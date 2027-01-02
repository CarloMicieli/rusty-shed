use crate::app_uow::{AppUnitOfWork, AppUowFactory, ReadSession};
use crate::backup::application::ImportSessionStore;
use crate::core::infrastructure::db::Database;
use crate::core::infrastructure::error::CommandError;
use crate::core::infrastructure::unit_of_work::SqliteUowFactory;
use crate::media::application::{ImageCodecPort, MediaStoragePort};
use crate::media::domain::StorageError;
use crate::media::infrastructure::{FileStoragePortImpl, ImageCodecPortImpl};
use crate::purchases::application::PurchasePricing;
#[cfg(test)]
use crate::purchases::application::pricing_testing as testing;
use parking_lot::RwLock;
use sqlx::sqlite::SqlitePool;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use tokio::sync::Mutex;

/// Lightweight sync operation state stored independent of domain types.
pub struct SyncState {
    pub operation_id: Option<String>,
    pub is_syncing: bool,
    pub progress_percent: f32,
    pub status_message: String,
}

/// Application-wide state managed by Tauri.
///
/// `AppState` is intended to be stored via `tauri::Builder::manage(...)` and
/// accessed in command handlers using `tauri::State<'_, AppState>`.
///
/// The struct contains a lightweight readiness flag (`initialized`) and a
/// `SqlitePool` instance (`db_pool`) that is cloned for callers. The
/// `initialized` flag is an `AtomicBool` so reads/writes are lock-free and
/// safe to perform from multiple threads.
///
/// Concurrency notes:
/// - Tauri stores managed state behind `Arc`, so `tauri::State<'_, AppState>` is
///   a cheap reference and can be used in async command handlers.
/// - `SqlitePool` itself is a cloneable handle to an internal pool and is
///   designed to be shared across threads. The `db_pool()` accessor clones the
///   handle for the caller.
/// - Mutable fields use `parking_lot::RwLock` to allow concurrent reads for
///   read-heavy operations (e.g., checking sync status, getting paths).
pub struct AppState {
    initialized: AtomicBool,
    /// Held while the database is initialized, so that it happens once.
    initialization: Mutex<()>,
    /// Raw pool – kept for direct uses outside the Unit of Work path
    /// (migrations, backups, import/export, cloud sync).
    db_pool: SqlitePool,
    /// Pool of the read sessions, whose connections refuse to write.
    read_pool: SqlitePool,
    /// Factory for creating Units of Work and read sessions in command handlers.
    uow_factory: Arc<dyn AppUowFactory>,
    /// Folder that contains the folders of the images.
    media_root: PathBuf,
    image_storage: FileStoragePortImpl,
    image_codec: ImageCodecPortImpl,
    /// Resolved path to the SQLite database file.
    db_path: PathBuf,
    /// Resolved path to the application log directory.
    log_dir: PathBuf,
    /// Email of the currently connected Google account (None if not connected).
    connected_email: RwLock<Option<String>>,
    /// Current cloud backup sync operation state.
    sync_state: RwLock<SyncState>,
    /// ISO 8601 timestamp of the last successful cloud backup sync.
    last_sync_at: RwLock<Option<String>>,
    /// Active import sessions.
    pub import_session_store: ImportSessionStore,
    /// Values the purchases in the currency of the user.
    pricing: PurchasePricing,
}

impl AppState {
    /// Create a new `AppState` wrapping an existing `SqlitePool`.
    pub fn new(
        db_pool: SqlitePool,
        media_root: PathBuf,
        db_path: PathBuf,
        log_dir: PathBuf,
        pricing: PurchasePricing,
    ) -> Self {
        let read_pool = Database::read_only_pool(&db_pool);
        let uow_factory = Arc::new(SqliteUowFactory::new(db_pool.clone(), read_pool.clone()));
        Self {
            initialized: AtomicBool::new(false),
            initialization: Mutex::new(()),
            db_pool,
            read_pool,
            uow_factory,
            image_storage: FileStoragePortImpl::new(media_root.clone()),
            image_codec: ImageCodecPortImpl::new(&media_root),
            media_root,
            db_path,
            log_dir,
            connected_email: RwLock::new(None),
            sync_state: RwLock::new(SyncState {
                operation_id: None,
                is_syncing: false,
                progress_percent: 0.0,
                status_message: String::new(),
            }),
            last_sync_at: RwLock::new(None),
            import_session_store: ImportSessionStore::new(),
            pricing,
        }
    }

