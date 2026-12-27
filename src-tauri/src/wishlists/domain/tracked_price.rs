use crate::core::domain::MonetaryAmount;
use crate::sellers::domain::seller_id::SellerId;
use crate::wishlists::domain::tracked_price_id::TrackedPriceId;
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

/// The price a seller asked for the model of a wishlist item on a given day.
///
/// Entries are a history: a new price is a new entry and never replaces another one,
/// nor the estimated price of the item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackedPrice {
    /// Stable identifier of this entry.
    pub id: TrackedPriceId,
    /// The seller that asked the price.
    pub seller_id: SellerId,
    /// The price asked, in minor currency units.
    pub price: MonetaryAmount,
    /// The day the price was seen.
    pub observed_on: NaiveDate,
}
