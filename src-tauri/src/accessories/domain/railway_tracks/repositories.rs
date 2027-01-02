use crate::accessories::domain::railway_tracks::views::{
    TrackInventoryListItem, TrackInventoryView, TrackProductView,
};
use crate::accessories::domain::railway_tracks::{
    TrackId, TrackInventory, TrackInventoryId, TrackProduct,
};
use crate::catalog::domain::manufacturer::ManufacturerId;
use crate::core::domain::Language;
use crate::core::domain::domain_error::DomainError;

/// Repository trait for accessing track product master data.
#[cfg_attr(test, mockall::automock)]
#[async_trait::async_trait]
pub trait TrackProductRepository: Send + Sync {
    /// Find a product by its canonical `TrackId`.
    async fn find_by_id(&mut self, id: &TrackId) -> Result<Option<TrackProduct>, DomainError>;

    /// Find a product by manufacturer and product code.
    async fn find_by_product_code(
        &mut self,
        manufacturer_id: &ManufacturerId,
        product_code: &str,
    ) -> Result<Option<TrackProduct>, DomainError>;

    /// Insert a `TrackProduct` master record.
    async fn insert_track(&mut self, track: &TrackProduct) -> Result<(), DomainError>;

    /// Create or update a translation row for the given product language.
    async fn upsert_translation(
        &mut self,
        track_id: &TrackId,
        lang: Language,
        description: Option<String>,
        details: Option<String>,
    ) -> Result<(), DomainError>;

    /// Save the changes to the master record of a product, which keeps its `TrackId`.
    async fn update_track(&mut self, track: &TrackProduct) -> Result<(), DomainError>;

    /// Set the description in one language, leaving its details and the other languages alone.
    async fn update_description(
        &mut self,
        track_id: &TrackId,
        lang: Language,
        description: &str,
    ) -> Result<(), DomainError>;

    /// Set or remove the details in one language, leaving its description and the other languages
    /// alone.
    async fn update_details(
        &mut self,
        track_id: &TrackId,
        lang: Language,
        details: Option<String>,
    ) -> Result<(), DomainError>;

    /// Return all track products as display views (joined with manufacturer name).
    async fn find_all_views(
        &mut self,
        lang: Language,
    ) -> Result<Vec<TrackProductView>, DomainError>;
}

/// Repository trait for accessing and persisting track inventories.
#[cfg_attr(test, mockall::automock)]
#[async_trait::async_trait]
pub trait TrackInventoryRepository: Send + Sync {
    /// Find an inventory aggregate by its id.
    async fn find_by_id(
        &mut self,
        id: &TrackInventoryId,
    ) -> Result<Option<TrackInventory>, DomainError>;

    /// Persist a `TrackInventory` aggregate.
    async fn save(&mut self, inventory: &mut TrackInventory) -> Result<(), DomainError>;

    /// Delete a track inventory (cascades to items and purchases via DB constraints).
    async fn delete(&mut self, id: &TrackInventoryId) -> Result<(), DomainError>;

    /// Return all inventories as summary list items (with item/quantity counts).
    async fn find_all_summaries(&mut self) -> Result<Vec<TrackInventoryListItem>, DomainError>;

    /// Return a fully-populated view for a single inventory, or `None` if not found.
    ///
    /// Track descriptions are in `lang`, or in English when they have no such translation.
    async fn find_view_by_id(
        &mut self,
        id: &TrackInventoryId,
        lang: Language,
    ) -> Result<Option<TrackInventoryView>, DomainError>;
}

/// Unit of Work extension providing access to track-related repositories.
pub trait TracksInventoryUowExt: Send {
    /// Returns a repository for track product master data.
    fn track_products_repo(&mut self) -> Box<dyn TrackProductRepository + '_>;

    /// Returns a repository for inventory aggregates.
    fn track_inventories_repo(&mut self) -> Box<dyn TrackInventoryRepository + '_>;
}

/// Focused Unit-of-Work extension exposing only the TrackProduct repository.
///
/// This mirrors the project's per-repository UoW extension pattern (for example
/// `ManufacturerUowExt`) and allows code that only needs product master data to
/// request a narrower interface from a unit of work implementation.
pub trait TrackProductUowExt: Send {
    /// Returns a repository for track product master data bound to the UoW
    /// lifetime.
    fn track_products_repo(&mut self) -> Box<dyn TrackProductRepository + '_>;
}
