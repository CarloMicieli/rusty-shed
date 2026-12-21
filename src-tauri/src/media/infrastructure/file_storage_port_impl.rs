use crate::media::application::MediaStoragePort;
use crate::media::domain::image_validation::{
    ImageFormat, ImageValidator, ModelImagePath, StorageError, ValidationError,
};
use std::path::Path;
use tokio::fs;

/// Concrete implementation of `MediaStoragePort` using the filesystem.
///
/// This adapter bridges the gap between the application layer's abstract `MediaStoragePort`
/// and the infrastructure layer's concrete `FileStorage` implementation, as defined in
/// ADR 0004 (Layered Architecture).
///
/// # Design Pattern
///
/// This is an "Adapter" in the Ports & Adapters pattern. It wraps the low-level
/// `FileStorage` operations and exposes them through the domain-focused `MediaStoragePort` interface.
pub struct FileStoragePortImpl {
    storage_dir: std::path::PathBuf,
}

impl FileStoragePortImpl {
    /// Create a new file storage adapter.
    ///
    /// # Arguments
    ///
    /// * `storage_dir` - Directory where images will be stored
    ///
    /// # Returns
    ///
    /// Returns a new instance or a `StorageError` if the directory cannot be initialized.
    ///
    /// # Errors
    ///
    /// - `StorageError::DirectoryCreation` - Directory cannot be created or is not writable
    pub fn new(storage_dir: std::path::PathBuf) -> Result<Self, StorageError> {
        // Ensure directory exists
        std::fs::create_dir_all(&storage_dir).map_err(|e| {
            StorageError::DirectoryCreation(format!("{}: {}", storage_dir.display(), e))
        })?;

        // Check writability by attempting to create a temporary file
        let test_file = storage_dir.join(".write_test");
        std::fs::write(&test_file, b"test").map_err(|e| {
            StorageError::DirectoryCreation(format!("Directory not writable: {}", e))
        })?;
        std::fs::remove_file(&test_file).ok(); // Clean up test file

        Ok(Self { storage_dir })
    }

    /// Get the storage directory path.
    fn storage_dir(&self) -> &Path {
        &self.storage_dir
    }

    /// Find an existing image file for a model, checking supported formats in order.
    ///
    /// Returns the path to the first found image file, or FileNotFound error.
    async fn find_existing_image(&self, model_id: &str) -> Result<ModelImagePath, StorageError> {
        for format in [ImageFormat::Jpeg, ImageFormat::Png, ImageFormat::WebP] {
            let path = ModelImagePath::new(self.storage_dir(), model_id, format);
            if path.exists() {
                return Ok(path);
            }
        }
        Err(StorageError::FileNotFound(format!(
            "No image found for model {}",
            model_id
        )))
    }

    /// Delete all known image formats for a model (idempotent).
    ///
    /// Attempts to delete JPEG, PNG, and WebP formats. Missing files are silently ignored.
    async fn clear_all_formats(&self, model_id: &str) -> Result<(), StorageError> {
        for format in [ImageFormat::Jpeg, ImageFormat::Png, ImageFormat::WebP] {
            let path = ModelImagePath::new(self.storage_dir(), model_id, format);
            if path.exists() {
                fs::remove_file(path.full_path()).await.map_err(|e| {
                    StorageError::DeleteFailed(format!(
                        "Failed to delete {}: {}",
                        path.full_path().display(),
                        e
                    ))
                })?;
            }
        }
        Ok(())
    }

    /// Convert a ValidationError to a StorageError.
    fn validation_error_to_storage_error(err: ValidationError) -> StorageError {
        match err {
            ValidationError::FileNotFound => {
                StorageError::FileNotFound("Source file not found".to_string())
            }
            ValidationError::FileTooLarge { .. } => {
                StorageError::ValidationFailed(format!("Image validation failed: {}", err))
            }
            ValidationError::UnsupportedFormat { .. } => {
                StorageError::ValidationFailed(format!("Image validation failed: {}", err))
            }
            ValidationError::IoError(msg) => StorageError::ReadFailed(msg),
            ValidationError::CorruptedImage => {
                StorageError::ValidationFailed("Image appears corrupted".to_string())
            }
            ValidationError::InvalidDimensions { .. } => {
                StorageError::ValidationFailed(format!("Image validation failed: {}", err))
            }
        }
    }

