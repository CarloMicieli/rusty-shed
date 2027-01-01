use super::{SceneryCategory, SceneryId, SceneryInventoryId, SceneryPurchaseId, SceneryScale};
use crate::catalog::domain::manufacturer::ManufacturerId;
use crate::catalog::domain::railway_model::DeliveryDate;
use crate::core::domain::monetary_amount::MonetaryAmount;
use crate::sellers::domain::seller_id::SellerId;
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

/// Summary of a scenery inventory for lists.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SceneryInventoryListItem {
    pub id: SceneryInventoryId,
    pub name: String,
    pub description: Option<String>,
    /// Number of different products.
    pub total_items: i64,
    /// Number of units over all products.
    pub total_quantity: i64,
}

/// A scenery inventory with its stock and purchases.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SceneryInventoryView {
    pub id: SceneryInventoryId,
    pub name: String,
    pub description: Option<String>,
    pub items: Vec<SceneryInventoryItemView>,
    /// Every purchase, most recent first.
    pub purchases: Vec<SceneryPurchaseView>,
}

/// The stock of one product.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SceneryInventoryItemView {
    pub product: SceneryProductView,
    pub quantity: i64,
}

/// A scenery product with its texts in the requested language.
///
/// A missing text is given in English, or else in any language that has it.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SceneryProductView {
    pub id: SceneryId,
    pub manufacturer_id: ManufacturerId,
    pub manufacturer_name: String,
    pub product_code: String,
    pub description: String,
    pub details: Option<String>,
    pub category: Option<SceneryCategory>,
    pub scale: SceneryScale,
    pub length_mm: Option<u32>,
    pub width_mm: Option<u32>,
    pub height_mm: Option<u32>,
    /// When the manufacturer released the product: `YYYY`, `YYYY/MM` or `YYYY/Qn`.
    #[specta(type = Option<String>)]
    pub delivery_date: Option<DeliveryDate>,
}

/// A purchase of a scenery product.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SceneryPurchaseView {
    pub id: SceneryPurchaseId,
    pub product: SceneryProductView,
    pub quantity: i64,
    /// Total amount paid.
    pub price: MonetaryAmount,
    pub seller_id: Option<SellerId>,
    pub seller_name: Option<String>,
    pub purchase_date: NaiveDate,
}
