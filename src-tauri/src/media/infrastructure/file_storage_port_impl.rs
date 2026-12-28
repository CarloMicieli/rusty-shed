use super::image_layout::{ImageFolder, file_name};
use crate::media::application::{ImageSource, MediaStoragePort};
use crate::media::domain::{
    ImageFormat, ImageValidator, MAX_FILE_SIZE_BYTES, StorageError, StoredImage,
};
use std::fs::File;
use std::io::{BufReader, ErrorKind, Read, Seek, Write};
use std::path::{Path, PathBuf};
use tempfile::NamedTempFile;

/// Stores images as files, in one folder for each kind.
///
/// The file system is only used on blocking threads or through `tokio::fs`.
pub struct FileStoragePortImpl {
    media_root: PathBuf,
}

impl FileStoragePortImpl {
    /// `media_root` is the folder that contains the folders of the images.
    pub fn new(media_root: PathBuf) -> Self {
        Self { media_root }
    }

    /// Creates the folders of the images, once at startup.
    pub async fn prepare(&self) -> Result<(), StorageError> {
        for folder in ImageFolder::ALL {
            let path = folder.path(&self.media_root);
            tokio::fs::create_dir_all(&path)
                .await
                .map_err(|e| directory_error(&path, &e))?;
        }
        Ok(())
    }
}

pub(super) fn directory_error(path: &Path, error: &std::io::Error) -> StorageError {
    StorageError::DirectoryCreation(format!("{}: {error}", path.display()))
}

pub(super) fn write_error(error: impl std::fmt::Display) -> StorageError {
    StorageError::WriteFailed(error.to_string())
}

/// Copies the new image to `target`, without reading more than the size allowed.
pub(super) fn copy_source(
    source: ImageSource,
    target: &mut impl Write,
) -> Result<(), StorageError> {
    match source {
        ImageSource::Bytes(bytes) => {
            ImageValidator::validate_size(bytes.len() as u64)?;
            target.write_all(&bytes).map_err(write_error)
        }
        ImageSource::Path(path) => {
            let read_error = |e: std::io::Error| match e.kind() {
                ErrorKind::NotFound => StorageError::FileNotFound(path.display().to_string()),
                _ => StorageError::ReadFailed(format!("{}: {e}", path.display())),
            };
            let metadata = std::fs::metadata(&path).map_err(read_error)?;
            if !metadata.is_file() {
                return Err(StorageError::FileNotFound(path.display().to_string()));
            }
            ImageValidator::validate_size(metadata.len())?;
            let file = File::open(&path).map_err(read_error)?;
            let copied = std::io::copy(&mut file.take(MAX_FILE_SIZE_BYTES + 1), target)
                .map_err(write_error)?;
            Ok(ImageValidator::validate_size(copied)?)
        }
    }
}

/// Puts a new image in place, and only then removes the previous one.
fn store_blocking(
    folder: &Path,
    id: &str,
    candidates: &[PathBuf],
    source: ImageSource,
) -> Result<ImageFormat, StorageError> {
    std::fs::create_dir_all(folder).map_err(|e| directory_error(folder, &e))?;
    // In the same folder, as a file cannot be renamed across file systems
    let mut new_file = NamedTempFile::new_in(folder).map_err(write_error)?;
    copy_source(source, new_file.as_file_mut())?;

    let content = new_file.as_file_mut();
    content.rewind().map_err(write_error)?;
    let format = ImageValidator::validate_content(BufReader::new(content))?;

    let target = folder.join(file_name(id, format.extension()));
    new_file.persist(&target).map_err(write_error)?;
    for previous in candidates.iter().filter(|path| **path != target) {
        remove_result(previous, std::fs::remove_file(previous))?;
    }
    Ok(format)
}

/// A file that is not there does not have to be removed.
fn remove_result(path: &Path, result: std::io::Result<()>) -> Result<(), StorageError> {
    match result {
        Err(e) if e.kind() != ErrorKind::NotFound => Err(StorageError::DeleteFailed(format!(
            "{}: {e}",
            path.display()
        ))),
        _ => Ok(()),
    }
}

/// Resolves links; `None` when there is nothing at the path.
async fn canonicalize(path: &Path) -> Result<Option<PathBuf>, StorageError> {
    match tokio::fs::canonicalize(path).await {
        Ok(path) => Ok(Some(path)),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(StorageError::ReadFailed(format!("{}: {e}", path.display()))),
    }
}

