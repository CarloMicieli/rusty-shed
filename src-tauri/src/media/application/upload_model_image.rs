#![allow(unused_imports)]

use crate::catalog::domain::railway_model::{RailwayModelId, RailwayModelUowExt};
use crate::core::domain::domain_error::DomainError;
use crate::media::application::MediaStoragePort;
use crate::media::domain::image_validation::{StorageError, ValidationError};
use std::path::{Path, PathBuf};

/// Input for path-based image upload (file explorer selection)
#[derive(Debug, Clone)]
pub struct UploadImageInput {
    pub model_id: RailwayModelId,
    pub file_path: PathBuf,
}

/// Input for bytes-based image upload (drag & drop)
#[derive(Debug, Clone)]
pub struct UploadImageBytesInput {
    pub model_id: RailwayModelId,
    pub file_name: String,
    pub file_data: Vec<u8>,
}

/// Use case for uploading model images from file paths
pub struct UploadModelImage<S: MediaStoragePort> {
    storage: S,
}

impl<S: MediaStoragePort> UploadModelImage<S> {
    /// Create a new instance with the given storage port
    pub fn new(storage: S) -> Self {
        Self { storage }
    }

    /// Execute the upload use case (path-based).
    ///
    /// # Steps
    /// 1. Validate model exists.
    /// 2. Store image from path via port.
    ///
    /// # Errors
    /// - [`ValidationError`]: Invalid file format, size, or missing file.
    /// - [`StorageError`]: File operations failed.
    /// - [`DomainError::NotFound`]: Model doesn't exist.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        &self,
        input: UploadImageInput,
        unit_of_work: &mut U,
    ) -> Result<(), UploadError>
    where
        U: RailwayModelUowExt + Send,
    {
        validate_model_exists(&input.model_id, unit_of_work).await?;
        self.storage
            .store_image_from_path(input.model_id.as_ref(), &input.file_path)
            .await
            .map_err(UploadError::Storage)?;
        tracing::info!(
            "Successfully uploaded image for model {}",
            input.model_id.as_ref()
        );
        Ok(())
    }
}

/// Use case for uploading model images from bytes
pub struct UploadModelImageBytes<S: MediaStoragePort> {
    storage: S,
}

impl<S: MediaStoragePort> UploadModelImageBytes<S> {
    /// Create a new instance with the given storage port
    pub fn new(storage: S) -> Self {
        Self { storage }
    }

    /// Execute the upload use case (bytes-based).
    ///
    /// # Steps
    /// 1. Validate model exists.
    /// 2. Store image from bytes via port.
    ///
    /// # Errors
    /// - [`ValidationError`]: Invalid file format, size, or corrupted data.
    /// - [`StorageError`]: File operations failed.
    /// - [`DomainError::NotFound`]: Model doesn't exist.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        &self,
        input: UploadImageBytesInput,
        unit_of_work: &mut U,
    ) -> Result<(), UploadError>
    where
        U: RailwayModelUowExt + Send,
    {
        validate_model_exists(&input.model_id, unit_of_work).await?;
        self.storage
            .store_image_from_bytes(input.model_id.as_ref(), &input.file_name, input.file_data)
            .await
            .map_err(UploadError::Storage)?;
        tracing::info!(
            "Successfully uploaded image for model {} from bytes",
            input.model_id.as_ref()
        );
        Ok(())
    }
}

/// Verify that the given model exists, returning [`UploadError::ModelNotFound`] when it does not.
async fn validate_model_exists<U>(
    model_id: &RailwayModelId,
    unit_of_work: &mut U,
) -> Result<(), UploadError>
where
    U: RailwayModelUowExt + Send,
{
    let mut repository = unit_of_work.railway_model_repository();
    let exists = repository
        .exists_by_id(model_id)
        .await
        .map_err(UploadError::Domain)?;

    if exists {
        Ok(())
    } else {
        Err(UploadError::ModelNotFound(model_id.as_ref().to_string()))
    }
}

/// Errors that can occur during image upload
#[derive(Debug, thiserror::Error)]
pub enum UploadError {
    #[error("Model not found: {0}")]
    ModelNotFound(String),

