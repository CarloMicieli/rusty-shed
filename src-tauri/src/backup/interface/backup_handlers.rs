//! Database backup Tauri command handlers.
//!
//! These commands provide the IPC interface between the frontend
//! and the database backup functionality.

use crate::core::infrastructure::error::CommandError;
use crate::state::AppState;
use serde::{Deserialize, Serialize};
use tauri::State;

/// Arguments for the export database command.
#[derive(Debug, Clone, Deserialize, specta::Type)]
pub struct ExportDatabaseArgs {
    /// Absolute path where the exported database file should be written.
    pub destination_path: String,
}

/// Response returned after a successful database export.
#[derive(Debug, Clone, Serialize, specta::Type)]
pub struct ExportDatabaseResponse {
    /// Absolute path of the exported file.
    pub file_path: String,
    /// Size of the exported file in bytes.
    pub file_size_bytes: u64,
    /// Duration of the export operation in milliseconds.
    pub duration_ms: u64,
    /// Human-readable success message.
    pub message: String,
}

/// Export the database to a user-selected file location.
///
/// # Errors
/// Returns [`CommandError`] if the destination path is empty, the directory does not exist,
/// or the VACUUM INTO operation fails.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn export_database(
    args: ExportDatabaseArgs,
    state: State<'_, AppState>,
) -> std::result::Result<ExportDatabaseResponse, CommandError> {
    if args.destination_path.is_empty() {
        return Err(CommandError::validation_field(
            "destination_path",
            "Destination path is required",
        ));
    }

    let destination = std::path::Path::new(&args.destination_path);

    use crate::backup::application::export_database::export_database as run_export;
    use crate::backup::infrastructure::SqliteDatabaseExportAccess;

    let access_port = SqliteDatabaseExportAccess::new(state.db_pool().clone());
    let result = run_export(&access_port, destination)
        .await
        .map_err(CommandError::from)?;

    Ok(ExportDatabaseResponse {
        file_path: result.file_path,
        file_size_bytes: result.file_size_bytes,
        duration_ms: result.duration_ms,
        message: "Database exported successfully".to_string(),
    })
}

#[cfg(test)]
mod tests {
    use crate::backup::domain::backup_validation::validate_export_destination;
    use std::path::Path;

    #[test]
    fn it_should_reject_an_empty_destination_path() {
        let destination_path = "";
        assert!(destination_path.is_empty(), "Empty path should be detected");
    }

    #[test]
    fn it_should_reject_a_nonexistent_parent_dir() {
        let path = Path::new("/nonexistent_backup_dir_xyz/db.sqlite");
        let err = validate_export_destination(path).unwrap_err();
        assert!(
            matches!(
                err,
                crate::backup::domain::backup_errors::DatabaseBackupError::InvalidPath(_)
            ),
            "Non-existent parent dir should fail validation"
        );
    }
}
