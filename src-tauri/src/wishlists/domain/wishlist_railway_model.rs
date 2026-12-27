use crate::catalog::domain::railway_model::{Category, Epoch, PowerMethod, RailwayModelId};
use crate::catalog::domain::scale::Scale;
use serde::Serialize;

/// What a wishlist shows of the model that an item stands for.
///
/// It is read from the catalogue together with the list, and is never stored with it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, sqlx::FromRow, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct WishlistRailwayModel {
    /// The unique identifier of the railway model.
    pub railway_model_id: RailwayModelId,
    /// The name of the manufacturer.
    pub manufacturer: String,
    /// The product code given by the manufacturer.
    pub product_code: String,
    /// The description in the requested language, or in another one when it is missing there.
    /// Empty when the model has none.
    pub description: String,
    /// The scale of the railway model.
    pub scale: Scale,
    /// The epoch of the railway model.
    pub epoch: Epoch,
    /// The category of the railway model.
    pub category: Category,
    /// The power method of the railway model.
    pub power_method: PowerMethod,
}
