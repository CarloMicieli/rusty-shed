use crate::data_management::application::ports::DatabaseExportAccessPort;
use crate::data_management::domain::backup_errors::DatabaseBackupError;
use std::path::Path;

/// Result returned by a successful database export operation.
pub struct ExportResult {
    /// Absolute path of the exported database file.
    pub file_path: String,
    /// Size of the exported file in bytes.
    pub file_size_bytes: u64,
    /// Time taken to complete the export in milliseconds.
    pub duration_ms: u64,
}

/// Export the database to a file using a database access port.
///
/// # Errors
/// Returns [`DatabaseBackupError`] if the destination is invalid, the VACUUM fails,
/// or the resulting file cannot be stat-ed.
pub async fn export_database(
    access_port: &dyn DatabaseExportAccessPort,
    destination_path: &Path,
) -> Result<ExportResult, DatabaseBackupError> {
    let (file_path, file_size_bytes, duration_ms) = access_port
        .export_database(destination_path)
        .await
        .map_err(|e| DatabaseBackupError::DatabaseError(e.to_string()))?;

    Ok(ExportResult {
        file_path,
        file_size_bytes,
        duration_ms,
    })
}
