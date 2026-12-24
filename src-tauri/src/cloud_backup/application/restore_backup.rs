use crate::cloud_backup::application::operation_lock::{OperationType, try_acquire_lock};
use crate::cloud_backup::application::ports::CloudBackupStoragePort;
use crate::cloud_backup::domain::{
    CloudBackupError, RestoreCompleteEvent, Result, dtos::RestoreBackupArgs,
};
use chrono::Utc;
use flate2::read::GzDecoder;
use std::future::Future;
use std::io::Read;
use std::path::Path;
use std::sync::Arc;

/// SQLite database file magic bytes (the string "SQLite format 3\000")
const SQLITE_MAGIC: &[u8] = b"SQLite format 3\x00";

/// Restore database from a backup.
///
/// # Process
/// 1. Acquire operation lock
/// 2. Validate "RESTORE" confirmation
/// 3. Check online status
/// 4. Download and decompress backup from Drive
/// 5. Validate SQLite integrity (magic bytes)
/// 6. Close DB connections
/// 7. Create safety backup of current DB and atomically replace the file
/// 8. Call `restart` with the outcome, as the closed connections cannot be reopened.
///    It is not called when the restore fails before closing them.
#[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn restore_backup<P: CloudBackupStoragePort, F, Fut, C, CFut, R>(
    args: RestoreBackupArgs,
    db_path: &Path,
    storage_port: Arc<P>,
    online_check: F,
    close_database: C,
    restart: R,
) -> Result<RestoreCompleteEvent>
where
    F: Fn() -> Fut,
    Fut: Future<Output = bool>,
    C: FnOnce() -> CFut,
    CFut: Future<Output = ()>,
    R: FnOnce(bool),
{
    // Acquire operation lock to prevent concurrent restores
    let _lock = try_acquire_lock(OperationType::Restore)?;

    validate_confirmation(&args.confirmation)?;
    ensure_online_with(&online_check).await?;

    restore_backup_core(args, db_path, storage_port, close_database, restart).await
}

fn validate_confirmation(confirmation: &str) -> Result<()> {
    if confirmation == "RESTORE" {
        Ok(())
    } else {
        Err(CloudBackupError::InvalidConfirmation)
    }
}

async fn ensure_online_with<F, Fut>(online_check: &F) -> Result<()>
where
    F: Fn() -> Fut,
    Fut: Future<Output = bool>,
{
    if !online_check().await {
        return Err(CloudBackupError::OfflineError);
    }

    Ok(())
}

async fn restore_backup_core<P: CloudBackupStoragePort, C, CFut, R>(
    args: RestoreBackupArgs,
    db_path: &Path,
    storage_port: Arc<P>,
    close_database: C,
    restart: R,
) -> Result<RestoreCompleteEvent>
where
    C: FnOnce() -> CFut,
    CFut: Future<Output = ()>,
    R: FnOnce(bool),
{
    let backup_id = args.backup_id;

    // Download backup file
    let compressed_data = storage_port.download_file(&backup_id).await?;

    // Decompress the backup
    let decompressed_data = decompress_backup(&compressed_data)?;

    // Validate SQLite integrity (check magic bytes)
    validate_sqlite_integrity(&decompressed_data)?;

    // Only now that the backup is known to be good: a failed download must
    // leave the app with a working database
    close_database().await;
    let replaced = replace_closed_database(db_path, &decompressed_data).await;
    // The closed connections cannot be reopened, so even a failure needs a restart
    restart(replaced.is_ok());
    replaced.map_err(announce_restart)?;

    Ok(RestoreCompleteEvent {
        backup_id,
        restored_at: Utc::now().to_rfc3339(),
    })
}

/// Tell the user why the app is about to restart.
fn announce_restart(error: CloudBackupError) -> CloudBackupError {
    match error {
        CloudBackupError::RestoreError(reason) => CloudBackupError::RestoreError(format!(
            "{reason} The app will restart, then you can try again."
        )),
        other => other,
    }
}

/// Replace the file of a closed database, keeping a copy of the current one.
async fn replace_closed_database(db_path: &Path, data: &[u8]) -> Result<()> {
    remove_wal_files(db_path).await?;
    create_safety_backup(db_path).await?;
    replace_database(db_path, data).await
}

