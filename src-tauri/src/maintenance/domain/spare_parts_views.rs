use super::{MaintenanceCardId, SpareMovementId, SparePartType, SpareProductId, SparePurchaseId};
use crate::catalog::domain::manufacturer::ManufacturerId;
use crate::core::domain::monetary_amount::MonetaryAmount;
use crate::sellers::domain::seller_id::SellerId;
use chrono::NaiveDate;
use serde::Serialize;

/// A spare product with the pieces available.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SpareProductView {
    pub id: SpareProductId,
    pub name: String,
    pub manufacturer_id: ManufacturerId,
    pub manufacturer_name: String,
    pub product_code: Option<String>,
    pub description: Option<String>,
    pub part_type: SparePartType,
    /// Pieces in one package.
    pub package_size: u32,
    /// Pieces available.
    pub stock: i64,
}

/// A purchase of a spare product.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SparePurchaseView {
    pub id: SparePurchaseId,
    /// Number of packages.
    pub quantity: u32,
    /// Pieces in one package when it was bought.
    pub package_size: u32,
    /// Price of one package.
    pub unit_price: MonetaryAmount,
    /// The whole amount paid.
    pub total_price: MonetaryAmount,
    pub seller_id: Option<SellerId>,
    pub seller_name: Option<String>,
    pub purchase_date: NaiveDate,
}

/// Why the stock changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type, strum_macros::EnumString)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[strum(serialize_all = "SCREAMING_SNAKE_CASE")]
pub enum SpareMovementKind {
    Purchase,
    Maintenance,
}

/// A change to the stock.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SpareMovementView {
    pub id: SpareMovementId,
    pub kind: SpareMovementKind,
    /// Pieces, negative when they left the stock.
    pub quantity: i64,
    pub date: NaiveDate,
    /// The card of the vehicle the pieces were used on, while it is in the collection.
    pub maintenance_card_id: Option<MaintenanceCardId>,
}

/// A spare product with everything bought and used, most recent first.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SpareProductHistoryView {
    pub product: SpareProductView,
    pub purchases: Vec<SparePurchaseView>,
    pub movements: Vec<SpareMovementView>,
}
