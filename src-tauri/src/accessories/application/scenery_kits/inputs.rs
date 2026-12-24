use crate::accessories::domain::scenery_kits::{SceneryId, SceneryPurchase, SceneryPurchaseId};
use crate::core::domain::monetary_amount::MonetaryAmount;
use crate::sellers::domain::seller_id::SellerId;
use chrono::NaiveDate;

/// Input used to create a scenery inventory.
#[derive(Debug, Clone)]
pub struct NewSceneryInventoryInput {
    pub name: String,
    pub description: Option<String>,
}

/// The content of a purchase, whether new or changed.
#[derive(Debug, Clone)]
pub struct SceneryPurchaseInput {
    pub scenery_id: SceneryId,
    pub quantity: i64,
    /// Total amount paid.
    pub price: MonetaryAmount,
    pub seller_id: Option<SellerId>,
    pub purchase_date: NaiveDate,
}

impl SceneryPurchaseInput {
    pub fn into_purchase(self, id: SceneryPurchaseId) -> SceneryPurchase {
        SceneryPurchase {
            id,
            scenery_id: self.scenery_id,
            quantity: self.quantity,
            price: self.price,
            seller_id: self.seller_id,
            purchase_date: self.purchase_date,
        }
    }
}
