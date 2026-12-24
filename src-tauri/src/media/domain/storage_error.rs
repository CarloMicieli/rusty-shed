use crate::media::domain::ValidationError;
use thiserror::Error;

/// Errors of the operations on stored images.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum StorageError {
    /// The id cannot be the name of a file.
    #[error("Invalid image id: {0}")]
    InvalidId(String),

    /// The stored file leads out of the folder of the images, through a link.
    #[error("The image is outside its folder: {0}")]
    OutsideStorage(String),

    /// The new image was rejected.
    #[error(transparent)]
    Validation(#[from] ValidationError),

    #[error("File not found: {0}")]
    FileNotFound(String),

    #[error("Failed to create the image folder: {0}")]
    DirectoryCreation(String),

    #[error("Failed to read the image: {0}")]
    ReadFailed(String),

    #[error("Failed to write the image: {0}")]
    WriteFailed(String),

    #[error("Failed to delete the image: {0}")]
    DeleteFailed(String),
}
