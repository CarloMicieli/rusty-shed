use crate::cloud_backup::application::operation_lock::{OperationType, try_acquire_lock};
use crate::cloud_backup::application::ports::{
    CloudBackupStoragePort, ConnectivityCheckPort, DatabaseSnapshotPort, ImportStatusPort,
};
use crate::cloud_backup::domain::{
    BackupLabel, BackupListItem, BackupMetadata, CloudBackupError, Result,
    SyncStage as DomainSyncStage,
};
use chrono::Utc;
use flate2::Compression;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::io::Write;
use std::sync::Arc;
const MAX_BACKUPS: usize = 5;

/// Progress tracker for sync operations
///
/// Used to report progress updates to the UI during backup upload.
/// Includes the current operation stage and percentage complete.
#[derive(Debug, Clone)]
pub struct SyncProgress {
    /// Unique operation identifier for tracking
    pub operation_id: String,
    /// Progress percentage (0.0 - 100.0)
    pub progress_percent: f32,
    /// Current stage of the sync operation
    pub stage: SyncStage,
}

/// Stages of sync operation
///
/// Describes the different phases of a backup sync process:
/// 1. Compressing: Database file is being compressed
/// 2. Uploading: Compressed file is being uploaded to Google Drive
/// 3. Finalizing: Version limits being enforced, metadata being updated
#[derive(Debug, Clone, Copy)]
pub enum SyncStage {
    /// Database is being compressed for upload
    Compressing,
    /// Compressed backup is being uploaded to Google Drive
    Uploading,
    /// Upload complete, enforcing version limits and finalizing
    Finalizing,
}

impl std::fmt::Display for SyncStage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SyncStage::Compressing => write!(f, "compressing"),
            SyncStage::Uploading => write!(f, "uploading"),
            SyncStage::Finalizing => write!(f, "finalizing"),
        }
    }
}

impl From<&SyncStage> for DomainSyncStage {
    fn from(stage: &SyncStage) -> Self {
        match stage {
            SyncStage::Compressing => DomainSyncStage::Compressing,
            SyncStage::Uploading => DomainSyncStage::Uploading,
            SyncStage::Finalizing => DomainSyncStage::Finalizing,
        }
    }
}

/// Get app version (should be read from config)
fn get_app_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

/// Get platform string
fn get_platform() -> String {
    if cfg!(target_os = "windows") {
        "windows".to_string()
    } else if cfg!(target_os = "linux") {
        "linux".to_string()
    } else if cfg!(target_os = "android") {
        "android".to_string()
    } else if cfg!(target_os = "macos") {
        "macos".to_string()
    } else {
        "unknown".to_string()
    }
}

/// Calculate SHA-256 checksum of data, returning a lowercase hex string.
fn calculate_checksum(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    hasher
        .finalize()
        .iter()
        .map(|b| format!("{:02x}", b))
        .collect::<String>()
}

/// Sync (backup) database to Google Drive
///
/// Creates a compressed backup of the collection database and uploads it to
/// the user's Google Drive in the app's private data folder.
///
/// # Process
/// 1. Checks that import is not in progress
/// 2. Verifies internet connectivity
/// 3. Acquires operation lock to prevent concurrent syncs
/// 4. Compresses the database file
/// 5. Uploads to Google Drive using stage-and-commit (temp name → rename to final)
/// 6. Enforces version limit (max 5 backups)
/// 7. Returns backup metadata
///
/// # Arguments
/// * `snapshot_port` - Port for copying the live database
/// * `storage_port` - Port for Drive storage operations
/// * `connectivity_port` - Port for checking connectivity
/// * `import_port` - Port for checking import status
/// * `record_count_fn` - Function to get current record count from database
/// * `schema_version_fn` - Function to get current schema version from database
#[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn sync_backup<
    DP: DatabaseSnapshotPort,
    SP: CloudBackupStoragePort,
    CP: ConnectivityCheckPort,
    IP: ImportStatusPort,
    RF: Fn() -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<u64>> + Send>>,
    SF: Fn() -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<i32>> + Send>>,
>(
    snapshot_port: Arc<DP>,
    storage_port: Arc<SP>,
    connectivity_port: Arc<CP>,
    import_port: Arc<IP>,
    record_count_fn: &RF,
    schema_version_fn: &SF,
) -> Result<BackupListItem> {
    // Acquire operation lock to prevent concurrent syncs
    let _lock = try_acquire_lock(OperationType::Backup)?;

    // Prevent backup during data import
    if import_port.is_import_in_progress().await? {
        return Err(CloudBackupError::ImportInProgress);
    }

    if !connectivity_port.is_online().await? {
        return Err(CloudBackupError::OfflineError);
    }

    sync_backup_core(
        snapshot_port,
        storage_port,
        record_count_fn,
        schema_version_fn,
    )
    .await
}

