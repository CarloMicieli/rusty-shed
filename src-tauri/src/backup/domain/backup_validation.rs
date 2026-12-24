use super::backup_errors::DatabaseBackupError;
use std::path::Path;

/// Validate that a destination path is writable for export.
///
/// # Errors
/// Returns [`DatabaseBackupError::InvalidPath`] if the parent directory does not exist
/// or if the path has no parent component.
pub fn validate_export_destination(path: &Path) -> Result<(), DatabaseBackupError> {
    if let Some(parent) = path.parent() {
        if !parent.exists() {
            return Err(DatabaseBackupError::InvalidPath(format!(
                "Directory does not exist: {}",
                parent.display()
            )));
        }
    } else {
        return Err(DatabaseBackupError::InvalidPath(
            "Invalid destination path".to_string(),
        ));
    }
    Ok(())
}

/// Validate that a source file is a valid SQLite database by checking its magic bytes.
///
/// # Errors
/// Returns [`DatabaseBackupError::InvalidPath`] if the path does not exist or is not a file.
/// Returns [`DatabaseBackupError::InvalidDatabase`] if the file is too small or not a SQLite db.
/// Returns [`DatabaseBackupError::FileSystemError`] on I/O errors.
pub async fn validate_sqlite_file(path: &Path) -> Result<(), DatabaseBackupError> {
    if !path.exists() {
        return Err(DatabaseBackupError::InvalidPath(format!(
            "File does not exist: {}",
            path.display()
        )));
    }

    if !path.is_file() {
        return Err(DatabaseBackupError::InvalidPath(format!(
            "Not a file: {}",
            path.display()
        )));
    }

    // Check SQLite magic bytes: first 16 bytes should be "SQLite format 3\000"
    let mut file = tokio::fs::File::open(path)
        .await
        .map_err(|e| DatabaseBackupError::FileSystemError(e.to_string()))?;

    let mut magic = [0u8; 16];
    use tokio::io::AsyncReadExt;
    let bytes_read = file
        .read(&mut magic)
        .await
        .map_err(|e| DatabaseBackupError::FileSystemError(e.to_string()))?;

    if bytes_read < 16 {
        return Err(DatabaseBackupError::InvalidDatabase(
            "File is too small to be a valid SQLite database".to_string(),
        ));
    }

    let sqlite_magic = b"SQLite format 3\x00";
    if &magic != sqlite_magic {
        return Err(DatabaseBackupError::InvalidDatabase(
            "File is not a valid SQLite database".to_string(),
        ));
    }

    Ok(())
}

/// Validate that the confirmation string matches `"RESTORE"`.
///
/// # Errors
/// Returns [`DatabaseBackupError::ConfirmationFailed`] if `confirmation` is not `"RESTORE"`.
pub fn validate_confirmation(confirmation: &str) -> Result<(), DatabaseBackupError> {
    if confirmation != "RESTORE" {
        return Err(DatabaseBackupError::ConfirmationFailed(
            "Must type 'RESTORE' to confirm".to_string(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;
    use tempfile::tempdir;
    use tokio::fs;

    #[test]
    fn it_should_accept_a_restore_confirmation() {
        assert!(validate_confirmation("RESTORE").is_ok());
    }

    #[test]
    fn it_should_reject_a_wrong_confirmation_string() {
        let err = validate_confirmation("restore").unwrap_err();
        assert!(matches!(err, DatabaseBackupError::ConfirmationFailed(_)));
    }

    #[test]
    fn it_should_reject_an_export_destination_with_a_nonexistent_parent() {
        let path = Path::new("/nonexistent_directory_abc123/output.sqlite");
        let err = validate_export_destination(path).unwrap_err();
        assert!(matches!(err, DatabaseBackupError::InvalidPath(_)));
    }

    #[tokio::test]
    async fn it_should_reject_a_missing_sqlite_file() {
        let dir = tempdir().expect("tempdir");
        let missing = dir.path().join("missing.sqlite");

        let err = validate_sqlite_file(&missing)
            .await
            .expect_err("missing path should fail");

        assert!(matches!(err, DatabaseBackupError::InvalidPath(_)));
    }

    #[tokio::test]
    async fn it_should_reject_a_directory_as_sqlite_file() {
        let dir = tempdir().expect("tempdir");

        let err = validate_sqlite_file(dir.path())
            .await
            .expect_err("directory path should fail");

        assert!(matches!(err, DatabaseBackupError::InvalidPath(_)));
    }

    #[tokio::test]
    async fn it_should_reject_a_too_short_sqlite_file() {
        let dir = tempdir().expect("tempdir");
        let file_path = dir.path().join("short.sqlite");
        fs::write(&file_path, b"SQLite").await.expect("write file");

        let err = validate_sqlite_file(&file_path)
            .await
            .expect_err("short file should fail");

        assert!(matches!(err, DatabaseBackupError::InvalidDatabase(_)));
    }

    #[tokio::test]
    async fn it_should_reject_a_sqlite_file_with_wrong_magic() {
        let dir = tempdir().expect("tempdir");
        let file_path = dir.path().join("invalid.sqlite");

        let mut bytes = [0u8; 16];
        bytes.copy_from_slice(b"NotSql format 0\0");
        fs::write(&file_path, bytes).await.expect("write file");

        let err = validate_sqlite_file(&file_path)
            .await
            .expect_err("invalid magic should fail");

        assert!(matches!(err, DatabaseBackupError::InvalidDatabase(_)));
    }

    #[tokio::test]
    async fn it_should_accept_a_sqlite_file_with_valid_magic() {
        let dir = tempdir().expect("tempdir");
        let file_path = dir.path().join("valid.sqlite");

        fs::write(&file_path, b"SQLite format 3\x00")
            .await
            .expect("write file");

        let result = validate_sqlite_file(&file_path).await;
        assert!(result.is_ok());
    }
}
