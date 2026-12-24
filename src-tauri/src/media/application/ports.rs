use crate::media::domain::{ImageFormat, ImageKind, StorageError};
use std::path::PathBuf;

/// Where the content of a new image comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImageSource {
    /// A file chosen by the user, which is copied
    Path(PathBuf),
    Bytes(Vec<u8>),
}

/// Port for the storage of images (ADR 0004).
///
/// Everything is addressed by [`ImageKind`]: where and under which name an image is stored is
/// up to the implementation.
#[cfg_attr(test, mockall::automock)]
#[async_trait::async_trait]
pub trait MediaStoragePort: Send + Sync {
    /// Stores an image in place of the one there may already be.
    ///
    /// The previous image is kept when the new one is rejected or cannot be written.
    async fn store(
        &self,
        image: &ImageKind,
        source: ImageSource,
    ) -> Result<ImageFormat, StorageError>;

    /// Returns the absolute path of an image, or `None` when there is none.
    async fn find(&self, image: &ImageKind) -> Result<Option<PathBuf>, StorageError>;

    /// Deletes an image; does nothing when there is none.
    async fn delete(&self, image: &ImageKind) -> Result<(), StorageError>;
}
