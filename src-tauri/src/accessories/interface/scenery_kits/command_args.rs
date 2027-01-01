use crate::accessories::application::scenery_kits::{
    NewSceneryInventoryInput, SceneryPurchaseInput,
};
use crate::accessories::domain::scenery_kits::{
    SceneryCategory, SceneryId, SceneryInventoryId, SceneryProductDetails, SceneryPurchaseId,
    SceneryScale, SceneryTranslation,
};
use crate::catalog::domain::manufacturer::ManufacturerId;
use crate::catalog::domain::railway_model::DeliveryDate;
use crate::core::domain::monetary_amount::MonetaryAmount;
use crate::core::domain::validation::validate_not_future_date;
use crate::sellers::domain::seller_id::SellerId;
use chrono::NaiveDate;
use garde::Validate;
use serde::Deserialize;

/// Command argument to create a scenery inventory.
#[derive(Debug, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct NewSceneryInventoryArgs {
    pub name: String,
    pub description: Option<String>,
}

/// Command argument to rename a scenery inventory.
#[derive(Debug, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct RenameSceneryInventoryArgs {
    pub id: SceneryInventoryId,
    pub new_name: String,
}

/// Command argument to set the stock of a product.
#[derive(Debug, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SetSceneryItemQuantityArgs {
    pub inventory_id: SceneryInventoryId,
    pub scenery_id: SceneryId,
    /// Zero takes the product out of the inventory.
    pub quantity: i64,
}

/// Command argument to add units of a product to the stock, without a purchase.
#[derive(Debug, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct AddSceneryItemArgs {
    /// The only one there is when missing.
    pub inventory_id: Option<SceneryInventoryId>,
    /// Name for the inventory to create when there is none yet; needed without an inventory.
    pub new_inventory_name: Option<String>,
    pub scenery_id: SceneryId,
    /// Added to the units already there.
    pub quantity: i64,
}

/// Command argument with the attributes and all the translations of a product.
#[derive(Debug, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SceneryProductArgs {
    pub manufacturer_id: ManufacturerId,
    pub product_code: String,
    pub category: Option<SceneryCategory>,
    /// A model scale, or `NEUTRAL` for products that fit every scale.
    pub scale: SceneryScale,
    /// Size in millimetres.
    pub length_mm: Option<u32>,
    pub width_mm: Option<u32>,
    pub height_mm: Option<u32>,
    /// When the manufacturer released the product: `YYYY`, `YYYY/MM` or `YYYY/Qn`.
    #[specta(type = Option<String>)]
    pub delivery_date: Option<DeliveryDate>,
    pub translations: Vec<SceneryTranslation>,
}

/// Command argument with the content of a purchase.
#[derive(Debug, Deserialize, specta::Type, Validate)]
#[garde(allow_unvalidated)]
#[serde(rename_all = "camelCase")]
pub struct SceneryPurchaseArgs {
    /// The only one there is when missing; needed to change a purchase.
    pub inventory_id: Option<SceneryInventoryId>,
    /// Name for the inventory to create when there is none yet; needed without an inventory.
    pub new_inventory_name: Option<String>,
    pub scenery_id: SceneryId,
    pub quantity: i64,
    /// Total amount paid.
    pub price: MonetaryAmount,
    pub seller_id: Option<SellerId>,
    #[garde(custom(validate_not_future_date))]
    pub purchase_date: NaiveDate,
}

/// Command argument to delete a purchase.
#[derive(Debug, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct DeleteSceneryPurchaseArgs {
    pub inventory_id: SceneryInventoryId,
    pub purchase_id: SceneryPurchaseId,
}

impl From<NewSceneryInventoryArgs> for NewSceneryInventoryInput {
    fn from(args: NewSceneryInventoryArgs) -> Self {
        Self {
            name: args.name,
            description: args.description,
        }
    }
}

impl From<SceneryProductArgs> for SceneryProductDetails {
    fn from(args: SceneryProductArgs) -> Self {
        Self {
            manufacturer_id: args.manufacturer_id,
            product_code: args.product_code,
            category: args.category,
            scale: args.scale,
            length_mm: args.length_mm,
            width_mm: args.width_mm,
            height_mm: args.height_mm,
            delivery_date: args.delivery_date,
            translations: args.translations,
        }
    }
}

impl From<SceneryPurchaseArgs> for SceneryPurchaseInput {
    fn from(args: SceneryPurchaseArgs) -> Self {
        Self {
            scenery_id: args.scenery_id,
            quantity: args.quantity,
            price: args.price,
            seller_id: args.seller_id,
            purchase_date: args.purchase_date,
        }
    }
}