#[async_trait::async_trait]
impl MediaStoragePort for FileStoragePortImpl {
    async fn store(
        &self,
        image: &StoredImage,
        source: ImageSource,
    ) -> Result<ImageFormat, StorageError> {
        let id = image.storage_id()?;
        let folder = ImageFolder::from(image);
        let candidates = folder.candidates(&self.media_root, &id);
        let folder = folder.path(&self.media_root);
        tokio::task::spawn_blocking(move || store_blocking(&folder, &id, &candidates, source))
            .await
            .map_err(write_error)?
    }

    async fn find(&self, image: &StoredImage) -> Result<Option<PathBuf>, StorageError> {
        let id = image.storage_id()?;
        let folder = ImageFolder::from(image);
        let Some(base) = canonicalize(&folder.path(&self.media_root)).await? else {
            return Ok(None);
        };
        for candidate in folder.candidates(&self.media_root, &id) {
            let Some(path) = canonicalize(&candidate).await? else {
                continue;
            };
            if !path.starts_with(&base) {
                return Err(StorageError::OutsideStorage(
                    candidate.display().to_string(),
                ));
            }
            if tokio::fs::metadata(&path).await.is_ok_and(|m| m.is_file()) {
                return Ok(Some(path));
            }
        }
        Ok(None)
    }

