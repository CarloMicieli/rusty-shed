use crate::catalog::domain::manufacturer::ManufacturerId;
use crate::catalog::domain::railway_model::{ProductCode, RailwayModelId, RailwayModelUowExt};
use crate::collecting::domain::{CollectionUowExt, StoredModelView};
use crate::core::domain::Language;
use crate::core::domain::domain_error::DomainError;

/// Query to find the model that would be used for a manufacturer and a product code.
#[derive(Debug)]
pub struct FindStoredModel;

impl FindStoredModel {
    /// Returns `None` when saving the two would create a new model.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        manufacturer_id: &str,
        product_code: &str,
        lang: Language,
    ) -> Result<Option<StoredModelView>, DomainError>
    where
        U: RailwayModelUowExt + CollectionUowExt + Send,
    {
        let manufacturer_id = ManufacturerId::try_from(manufacturer_id)
            .map_err(|e| DomainError::validation(e.to_string()))?;
        let product_code = ProductCode::try_from(product_code)
            .map_err(|e| DomainError::validation(e.to_string()))?;
        // The same id as when the model is saved
        let id = RailwayModelId::new(&manufacturer_id, &product_code.to_string())
            .map_err(|e| DomainError::validation(e.to_string()))?;

        let Some(model) = unit_of_work
            .railway_model_repository()
            .find_view_by_id(&id, lang)
            .await?
        else {
            return Ok(None);
        };
        let copies = unit_of_work
            .collections_repository()
            .find_copies(&id)
            .await?;
        Ok(Some(StoredModelView { model, copies }))
    }
}