    /// Create an `AppState` with a custom `AppUowFactory` – used in tests to
    /// inject a mock Unit of Work without a real SQLite database.
    #[cfg(test)]
    pub fn new_with_factory(db_pool: SqlitePool, uow_factory: Arc<dyn AppUowFactory>) -> Self {
        let read_pool = Database::read_only_pool(&db_pool);
        Self {
            initialized: AtomicBool::new(false),
            initialization: Mutex::new(()),
            db_pool,
            read_pool,
            uow_factory,
            image_storage: FileStoragePortImpl::new(PathBuf::new()),
            image_codec: ImageCodecPortImpl::new(Path::new("")),
            media_root: PathBuf::new(),
            db_path: PathBuf::new(),
            log_dir: PathBuf::new(),
            connected_email: RwLock::new(None),
            sync_state: RwLock::new(SyncState {
                operation_id: None,
                is_syncing: false,
                progress_percent: 0.0,
                status_message: String::new(),
            }),
            last_sync_at: RwLock::new(None),
            import_session_store: ImportSessionStore::new(),
            pricing: testing::pricing_with(None).0,
        }
    }

    /// Mark the database as initialized.
    pub fn set_initialized(&self) {
        self.initialized.store(true, Ordering::SeqCst);
    }

    /// Return whether the database is considered initialized.
    pub fn is_initialized(&self) -> bool {
        self.initialized.load(Ordering::SeqCst)
    }

    /// Run `initialize` unless the database is already initialized.
    ///
    /// A call made while another one is running waits for it, and runs only if that one failed.
    pub async fn initialize_once<E>(
        &self,
        initialize: impl Future<Output = Result<(), E>>,
    ) -> Result<(), E> {
        let _guard = self.initialization.lock().await;
        if !self.is_initialized() {
            initialize.await?;
            self.set_initialized();
        }
        Ok(())
    }

    /// Return the service that values purchases in the currency of the user.
    pub fn pricing(&self) -> &PurchasePricing {
        &self.pricing
    }

    /// Return a cloned `SqlitePool` handle for use by callers.
    pub fn db_pool(&self) -> SqlitePool {
        self.db_pool.clone()
    }

    /// Return the folder that contains the folders of the images, for the backups.
    pub fn media_root(&self) -> &Path {
        &self.media_root
    }

    /// Return the storage of the images.
    pub fn image_storage(&self) -> &dyn MediaStoragePort {
        &self.image_storage
    }

    /// Return the converter of the images that the web view cannot read or write.
    pub fn image_codec(&self) -> &dyn ImageCodecPort {
        &self.image_codec
    }

    /// Create the folders of the images, and remove old previews. Call it once, at startup.
    pub async fn prepare_image_storage(&self) -> Result<(), StorageError> {
        self.image_codec.clear_previews().await?;
        self.image_storage.prepare().await
    }

    /// Return a reference to the resolved database file path.
    pub fn db_path(&self) -> &Path {
        &self.db_path
    }

    /// Return a reference to the resolved application log directory.
    pub fn log_dir(&self) -> &Path {
        &self.log_dir
    }

    /// Create a new `AppUnitOfWork` via the injected factory, for a command that writes.
    pub async fn unit_of_work(&self) -> Result<Box<dyn AppUnitOfWork>, CommandError> {
        self.uow_factory.create_uow().await
    }

    /// Open a [`ReadSession`] for one query.
    ///
    /// It sees everything saved before it was opened, and does not wait for writers. Do not keep
    /// it: it goes on showing the data from when it was opened.
    pub async fn read_session(&self) -> Result<ReadSession, CommandError> {
        self.uow_factory.create_read_session().await
    }

