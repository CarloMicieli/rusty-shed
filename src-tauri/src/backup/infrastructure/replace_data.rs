//! Replaces the data of the user with the records of an archive.
//!
//! The archive is first imported into a new database, next to the current one and with its own
//! folders for the images. Only when that is done, its content takes the place of the current one.

use crate::backup::application::ports::{ImportRepository, ImportedRecords};
use crate::backup::domain::{BackupError, DataContainerDto};
use crate::backup::infrastructure::SqliteImportRepository;
use crate::core::infrastructure::db::Database;
use crate::media::infrastructure::image_layout::ImageFolder;
use sqlx::{Connection, SqliteConnection, SqlitePool};
use std::path::{Path, PathBuf};
use tempfile::TempDir;
use tracing::{error, warn};

fn database_error(error: impl std::fmt::Display) -> BackupError {
    BackupError::DatabaseError(error.to_string())
}

fn io_error(error: std::io::Error) -> BackupError {
    BackupError::IoError(error.to_string())
}

/// Delete everything, then import the archive as a new installation would.
///
/// When it fails, the data and the images are still the ones that were there.
pub(super) async fn replace_data(
    pool: &SqlitePool,
    data: &DataContainerDto,
    archive_path: &Path,
    media_root: &Path,
) -> Result<ImportedRecords, BackupError> {
    tokio::fs::create_dir_all(media_root)
        .await
        .map_err(io_error)?;
    // On the disk of the images, so that they can be moved instead of copied
    let folder = tempfile::Builder::new()
        .prefix(".import-")
        .tempdir_in(media_root)
        .map_err(io_error)?;
    let new_database = folder.path().join("database.sqlite");
    let new_media = folder.path().join("new");

    let imported = import_into_new_database(&new_database, data, archive_path, &new_media).await?;

    // Closed at the end, because the settings below must not reach the rest of the app
    let mut connection = pool.acquire().await.map_err(database_error)?.detach();
    let mut images = ImageSwap::new(media_root, folder);
    let replaced = replace_content(&mut connection, &new_database, &mut images).await;
    if let Err(e) = connection.close().await {
        warn!("Failed to close the connection that replaced the data: {e}");
    }
    if replaced.is_err() {
        images.undo().await;
    }
    replaced.map(|()| imported)
}

async fn import_into_new_database(
    database: &Path,
    data: &DataContainerDto,
    archive_path: &Path,
    media_root: &Path,
) -> Result<ImportedRecords, BackupError> {
    let pool = Database::new_sqlite_pool(database)
        .await
        .map_err(database_error)?;
    let imported = async {
        Database::run_migrations(&pool)
            .await
            .map_err(database_error)?;
        Database::run_initial_seed(&pool)
            .await
            .map_err(database_error)?;

        let repository = SqliteImportRepository::new(pool.clone());
        let duplicates = repository.check_duplicates(data).await?;
        let persisted = repository
            .persist(data, &duplicates, archive_path, media_root)
            .await?;
        Ok(ImportedRecords {
            persisted,
            model_warnings: duplicates.model_warnings,
        })
    }
    .await;
    // Also after an error: a file that is open can't be deleted on every system
    pool.close().await;
    imported
}

/// Copy every table of the new database over the current one, and move the images.
async fn replace_content(
    connection: &mut SqliteConnection,
    new_database: &Path,
    images: &mut ImageSwap,
) -> Result<(), BackupError> {
    // The tables are not in the order of their references. They are checked at the end.
    sqlx::query("PRAGMA foreign_keys = OFF")
        .execute(&mut *connection)
        .await
        .map_err(database_error)?;
    sqlx::query("ATTACH DATABASE ?1 AS replacement")
        .bind(new_database.to_string_lossy())
        .execute(&mut *connection)
        .await
        .map_err(database_error)?;

    let mut tx = connection
        .begin_with("BEGIN IMMEDIATE")
        .await
        .map_err(database_error)?;
    copy_tables(&mut tx).await.map_err(database_error)?;

    let broken = sqlx::query("PRAGMA main.foreign_key_check")
        .fetch_all(&mut *tx)
        .await
        .map_err(database_error)?;
    if !broken.is_empty() {
        return Err(BackupError::DatabaseError(format!(
            "{} references are broken after replacing the data",
            broken.len()
        )));
    }

    images.swap().await.map_err(io_error)?;
    tx.commit().await.map_err(database_error)
}

