//! Infrastructure adapters that implement application ports.
//!
//! These adapters wrap the existing infrastructure implementations
//! to provide clean port-based dependencies for the application layer.

use crate::backup::application::session_store::ImportSessionStore;
use crate::backup::domain::ImportState;
use crate::cloud_backup::application::ports::*;
use crate::cloud_backup::domain::{CloudBackupError, GoogleConnection};
use crate::cloud_backup::infrastructure::{DriveClient, OAuthService, OAuthTokens, SecureStorage};
use async_trait::async_trait;
use serde_json::Value;
use sqlx::SqlitePool;
use std::path::PathBuf;
use std::sync::Arc;
#[cfg(not(target_os = "android"))]
use std::{sync::Mutex, time::Duration};
#[cfg(not(target_os = "android"))]
use tokio::sync::oneshot;

type Result<T> = std::result::Result<T, CloudBackupError>;

/// OAuth port adapter for OAuthService
pub struct OAuthServiceAdapter {
    oauth_service: Arc<OAuthService>,
    storage: Arc<dyn SecureStorage>,
}

impl OAuthServiceAdapter {
    pub fn new(oauth_service: Arc<OAuthService>, storage: Arc<dyn SecureStorage>) -> Self {
        Self {
            oauth_service,
            storage,
        }
    }
}

#[async_trait]
impl GoogleOAuthPort for OAuthServiceAdapter {
    fn start_oauth_flow(&self, redirect_uri: &str) -> Result<(String, String, String)> {
        let (auth_url, pkce_verifier, csrf_token) =
            self.oauth_service.start_oauth_flow(redirect_uri)?;
        Ok((
            auth_url,
            pkce_verifier.secret().to_string(),
            csrf_token.secret().to_string(),
        ))
    }

    async fn complete_oauth_flow(
        &self,
        auth_code: String,
        pkce_verifier: String,
        redirect_uri: &str,
    ) -> Result<GoogleConnection> {
        self.oauth_service
            .complete_oauth_flow(
                auth_code,
                oauth2::PkceCodeVerifier::new(pkce_verifier),
                redirect_uri,
            )
            .await
    }

    async fn store_tokens(&self, tokens: &OAuthTokens) -> Result<()> {
        let account = self
            .storage
            .active_account()
            .await?
            .ok_or(CloudBackupError::NotConnected)?;
        self.storage.store_tokens(&account, tokens).await
    }

    async fn retrieve_tokens(&self) -> Result<Option<OAuthTokens>> {
        match self.storage.active_account().await? {
            Some(account) => self.storage.retrieve_tokens(&account).await,
            None => Ok(None),
        }
    }

    async fn clear_tokens(&self) -> Result<()> {
        match self.storage.active_account().await? {
            Some(account) => self.oauth_service.revoke_token(&account).await,
            None => Ok(()),
        }
    }

    async fn has_valid_tokens(&self) -> Result<bool> {
        Ok(self
            .retrieve_tokens()
            .await?
            .is_some_and(|tokens| !tokens.is_expired() || tokens.refresh_token_str().is_some()))
    }

    async fn refresh_token(&self, refresh_token: &str) -> Result<OAuthTokens> {
        let _ = refresh_token;
        Err(CloudBackupError::NotImplemented)
    }

    async fn get_stored_email(&self) -> Result<Option<String>> {
        self.storage.active_account().await
    }
}

/// Database snapshot adapter backed by SQLite's `VACUUM INTO`.
pub struct SqliteSnapshotAdapter {
    pool: SqlitePool,
    db_path: PathBuf,
}

impl SqliteSnapshotAdapter {
    pub fn new(pool: SqlitePool, db_path: PathBuf) -> Self {
        Self { pool, db_path }
    }
}

#[async_trait]
impl DatabaseSnapshotPort for SqliteSnapshotAdapter {
    async fn snapshot(&self) -> Result<Vec<u8>> {
        let failed = |error: String| {
            CloudBackupError::UnexpectedError(format!("Failed to copy the database: {error}"))
        };

        // Next to the database, where only the user has access; removed when dropped
        let parent = self
            .db_path
            .parent()
            .ok_or_else(|| failed("no parent directory".to_string()))?;
        let dir = tempfile::tempdir_in(parent).map_err(|e| failed(e.to_string()))?;
        let copy = dir.path().join("snapshot.sqlite");
        let copy_str = copy
            .to_str()
            .ok_or_else(|| failed("invalid path encoding".to_string()))?;

        sqlx::query("VACUUM INTO ?")
            .bind(copy_str)
            .execute(&self.pool)
            .await
            .map_err(|e| failed(e.to_string()))?;

        tokio::fs::read(&copy)
            .await
            .map_err(|e| failed(e.to_string()))
    }
}

