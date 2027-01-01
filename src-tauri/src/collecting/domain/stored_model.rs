use crate::catalog::domain::railway_model::RailwayModelView;
use crate::collecting::domain::CollectionItemId;
use serde::Serialize;

/// A copy of a model in the collection, neither sold nor removed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ModelCopy {
    pub collection_item_id: CollectionItemId,
    /// It was ordered, and has not arrived yet.
    pub is_preorder: bool,
}

/// A model that the catalog already has, with the copies of it in the collection.
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct StoredModelView {
    pub model: RailwayModelView,
    /// Empty when the model is only in a wishlist, or was sold.
    pub copies: Vec<ModelCopy>,
}
