use crate::data_management::application::ports::DatabaseImportAccessPort;
use crate::data_management::domain::backup_errors::DatabaseBackupError;
use std::path::Path;

/// Result returned by a successful database import (restore) operation.
pub struct ImportResult {
    /// Absolute path of the source backup file that was imported.
    pub file_path: String,
    /// Size of the imported file in bytes.
    pub file_size_bytes: u64,
    /// Time taken to complete the import in milliseconds.
    pub duration_ms: u64,
    /// Whether the application must be restarted for changes to take effect.
    pub requires_restart: bool,
}

/// Import (restore) a database from a backup file by copying it over the current database.
///
/// # Errors
/// Returns [`DatabaseBackupError`] if confirmation fails, the source is not a valid SQLite db,
/// or the file copy operation fails.
pub async fn import_database(
    access_port: &dyn DatabaseImportAccessPort,
    source_path: &Path,
    destination_path: &Path,
    confirmation: &str,
) -> Result<ImportResult, DatabaseBackupError> {
    let (file_path, file_size_bytes, duration_ms, requires_restart) = access_port
        .import_database(source_path, destination_path, confirmation)
        .await
        .map_err(|e| DatabaseBackupError::DatabaseError(e.to_string()))?;

    Ok(ImportResult {
        file_path,
        file_size_bytes,
        duration_ms,
        requires_restart,
    })
}