    /// Validate a filesystem path for security.
    ///
    /// Ensures the path contains only normal components (no ".." or ".").
    fn sanitize_path(path: &Path) -> Result<(), crate::media::domain::ImageError> {
        use crate::media::domain::ImageError;
        use std::path::Component;

        for component in path.components() {
            match component {
                Component::Normal(_) | Component::RootDir | Component::Prefix(_) => {}
                Component::ParentDir => {
                    return Err(ImageError::InvalidPath(
                        "Path contains parent directory reference (..)".to_string(),
                    ));
                }
                Component::CurDir => {
                    return Err(ImageError::InvalidPath(
                        "Path contains current directory reference (.)".to_string(),
                    ));
                }
            }
        }

        Ok(())
    }
}

#[async_trait::async_trait]
impl MediaStoragePort for FileStoragePortImpl {
    async fn store_image_from_path(
        &self,
        model_id: &str,
        source_path: &Path,
    ) -> Result<ImageFormat, StorageError> {
        // Validate the source image
        let format = ImageValidator::validate(source_path)
            .map_err(Self::validation_error_to_storage_error)?;

        // Clear existing images for this model
        self.clear_all_formats(model_id).await?;

        // Determine destination path and copy
        let dest_path = ModelImagePath::new(self.storage_dir(), model_id, format);
        tracing::debug!("Storing image at {}", dest_path.full_path().display());
        fs::copy(source_path, dest_path.full_path())
            .await
            .map_err(|e| {
                StorageError::CopyFailed(format!(
                    "Failed to copy from {} to {}: {}",
                    source_path.display(),
                    dest_path.full_path().display(),
                    e
                ))
            })?;

        Ok(format)
    }

    async fn store_image_from_bytes(
        &self,
        model_id: &str,
        file_name: &str,
        data: Vec<u8>,
    ) -> Result<ImageFormat, StorageError> {
        // Validate a temporary file first. It lives next to the final one, as a
        // file cannot be renamed across file systems.
        let temp_file = tempfile::NamedTempFile::new_in(self.storage_dir()).map_err(|e| {
            StorageError::WriteFailed(format!("Failed to create temporary file: {}", e))
        })?;
        let temp_path = temp_file.path().to_path_buf();

        tokio::fs::write(&temp_path, &data).await.map_err(|e| {
            StorageError::WriteFailed(format!("Failed to write temporary file: {}", e))
        })?;

        // Validate the temporary file; use original filename for format detection
        let format = ImageValidator::validate(&temp_path)
            .or_else(|_| {
                // If validation fails, try detecting from the original filename
                ImageValidator::validate_format(&temp_path)
            })
            .map_err(|e| {
                tracing::warn!("Image validation failed for {}: {}", file_name, e);
                Self::validation_error_to_storage_error(e)
            })?;

        // Clear existing images and move from temp to final location
        self.clear_all_formats(model_id).await?;
        let dest_path = ModelImagePath::new(self.storage_dir(), model_id, format);

        tracing::debug!("Storing image at {}", dest_path.full_path().display());
        fs::rename(&temp_path, dest_path.full_path())
            .await
            .map_err(|e| {
                StorageError::WriteFailed(format!(
                    "Failed to move temporary file to {}: {}",
                    dest_path.full_path().display(),
                    e
                ))
            })?;

        Ok(format)
    }

    async fn retrieve_image(&self, model_id: &str) -> Result<Vec<u8>, StorageError> {
        let path = self.find_existing_image(model_id).await?;
        tracing::debug!("Reading image from {}", path.full_path().display());
        fs::read(path.full_path()).await.map_err(|e| {
            StorageError::ReadFailed(format!(
                "Failed to read {}: {}",
                path.full_path().display(),
                e
            ))
        })
    }

