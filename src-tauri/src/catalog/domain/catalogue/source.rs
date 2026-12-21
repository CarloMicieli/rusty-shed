use super::{CatalogueLookupError, CatalogueModel};
use crate::catalog::domain::railway_model::ProductCode;

/// Port to the online catalogue.
#[cfg_attr(test, mockall::automock)]
#[async_trait::async_trait]
pub trait CatalogueSource: Send + Sync {
    /// Retrieves the model with the given product code.
    ///
    /// # Arguments
    /// - `manufacturer_slug` - The last part of the manufacturer identifier.
    /// - `product_code` - The product code, exactly as written by the manufacturer.
    async fn fetch(
        &self,
        manufacturer_slug: &str,
        product_code: &ProductCode,
    ) -> Result<CatalogueModel, CatalogueLookupError>;
}