/// Both databases have the same tables, because both have all the migrations.
async fn copy_tables(connection: &mut SqliteConnection) -> Result<(), sqlx::Error> {
    // Without the tables that belong to a search index, which fills them by itself
    let tables: Vec<(String, String)> = sqlx::query_as(
        "SELECT t.name, (SELECT group_concat('\"' || c.name || '\"') FROM pragma_table_info(t.name) c)
         FROM pragma_table_list t
         WHERE t.schema = 'main' AND t.type IN ('table', 'virtual')
           AND t.name NOT GLOB 'sqlite_*' AND t.name <> '_sqlx_migrations'",
    )
    .fetch_all(&mut *connection)
    .await?;

    for (table, columns) in tables {
        // The names come from the schema of the app
        sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
            "DELETE FROM main.\"{table}\";
             INSERT INTO main.\"{table}\" ({columns}) SELECT {columns} FROM replacement.\"{table}\";"
        )))
        .execute(&mut *connection)
        .await?;
    }
    Ok(())
}

/// Puts the folders of the new images in the place of the current ones, which are deleted with
/// the temporary folder.
struct ImageSwap {
    media_root: PathBuf,
    folder: TempDir,
    /// What was moved so far, as origin and destination
    moved: Vec<(PathBuf, PathBuf)>,
}

impl ImageSwap {
    fn new(media_root: &Path, folder: TempDir) -> Self {
        Self {
            media_root: media_root.to_path_buf(),
            folder,
            moved: Vec::new(),
        }
    }

    async fn swap(&mut self) -> std::io::Result<()> {
        let new = self.folder.path().join("new");
        let old = self.folder.path().join("old");
        tokio::fs::create_dir_all(&old).await?;
        for kind in ImageFolder::ALL {
            let current = kind.path(&self.media_root);
            let replacement = kind.path(&new);
            // An archive may have no images of this kind
            tokio::fs::create_dir_all(&replacement).await?;
            if tokio::fs::try_exists(&current).await? {
                self.rename(current.clone(), kind.path(&old)).await?;
            }
            self.rename(replacement, current).await?;
        }
        Ok(())
    }

    async fn rename(&mut self, from: PathBuf, to: PathBuf) -> std::io::Result<()> {
        tokio::fs::rename(&from, &to).await?;
        self.moved.push((from, to));
        Ok(())
    }

    /// Move everything back.
    async fn undo(mut self) {
        while let Some((from, to)) = self.moved.pop() {
            if let Err(e) = tokio::fs::rename(&to, &from).await {
                // The images of the user may be in there
                let kept = self.folder.keep();
                error!(
                    "Failed to move the images back, they are in {}: {e}",
                    kept.display()
                );
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    fn write(path: &Path) {
        std::fs::create_dir_all(path.parent().expect("folder")).expect("folder");
        std::fs::write(path, path.to_string_lossy().as_bytes()).expect("image");
    }

    fn swap_in(media_root: &Path) -> ImageSwap {
        let folder = tempfile::tempdir_in(media_root).expect("folder");
        write(&folder.path().join("new/models/new.png"));
        ImageSwap::new(media_root, folder)
    }

    #[tokio::test]
    async fn it_should_replace_the_images_and_delete_the_old_ones() {
        let root = tempfile::tempdir().expect("root");
        write(&root.path().join("models/old.png"));
        write(&root.path().join("tracks/old.png"));

        let mut images = swap_in(root.path());
        images.swap().await.expect("swap");
        drop(images);

        assert!(root.path().join("models/new.png").exists());
        assert!(!root.path().join("models/old.png").exists());
        assert!(!root.path().join("tracks/old.png").exists());
        let folders = std::fs::read_dir(root.path()).expect("root").count();
        assert_eq!(folders, ImageFolder::ALL.len());
    }

    #[tokio::test]
    async fn it_should_put_the_images_back() {
        let root = tempfile::tempdir().expect("root");
        write(&root.path().join("models/old.png"));

        let mut images = swap_in(root.path());
        images.swap().await.expect("swap");
        images.undo().await;

        assert!(root.path().join("models/old.png").exists());
        assert!(!root.path().join("models/new.png").exists());
    }
}