/// Adapter that handles transport-specific OAuth authorization flow for desktop.
pub struct TauriOAuthFlowAdapter;

impl TauriOAuthFlowAdapter {
    pub fn new() -> Self {
        Self
    }

    #[cfg(not(target_os = "android"))]
    fn extract_auth_code(url: &str) -> Option<String> {
        url::Url::parse(url).ok().and_then(|parsed| {
            parsed
                .query_pairs()
                .find(|(k, _)| k == "code")
                .map(|(_, v)| v.to_string())
        })
    }
}

impl Default for TauriOAuthFlowAdapter {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl OAuthAuthorizationFlowPort for TauriOAuthFlowAdapter {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    async fn complete_connection(
        &self,
        oauth_port: Arc<dyn GoogleOAuthPort>,
    ) -> Result<GoogleConnection> {
        #[cfg(not(target_os = "android"))]
        {
            let (tx, rx) = oneshot::channel::<Result<String>>();
            let tx_cell = Arc::new(Mutex::new(Some(tx)));
            let tx_for_closure = tx_cell.clone();

            let port = tauri_plugin_oauth::start(move |url| {
                let maybe_sender = match tx_for_closure.lock() {
                    Ok(mut sender) => sender.take(),
                    Err(_) => {
                        tracing::warn!("OAuth callback sender mutex is poisoned");
                        None
                    }
                };

                if let Some(sender) = maybe_sender {
                    let send_result = match Self::extract_auth_code(&url) {
                        Some(code) => sender.send(Ok(code)),
                        None => sender.send(Err(CloudBackupError::OAuthFailed(
                            "No authorization code in callback URL".to_string(),
                        ))),
                    };
                    if send_result.is_err() {
                        tracing::warn!("OAuth callback receiver dropped before completion");
                    }
                }
            })
            .map_err(|error| {
                CloudBackupError::OAuthFailed(format!("Failed to start OAuth server: {error}"))
            })?;

            let redirect_uri = format!("http://127.0.0.1:{port}");
            let (auth_url, pkce_verifier, _csrf_token) =
                oauth_port.start_oauth_flow(&redirect_uri)?;

            tauri_plugin_opener::open_url(&auth_url, None::<&str>).map_err(|error| {
                CloudBackupError::OAuthFailed(format!("Failed to open OAuth URL: {error}"))
            })?;

            let auth_code = tokio::select! {
                result = rx => result.map_err(|_| CloudBackupError::OAuthCancelled)??,
                _ = tokio::time::sleep(Duration::from_secs(300)) => return Err(CloudBackupError::OAuthTimeout),
            };

            return oauth_port
                .complete_oauth_flow(auth_code, pkce_verifier, &redirect_uri)
                .await;
        }

        #[cfg(target_os = "android")]
        {
            let _ = oauth_port;
            Err(CloudBackupError::NotImplemented)
        }
    }
}

/// CloudBackup storage port adapter
pub struct CloudBackupStorageAdapter {
    drive_client: Arc<dyn DriveClient>,
}

impl CloudBackupStorageAdapter {
    pub fn new(drive_client: Arc<dyn DriveClient>) -> Self {
        Self { drive_client }
    }
}

#[async_trait]
impl CloudBackupStoragePort for CloudBackupStorageAdapter {
    async fn get_or_create_backup_folder(&self) -> Result<String> {
        self.drive_client.get_or_create_backup_folder().await
    }

    async fn upload_file(
        &self,
        folder_id: &str,
        file_name: &str,
        file_data: Vec<u8>,
        metadata: Value,
    ) -> Result<crate::cloud_backup::infrastructure::UploadedFile> {
        self.drive_client
            .upload_file(folder_id, file_name, file_data, metadata)
            .await
    }

    async fn download_file(&self, file_id: &str) -> Result<Vec<u8>> {
        self.drive_client.download_file(file_id).await
    }

