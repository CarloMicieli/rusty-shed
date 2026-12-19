use crate::catalog::domain::railway_model::RailwayModelId;
use crate::media::domain::ImageError;
use crate::media::domain::image_validation::{ImageFormat, StorageError};
use std::path::{Path, PathBuf};

/// Abstract port for media storage operations.
///
/// This trait defines the contract for storing, retrieving, and deleting model images.
/// Implementations should handle file I/O, path validation, and error handling.
///
/// # Design Pattern
///
/// This is a "Port" in the Ports & Adapters (Hexagonal) architecture pattern.
/// It allows the application layer to depend on abstractions rather than concrete
/// infrastructure implementations, satisfying ADR 0004 (Layered Architecture).
#[async_trait::async_trait]
pub trait MediaStoragePort: Send + Sync {
    /// Store an image file from the filesystem.
    ///
    /// Copies an image from `source_path` to storage, identified by `model_id`.
    /// The concrete path and format are determined by the implementation.
    ///
    /// # Arguments
    ///
    /// * `model_id` - Unique identifier for the railway model
    /// * `source_path` - Path to the source image file
    ///
    /// # Returns
    ///
    /// Returns the format in which the image was stored, or a `StorageError`.
    ///
    /// # Errors
    ///
    /// - `StorageError::ValidationFailed` - Invalid image format or dimensions
    /// - `StorageError::CopyFailed` - Failed to copy the file
    /// - `StorageError::FileNotFound` - Source file doesn't exist
    async fn store_image_from_path(
        &self,
        model_id: &str,
        source_path: &Path,
    ) -> Result<ImageFormat, StorageError>;

    /// Store an image from byte data.
    ///
    /// Writes raw image bytes to storage for the given `model_id`.
    /// The implementation is responsible for validating the image format.
    ///
    /// # Arguments
    ///
    /// * `model_id` - Unique identifier for the railway model
    /// * `file_name` - Original filename (used for format detection)
    /// * `data` - Raw image bytes
    ///
    /// # Returns
    ///
    /// Returns the format in which the image was stored, or a `StorageError`.
    ///
    /// # Errors
    ///
    /// - `StorageError::ValidationFailed` - Invalid image format or dimensions
    /// - `StorageError::WriteFailed` - Failed to write the file
    async fn store_image_from_bytes(
        &self,
        model_id: &str,
        file_name: &str,
        data: Vec<u8>,
    ) -> Result<ImageFormat, StorageError>;

    /// Retrieve an image for the given model.
    ///
    /// Attempts to find and read an image file for the given `model_id`.
    /// Checks for multiple supported formats (JPEG, PNG, WebP) in a consistent order.
    ///
    /// # Arguments
    ///
    /// * `model_id` - Unique identifier for the railway model
    ///
    /// # Returns
    ///
    /// Returns the raw image bytes if found, or a `StorageError`.
    ///
    /// # Errors
    ///
    /// - `StorageError::FileNotFound` - No image exists for this model
    /// - `StorageError::ReadFailed` - Failed to read the file
    async fn retrieve_image(&self, model_id: &str) -> Result<Vec<u8>, StorageError>;

    /// Delete an image for the given model.
    ///
    /// Attempts to find and delete an image file for the given `model_id`.
    /// This operation is idempotent—no error is returned if the image doesn't exist.
    /// Checks for multiple supported formats (JPEG, PNG, WebP) in a consistent order.
    ///
    /// # Arguments
    ///
    /// * `model_id` - Unique identifier for the railway model
    ///
    /// # Returns
    ///
    /// Returns `Ok(())` on success or if the image doesn't exist.
    ///
    /// # Errors
    ///
    /// - `StorageError::DeleteFailed` - Failed to delete an existing file
    async fn delete_image(&self, model_id: &str) -> Result<(), StorageError>;

    /// Find an image file for a railway model in the filesystem.
    ///
    /// Searches for the image file with supported extensions (.png, .jpg, .jpeg)
    /// and validates the path for security.
    ///
    /// # Arguments
    ///
    /// * `model_id` - The railway model identifier
    /// * `models_dir` - Base directory containing model images
    ///
    /// # Returns
    ///
    /// Returns the absolute path to the image file if found.
    ///
    /// # Errors
    ///
    /// - `ImageError::NotFound` - No image file found with supported extensions
    /// - `ImageError::InvalidPath` - Path validation failed (security)
    /// - `ImageError::IoError` - Filesystem access error
    async fn find_image(
        &self,
        model_id: &RailwayModelId,
        models_dir: &Path,
    ) -> Result<PathBuf, ImageError>;
}