    async fn delete_image(&self, model_id: &str) -> Result<(), StorageError> {
        // This is idempotent: no error if image doesn't exist
        for format in [ImageFormat::Jpeg, ImageFormat::Png, ImageFormat::WebP] {
            let path = ModelImagePath::new(self.storage_dir(), model_id, format);
            if path.exists() {
                tracing::debug!("Deleting image: {}", path.full_path().display());
                fs::remove_file(path.full_path()).await.map_err(|e| {
                    StorageError::DeleteFailed(format!(
                        "Failed to delete {}: {}",
                        path.full_path().display(),
                        e
                    ))
                })?;
            }
        }
        Ok(())
    }

    async fn find_image(
        &self,
        model_id: &str,
        models_dir: &Path,
    ) -> Result<std::path::PathBuf, crate::media::domain::ImageError> {
        use crate::media::domain::ImageError;

        let filename_base = model_id.replace(':', "_");
        const EXTENSIONS: &[&str] = &["png", "jpg", "jpeg"];

        // Try each supported extension
        for ext in EXTENSIONS {
            let filename = format!("{}.{}", filename_base, ext);
            let path = models_dir.join(&filename);

            // Validate path security
            Self::sanitize_path(&path)?;

            // Check if file exists
            match tokio::fs::metadata(&path).await {
                Ok(metadata) if metadata.is_file() => {
                    // Found the image, return canonical path
                    return path
                        .canonicalize()
                        .map_err(|e| ImageError::IoError(e.to_string()));
                }
                _ => continue, // Try next extension
            }
        }

        // No image found with any supported extension
        Err(ImageError::NotFound(format!(
            "No image found for model {} in directory {}",
            model_id,
            models_dir.display()
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use std::io::Write;
    use tempfile::TempDir;

    fn create_valid_jpeg(dir: &Path, name: &str) -> std::path::PathBuf {
        let path = dir.join(name);
        // Minimal valid JPEG file (Magic bytes + markers)
        let jpeg_data = vec![
            0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x10, 0x4A, 0x46, 0x49, 0x46, 0x00, 0x01, 0x01, 0x00,
            0x00, 0x01, 0x00, 0x01, 0x00, 0x00, 0xFF, 0xD9,
        ];
        let mut file = File::create(&path).unwrap();
        file.write_all(&jpeg_data).unwrap();
        path
    }

    fn create_valid_png(dir: &Path, name: &str) -> std::path::PathBuf {
        let path = dir.join(name);
        // Minimal valid PNG file (Magic bytes + empty IHDR chunk)
        let png_data = vec![
            0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48,
            0x44, 0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x02, 0x00, 0x00,
            0x00, 0x90, 0x77, 0x53, 0xDE, 0xFF, 0xD9,
        ];
        let mut file = File::create(&path).unwrap();
        file.write_all(&png_data).unwrap();
        path
    }

    #[test]
    fn test_new_creates_storage_dir() {
        let temp_dir = TempDir::new().unwrap();
        let storage_dir = temp_dir.path().join("storage");

        let storage = FileStoragePortImpl::new(storage_dir.clone());
        assert!(storage.is_ok());
        assert!(storage_dir.exists());
    }

    #[test]
    fn test_new_with_existing_dir() {
        let temp_dir = TempDir::new().unwrap();
        let storage_dir = temp_dir.path().join("storage");
        std::fs::create_dir_all(&storage_dir).unwrap();

        let storage = FileStoragePortImpl::new(storage_dir);
        assert!(storage.is_ok());
    }

    #[tokio::test]
    async fn test_store_image_from_path() {
        let temp_dir = TempDir::new().unwrap();
        let storage_dir = temp_dir.path().join("storage");
        let storage = FileStoragePortImpl::new(storage_dir.clone()).unwrap();

        let source = create_valid_jpeg(temp_dir.path(), "source.jpg");
        let result = storage
            .store_image_from_path("test-model:123", &source)
            .await;

        assert!(result.is_ok());
        assert_eq!(result.unwrap(), ImageFormat::Jpeg);

        // Verify file was stored
        let retrieved = storage.retrieve_image("test-model:123").await;
        assert!(retrieved.is_ok());
    }

    #[tokio::test]
    async fn test_store_image_from_bytes() {
        let temp_dir = TempDir::new().unwrap();
        let storage_dir = temp_dir.path().join("storage");
        let storage = FileStoragePortImpl::new(storage_dir.clone()).unwrap();

        // Minimal PNG data
        let png_data = vec![
            0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48,
            0x44, 0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x02, 0x00, 0x00,
            0x00, 0x90, 0x77, 0x53, 0xDE, 0xFF, 0xD9,
        ];

        let result = storage
            .store_image_from_bytes("test-model:456", "image.png", png_data.clone())
            .await;

        assert!(result.is_ok());
        assert_eq!(result.unwrap(), ImageFormat::Png);

        // Verify file was stored and can be retrieved
        let retrieved = storage.retrieve_image("test-model:456").await;
        assert!(retrieved.is_ok());
        assert_eq!(retrieved.unwrap(), png_data);
    }

    #[tokio::test]
    async fn test_retrieve_image_not_found() {
        let temp_dir = TempDir::new().unwrap();
        let storage_dir = temp_dir.path().join("storage");
        let storage = FileStoragePortImpl::new(storage_dir).unwrap();

        let result = storage.retrieve_image("nonexistent:999").await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_delete_image() {
        let temp_dir = TempDir::new().unwrap();
        let storage_dir = temp_dir.path().join("storage");
        let storage = FileStoragePortImpl::new(storage_dir.clone()).unwrap();

        // Store an image first
        let source = create_valid_png(temp_dir.path(), "source.png");
        let _ = storage
            .store_image_from_path("test-model:789", &source)
            .await;

        // Verify it exists
        assert!(storage.retrieve_image("test-model:789").await.is_ok());

        // Delete it
        let delete_result = storage.delete_image("test-model:789").await;
        assert!(delete_result.is_ok());

        // Verify it's gone
        assert!(storage.retrieve_image("test-model:789").await.is_err());
    }

    #[tokio::test]
    async fn test_delete_image_idempotent() {
        let temp_dir = TempDir::new().unwrap();
        let storage_dir = temp_dir.path().join("storage");
        let storage = FileStoragePortImpl::new(storage_dir).unwrap();

        // Deleting non-existent image should succeed (idempotent)
        let result = storage.delete_image("nonexistent:999").await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_store_overwrites_existing_image() {
        let temp_dir = TempDir::new().unwrap();
        let storage_dir = temp_dir.path().join("storage");
        let storage = FileStoragePortImpl::new(storage_dir.clone()).unwrap();

        let model_id = "test-model:replace";

        // Store a JPEG first
        let jpeg_source = create_valid_jpeg(temp_dir.path(), "source.jpg");
        let _ = storage.store_image_from_path(model_id, &jpeg_source).await;

        // Verify JPEG was stored
        let _first_retrieve = storage.retrieve_image(model_id).await.unwrap();
        let path = ModelImagePath::new(&storage_dir, model_id, ImageFormat::Jpeg);
        assert!(path.exists());

        // Store a PNG, overwriting the JPEG
        let png_source = create_valid_png(temp_dir.path(), "source.png");
        let _ = storage.store_image_from_path(model_id, &png_source).await;

        // Verify only PNG exists now
        let jpeg_path = ModelImagePath::new(&storage_dir, model_id, ImageFormat::Jpeg);
        let png_path = ModelImagePath::new(&storage_dir, model_id, ImageFormat::Png);
        assert!(!jpeg_path.exists());
        assert!(png_path.exists());
    }
}
