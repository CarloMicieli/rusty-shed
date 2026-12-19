#![allow(unused_imports)]

use std::path::{Path, PathBuf};

use crate::catalog::domain::railway_model::RailwayModelId;
use crate::media::application::MediaStoragePort;
use crate::media::domain::{ImageError, RailwayModelImage};

/// Use case for retrieving railway model images.
///
/// This use case coordinates domain logic and the `MediaStoragePort` to
/// locate and return railway model images, maintaining the abstraction
/// boundary defined by ADR 0004 (Layered Architecture).
pub struct GetRailwayModelImage;

impl GetRailwayModelImage {
    /// Execute the use case to retrieve a railway model image.
    ///
    /// # Arguments
    ///
    /// * `model_id` - The railway model identifier
    /// * `storage` - The abstract storage port
    ///
    /// # Returns
    ///
    /// Returns a `RailwayModelImage` if found, or an `ImageError` if:
    /// - The image file doesn't exist
    /// - Path validation fails
    /// - I/O errors occur
    ///
    /// # Errors
    ///
    /// - `ImageError::NotFound` - No image file found for the model
    /// - `ImageError::InvalidPath` - Path validation failed
    /// - `ImageError::IoError` - Filesystem access error
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<S: MediaStoragePort>(
        &self,
        model_id: &RailwayModelId,
        models_dir: &Path,
        storage: &S,
    ) -> Result<RailwayModelImage, ImageError> {
        // Retrieve the image bytes from storage to verify it exists
        storage
            .retrieve_image(model_id.as_ref())
            .await
            .map_err(|err| {
                // Check if this is a "file not found" error
                let err_msg = err.to_string();
                if err_msg.contains("not found") || err_msg.contains("No image found") {
                    ImageError::NotFound(format!("No image found for model {}", model_id.as_ref()))
                } else {
                    ImageError::IoError(err_msg)
                }
            })?;

        // Find the actual image file on disk with the correct extension using the port
        let image_path = storage.find_image(model_id, models_dir).await?;

        // Create domain entity for the image with the correct path
        let image = RailwayModelImage::from_model_id(model_id, models_dir)?
            .with_path_and_exists(image_path, true);

        Ok(image)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::media::domain::image_validation::ImageFormat;
    use std::sync::Arc;
    use tokio::sync::Mutex;

    // Mock storage port for testing
    struct MockStoragePort {
        retrieve_error: Option<String>,
    }

    impl MockStoragePort {
        fn new() -> Self {
            Self {
                retrieve_error: None,
            }
        }

        fn with_error(error: String) -> Self {
            Self {
                retrieve_error: Some(error),
            }
        }
    }

    #[async_trait::async_trait]
    impl MediaStoragePort for MockStoragePort {
        async fn store_image_from_path(
            &self,
            _model_id: &str,
            _source_path: &std::path::Path,
        ) -> Result<ImageFormat, crate::media::domain::image_validation::StorageError> {
            unimplemented!("Not needed for retrieve tests")
        }

        async fn store_image_from_bytes(
            &self,
            _model_id: &str,
            _file_name: &str,
            _data: Vec<u8>,
        ) -> Result<ImageFormat, crate::media::domain::image_validation::StorageError> {
            unimplemented!("Not needed for retrieve tests")
        }

        async fn retrieve_image(
            &self,
            _model_id: &str,
        ) -> Result<Vec<u8>, crate::media::domain::image_validation::StorageError> {
            if let Some(ref err) = self.retrieve_error {
                Err(crate::media::domain::image_validation::StorageError::ReadFailed(err.clone()))
            } else {
                Ok(vec![0x89, 0x50, 0x4E, 0x47]) // PNG magic bytes
            }
        }

        async fn delete_image(
            &self,
            _model_id: &str,
        ) -> Result<(), crate::media::domain::image_validation::StorageError> {
            unimplemented!("Not needed for retrieve tests")
        }

        async fn find_image(
            &self,
            model_id: &RailwayModelId,
            models_dir: &Path,
        ) -> Result<PathBuf, ImageError> {
            use std::fs;

            // Try to find the image file with standard extensions
            const EXTENSIONS: &[&str] = &["png", "jpg", "jpeg"];
            let filename_base = RailwayModelImage::resolve_filename(model_id);

            for ext in EXTENSIONS {
                let filename = format!("{}.{}", filename_base, ext);
                let path = models_dir.join(&filename);

                if path.exists() && fs::metadata(&path).map(|m| m.is_file()).unwrap_or(false) {
                    return Ok(path);
                }
            }

            Err(ImageError::NotFound(format!(
                "No image found for model {} in directory {}",
                model_id.as_ref(),
                models_dir.display()
            )))
        }
    }

    #[tokio::test]
    async fn test_execute_image_found() {
        use std::fs;
        use tempfile::TempDir;

        let model_id = RailwayModelId::try_from("trn:railway-model:roco:43210").unwrap();
        let temp_dir = TempDir::new().unwrap();
        let models_dir = temp_dir.path();

        // Create a test image file
        let filename = format!(
            "{}.png",
            crate::media::domain::RailwayModelImage::resolve_filename(&model_id)
        );
        let image_path = models_dir.join(&filename);
        fs::write(&image_path, b"PNG test data").unwrap();

        let storage = MockStoragePort::new();
        let use_case = GetRailwayModelImage;

        let result = use_case.execute(&model_id, models_dir, &storage).await;

        assert!(result.is_ok());
        let image = result.unwrap();
        assert!(image.exists()); // Should be true since we created the file
        assert!(
            image
                .path()
                .to_str()
                .unwrap()
                .contains("trn_railway-model_roco_43210.png")
        );
    }

    #[tokio::test]
    async fn test_execute_image_not_found() {
        let model_id = RailwayModelId::try_from("trn:railway-model:nonexistent:999").unwrap();
        let storage = MockStoragePort::with_error("File not found".to_string());
        let use_case = GetRailwayModelImage;
        let models_dir = PathBuf::from("/tmp/models");

        let result = use_case.execute(&model_id, &models_dir, &storage).await;

        assert!(result.is_err());
    }
}
