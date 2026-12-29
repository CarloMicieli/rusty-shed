use crate::backup::application::execute_export::export_to_archive;
use crate::backup::domain::{ExportEntitySelection, ExportError, ExportUowExt};
use chrono::{DateTime, Local};
use std::path::{Path, PathBuf};

/// The folder of the safety copies, inside the folder of the images.
pub const SAFETY_COPY_FOLDER: &str = "backups";

/// Export everything before it is replaced, to an archive that the app can import again.
///
/// Returns the path of the archive. Nothing is left behind when it can't be written.
pub async fn save_safety_copy<U>(
    unit_of_work: &mut U,
    media_dir: &Path,
    now: DateTime<Local>,
) -> Result<PathBuf, ExportError>
where
    U: ExportUowExt + Send,
{
    let folder = media_dir.join(SAFETY_COPY_FOLDER);
    tokio::fs::create_dir_all(&folder).await?;
    let archive = folder.join(format!(
        "rusty-shed-before-import-{}.zip",
        now.format("%Y-%m-%d-%H%M%S-%3f")
    ));

    let everything = ExportEntitySelection::everything();
    if let Err(error) = export_to_archive(unit_of_work, &archive, media_dir, &everything).await {
        // An incomplete archive would look like a good one
        if let Err(e) = tokio::fs::remove_file(&archive).await
            && e.kind() != std::io::ErrorKind::NotFound
        {
            tracing::warn!("Failed to remove {}: {e}", archive.display());
        }
        return Err(error);
    }
    Ok(archive)
}
