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

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn it_should_reject_an_export_destination_with_a_nonexistent_parent() {
        let path = Path::new("/nonexistent_directory_abc123/output.sqlite");
        let err = validate_export_destination(path).unwrap_err();
        assert!(matches!(err, DatabaseBackupError::InvalidPath(_)));
    }
}