/// Decompress a gzip-compressed backup
fn decompress_backup(compressed_data: &[u8]) -> Result<Vec<u8>> {
    let mut decoder = GzDecoder::new(compressed_data);
    let mut decompressed = Vec::new();
    decoder
        .read_to_end(&mut decompressed)
        .map_err(|e| CloudBackupError::CompressionError(format!("Decompression failed: {}", e)))?;

    Ok(decompressed)
}

/// Validate that the decompressed data is a valid SQLite database.
///
/// Checks the 16-byte SQLite header magic string at byte offset 0.
fn validate_sqlite_integrity(data: &[u8]) -> Result<()> {
    if data.len() < SQLITE_MAGIC.len() {
        return Err(CloudBackupError::IntegrityCheckFailed(
            "File too small to be a SQLite database".to_string(),
        ));
    }

    if &data[..SQLITE_MAGIC.len()] != SQLITE_MAGIC {
        return Err(CloudBackupError::IntegrityCheckFailed(
            "Invalid SQLite magic bytes — backup may be corrupted".to_string(),
        ));
    }

    Ok(())
}

/// Remove the WAL files of the closed database.
///
/// SQLite could replay a leftover WAL onto the restored file and corrupt it.
/// Closing the last connection empties the WAL, so one with content means that
/// something still uses the database, and its changes are not in the main file.
async fn remove_wal_files(db_path: &Path) -> Result<()> {
    for suffix in ["-wal", "-shm"] {
        let mut path = db_path.as_os_str().to_owned();
        path.push(suffix);

        let Ok(metadata) = tokio::fs::metadata(&path).await else {
            continue;
        };
        if suffix == "-wal" && metadata.len() > 0 {
            return Err(CloudBackupError::RestoreError(
                "The database is still in use.".to_string(),
            ));
        }
        tokio::fs::remove_file(&path).await.map_err(|e| {
            CloudBackupError::RestoreError(format!("Failed to remove WAL file: {}", e))
        })?;
    }

    Ok(())
}

/// Create a safety backup before replacing database
async fn create_safety_backup(db_path: &Path) -> Result<()> {
    // Create backup path with timestamp
    let timestamp = chrono::Utc::now().format("%Y%m%d_%H%M%S");
    let backup_path = db_path.with_extension(format!("backup_{}.sqlite", timestamp));

    // Check if original exists
    if tokio::fs::metadata(db_path).await.is_err() {
        // No existing database, nothing to backup
        return Ok(());
    }

    // Copy current database to backup
    tokio::fs::copy(db_path, &backup_path).await.map_err(|e| {
        CloudBackupError::RestoreError(format!("Failed to create safety backup: {}", e))
    })?;

    tracing::info!("Created safety backup at: {}", backup_path.display());

    Ok(())
}