    async fn delete(&self, image: &StoredImage) -> Result<(), StorageError> {
        let id = image.storage_id()?;
        for path in ImageFolder::from(image).candidates(&self.media_root, &id) {
            // Removes a link, not the file it leads to
            remove_result(&path, tokio::fs::remove_file(&path).await)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::media::domain::{ImageKind, ValidationError};
    use crate::media::test_images::{avif, jpeg, png, webp};
    use pretty_assertions::assert_eq;
    use serde_json::json;
    use tempfile::TempDir;

    const MODEL_IMAGE: &str = "550e8400-e29b-41d4-a716-446655440000";

    fn kind(kind: &str, id: &str) -> StoredImage {
        let image: ImageKind =
            serde_json::from_value(json!({ "kind": kind, "id": id })).expect("image kind");
        StoredImage::from(&image)
    }

    /// An image of each kind, with its file without extension.
    fn every_kind() -> [(StoredImage, &'static str); 4] {
        [
            (
                StoredImage::RailwayModel(MODEL_IMAGE.parse().expect("image id")),
                "models/550e8400-e29b-41d4-a716-446655440000",
            ),
            (kind("track", "trn:track:roco:1"), "tracks/trn_track_roco_1"),
            (
                kind("accessory", "trn:scenery:faller:1"),
                "accessories/trn_scenery_faller_1",
            ),
            (
                kind("publication", "trn:publication:steam"),
                "publications/trn_publication_steam",
            ),
        ]
    }

    async fn setup() -> (TempDir, FileStoragePortImpl) {
        let dir = tempfile::tempdir().expect("tempdir");
        let storage = FileStoragePortImpl::new(dir.path().to_path_buf());
        storage.prepare().await.expect("prepare");
        (dir, storage)
    }

    /// The files in every folder, relative to the root.
    fn files(root: &Path) -> Vec<String> {
        ImageFolder::ALL
            .iter()
            .flat_map(|folder| std::fs::read_dir(folder.path(root)).expect("read dir"))
            .map(|entry| {
                let path = entry.expect("entry").path();
                let relative = path.strip_prefix(root).expect("inside the root");
                relative.to_string_lossy().replace('\\', "/")
            })
            .collect()
    }

    #[tokio::test]
    async fn it_should_store_replace_and_delete_images_of_every_kind() {
        let (dir, storage) = setup().await;
        for (image, stem) in every_kind() {
            assert_eq!(storage.find(&image).await, Ok(None));
            // Left by an import
            std::fs::write(dir.path().join(format!("{stem}.jpeg")), b"old").unwrap();
            assert!(storage.find(&image).await.unwrap().is_some());

            for (bytes, extension) in [
                (jpeg(), "jpg"),
                (png(), "png"),
                (webp(), "webp"),
                (avif(), "avif"),
            ] {
                let source = ImageSource::Bytes(bytes.clone());
                let format = storage.store(&image, source).await.expect("store");
                assert_eq!(format.extension(), extension);
                assert_eq!(files(dir.path()), [format!("{stem}.{extension}")]);
                let path = storage.find(&image).await.unwrap().expect("image");
                assert_eq!(std::fs::read(path).unwrap(), bytes);
            }

            for _ in 0..2 {
                assert_eq!(storage.delete(&image).await, Ok(()));
            }
            assert!(files(dir.path()).is_empty());
        }
    }

    #[tokio::test]
    async fn it_should_delete_every_extension() {
        let (dir, storage) = setup().await;
        let [(image, stem), ..] = every_kind();
        for extension in ["jpg", "jpeg", "png", "webp", "avif"] {
            std::fs::write(dir.path().join(format!("{stem}.{extension}")), b"x").unwrap();
        }
        storage.delete(&image).await.expect("delete");
        assert!(files(dir.path()).is_empty());
    }

    #[tokio::test]
    async fn it_should_copy_a_chosen_file_whatever_its_extension() {
        let (dir, storage) = setup().await;
        let [(image, stem), ..] = every_kind();
        let chosen = dir.path().join("photo.jpg");
        std::fs::write(&chosen, png()).unwrap();

        storage
            .store(&image, ImageSource::Path(chosen.clone()))
            .await
            .expect("store");

        assert_eq!(files(dir.path()), [format!("{stem}.png")]);
        assert!(chosen.exists());

        let missing = ImageSource::Path(dir.path().join("missing.png"));
        assert!(matches!(
            storage.store(&image, missing).await,
            Err(StorageError::FileNotFound(_))
        ));
    }

    #[tokio::test]
    async fn it_should_keep_the_previous_image_when_the_new_one_is_rejected() {
        let (dir, storage) = setup().await;
        let [(image, stem), ..] = every_kind();
        storage
            .store(&image, ImageSource::Bytes(jpeg()))
            .await
            .expect("store");

        let truncated = png()[..40].to_vec();
        let huge = dir.path().join("huge.png");
        File::create(&huge)
            .and_then(|file| file.set_len(MAX_FILE_SIZE_BYTES + 1))
            .unwrap();
        for source in [
            ImageSource::Bytes(truncated),
            ImageSource::Bytes(b"not an image".to_vec()),
            ImageSource::Bytes(vec![0; MAX_FILE_SIZE_BYTES as usize + 1]),
            ImageSource::Path(huge),
        ] {
            let result = storage.store(&image, source).await;
            assert!(matches!(result, Err(StorageError::Validation(_))));
        }

        let name = format!("{stem}.jpg");
        assert_eq!(files(dir.path()), [name.as_str()]);
        assert_eq!(std::fs::read(dir.path().join(name)).unwrap(), jpeg());
    }

    #[tokio::test]
    async fn it_should_reject_unsafe_ids() {
        let (dir, storage) = setup().await;
        let image = kind("track", "trn:track:/../../secret");
        let invalid = StorageError::InvalidId("trn:track:/../../secret".to_string());

        assert_eq!(storage.find(&image).await, Err(invalid.clone()));
        assert_eq!(storage.delete(&image).await, Err(invalid.clone()));
        let stored = storage.store(&image, ImageSource::Bytes(jpeg())).await;
        assert_eq!(stored, Err(invalid));
        assert!(files(dir.path()).is_empty());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn it_should_not_follow_links_out_of_the_folder() {
        let (dir, storage) = setup().await;
        let [(image, stem), ..] = every_kind();
        let secret = dir.path().join("secret.jpg");
        let link = dir.path().join(format!("{stem}.jpg"));
        std::fs::write(&secret, b"secret").unwrap();
        std::os::unix::fs::symlink(&secret, &link).unwrap();

        assert!(matches!(
            storage.find(&image).await,
            Err(StorageError::OutsideStorage(_))
        ));

        // Neither replacing nor deleting the image touches the other file
        storage
            .store(&image, ImageSource::Bytes(jpeg()))
            .await
            .expect("store");
        assert!(!link.is_symlink());
        std::fs::remove_file(&link).unwrap();
        std::os::unix::fs::symlink(&secret, &link).unwrap();
        storage.delete(&image).await.expect("delete");
        assert!(!link.is_symlink());
        assert_eq!(std::fs::read(&secret).unwrap(), b"secret");
    }

    #[tokio::test]
    async fn it_should_find_nothing_before_the_folders_exist() {
        let dir = tempfile::tempdir().expect("tempdir");
        let storage = FileStoragePortImpl::new(dir.path().join("new"));
        let [(image, _), ..] = every_kind();
        assert_eq!(storage.find(&image).await, Ok(None));
        assert_eq!(storage.delete(&image).await, Ok(()));
        let bad = storage.store(&image, ImageSource::Bytes(vec![1])).await;
        assert_eq!(bad, Err(ValidationError::CorruptedImage.into()));
        let good = storage.store(&image, ImageSource::Bytes(jpeg())).await;
        assert_eq!(good, Ok(ImageFormat::Jpeg));
    }
}