async fn sync_backup_core<
    DP: DatabaseSnapshotPort,
    SP: CloudBackupStoragePort,
    RF: Fn() -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<u64>> + Send>>,
    SF: Fn() -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<i32>> + Send>>,
>(
    snapshot_port: Arc<DP>,
    storage_port: Arc<SP>,
    record_count_fn: &RF,
    schema_version_fn: &SF,
) -> Result<BackupListItem> {
    // Stage 1: Compress database
    let db_data = snapshot_port.snapshot().await?;

    // Calculate SHA-256 checksum of uncompressed database
    let checksum = calculate_checksum(&db_data);

    // Count records and get schema version
    let record_count = record_count_fn().await.unwrap_or(0);
    let schema_version = schema_version_fn().await?;

    // Compress database
    let compressed_data = compress_database(&db_data)?;

    // Stage 2: Upload file (stage-and-commit)
    // Get or create backup folder
    let folder_id = storage_port.get_or_create_backup_folder().await?;

    // Determine if this is the initial backup
    let existing_files = storage_port.list_files(&folder_id).await?;
    let is_initial = existing_files.is_empty();

    let timestamp = Utc::now();
    let label = if is_initial {
        BackupLabel::initial()
    } else {
        BackupLabel::manual(timestamp)
    };

    // Create final file name with schema version
    let final_file_name = format!(
        "rusty_shed_backup_{}_v{}.db.gz",
        timestamp.format("%Y%m%dT%H%M%SZ"),
        schema_version
    );

    // Upload to a temporary name first (stage-and-commit pattern)
    let temp_file_name = format!("{}.tmp", final_file_name);

    // Create metadata
    let metadata = BackupMetadata::new(
        get_app_version(),
        record_count,
        get_platform(),
        checksum.clone(),
    );

    // Prepare app properties for metadata
    let app_properties = json!({
        "appVersion": metadata.app_version,
        "dbSchemaVersion": schema_version.to_string(),
        "recordCount": record_count.to_string(),
        "backupTimestamp": timestamp.to_rfc3339(),
        "platform": metadata.platform,
        "checksum": checksum,
        "isInitial": is_initial.to_string(),
    });

    let file_metadata = json!({
        "appProperties": app_properties
    });

    // Upload file under temporary name
    let uploaded = storage_port
        .upload_file(
            &folder_id,
            &temp_file_name,
            compressed_data.clone(),
            file_metadata,
        )
        .await?;

    // Rename to final name (commit the temp upload)
    storage_port
        .rename_file(&uploaded.id, &final_file_name)
        .await?;

    // Stage 3: Enforce version limit
    // List all backup files again to enforce max backup limit
    let all_files = storage_port.list_files(&folder_id).await?;

    // If we exceed MAX_BACKUPS, delete oldest backups
    if all_files.len() > MAX_BACKUPS {
        let files_to_delete: Vec<_> = all_files
            .iter()
            .skip(MAX_BACKUPS)
            .map(|f| f.id.clone())
            .collect();

        for file_id in files_to_delete {
            let _ = storage_port.delete_file(&file_id).await;
        }
    }

    Ok(BackupListItem {
        id: uploaded.id,
        label: label.to_string(),
        created_at: timestamp.to_rfc3339(),
        size_bytes: uploaded.size as u64,
        size_formatted: format_bytes(uploaded.size as u64),
        record_count,
        is_initial,
    })
}

/// Compress a database file using gzip
fn compress_database(data: &[u8]) -> Result<Vec<u8>> {
    let mut encoder = flate2::write::GzEncoder::new(Vec::new(), Compression::default());
    encoder
        .write_all(data)
        .map_err(|e| CloudBackupError::CompressionError(format!("Failed to compress: {}", e)))?;
    encoder.finish().map_err(|e| {
        CloudBackupError::CompressionError(format!("Failed to finish compression: {}", e))
    })
}

