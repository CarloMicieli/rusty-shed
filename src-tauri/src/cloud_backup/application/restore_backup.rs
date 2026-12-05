use crate::cloud_backup::application::operation_lock::{OperationType, try_acquire_lock};
use crate::cloud_backup::domain::{
    CloudBackupError, RestoreCompleteEvent, Result, dtos::RestoreBackupArgs,
};
use crate::cloud_backup::application::ports::CloudBackupStoragePort;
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
/// 6. Create safety backup of current DB
/// 7. Close DB connections and atomically replace the file
/// 8. Caller emits `cloud-backup://restore-complete` event for frontend reload
#[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn restore_backup<P: CloudBackupStoragePort, F, Fut>(
    args: RestoreBackupArgs,
    db_path: &Path,
    storage_port: Arc<P>,
    online_check: F,
) -> Result<RestoreCompleteEvent>
where
    F: Fn() -> Fut,
    Fut: Future<Output = bool>,
{
    // Acquire operation lock to prevent concurrent restores
    let _lock = try_acquire_lock(OperationType::Restore)?;

    validate_confirmation(&args.confirmation)?;
    ensure_online_with(&online_check).await?;

    restore_backup_core(args, db_path, storage_port).await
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

async fn restore_backup_core<P: CloudBackupStoragePort>(
    args: RestoreBackupArgs,
    db_path: &Path,
    storage_port: Arc<P>,
) -> Result<RestoreCompleteEvent> {
    let backup_id = args.backup_id;

    // Download backup file
    let compressed_data = storage_port.download_file(&backup_id).await?;

    // Decompress the backup
    let decompressed_data = decompress_backup(&compressed_data)?;

    // Validate SQLite integrity (check magic bytes)
    validate_sqlite_integrity(&decompressed_data)?;

    // Create safety backup before replacing
    create_safety_backup(db_path).await?;

    // Replace database file
    replace_database(db_path, &decompressed_data).await?;

    Ok(RestoreCompleteEvent {
        backup_id,
        restored_at: Utc::now().to_rfc3339(),
    })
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
    use crate::cloud_backup::domain::dtos::RestoreBackupArgs;
    use crate::cloud_backup::infrastructure::UploadedFile;
    use async_trait::async_trait;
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
        ) -> Result<Vec<crate::cloud_backup::infrastructure::DriveFile>> {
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
    fn test_decompress_backup() {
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
    fn test_validate_sqlite_integrity_valid() {
        let mut data = Vec::new();
        data.extend_from_slice(SQLITE_MAGIC);
        data.extend_from_slice(&[0u8; 100]);
        assert!(validate_sqlite_integrity(&data).is_ok());
    }

    #[test]
    fn test_validate_sqlite_integrity_invalid() {
        let data = b"not a sqlite file at all";
        let err = validate_sqlite_integrity(data).unwrap_err();
        assert!(matches!(err, CloudBackupError::IntegrityCheckFailed(_)));
    }

    #[test]
    fn test_validate_sqlite_integrity_too_small() {
        let data = b"small";
        let err = validate_sqlite_integrity(data).unwrap_err();
        assert!(matches!(err, CloudBackupError::IntegrityCheckFailed(_)));
    }

    #[tokio::test]
    async fn restore_backup_core_replaces_db_with_downloaded_sqlite() {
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
        )
        .await;

        assert!(result.is_ok());
        let event = result.unwrap();
        assert_eq!(event.backup_id, "backup-123");

        let replaced_data = std::fs::read(&db_path).expect("should be able to read replaced file");
        assert_eq!(&replaced_data[..SQLITE_MAGIC.len()], SQLITE_MAGIC);
    }

    #[test]
    fn test_validate_confirmation_success() {
        assert!(validate_confirmation("RESTORE").is_ok());
    }

    #[test]
    fn test_validate_confirmation_failure() {
        let err = validate_confirmation("restore").unwrap_err();
        assert!(matches!(err, CloudBackupError::InvalidConfirmation));
    }

    #[tokio::test]
    async fn test_ensure_online_success() {
        let result = ensure_online_with(&|| async { true }).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_ensure_online_failure() {
        let err = ensure_online_with(&|| async { false }).await.unwrap_err();
        assert!(matches!(err, CloudBackupError::OfflineError));
    }
}
    let compressed_data = drive_client.download_file(&backup_id).await?;