/// Replace database file with restored data
async fn replace_database(db_path: &Path, data: &[u8]) -> Result<()> {
    // Write to a temporary file first
    let temp_path = db_path.with_extension("tmp");

    tokio::fs::write(&temp_path, data).await.map_err(|e| {
        CloudBackupError::RestoreError(format!("Failed to write temporary file: {}", e))
    })?;

    // Atomic rename
    tokio::fs::rename(&temp_path, db_path).await.map_err(|e| {
        // Try to clean up temp file
        let _ = std::fs::remove_file(&temp_path);
        CloudBackupError::RestoreError(format!("Failed to replace database: {}", e))
    })?;

    tracing::info!("Database restored successfully");

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cloud_backup::domain::UploadedFile;
    use crate::cloud_backup::domain::dtos::RestoreBackupArgs;
    use async_trait::async_trait;
    use pretty_assertions::assert_eq;
    use std::io::Write;
    use std::sync::Arc;
    use tempfile::tempdir;

    struct TestStoragePort {
        backup_data: Vec<u8>,
    }

    #[async_trait]
    impl CloudBackupStoragePort for TestStoragePort {
        async fn get_or_create_backup_folder(&self) -> Result<String> {
            Ok("folder-id".to_string())
        }

        async fn upload_file(
            &self,
            _folder_id: &str,
            _file_name: &str,
            _file_data: Vec<u8>,
            _metadata: serde_json::Value,
        ) -> Result<UploadedFile> {
            Err(CloudBackupError::NotImplemented)
        }

        async fn download_file(&self, _file_id: &str) -> Result<Vec<u8>> {
            Ok(self.backup_data.clone())
        }

        async fn list_files(
            &self,
            _folder_id: &str,
        ) -> Result<Vec<crate::cloud_backup::domain::DriveFile>> {
            Ok(Vec::new())
        }

        async fn delete_file(&self, _file_id: &str) -> Result<()> {
            Ok(())
        }

        async fn rename_file(&self, _file_id: &str, _new_name: &str) -> Result<()> {
            Ok(())
        }
    }

    #[test]
    fn it_should_decompress_a_backup() {
        // Create test data and compress it
        let original = b"test database content";
        let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        encoder.write_all(original).unwrap();
        let compressed = encoder.finish().unwrap();

        // Decompress and verify
        let decompressed = decompress_backup(&compressed).unwrap();
        assert_eq!(decompressed, original);
    }

    #[test]
    fn it_should_accept_a_valid_sqlite_database() {
        let mut data = Vec::new();
        data.extend_from_slice(SQLITE_MAGIC);
        data.extend_from_slice(&[0u8; 100]);
        assert!(validate_sqlite_integrity(&data).is_ok());
    }

    #[test]
    fn it_should_reject_an_invalid_sqlite_database() {
        let data = b"not a sqlite file at all";
        let err = validate_sqlite_integrity(data).unwrap_err();
        assert!(matches!(err, CloudBackupError::IntegrityCheckFailed(_)));
    }

    #[test]
    fn it_should_reject_a_too_small_sqlite_database() {
        let data = b"small";
        let err = validate_sqlite_integrity(data).unwrap_err();
        assert!(matches!(err, CloudBackupError::IntegrityCheckFailed(_)));
    }

    #[tokio::test]
    async fn it_should_replace_the_db_with_the_downloaded_sqlite() {
        let tmp = tempdir().expect("tempdir should be created");
        let db_path = tmp.path().join("app.sqlite");
        std::fs::write(&db_path, b"old database bytes").expect("seed db should be writable");

        let mut sqlite_bytes = Vec::from(SQLITE_MAGIC);
        sqlite_bytes.extend_from_slice(&[1_u8; 256]);

        let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        encoder
            .write_all(&sqlite_bytes)
            .expect("compressing sqlite bytes should work");
        let compressed = encoder.finish().expect("finishing encoder should work");

        let storage = Arc::new(TestStoragePort {
            backup_data: compressed,
        });

        let result = restore_backup_core(
            RestoreBackupArgs {
                backup_id: "backup-123".to_string(),
                confirmation: "RESTORE".to_string(),
            },
            &db_path,
            storage,
            || async {},
            |_| {},
        )
        .await;

        assert!(result.is_ok());
        let event = result.unwrap();
        assert_eq!(event.backup_id, "backup-123");

        let replaced_data = std::fs::read(&db_path).expect("should be able to read replaced file");
        assert_eq!(&replaced_data[..SQLITE_MAGIC.len()], SQLITE_MAGIC);
    }

    #[tokio::test]
    async fn it_should_keep_the_database_open_when_the_backup_is_bad() {
        let tmp = tempdir().expect("tempdir should be created");
        let db_path = tmp.path().join("app.sqlite");
        std::fs::write(&db_path, b"old database bytes").expect("seed db should be writable");
        let closed = std::sync::atomic::AtomicBool::new(false);
        let mut restarted = false;

        let result = restore_backup_core(
            RestoreBackupArgs {
                backup_id: "backup-123".to_string(),
                confirmation: "RESTORE".to_string(),
            },
            &db_path,
            Arc::new(TestStoragePort {
                backup_data: b"not gzip".to_vec(),
            }),
            || async { closed.store(true, std::sync::atomic::Ordering::SeqCst) },
            |_| restarted = true,
        )
        .await;

        assert!(result.is_err());
        assert!(!closed.load(std::sync::atomic::Ordering::SeqCst));
        assert!(!restarted);
        assert_eq!(
            std::fs::read(&db_path).expect("db should be readable"),
            b"old database bytes"
        );
    }

    #[tokio::test]
    async fn it_should_refuse_to_remove_a_wal_with_content() {
        let tmp = tempdir().expect("tempdir should be created");
        let db_path = tmp.path().join("app.sqlite");
        let wal_path = tmp.path().join("app.sqlite-wal");

        std::fs::write(&wal_path, b"changes").expect("wal should be writable");
        assert!(remove_wal_files(&db_path).await.is_err());
        assert!(wal_path.exists());

        std::fs::write(&wal_path, b"").expect("wal should be writable");
        assert!(remove_wal_files(&db_path).await.is_ok());
        assert!(!wal_path.exists());
    }

    /// A compressed backup that passes the integrity check
    fn compressed_sqlite() -> Vec<u8> {
        let mut bytes = Vec::from(SQLITE_MAGIC);
        bytes.extend_from_slice(&[1_u8; 256]);
        let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        encoder.write_all(&bytes).expect("compression should work");
        encoder.finish().expect("compression should finish")
    }

    /// Restores a good backup over `db_path`, returning what the restart was told
    async fn restore_good_backup(db_path: &Path) -> (Result<RestoreCompleteEvent>, Option<bool>) {
        let mut restarted = None;
        let result = restore_backup_core(
            RestoreBackupArgs {
                backup_id: "backup-123".to_string(),
                confirmation: "RESTORE".to_string(),
            },
            db_path,
            Arc::new(TestStoragePort {
                backup_data: compressed_sqlite(),
            }),
            || async {},
            |restored| restarted = Some(restored),
        )
        .await;
        (result, restarted)
    }

    #[tokio::test]
    async fn it_should_restart_after_a_restore() {
        let tmp = tempdir().expect("tempdir should be created");
        let db_path = tmp.path().join("app.sqlite");
        std::fs::write(&db_path, b"old database bytes").expect("seed db should be writable");

        let (result, restarted) = restore_good_backup(&db_path).await;

        assert!(result.is_ok());
        assert_eq!(restarted, Some(true));
    }

    #[tokio::test]
    async fn it_should_restart_when_a_restore_fails_after_closing_the_database() {
        let tmp = tempdir().expect("tempdir should be created");
        let db_path = tmp.path().join("app.sqlite");
        std::fs::write(&db_path, b"old database bytes").expect("seed db should be writable");
        std::fs::write(tmp.path().join("app.sqlite-wal"), b"changes")
            .expect("wal should be writable");

        let (result, restarted) = restore_good_backup(&db_path).await;

        assert!(matches!(
            result,
            Err(CloudBackupError::RestoreError(reason)) if reason.contains("will restart")
        ));
        assert_eq!(restarted, Some(false));
        assert_eq!(
            std::fs::read(&db_path).expect("db should be readable"),
            b"old database bytes"
        );
    }

    #[tokio::test]
    async fn it_should_keep_a_safety_copy_of_the_replaced_database() {
        let tmp = tempdir().expect("tempdir should be created");
        let db_path = tmp.path().join("app.sqlite");
        std::fs::write(&db_path, b"old database bytes").expect("seed db should be writable");

        let (result, _) = restore_good_backup(&db_path).await;

        assert!(result.is_ok());
        let copies: Vec<_> = std::fs::read_dir(tmp.path())
            .expect("dir should be readable")
            .map(|entry| entry.expect("entry should be readable").path())
            .filter(|path| path.to_string_lossy().contains(".backup_"))
            .collect();
        assert_eq!(copies.len(), 1);
        assert_eq!(
            std::fs::read(&copies[0]).expect("copy should be readable"),
            b"old database bytes"
        );
    }

    #[test]
    fn it_should_accept_a_valid_confirmation() {
        assert!(validate_confirmation("RESTORE").is_ok());
    }

    #[test]
    fn it_should_reject_an_invalid_confirmation() {
        let err = validate_confirmation("restore").unwrap_err();
        assert!(matches!(err, CloudBackupError::InvalidConfirmation));
    }

    #[tokio::test]
    async fn it_should_succeed_when_online() {
        let result = ensure_online_with(&|| async { true }).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn it_should_fail_when_offline() {
        let err = ensure_online_with(&|| async { false }).await.unwrap_err();
        assert!(matches!(err, CloudBackupError::OfflineError));
    }
}
