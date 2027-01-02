use std::path::Path;

use crate::backup::domain::{ExportEntitySelection, ExportError, ExportResult, ExportUowExt};

/// Execute the export operation.
///
/// # Arguments
/// * `unit_of_work` - Unit of work exposing export repositories
/// * `archive_path` - Full path of the output ZIP file (e.g. `/home/user/Desktop/rusty-shed-export-2026-03-15.zip`)
/// * `media_dir` - App media/models directory where images are stored
/// * `selection` - Entity types to include in the export
pub async fn export_to_archive<U>(
    unit_of_work: &mut U,
    archive_path: &Path,
    media_dir: &Path,
    selection: &ExportEntitySelection,
) -> Result<ExportResult, ExportError>
where
    U: ExportUowExt + Send,
{
    // Validate entity selection
    if !selection.is_valid() {
        return Err(ExportError::NoDataToExport);
    }

    // Validate destination directory exists
    let dest_dir = archive_path
        .parent()
        .ok_or_else(|| ExportError::InvalidPath(archive_path.display().to_string()))?;

    if !dest_dir.exists() {
        return Err(ExportError::InvalidPath(dest_dir.display().to_string()));
    }

    let repo = unit_of_work.export_repo();

    // Check available disk space (100 MB estimated)
    const ESTIMATED_SIZE: u64 = 100 * 1024 * 1024;
    repo.validate_disk_space(dest_dir, ESTIMATED_SIZE).await?;

    // Build manifest from database
    let manifest = repo.build_manifest(selection, media_dir).await?;

    // Collect media files
    let media_files = repo.collect_media_files(selection, media_dir).await?;

    // Extract directory and filename from archive_path
    let filename = archive_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("rusty-shed-export.zip");

    // Create archive
    let created_path = repo
        .create_archive(dest_dir, &manifest, media_files, filename)
        .await?;

    let file_size = tokio::fs::metadata(&created_path).await?.len();

    Ok(ExportResult::new(
        created_path.display().to_string(),
        file_size,
        selection.get_entity_count(),
    ))
}
