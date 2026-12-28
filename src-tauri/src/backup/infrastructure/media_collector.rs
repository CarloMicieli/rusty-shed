use sqlx::SqlitePool;
use std::path::PathBuf;

use crate::backup::domain::{ExportEntitySelection, ExportError};
use crate::media::infrastructure::image_layout::{ImageFolder, has_image_extension};

/// Represents a media file to be included in export
#[derive(Debug, Clone)]
pub struct MediaFile {
    pub source_path: PathBuf,
    pub relative_path: String,
    pub size_bytes: u64,
}

/// Collect media files for export.
///
/// For MVP: returns every image in the folders of the images. Their names start with the kind
/// of what they belong to, so that they stay unique in the archive.
///
/// # Arguments
/// * `_pool` - Database connection pool (reserved for future FK-based filtering)
/// * `_selection` - Selected entity types (reserved for future selective collection)
/// * `media_root` - The folder that contains the folders of the images
pub async fn collect_media_files(
    _pool: &SqlitePool,
    _selection: &ExportEntitySelection,
    media_root: &std::path::Path,
) -> Result<Vec<PathBuf>, ExportError> {
    let mut image_files = Vec::new();
    for folder in ImageFolder::ALL {
        let mut entries = match tokio::fs::read_dir(folder.path(media_root)).await {
            Ok(entries) => entries,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => return Err(ExportError::IoError(e)),
        };
        while let Some(entry) = entries.next_entry().await.map_err(ExportError::IoError)? {
            let path = entry.path();
            if has_image_extension(&path) && path.is_file() {
                image_files.push(path);
            }
        }
    }
    Ok(image_files)
}

/// Detect orphaned images (not referenced by any record).
/// MVP stub — returns empty list.
pub async fn detect_orphaned_images() -> Result<Vec<MediaFile>, ExportError> {
    Ok(Vec::new())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backup::domain::ExportEntitySelection;
    use pretty_assertions::assert_eq;
    use sqlx::SqlitePool;

    fn all_selection() -> ExportEntitySelection {
        ExportEntitySelection {
            include_railway_models: true,
            include_collection_items: true,
            include_sellers: true,
            include_maintenance_logs: true,
            include_dcc_roster: true,
            include_orphaned_images: false,
            include_track_inventory: true,
            include_scenery_inventory: true,
            include_spare_parts: true,
            include_publications: true,
            include_train_formations: false,
            include_wishlists: false,
            include_budget: false,
        }
    }

    async fn make_pool() -> SqlitePool {
        let pool = SqlitePool::connect(":memory:")
            .await
            .expect("in-memory pool");
        sqlx::query("PRAGMA foreign_keys = ON")
            .execute(&pool)
            .await
            .expect("enable foreign keys");
        pool
    }

    /// Creates the folders of the images, and a file in one of them for each name.
    fn media_root(names: &[&str]) -> tempfile::TempDir {
        let root = tempfile::tempdir().expect("tempdir");
        let folders = ImageFolder::ALL.map(|folder| folder.path(root.path()));
        for folder in &folders {
            std::fs::create_dir(folder).expect("create folder");
        }
        for (name, folder) in names.iter().zip(folders.iter().cycle()) {
            std::fs::write(folder.join(name), b"content").expect("write");
        }
        root
    }

    #[tokio::test]
    async fn it_should_return_no_images_for_an_empty_media_dir() {
        let pool = make_pool().await;
        let dir = media_root(&[]);
        let selection = all_selection();

        let files = collect_media_files(&pool, &selection, dir.path())
            .await
            .expect("collect");

        assert!(files.is_empty());
    }

    #[tokio::test]
    async fn it_should_collect_images_from_every_folder() {
        let pool = make_pool().await;
        let dir = media_root(&["a.png", "b.jpg", "c.jpeg", "d.webp", "e.avif"]);
        let selection = all_selection();

        let mut files = collect_media_files(&pool, &selection, dir.path())
            .await
            .expect("collect");
        files.sort();

        let names: Vec<&str> = files
            .iter()
            .filter_map(|p| p.file_name()?.to_str())
            .collect();
        for name in ["a.png", "b.jpg", "c.jpeg", "d.webp", "e.avif"] {
            assert!(names.contains(&name), "{name}");
        }
        assert_eq!(files.len(), 5);
    }

    #[tokio::test]
    async fn it_should_ignore_non_image_files() {
        let pool = make_pool().await;
        let dir = media_root(&["readme.txt", "data.json", "image.png"]);
        // The folder of the images also contains other data of the app
        std::fs::write(dir.path().join("other.png"), b"PNG").expect("write");
        let selection = all_selection();

        let files = collect_media_files(&pool, &selection, dir.path())
            .await
            .expect("collect");

        assert_eq!(files.len(), 1);
        assert_eq!(
            files[0].file_name().and_then(|n| n.to_str()),
            Some("image.png")
        );
    }

    #[tokio::test]
    async fn it_should_return_no_images_for_a_nonexistent_media_dir() {
        let pool = make_pool().await;
        let dir = tempfile::tempdir().expect("tempdir");
        let selection = all_selection();
        let nonexistent = dir.path().join("does_not_exist");

        let files = collect_media_files(&pool, &selection, &nonexistent)
            .await
            .expect("collect");

        assert!(files.is_empty());
    }
}
