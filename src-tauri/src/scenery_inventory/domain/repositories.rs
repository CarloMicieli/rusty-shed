use super::views::{SceneryInventoryListItem, SceneryInventoryView, SceneryProductView};
use super::{SceneryId, SceneryInventory, SceneryInventoryId, SceneryProduct};
use crate::catalog::domain::manufacturer::ManufacturerId;
use crate::core::domain::Language;
use crate::core::domain::domain_error::DomainError;

/// Stores scenery products together with their translations and search index.
#[cfg_attr(test, mockall::automock)]
#[async_trait::async_trait]
pub trait SceneryProductRepository: Send + Sync {
    async fn find_by_id(&mut self, id: &SceneryId) -> Result<Option<SceneryProduct>, DomainError>;

    /// Finds which product has a manufacturer's code.
    async fn find_id_by_code(
        &mut self,
        manufacturer_id: &ManufacturerId,
        product_code: &str,
    ) -> Result<Option<SceneryId>, DomainError>;

    async fn insert(&mut self, product: &SceneryProduct) -> Result<(), DomainError>;

    /// Replaces the attributes and all the translations of a product.
    async fn update(&mut self, product: &SceneryProduct) -> Result<(), DomainError>;

    /// Returns all products with their texts in `lang`.
    async fn find_all_views(
        &mut self,
        lang: Language,
    ) -> Result<Vec<SceneryProductView>, DomainError>;

    /// Finds the products with every word of `query` in the texts shown for
    /// `lang`, in the manufacturer name or in the product code.
    async fn search(&mut self, query: &str, lang: Language) -> Result<Vec<SceneryId>, DomainError>;
}

/// Stores scenery inventories, keeping the stock in line with the purchases.
#[cfg_attr(test, mockall::automock)]
#[async_trait::async_trait]
pub trait SceneryInventoryRepository: Send + Sync {
    async fn find_by_id(
        &mut self,
        id: &SceneryInventoryId,
    ) -> Result<Option<SceneryInventory>, DomainError>;

    /// Stores the pending events of an inventory.
    async fn save(&mut self, inventory: &mut SceneryInventory) -> Result<(), DomainError>;

    /// Deletes an inventory with its stock and purchases. Returns whether it existed.
    async fn delete(&mut self, id: &SceneryInventoryId) -> Result<bool, DomainError>;

    async fn find_all_summaries(&mut self) -> Result<Vec<SceneryInventoryListItem>, DomainError>;

    /// Returns an inventory with its product texts in `lang`.
    async fn find_view_by_id(
        &mut self,
        id: &SceneryInventoryId,
        lang: Language,
    ) -> Result<Option<SceneryInventoryView>, DomainError>;
}

/// Unit of Work extension providing access to the scenery repositories.
pub trait SceneryInventoryUowExt: Send {
    fn scenery_products_repo(&mut self) -> Box<dyn SceneryProductRepository + '_>;

    fn scenery_inventories_repo(&mut self) -> Box<dyn SceneryInventoryRepository + '_>;
}
