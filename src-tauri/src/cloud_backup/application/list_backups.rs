use crate::cloud_backup::domain::{
    CloudBackupError, Result,
    dtos::{BackupListItem, BackupListResponse, ListBackupsArgs},
};
use crate::cloud_backup::application::ports::CloudBackupStoragePort;
use crate::cloud_backup::infrastructure::DriveFile;
use chrono::DateTime;
use std::sync::Arc;

/// List all backups available in Google Drive
#[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn list_backups<P: CloudBackupStoragePort>(
    _args: ListBackupsArgs,
    storage_port: Arc<P>,
) -> Result<BackupListResponse> {
    // Get backup folder
    let folder_id = storage_port.get_or_create_backup_folder().await?;

    // List all files in folder
    let files = storage_port.list_files(&folder_id).await?;

    let backups = map_drive_files(files);

    Ok(BackupListResponse {
        total_count: backups.len(),
        backups,
    })
}

fn map_drive_files(files: Vec<DriveFile>) -> Vec<BackupListItem> {
    files.into_iter().map(map_drive_file).collect()
}

fn map_drive_file(file: DriveFile) -> BackupListItem {
    let app_props = file.app_properties.as_ref();

    let record_count = app_props
        .and_then(|p| p.get("recordCount"))
        .and_then(|v| v.as_str())
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(0);

    let is_initial = app_props
        .and_then(|p| p.get("isInitial"))
        .and_then(|v| v.as_str())
        .map(|value| value == "true")
        .unwrap_or(false);

    let created_at = app_props
        .and_then(|p| p.get("backupTimestamp"))
        .and_then(|v| v.as_str())
        .and_then(|t| DateTime::parse_from_rfc3339(t).ok())
        .map(|dt| dt.to_rfc3339())
        .or_else(|| {
            file.modified_time
                .as_ref()
                .and_then(|t| DateTime::parse_from_rfc3339(t).ok())
                .map(|dt| dt.to_rfc3339())
        })
        .unwrap_or_else(|| chrono::Utc::now().to_rfc3339());

    BackupListItem {
        id: file.id,
        label: file.name,
        created_at,
        size_bytes: file.size,
        size_formatted: format_bytes(file.size),
        record_count,
        is_initial,
    }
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
    use crate::cloud_backup::infrastructure::{UploadedFile, DriveFile};
    use async_trait::async_trait;
    use serde_json::json;

    #[test]
    fn test_format_bytes() {
        assert_eq!(format_bytes(0), "0 B");
        assert_eq!(format_bytes(500), "500.0 B");
        assert_eq!(format_bytes(1024), "1.0 KB");
        assert_eq!(format_bytes(1_048_576), "1.0 MB");
        assert_eq!(format_bytes(1_073_741_824), "1.0 GB");
    }

    struct TestStoragePort {
        files: Vec<DriveFile>,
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
            Err(CloudBackupError::NotImplemented)
        }

        async fn list_files(&self, _folder_id: &str) -> Result<Vec<DriveFile>> {
            Ok(self.files.clone())
        }

        async fn delete_file(&self, _file_id: &str) -> Result<()> {
            Ok(())
        }

        async fn rename_file(&self, _file_id: &str, _new_name: &str) -> Result<()> {
            Ok(())
        }
    }

    #[test]
    fn test_format_bytes_coverage() {
        assert_eq!(format_bytes(0), "0 B");
        assert_eq!(format_bytes(1), "1.0 B");
        assert_eq!(format_bytes(1024), "1.0 KB");
        assert_eq!(format_bytes(1_048_576), "1.0 MB");
    }

    #[test]
    fn map_drive_file_uses_app_properties_when_present() {
        let mut props = serde_json::Map::new();
        props.insert("recordCount".to_string(), json!("17"));
        props.insert("isInitial".to_string(), json!("true"));
        props.insert("backupTimestamp".to_string(), json!("2025-01-01T10:00:00Z"));

        let item = map_drive_file(DriveFile {
            id: "file-1".to_string(),
            name: "Backup #1".to_string(),
            size: 1024,
            modified_time: Some("2024-12-01T09:00:00Z".to_string()),
            app_properties: Some(props),
        });

        assert_eq!(item.id, "file-1");
        assert_eq!(item.label, "Backup #1");
        assert_eq!(item.size_bytes, 1024);
        assert_eq!(item.size_formatted, "1.0 KB");
        assert_eq!(item.record_count, 17);
        assert!(item.is_initial);
        assert_eq!(item.created_at, "2025-01-01T10:00:00+00:00");
    }

    #[test]
    fn map_drive_file_falls_back_to_modified_time_and_defaults() {
        let mut props = serde_json::Map::new();
        props.insert("recordCount".to_string(), json!("invalid"));
        props.insert("isInitial".to_string(), json!("false"));

        let item = map_drive_file(DriveFile {
            id: "file-2".to_string(),
            name: "Backup #2".to_string(),
            size: 500,
            modified_time: Some("2024-11-10T15:30:00Z".to_string()),
            app_properties: Some(props),
        });

        assert_eq!(item.record_count, 0);
        assert!(!item.is_initial);
        assert_eq!(item.size_formatted, "500.0 B");
        assert_eq!(item.created_at, "2024-11-10T15:30:00+00:00");
    }

    #[test]
    fn map_drive_file_uses_now_when_no_timestamp_is_available() {
        let item = map_drive_file(DriveFile {
            id: "file-3".to_string(),
            name: "Backup #3".to_string(),
            size: 1,
            modified_time: None,
            app_properties: None,
        });

        assert_eq!(item.record_count, 0);
        assert!(!item.is_initial);
        assert!(DateTime::parse_from_rfc3339(&item.created_at).is_ok());
    }
}
