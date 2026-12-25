use super::scenery_id::SceneryId;
use super::scenery_purchase_id::SceneryPurchaseId;
use crate::core::domain::domain_error::DomainError;
use crate::core::domain::monetary_amount::MonetaryAmount;
use crate::core::domain::validation::ensure_max_count;
use crate::sellers::domain::seller_id::SellerId;
use chrono::NaiveDate;

/// A single purchase of a scenery product. The same product can be bought many times.
#[derive(Debug, Clone, PartialEq)]
pub struct SceneryPurchase {
    pub id: SceneryPurchaseId,
    pub scenery_id: SceneryId,
    /// Number of units acquired.
    pub quantity: i64,
    /// Total amount paid.
    pub price: MonetaryAmount,
    pub seller_id: Option<SellerId>,
    pub purchase_date: NaiveDate,
}

impl SceneryPurchase {
    /// Checks the invariants every stored purchase has to satisfy.
    pub fn validate(&self) -> Result<(), DomainError> {
        if self.quantity <= 0 {
            return Err(DomainError::validation_general(
                "Purchase quantity must be greater than zero",
            ));
        }
        ensure_max_count(self.quantity)?;
        if self.price.amount <= 0 {
            return Err(DomainError::validation_general(
                "Purchase price must be greater than zero",
            ));
        }
        Ok(())
    }
}