    /// Close every connection to the database. The pools cannot be opened again.
    ///
    /// The connections that can write are the last to close, because SQLite then copies the
    /// write-ahead log into the database file.
    pub fn close_database(&self) -> impl Future<Output = ()> + Send + 'static {
        let (read_pool, db_pool) = (self.read_pool.clone(), self.db_pool.clone());
        async move {
            read_pool.close().await;
            db_pool.close().await;
        }
    }

    /// Return the email of the currently connected Google account.
    pub fn connected_email(&self) -> Option<String> {
        self.connected_email.read().clone()
    }

    /// Set (or clear) the connected Google account email.
    pub fn set_connected_email(&self, email: Option<String>) {
        *self.connected_email.write() = email;
    }

    /// Return a snapshot of the current sync operation state.
    pub fn sync_state(&self) -> (Option<String>, bool, f32, String) {
        let s = self.sync_state.read();
        (
            s.operation_id.clone(),
            s.is_syncing,
            s.progress_percent,
            s.status_message.clone(),
        )
    }

    /// Update the current sync operation state.
    pub fn set_sync_state(
        &self,
        operation_id: Option<String>,
        is_syncing: bool,
        progress_percent: f32,
        status_message: impl Into<String>,
    ) {
        let mut s = self.sync_state.write();
        s.operation_id = operation_id;
        s.is_syncing = is_syncing;
        s.progress_percent = progress_percent;
        s.status_message = status_message.into();
    }

    /// Atomically update multiple fields of the sync state using a closure.
    ///
    /// The closure receives a mutable reference to `SyncState` and can modify
    /// any combination of its fields in a single, lock-protected operation.
    ///
    /// Prefer this method over multiple separate calls to [`AppState::set_sync_state`]
    /// when you need to change several fields at once without releasing the write
    /// lock between individual field assignments. This prevents intermediate states
    /// from being observed by concurrent readers.
    ///
    /// # Thread Safety
    ///
    /// This method acquires a `parking_lot::RwLock` write guard for the duration
    /// of the closure. All other readers and writers are blocked until the closure
    /// returns and the guard is dropped.
    pub fn update_sync_state<F: FnOnce(&mut SyncState)>(&self, f: F) {
        let mut s = self.sync_state.write();
        f(&mut s);
    }

    /// Return the ISO 8601 timestamp of the last successful cloud backup.
    pub fn last_sync_at(&self) -> Option<String> {
        self.last_sync_at.read().clone()
    }

    /// Set the last successful cloud backup timestamp.
    pub fn set_last_sync_at(&self, timestamp: Option<String>) {
        *self.last_sync_at.write() = timestamp;
    }

    /// Create an `AppState` backed by the given pool with no image folders.
    ///
    /// Intended for use in `#[sqlx::test]` tests where the pool is provided by
    /// the test harness and no real filesystem paths are needed.
    #[cfg(test)]
    pub fn for_test(pool: SqlitePool) -> Self {
        Self::for_test_with(pool, PathBuf::new())
    }

    /// Like [`Self::for_test`], with a folder for the images.
    ///
    /// Purchases are valued in euros, and there is no connection to obtain exchange rates.
    #[cfg(test)]
    pub fn for_test_with(pool: SqlitePool, media_root: PathBuf) -> Self {
        let pricing = testing::pricing_with(None).0;
        Self::new(pool, media_root, PathBuf::new(), PathBuf::new(), pricing)
    }

    /// Replace how purchases are valued.
    #[cfg(test)]
    pub fn with_pricing(mut self, pricing: PurchasePricing) -> Self {
        self.pricing = pricing;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{check_database_inner, has_user_records_inner, init_database_inner};
    use pretty_assertions::assert_eq;

    /// A restore replaces the database file, so that no connection may be left on it.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_close_both_pools_with_the_database(pool: SqlitePool) {
        let state = AppState::for_test(pool.clone());
        drop(state.read_session().await.expect("session"));

        state.close_database().await;

        assert!(pool.is_closed());
        assert!(state.read_session().await.is_err());
        assert!(state.unit_of_work().await.is_err());
    }

    /// A page that is reloaded during startup asks for the initialization again.
    #[tokio::test]
    async fn it_should_initialize_the_database_once() {
        let folder = tempfile::tempdir().expect("folder");
        let pool = Database::new_sqlite_pool(&folder.path().join("database.sqlite"))
            .await
            .expect("pool");
        let state = AppState::for_test(pool);

        let outcomes = tokio::join!(
            init_database_inner(&state),
            init_database_inner(&state),
            init_database_inner(&state),
        );

        assert!(outcomes.0.is_ok(), "{:?}", outcomes.0);
        assert!(outcomes.1.is_ok(), "{:?}", outcomes.1);
        assert!(outcomes.2.is_ok(), "{:?}", outcomes.2);
        assert!(state.is_initialized());
    }

    #[tokio::test]
    async fn it_should_tell_the_records_of_the_user_from_those_of_the_app() {
        let folder = tempfile::tempdir().expect("folder");
        let pool = Database::new_sqlite_pool(&folder.path().join("database.sqlite"))
            .await
            .expect("pool");
        let state = AppState::for_test(pool.clone());

        // A new installation, whose tables must wait for the end of the welcome
        assert!(!has_user_records_inner(&state).await.expect("no tables"));
        assert!(!Database::has_tables(&pool).await.expect("tables"));
        assert!(!state.is_initialized());

        init_database_inner(&state).await.expect("initialized");
        assert!(!has_user_records_inner(&state).await.expect("seeded"));

        sqlx::query("INSERT INTO sellers (id, name, type) VALUES ('mine', 'My shop', 'SHOP')")
            .execute(&pool)
            .await
            .expect("seller");
        assert!(has_user_records_inner(&state).await.expect("with data"));
    }

    /// A file with the header of a database, but nothing else that can be read.
    async fn damaged_database(folder: &Path) -> Vec<u8> {
        let path = folder.join("healthy.sqlite");
        let pool = Database::new_sqlite_pool(&path).await.expect("pool");
        Database::run_migrations(&pool).await.expect("migrations");
        pool.close().await;
        let mut bytes = std::fs::read(&path).expect("the file should be readable");
        std::fs::remove_file(&path).expect("the file should be removable");
        bytes[100..].fill(0xff);
        bytes
    }

    #[tokio::test]
    async fn it_should_report_a_damaged_database_and_leave_it_as_it_is() {
        let folder = tempfile::tempdir().expect("folder");
        let damaged = damaged_database(folder.path()).await;
        let path = folder.path().join("database.sqlite");

        for content in [b"not a database, but the only copy".to_vec(), damaged] {
            std::fs::write(&path, &content).expect("the file should be writable");
            let state =
                AppState::for_test(Database::lazy_sqlite_pool(&path).expect("a pool without file"));

            let checked = check_database_inner(&state).await;
            assert!(
                matches!(checked, Err(CommandError::DatabaseError { .. })),
                "{checked:?}"
            );
            let initialized = init_database_inner(&state).await;
            assert!(
                matches!(initialized, Err(CommandError::DatabaseError { .. })),
                "{initialized:?}"
            );
            state.close_database().await;
            assert!(content == std::fs::read(&path).expect("the file should still be there"));

            // The user moves the file away, and tries again
            std::fs::remove_file(&path).expect("the file should be removable");
            let state =
                AppState::for_test(Database::lazy_sqlite_pool(&path).expect("a pool without file"));
            let checked = check_database_inner(&state).await;
            assert!(checked.is_ok(), "{checked:?}");
            state.close_database().await;
        }
    }

    #[sqlx::test]
    async fn it_should_allow_repeating_a_failed_initialization(pool: SqlitePool) {
        let state = AppState::for_test(pool);

        let failed = state.initialize_once(async { Err("no disk space") }).await;
        assert_eq!(failed, Err("no disk space"));
        assert!(!state.is_initialized());

        assert_eq!(
            state.initialize_once(async { Ok::<_, &str>(()) }).await,
            Ok(())
        );
        assert!(state.is_initialized());
    }
}
