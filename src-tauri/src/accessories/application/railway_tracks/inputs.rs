use crate::accessories::domain::railway_tracks::{
    TrackCode, TrackId, TrackInventoryId, TrackPurchaseId, TrackType,
};
use crate::catalog::domain::manufacturer::ManufacturerId;
use crate::catalog::domain::railway_model::PowerMethod;
use crate::catalog::domain::scale::Scale;
use crate::core::domain::Language;
use crate::core::domain::length::Length;
use crate::core::domain::monetary_amount::MonetaryAmount;
use crate::sellers::domain::seller_id::SellerId;
use chrono::NaiveDate;

/// Input DTOs for the tracks inventory application layer.
#[derive(Debug, Clone)]
pub struct NewTrackInventoryInput {
    /// The name of the new track inventory.
    pub name: String,
    /// An optional description for the new track inventory.
    pub description: Option<String>,
}

/// Input used to add a purchase to an existing `TrackInventory`.
#[derive(Debug, Clone)]
pub struct AddTrackPurchaseInput {
    pub id: TrackInventoryId,

    /// Reference to the purchased track product (canonical `TrackId`).
    pub track_id: TrackId,

    /// Quantity of track items acquired in this purchase.
    pub quantity: i64,

    /// Total monetary amount paid for this purchase.
    pub price: MonetaryAmount,

    /// Optional seller reference for where the items were bought.
    pub seller_id: Option<SellerId>,

    /// Date when the purchase occurred.
    pub purchase_date: NaiveDate,
}

/// Input used to add pieces of a track to the stock of a `TrackInventory`.
#[derive(Debug, Clone)]
pub struct AddTrackItemInput {
    pub inventory_id: TrackInventoryId,
    pub track_id: TrackId,
    /// How many pieces to add to those already there.
    pub quantity: i64,
}

/// Input used to change a purchase of a `TrackInventory`.
#[derive(Debug, Clone)]
pub struct UpdateTrackPurchaseInput {
    pub inventory_id: TrackInventoryId,
    pub purchase_id: TrackPurchaseId,
    pub track_id: TrackId,
    pub quantity: i64,
    /// Total monetary amount paid for this purchase.
    pub price: MonetaryAmount,
    pub seller_id: Option<SellerId>,
    pub purchase_date: NaiveDate,
}

/// Input used to rename an existing `TrackInventory`.
#[derive(Debug, Clone)]
pub struct RenameTrackInventoryInput {
    /// The identifier of the track inventory to be renamed.
    pub id: TrackInventoryId,
    /// The new name for the track inventory.
    pub new_name: String,
}

/// Input used to set the quantities of a track in an inventory. What is `None` doesn't change.
#[derive(Debug, Clone)]
pub struct SetTrackItemQuantitiesInput {
    /// The identifier of the track inventory to update.
    pub inventory_id: TrackInventoryId,

    /// The canonical identifier of the track product.
    pub track_id: TrackId,

    /// How many pieces there are. Values <= 0 remove the item.
    pub quantity: Option<i64>,

    /// How many pieces are needed.
    pub required: Option<i64>,
}

/// Input used to create a new track product.
#[derive(Debug, Clone)]
pub struct CreateTrackProductInput {
    /// Manufacturer that produces this track product.
    pub manufacturer_id: ManufacturerId,
    /// Language for the translation payload.
    pub lang: Language,

    /// Manufacturer's product code or name.
    pub product_code: String,
    /// Human-readable description of the track piece.
    pub description: Option<String>,
    /// Optional long details for the track piece.
    pub details: Option<String>,
    /// Geometric type of the track piece.
    pub track_type: TrackType,
    /// Rail profile code describing the rail height.
    pub track_code: TrackCode,
    /// Whether this track piece includes an integrated roadbed.
    pub with_roadbed: bool,
    /// Length for straight track pieces, when applicable.
    pub length: Option<Length>,
    /// Radius for curved track elements, when applicable.
    pub radius: Option<Length>,
    /// The modelling scale, when known
    pub scale: Option<Scale>,
    /// The power method of the track, when known
    pub power_method: Option<PowerMethod>,
}

/// Input used to change a track product.
#[derive(Debug, Clone)]
pub struct UpdateTrackProductInput {
    /// The product to change, which keeps this identifier
    pub track_id: TrackId,
    /// Language of the description
    pub lang: Language,
    /// Manufacturer that produces this track product
    pub manufacturer_id: ManufacturerId,
    /// Manufacturer's product code or name
    pub product_code: String,
    /// The new description in `lang`, or nothing to leave it as it is
    pub description: Option<String>,
    /// The new details in `lang`, empty to remove them, or nothing to leave them as they are
    pub details: Option<String>,
    /// Geometric type of the track piece
    pub track_type: TrackType,
    /// Rail profile code describing the rail height
    pub track_code: TrackCode,
    /// Whether this track piece includes an integrated roadbed
    pub with_roadbed: bool,
    /// Length for straight track pieces, when applicable
    pub length: Option<Length>,
    /// Radius for curved track elements, when applicable
    pub radius: Option<Length>,
    /// The modelling scale, when known
    pub scale: Option<Scale>,
    /// The power method of the track, when known
    pub power_method: Option<PowerMethod>,
}
