use crate::core::domain::MonetaryAmount;
use crate::sellers::domain::seller_id::SellerId;
use crate::wishlists::domain::tracked_price::TrackedPrice;
use crate::wishlists::domain::tracked_price_id::TrackedPriceId;
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

/// A price a seller asked for the model of a wishlist item.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct TrackedPriceView {
    /// Identifier of the entry.
    pub id: TrackedPriceId,
    /// The seller that asked the price.
    pub seller_id: SellerId,
    /// The price asked.
    pub price: MonetaryAmount,
    /// The day the price was seen (YYYY-MM-DD).
    pub observed_on: NaiveDate,
}

impl From<TrackedPrice> for TrackedPriceView {
    fn from(value: TrackedPrice) -> Self {
        Self {
            id: value.id,
            seller_id: value.seller_id,
            price: value.price,
            observed_on: value.observed_on,
        }
    }
}
