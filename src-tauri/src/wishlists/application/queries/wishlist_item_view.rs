use crate::catalog::domain::railway_model::RailwayModelId;
use crate::core::domain::MonetaryAmount;
use crate::wishlists::application::TrackedPriceView;
use crate::wishlists::domain::wishlist_item_id::WishlistItemId;
use crate::wishlists::domain::wishlist_priority::WishlistPriority;
use crate::wishlists::domain::wishlist_railway_model::WishlistRailwayModel;
use crate::wishlists::domain::wishlist_status::WishlistStatus;
use chrono::NaiveDate;
use serde::Serialize;

/// View model representing a single wishlist item.
///
/// This is a lightweight, serializable representation of `WishlistItem` tailored
/// for use in application queries and for returning over the interface layer.
/// Fields mirror the domain `WishlistItem`, plus what a list shows of its model. They
/// intentionally do not include any references to the aggregate root.
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct WishlistItemView {
    /// Stable identifier for this wishlist item (e.g. `trn:wishlist-item:{uuid}`).
    pub id: WishlistItemId,
    /// Identifier of the referenced railway model (TRN form).
    pub railway_model_id: RailwayModelId,
    /// What the list shows of that model.
    pub railway_model: WishlistRailwayModel,
    /// The user's priority for this item.
    pub priority: WishlistPriority,
    /// The current procurement/status lifecycle state for the item.
    pub status: WishlistStatus,
    /// Date the item was added to the wishlist (YYYY-MM-DD).
    pub added_date: NaiveDate,
    /// Optional date when the item was removed from the wishlist.
    pub removed_date: Option<NaiveDate>,
    /// Optional free-form notes attached to the item.
    pub notes: Option<String>,
    /// Estimated price of the item (monetary amount); tracked prices never change it.
    pub desired_price: Option<MonetaryAmount>,
    /// Actual purchased price if available (monetary amount).
    pub purchased_price: Option<MonetaryAmount>,
    /// Prices asked by sellers, the most recent first.
    pub tracked_prices: Vec<TrackedPriceView>,
}
