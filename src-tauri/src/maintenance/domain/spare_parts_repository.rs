use super::spare_parts_views::{SpareProductHistoryView, SpareProductView};
use super::{MaintenanceEventId, SpareProduct, SpareProductId};
use crate::core::domain::domain_error::DomainError;

/// Stores spare products with their purchases and stock movements.
#[cfg_attr(test, mockall::automock)]
#[async_trait::async_trait]
pub trait SparePartsRepository: Send {
    async fn find_by_id(
        &mut self,
        id: &SpareProductId,
    ) -> Result<Option<SpareProduct>, DomainError>;

    /// Stores the pending events of a product.
    ///
    /// Fails with a conflict when its manufacturer has another product with the same name.
    async fn save(&mut self, product: &mut SpareProduct) -> Result<(), DomainError>;

    /// Whether anything was ever bought or used of a product, and still counts.
    async fn has_movements(&mut self, id: &SpareProductId) -> Result<bool, DomainError>;

    /// Returns false when there is no such product.
    async fn delete(&mut self, id: &SpareProductId) -> Result<bool, DomainError>;

    /// Returns to the stock the pieces a service used, if any.
    async fn return_pieces(&mut self, event_id: &MaintenanceEventId) -> Result<(), DomainError>;

    /// Every product with its stock, by manufacturer and name.
    async fn find_all_views(&mut self) -> Result<Vec<SpareProductView>, DomainError>;

    async fn find_history(
        &mut self,
        id: &SpareProductId,
    ) -> Result<Option<SpareProductHistoryView>, DomainError>;
}

/// Extension trait to attach the spare parts repository to the Unit of Work.
pub trait SparePartsUowExt: Send {
    fn spare_parts_repo(&mut self) -> Box<dyn SparePartsRepository + '_>;
}