    #[error("Validation error: {0}")]
    Validation(#[from] ValidationError),

    #[error("Storage error: {0}")]
    Storage(#[from] StorageError),

    #[error("Domain error: {0}")]
    Domain(#[from] DomainError),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::domain::railway_model::{
        MockRailwayModelRepository, RailwayModelRepository,
    };
    use crate::media::domain::image_validation::ImageFormat;
    use mockall::predicate::*;
    use std::io::Write;
    use std::sync::Arc;
    use tempfile::TempDir;
    use tokio::sync::Mutex;

    // Mock storage port for testing
    struct MockStoragePort {
        store_path_error: Option<StorageError>,
        store_bytes_error: Option<StorageError>,
    }

    impl MockStoragePort {
        fn new() -> Self {
            Self {
                store_path_error: None,
                store_bytes_error: None,
            }
        }

        fn with_path_error(error: StorageError) -> Self {
            Self {
                store_path_error: Some(error),
                store_bytes_error: None,
            }
        }
    }

    #[async_trait::async_trait]
    impl MediaStoragePort for MockStoragePort {
        async fn store_image_from_path(
            &self,
            _model_id: &str,
            _source_path: &Path,
        ) -> Result<ImageFormat, StorageError> {
            if let Some(ref err) = self.store_path_error {
                Err(StorageError::CopyFailed(err.to_string()))
            } else {
                Ok(ImageFormat::Jpeg)
            }
        }

        async fn store_image_from_bytes(
            &self,
            _model_id: &str,
            _file_name: &str,
            _data: Vec<u8>,
        ) -> Result<ImageFormat, StorageError> {
            if let Some(ref err) = self.store_bytes_error {
                Err(StorageError::WriteFailed(err.to_string()))
            } else {
                Ok(ImageFormat::Png)
            }
        }

        async fn retrieve_image(&self, _model_id: &str) -> Result<Vec<u8>, StorageError> {
            unimplemented!("Not needed for upload tests")
        }

        async fn delete_image(&self, _model_id: &str) -> Result<(), StorageError> {
            unimplemented!("Not needed for upload tests")
        }

        async fn find_image(
            &self,
            _model_id: &crate::catalog::domain::railway_model::RailwayModelId,
            _models_dir: &Path,
        ) -> Result<std::path::PathBuf, crate::media::domain::ImageError> {
            unimplemented!("Not needed for upload tests")
        }
    }

    // Mock UnitOfWork for testing
    #[derive(Default)]
    struct FakeUow {
        railway_models_repo: Option<MockRailwayModelRepository>,
    }

    impl FakeUow {
        fn with_railway_models_repo(railway_models_repo: MockRailwayModelRepository) -> Self {
            Self {
                railway_models_repo: Some(railway_models_repo),
            }
        }
    }

    impl RailwayModelUowExt for FakeUow {
        fn railway_model_repository(&mut self) -> Box<dyn RailwayModelRepository + '_> {
            Box::new(
                self.railway_models_repo
                    .take()
                    .expect("railway model repository already taken"),
            )
        }
    }

    fn create_valid_jpeg(dir: &Path, name: &str) -> PathBuf {
        let path = dir.join(name);
        let mut file = std::fs::File::create(&path).unwrap();
        // Write a minimal valid JPEG file
        let jpeg_data = vec![
            0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x10, 0x4A, 0x46, 0x49, 0x46, 0x00, 0x01, 0x01, 0x00,
            0x00, 0x01, 0x00, 0x01, 0x00, 0x00, 0xFF, 0xD9,
        ];
        file.write_all(&jpeg_data).unwrap();
        path
    }

    fn create_invalid_file(dir: &Path, name: &str) -> PathBuf {
        let path = dir.join(name);
        let mut file = std::fs::File::create(&path).unwrap();
        file.write_all(b"This is not an image file").unwrap();
        path
    }

    #[tokio::test]
    async fn test_upload_image_success() {
        let temp_dir = TempDir::new().unwrap();

        // Create a valid JPEG source file
        let source_file = create_valid_jpeg(temp_dir.path(), "test_image.jpg");

        let model_id_str = "trn:railway-model:marklin:39216";
        let model_id = RailwayModelId::try_from(model_id_str).unwrap();

        // Setup mock repository to confirm model exists
        let mut mock_repo = MockRailwayModelRepository::new();
        mock_repo
            .expect_exists_by_id()
            .withf(move |id| id.as_ref() == model_id_str)
            .times(1)
            .returning(|_| Ok(true));

        let mut uow = FakeUow::with_railway_models_repo(mock_repo);

        // Execute the use case
        let storage = MockStoragePort::new();
        let use_case = UploadModelImage::new(storage);
        let input = UploadImageInput {
            model_id,
            file_path: source_file,
        };

        let result = use_case.execute(input, &mut uow).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_upload_image_model_not_found() {
        let temp_dir = TempDir::new().unwrap();

        let source_file = create_valid_jpeg(temp_dir.path(), "test_image.jpg");

        let model_id_str = "trn:railway-model:nonexistent:999";
        let model_id = RailwayModelId::try_from(model_id_str).unwrap();

        // Setup mock repository to report model not found
        let mut mock_repo = MockRailwayModelRepository::new();
        mock_repo
            .expect_exists_by_id()
            .withf(move |id| id.as_ref() == model_id_str)
            .times(1)
            .returning(|_| Ok(false));

        let mut uow = FakeUow::with_railway_models_repo(mock_repo);

        let storage = MockStoragePort::new();
        let use_case = UploadModelImage::new(storage);
        let input = UploadImageInput {
            model_id,
            file_path: source_file,
        };

        let result = use_case.execute(input, &mut uow).await;
        assert!(result.is_err());
        assert!(matches!(result, Err(UploadError::ModelNotFound(_))));
    }

    #[tokio::test]
    async fn test_upload_image_bytes_success() {
        let model_id_str = "trn:railway-model:roco:12345";
        let model_id = RailwayModelId::try_from(model_id_str).unwrap();

        // Create valid JPEG bytes
        let jpeg_bytes = vec![
            0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x10, 0x4A, 0x46, 0x49, 0x46, 0x00, 0x01, 0x01, 0x00,
            0x00, 0x01, 0x00, 0x01, 0x00, 0x00, 0xFF, 0xD9,
        ];

        let mut mock_repo = MockRailwayModelRepository::new();
        mock_repo
            .expect_exists_by_id()
            .withf(move |id| id.as_ref() == model_id_str)
            .times(1)
            .returning(|_| Ok(true));

        let mut uow = FakeUow::with_railway_models_repo(mock_repo);

        let storage = MockStoragePort::new();
        let use_case = UploadModelImageBytes::new(storage);
        let input = UploadImageBytesInput {
            model_id,
            file_name: "image.jpg".to_string(),
            file_data: jpeg_bytes,
        };

        let result = use_case.execute(input, &mut uow).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_upload_image_bytes_model_not_found() {
        let model_id_str = "trn:railway-model:nonexistent:999";
        let model_id = RailwayModelId::try_from(model_id_str).unwrap();

        let jpeg_bytes = vec![
            0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x10, 0x4A, 0x46, 0x49, 0x46, 0x00, 0x01, 0x01, 0x00,
            0x00, 0x01, 0x00, 0x01, 0x00, 0x00, 0xFF, 0xD9,
        ];

        let mut mock_repo = MockRailwayModelRepository::new();
        mock_repo
            .expect_exists_by_id()
            .withf(move |id| id.as_ref() == model_id_str)
            .times(1)
            .returning(|_| Ok(false));

        let mut uow = FakeUow::with_railway_models_repo(mock_repo);

        let storage = MockStoragePort::new();
        let use_case = UploadModelImageBytes::new(storage);
        let input = UploadImageBytesInput {
            model_id,
            file_name: "image.jpg".to_string(),
            file_data: jpeg_bytes,
        };

        let result = use_case.execute(input, &mut uow).await;
        assert!(result.is_err());
        assert!(matches!(result, Err(UploadError::ModelNotFound(_))));
    }
}