    async fn list_files(
        &self,
        folder_id: &str,
    ) -> Result<Vec<crate::cloud_backup::infrastructure::DriveFile>> {
        self.drive_client.list_files(folder_id).await
    }

    async fn delete_file(&self, file_id: &str) -> Result<()> {
        self.drive_client.delete_file(file_id).await
    }

    async fn rename_file(&self, file_id: &str, new_name: &str) -> Result<()> {
        self.drive_client.rename_file(file_id, new_name).await
    }
}

/// Connectivity check port adapter
pub struct ConnectivityCheckAdapter;

impl ConnectivityCheckAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl Default for ConnectivityCheckAdapter {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl ConnectivityCheckPort for ConnectivityCheckAdapter {
    async fn is_online(&self) -> Result<bool> {
        Ok(crate::cloud_backup::infrastructure::is_online().await)
    }

    async fn watch_connectivity(&self) -> Result<tokio::sync::broadcast::Receiver<bool>> {
        // This requires starting the connectivity monitor in infrastructure
        // For now, return a dummy receiver that only sends initial state
        let (tx, rx) = tokio::sync::broadcast::channel(1);
        let _ = tx.send(crate::cloud_backup::infrastructure::is_online().await);
        Ok(rx)
    }
}

/// Import status port adapter backed by the application session store.
pub struct ImportStatusAdapter<'a> {
    store: &'a ImportSessionStore,
}

impl<'a> ImportStatusAdapter<'a> {
    pub fn new(store: &'a ImportSessionStore) -> Self {
        Self { store }
    }
}

#[async_trait]
impl ImportStatusPort for ImportStatusAdapter<'_> {
    async fn is_import_in_progress(&self) -> Result<bool> {
        Ok(self
            .store
            .any(|session| matches!(session.state, ImportState::Importing))
            .await)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backup::domain::ImportMode;
    use crate::backup::domain::{ArchiveFormat, DataContainerDto, ImportSession, ManifestDto};
    use crate::backup::interface::ExecuteImportArgs;
    use crate::backup::interface::import_handlers::execute_import_inner;
    use crate::cloud_backup::application::sync_backup;
    use crate::cloud_backup::infrastructure::mock::MockDriveClient;
    use crate::core::infrastructure::db::Database;
    use crate::state::AppState;
    use pretty_assertions::assert_eq;
    use serial_test::serial;
    use std::collections::HashMap;
    use std::task::Poll;

    #[derive(Default)]
    struct TestStorage {
        tokens: Mutex<HashMap<String, OAuthTokens>>,
        active: Mutex<Option<String>>,
    }

    #[async_trait]
    impl SecureStorage for TestStorage {
        async fn store_tokens(&self, user_id: &str, tokens: &OAuthTokens) -> Result<()> {
            self.tokens
                .lock()
                .expect("storage lock")
                .insert(user_id.to_string(), tokens.clone());
            Ok(())
        }

        async fn retrieve_tokens(&self, user_id: &str) -> Result<Option<OAuthTokens>> {
            Ok(self
                .tokens
                .lock()
                .expect("storage lock")
                .get(user_id)
                .cloned())
        }

        async fn delete_tokens(&self, user_id: &str) -> Result<()> {
            self.tokens.lock().expect("storage lock").remove(user_id);
            Ok(())
        }

        async fn has_tokens(&self, user_id: &str) -> Result<bool> {
            Ok(self.retrieve_tokens(user_id).await?.is_some())
        }

        async fn set_active_account(&self, user_id: &str) -> Result<()> {
            *self.active.lock().expect("storage lock") = Some(user_id.to_string());
            Ok(())
        }

        async fn active_account(&self) -> Result<Option<String>> {
            Ok(self.active.lock().expect("storage lock").clone())
        }

        async fn clear_active_account(&self) -> Result<()> {
            *self.active.lock().expect("storage lock") = None;
            Ok(())
        }
    }

    async fn adapter_with(refresh_token: Option<&str>, expires_in: i64) -> OAuthServiceAdapter {
        let storage = Arc::new(TestStorage::default());
        storage
            .store_tokens(
                "alice@example.com",
                &OAuthTokens::new(
                    "access".to_string(),
                    refresh_token.map(str::to_string),
                    chrono::Utc::now().timestamp() + expires_in,
                    "Bearer".to_string(),
                ),
            )
            .await
            .expect("tokens should store");
        storage
            .set_active_account("alice@example.com")
            .await
            .expect("account should store");
        let service = Arc::new(OAuthService::new("id".to_string(), storage.clone()));
        OAuthServiceAdapter::new(service, storage)
    }

    #[tokio::test]
    async fn it_should_find_the_tokens_of_the_connected_account() {
        let adapter = adapter_with(None, 3600).await;

        assert!(adapter.has_valid_tokens().await.expect("should read"));
        assert_eq!(
            adapter.get_stored_email().await.expect("should read"),
            Some("alice@example.com".to_string())
        );
    }

    #[tokio::test]
    async fn it_should_count_an_expired_token_as_connected_only_if_refreshable() {
        let refreshable = adapter_with(Some("refresh"), -10).await;
        let dead = adapter_with(None, -10).await;

        assert!(refreshable.has_valid_tokens().await.expect("should read"));
        assert!(!dead.has_valid_tokens().await.expect("should read"));
    }

    #[tokio::test]
    async fn it_should_include_changes_still_in_the_wal_in_the_snapshot() {
        let dir = tempfile::tempdir().expect("tempdir should be created");
        let db_path = dir.path().join("live.sqlite");
        let pool = Database::new_sqlite_pool(&db_path)
            .await
            .expect("db should open");
        sqlx::query("CREATE TABLE seed (id INTEGER PRIMARY KEY)")
            .execute(&pool)
            .await
            .expect("table should be created");
        sqlx::query("INSERT INTO seed (id) VALUES (1), (2), (3)")
            .execute(&pool)
            .await
            .expect("rows should be inserted");

        let bytes = SqliteSnapshotAdapter::new(pool.clone(), db_path)
            .snapshot()
            .await
            .expect("snapshot should succeed");

        let copy_path = dir.path().join("copy.sqlite");
        std::fs::write(&copy_path, bytes).expect("copy should be writable");
        let copy = Database::new_sqlite_pool(&copy_path)
            .await
            .expect("copy should open");
        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM seed")
            .fetch_one(&copy)
            .await
            .expect("copy should be readable");
        assert_eq!(count, 3);
    }

    struct Offline;

    #[async_trait]
    impl ConnectivityCheckPort for Offline {
        async fn is_online(&self) -> Result<bool> {
            Ok(false)
        }

        async fn watch_connectivity(&self) -> Result<tokio::sync::broadcast::Receiver<bool>> {
            Err(CloudBackupError::NotImplemented)
        }
    }

    /// Try a backup while offline: it stops before the snapshot, and the mock refuses any call.
    async fn try_backup(state: &AppState) -> CloudBackupError {
        sync_backup(
            Arc::new(SqliteSnapshotAdapter::new(state.db_pool(), PathBuf::new())),
            Arc::new(CloudBackupStorageAdapter::new(Arc::new(
                MockDriveClient::new(),
            ))),
            Arc::new(Offline),
            Arc::new(ImportStatusAdapter::new(&state.import_session_store)),
            &|| Box::pin(async { Ok(0) }),
            &|| Box::pin(async { Ok(0) }),
        )
        .await
        .expect_err("no backup should be made while offline")
    }

    #[sqlx::test(migrations = "./migrations")]
    #[serial]
    async fn it_should_refuse_a_backup_only_while_an_import_runs(pool: SqlitePool) {
        let state = AppState::for_test(pool);
        let mut session = ImportSession::new(PathBuf::from("/tmp/unused.zip"), ArchiveFormat::Zip);
        session.validated_manifest = Some(ManifestDto {
            schema: None,
            version: "2.0".to_string(),
            exported_at: None,
            source: None,
            data: DataContainerDto::default(),
        });
        let session_id = session.id.clone();
        state.import_session_store.insert(session).await;
        let mut import = Box::pin(execute_import_inner(
            &state,
            ExecuteImportArgs {
                session_id,
                mode: ImportMode::Merge,
            },
        ));
        // Start the import, then leave it waiting for the database
        let started = std::future::poll_fn(|cx| Poll::Ready(import.as_mut().poll(cx))).await;
        assert!(started.is_pending());

        assert!(matches!(
            try_backup(&state).await,
            CloudBackupError::ImportInProgress
        ));

        import.await.expect("import should succeed");
        assert!(matches!(
            try_backup(&state).await,
            CloudBackupError::OfflineError
        ));
    }
}
