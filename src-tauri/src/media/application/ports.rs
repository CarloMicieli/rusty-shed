use crate::media::domain::{ImageFormat, StorageError, StoredImage};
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
/// Everything is addressed by [`StoredImage`]: where and under which name an image is stored is
/// up to the implementation.
#[cfg_attr(test, mockall::automock)]
#[async_trait::async_trait]
pub trait MediaStoragePort: Send + Sync {
    /// Stores an image in place of the one there may already be.
    ///
    /// The previous image is kept when the new one is rejected or cannot be written.
    async fn store(
        &self,
        image: &StoredImage,
        source: ImageSource,
    ) -> Result<ImageFormat, StorageError>;

    /// Returns the absolute path of an image, or `None` when there is none.
    async fn find(&self, image: &StoredImage) -> Result<Option<PathBuf>, StorageError>;

    /// Deletes an image; does nothing when there is none.
    async fn delete(&self, image: &StoredImage) -> Result<(), StorageError>;
}

/// Port for the images that the web view cannot read or write by itself.
#[cfg_attr(test, mockall::automock)]
#[async_trait::async_trait]
pub trait ImageCodecPort: Send + Sync {
    /// Converts an image to a PNG that any web view shows, upright, and returns its path.
    ///
    /// `None` when the web view of this system shows the image as it is.
    async fn preview(&self, source: ImageSource) -> Result<Option<PathBuf>, StorageError>;

    /// Converts an image in any supported format to AVIF. Transparency is kept.
    async fn encode_avif(&self, content: Vec<u8>) -> Result<Vec<u8>, StorageError>;
}
