use crate::catalog::domain::railway_model::Category;
use crate::collecting::domain::CollectionItemId;
use chrono::NaiveDate;

/// Input structure for removing an item from the collection.
///
/// This domain-level input DTO carries the necessary information
/// to process a collection item removal operation. All fields are
/// domain concepts, making this type semantically part of the domain layer.
#[derive(Debug, Clone)]
pub struct RemoveCollectionItemInput {
    /// The ID of the collection item to remove.
    pub collection_item_id: CollectionItemId,
    /// The category of the item.
    pub category: Category,
    /// The date the item was removed from the collection.
    pub removed_date: NaiveDate,
}