/// Format bytes to human-readable string
fn format_bytes(bytes: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB"];
    if bytes == 0 {
        return "0 B".to_string();
    }

    let bytes_f = bytes as f64;
    let index = (bytes_f.log10() / 3.0).floor() as usize;
    let index = index.min(UNITS.len() - 1);
    let value = bytes_f / 1024_f64.powi(index as i32);

    format!("{:.1} {}", value, UNITS[index])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cloud_backup::domain::{DriveFile, UploadedFile};
    use async_trait::async_trait;
    use flate2::read::GzDecoder;
    use pretty_assertions::assert_eq;
    use serial_test::serial;
    use std::future::Future;
    use std::io::Read;
    use std::pin::Pin;
    use std::sync::Mutex;

    const DATABASE: &[u8] = b"SQLite format 3\x00 the collection";

    /// A Drive folder that records what happens to it
    #[derive(Default)]
    struct FakeDrive {
        /// Identifiers of the stored files, newest first
        files: Mutex<Vec<String>>,
        calls: Mutex<Vec<String>>,
        upload: Mutex<Option<(Vec<u8>, serde_json::Value)>>,
        fail_upload: bool,
        fail_rename: bool,
    }

    impl FakeDrive {
        fn holding(ids: &[&str]) -> Self {
            Self {
                files: Mutex::new(ids.iter().map(|id| id.to_string()).collect()),
                ..Self::default()
            }
        }

        fn record(&self, call: impl Into<String>) {
            self.calls.lock().expect("calls").push(call.into());
        }

        fn calls(&self) -> Vec<String> {
            self.calls.lock().expect("calls").clone()
        }

        fn deletions(&self) -> Vec<String> {
            self.calls()
                .into_iter()
                .filter(|call| call.starts_with("delete "))
                .collect()
        }
    }

    #[async_trait]
    impl CloudBackupStoragePort for FakeDrive {
        async fn get_or_create_backup_folder(&self) -> Result<String> {
            self.record("folder");
            Ok("folder-id".to_string())
        }

        async fn upload_file(
            &self,
            _folder_id: &str,
            file_name: &str,
            file_data: Vec<u8>,
            metadata: serde_json::Value,
        ) -> Result<UploadedFile> {
            self.record(format!("upload {file_name}"));
            if self.fail_upload {
                return Err(CloudBackupError::NetworkError("reset".to_string()));
            }
            let size = file_data.len() as u64;
            *self.upload.lock().expect("upload") = Some((file_data, metadata));
            self.files
                .lock()
                .expect("files")
                .insert(0, "new".to_string());
            Ok(UploadedFile {
                id: "new".to_string(),
                name: file_name.to_string(),
                size,
            })
        }

        async fn download_file(&self, _file_id: &str) -> Result<Vec<u8>> {
            Err(CloudBackupError::NotImplemented)
        }

        async fn list_files(&self, _folder_id: &str) -> Result<Vec<DriveFile>> {
            self.record("list");
            Ok(self
                .files
                .lock()
                .expect("files")
                .iter()
                .map(|id| DriveFile {
                    id: id.clone(),
                    name: id.clone(),
                    size: 1,
                    modified_time: None,
                    app_properties: None,
                })
                .collect())
        }

        async fn delete_file(&self, file_id: &str) -> Result<()> {
            self.record(format!("delete {file_id}"));
            Ok(())
        }

        async fn rename_file(&self, file_id: &str, new_name: &str) -> Result<()> {
            self.record(format!("rename {file_id} {new_name}"));
            if self.fail_rename {
                return Err(CloudBackupError::NetworkError("reset".to_string()));
            }
            Ok(())
        }
    }

    struct FakeSnapshot;

    #[async_trait]
    impl DatabaseSnapshotPort for FakeSnapshot {
        async fn snapshot(&self) -> Result<Vec<u8>> {
            Ok(DATABASE.to_vec())
        }
    }

    struct FakeConnectivity(bool);

    #[async_trait]
    impl ConnectivityCheckPort for FakeConnectivity {
        async fn is_online(&self) -> Result<bool> {
            Ok(self.0)
        }

        async fn watch_connectivity(&self) -> Result<tokio::sync::broadcast::Receiver<bool>> {
            Err(CloudBackupError::NotImplemented)
        }
    }

    struct FakeImportStatus(bool);

    #[async_trait]
    impl ImportStatusPort for FakeImportStatus {
        async fn is_import_in_progress(&self) -> Result<bool> {
            Ok(self.0)
        }
    }

    type Answer<T> = Pin<Box<dyn Future<Output = Result<T>> + Send>>;

    async fn sync(drive: &Arc<FakeDrive>, online: bool, importing: bool) -> Result<BackupListItem> {
        let record_count = || -> Answer<u64> { Box::pin(async { Ok(42) }) };
        let schema_version = || -> Answer<i32> { Box::pin(async { Ok(7) }) };
        sync_backup(
            Arc::new(FakeSnapshot),
            drive.clone(),
            Arc::new(FakeConnectivity(online)),
            Arc::new(FakeImportStatus(importing)),
            &record_count,
            &schema_version,
        )
        .await
    }

    #[tokio::test]
    #[serial]
    async fn it_should_upload_under_a_temporary_name_then_rename() {
        let drive = Arc::new(FakeDrive::default());

        let item = sync(&drive, true, false).await.expect("sync should work");

        let calls = drive.calls();
        let uploaded_name = calls[2]
            .strip_prefix("upload ")
            .expect("third call should upload");
        let final_name = uploaded_name
            .strip_suffix(".tmp")
            .expect("upload should use a temporary name");
        assert!(final_name.ends_with("_v7.db.gz"));
        assert_eq!(calls[3], format!("rename new {final_name}"));

        let (data, metadata) = drive
            .upload
            .lock()
            .expect("upload")
            .clone()
            .expect("something should be uploaded");
        let mut restored = Vec::new();
        GzDecoder::new(data.as_slice())
            .read_to_end(&mut restored)
            .expect("upload should be gzip");
        assert_eq!(restored, DATABASE);
        assert_eq!(
            metadata["appProperties"]["checksum"],
            calculate_checksum(DATABASE)
        );
        assert_eq!(metadata["appProperties"]["recordCount"], "42");
        assert!(item.is_initial);
        assert_eq!(item.record_count, 42);
    }

    #[tokio::test]
    #[serial]
    async fn it_should_delete_only_the_backups_beyond_the_newest_five() {
        let drive = Arc::new(FakeDrive::holding(&["e", "d", "c", "b", "a"]));

        let item = sync(&drive, true, false).await.expect("sync should work");

        assert!(!item.is_initial);
        assert_eq!(drive.deletions(), vec!["delete a".to_string()]);
    }

    #[rstest::rstest]
    #[case::upload(true, false)]
    #[case::rename(false, true)]
    #[tokio::test]
    #[serial]
    async fn it_should_delete_nothing_when_the_new_backup_is_not_stored(
        #[case] fail_upload: bool,
        #[case] fail_rename: bool,
    ) {
        let drive = Arc::new(FakeDrive {
            fail_upload,
            fail_rename,
            ..FakeDrive::holding(&["e", "d", "c", "b", "a"])
        });

        let result = sync(&drive, true, false).await;

        assert!(matches!(result, Err(CloudBackupError::NetworkError(_))));
        assert!(drive.deletions().is_empty());
    }

    #[tokio::test]
    #[serial]
    async fn it_should_not_upload_while_offline() {
        let drive = Arc::new(FakeDrive::default());

        let result = sync(&drive, false, false).await;

        assert!(matches!(result, Err(CloudBackupError::OfflineError)));
        assert!(drive.calls().is_empty());
    }

    #[tokio::test]
    #[serial]
    async fn it_should_not_upload_during_an_import() {
        let drive = Arc::new(FakeDrive::default());

        let result = sync(&drive, true, true).await;

        assert!(matches!(result, Err(CloudBackupError::ImportInProgress)));
        assert!(drive.calls().is_empty());
    }

    #[test]
    fn it_should_calculate_a_checksum() {
        let data = b"hello world";
        let checksum = calculate_checksum(data);
        assert_eq!(
            checksum.len(),
            64,
            "SHA-256 hex output must be 64 characters"
        );
        assert!(checksum.chars().all(|c| c.is_ascii_hexdigit()));
    }

    #[test]
    fn it_should_format_bytes() {
        assert_eq!(format_bytes(0), "0 B");
        assert_eq!(format_bytes(500), "500.0 B");
        assert_eq!(format_bytes(1024), "1.0 KB");
        assert_eq!(format_bytes(1_048_576), "1.0 MB");
        assert_eq!(format_bytes(1_073_741_824), "1.0 GB");
    }

    #[test]
    fn it_should_compress_the_database() {
        let data = b"test data for compression";
        let compressed = compress_database(data).unwrap();
        assert!(!compressed.is_empty());
    }

    #[test]
    fn it_should_display_the_sync_stage() {
        assert_eq!(SyncStage::Compressing.to_string(), "compressing");
        assert_eq!(SyncStage::Uploading.to_string(), "uploading");
        assert_eq!(SyncStage::Finalizing.to_string(), "finalizing");
    }
}
