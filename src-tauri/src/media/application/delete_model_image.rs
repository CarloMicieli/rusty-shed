use crate::catalog::domain::railway_model::{RailwayModelId, RailwayModelUowExt};
use crate::core::domain::Language;
use crate::core::domain::domain_error::DomainError;
use crate::media::application::MediaStoragePort;
use crate::media::domain::image_validation::StorageError;

/// Input for image deletion
#[derive(Debug, Clone)]
pub struct DeleteImageInput {
    pub model_id: RailwayModelId,
}

/// Use case for deleting model images
pub struct DeleteModelImage<S: MediaStoragePort> {
    storage: S,
}

impl<S: MediaStoragePort> DeleteModelImage<S> {
    /// Create a new instance with the given storage port
    pub fn new(storage: S) -> Self {
        Self { storage }
    }

    /// Execute the delete use case
    ///
    /// # Steps
    /// 1. Validate model exists
    /// 2. Delete image (idempotent - no error if image doesn't exist)
    ///
    /// # Errors
    /// - DomainError::NotFound: Model doesn't exist
    /// - StorageError: File deletion failed (permissions, etc.)
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        &self,
        input: DeleteImageInput,
        unit_of_work: &mut U,
    ) -> Result<(), DeleteError>
    where
        U: RailwayModelUowExt + Send,
    {
        // Step 1: Validate model exists
        self.validate_model_exists(&input.model_id, unit_of_work)
            .await?;

        // Step 2: Delete image (idempotent)
        tracing::debug!(
            "Attempting to delete image for model {}",
            input.model_id.as_ref()
        );
        self.storage
            .delete_image(input.model_id.as_ref())
            .await
            .map_err(DeleteError::Storage)?;

        tracing::info!(
            "Successfully handled deletion for model {}",
            input.model_id.as_ref()
        );

        Ok(())
    }

    /// Validate that the model exists in the database
    async fn validate_model_exists<U>(
        &self,
        model_id: &RailwayModelId,
        unit_of_work: &mut U,
    ) -> Result<(), DeleteError>
    where
        U: RailwayModelUowExt + Send,
    {
        let mut repository = unit_of_work.railway_model_repository();
        let model = repository
            .find_by_id(model_id, Language::English)
            .await
            .map_err(DeleteError::Domain)?;

        match model {
            Some(_) => Ok(()),
            None => Err(DeleteError::ModelNotFound(model_id.as_ref().to_string())),
        }
    }
}

/// Errors that can occur during image deletion
#[derive(Debug, thiserror::Error)]
pub enum DeleteError {
    #[error("Model not found: {0}")]
    ModelNotFound(String),

    #[error("Storage error: {0}")]
    Storage(#[from] StorageError),

    #[error("Domain error: {0}")]
    Domain(#[from] DomainError),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::domain::manufacturer::ManufacturerId;
    use crate::catalog::domain::railway_model::localized_field::LocalizedField;
    use crate::catalog::domain::railway_model::{
        Category, MockRailwayModelRepository, PowerMethod, ProductCode, RailwayModel,
        RailwayModelRepository,
    };
    use crate::catalog::domain::scale::Scale;
    use crate::core::domain::Language;
    use crate::core::domain::identifiers::Identifier;
    use crate::media::domain::image_validation::ImageFormat;
    use mockall::predicate::*;
    use std::sync::Arc;
    use tokio::sync::Mutex;

    // Mock storage port for testing
    #[derive(Clone)]
    struct MockStoragePort {
        delete_called: Arc<Mutex<Vec<String>>>,
        delete_error: Option<StorageError>,
    }

    impl MockStoragePort {
        fn new() -> Self {
            Self {
                delete_called: Arc::new(Mutex::new(Vec::new())),
                delete_error: None,
            }
        }

        async fn calls(&self) -> Vec<String> {
            self.delete_called.lock().await.clone()
        }
    }

    #[async_trait::async_trait]
    impl MediaStoragePort for MockStoragePort {
        async fn store_image_from_path(
            &self,
            _model_id: &str,
            _source_path: &std::path::Path,
        ) -> Result<ImageFormat, StorageError> {
            unimplemented!("Not needed for delete tests")
        }

        async fn store_image_from_bytes(
            &self,
            _model_id: &str,
            _file_name: &str,
            _data: Vec<u8>,
        ) -> Result<ImageFormat, StorageError> {
            unimplemented!("Not needed for delete tests")
        }

        async fn retrieve_image(&self, _model_id: &str) -> Result<Vec<u8>, StorageError> {
            unimplemented!("Not needed for delete tests")
        }

        async fn delete_image(&self, model_id: &str) -> Result<(), StorageError> {
            self.delete_called.lock().await.push(model_id.to_string());

            if let Some(ref err) = self.delete_error {
                Err(StorageError::DeleteFailed(err.to_string()))
            } else {
                Ok(())
            }
        }

        async fn find_image(
            &self,
            _model_id: &crate::catalog::domain::railway_model::RailwayModelId,
            _models_dir: &std::path::Path,
        ) -> Result<std::path::PathBuf, crate::media::domain::ImageError> {
            unimplemented!("Not needed for delete tests")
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

    fn create_test_railway_model(model_id_str: &str) -> RailwayModel {
        let railway_model_id = RailwayModelId::try_from(model_id_str).unwrap();
        RailwayModel {
            id: railway_model_id.clone(),
            manufacturer_id: ManufacturerId::from_string_unchecked(
                "trn:manufacturer:marklin".to_string(),
            ),
            product_code: ProductCode::try_from("39216").unwrap(),
            description: LocalizedField {
                lang: Language::English,
                value: "Test model".to_string(),
            },
            details: None,
            power_method: PowerMethod::DC,
            scale: Scale::H0,
            epoch: "IV".into(),
            category: Category::Locomotives,
            delivery_date: None,
            availability_status: None,
            rolling_stocks: vec![],
            pending_events: Vec::new(),
        }
    }

    #[tokio::test]
    async fn test_delete_image_success() {
        let model_id_str = "trn:railway-model:marklin:39216";

        let model_id = RailwayModelId::try_from(model_id_str).unwrap();

        let mut mock_repo = MockRailwayModelRepository::new();
        let test_model = create_test_railway_model(model_id_str);
        mock_repo
            .expect_find_by_id()
            .withf(move |id, _lang| id.as_ref() == model_id_str)
            .times(1)
            .returning(move |_, _| Ok(Some(test_model.clone())));

        let mut uow = FakeUow::with_railway_models_repo(mock_repo);

        let storage = MockStoragePort::new();
        let use_case = DeleteModelImage::new(storage.clone());
        let input = DeleteImageInput { model_id };

        let result = use_case.execute(input, &mut uow).await;
        assert!(result.is_ok());
        assert_eq!(storage.calls().await, vec![model_id_str]);
    }

    #[tokio::test]
    async fn test_delete_image_model_not_found() {
        let model_id_str = "trn:railway-model:nonexistent:999";
        let model_id = RailwayModelId::try_from(model_id_str).unwrap();

        let mut mock_repo = MockRailwayModelRepository::new();
        mock_repo
            .expect_find_by_id()
            .withf(move |id, _lang| id.as_ref() == model_id_str)
            .times(1)
            .returning(|_, _| Ok(None));

        let mut uow = FakeUow::with_railway_models_repo(mock_repo);

        let storage = MockStoragePort::new();
        let use_case = DeleteModelImage::new(storage);
        let input = DeleteImageInput { model_id };

        let result = use_case.execute(input, &mut uow).await;
        assert!(result.is_err());
        assert!(matches!(result, Err(DeleteError::ModelNotFound(_))));
    }
}
