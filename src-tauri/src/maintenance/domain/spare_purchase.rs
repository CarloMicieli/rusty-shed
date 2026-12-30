use super::spare_purchase_id::SparePurchaseId;
use crate::core::domain::domain_error::DomainError;
use crate::core::domain::monetary_amount::MonetaryAmount;
use crate::sellers::domain::seller_id::SellerId;
use chrono::NaiveDate;

/// What the user states about a purchase.
#[derive(Debug, Clone, PartialEq)]
pub struct SparePurchaseDetails {
    pub seller_id: Option<SellerId>,
    /// Number of packages.
    pub quantity: u32,
    /// Price of one package.
    pub unit_price: MonetaryAmount,
    pub purchase_date: NaiveDate,
}

/// A purchase of one or more packages of a spare product.
#[derive(Debug, Clone, PartialEq)]
pub struct SparePurchase {
    pub id: SparePurchaseId,
    /// Missing when it was not given, and once the seller has been removed.
    pub seller_id: Option<SellerId>,
    pub quantity: u32,
    /// Pieces in one package when it was bought, whatever the product says now.
    pub package_size: u32,
    pub unit_price: MonetaryAmount,
    pub purchase_date: NaiveDate,
}

impl SparePurchase {
    pub fn new(
        id: SparePurchaseId,
        package_size: u32,
        details: SparePurchaseDetails,
    ) -> Result<Self, DomainError> {
        if details.quantity == 0 {
            return Err(DomainError::validation_general(
                "Purchase quantity must be greater than zero",
            ));
        }
        if details.unit_price.amount <= 0 {
            return Err(DomainError::validation_general(
                "Purchase price must be greater than zero",
            ));
        }
        if details
            .unit_price
            .amount
            .checked_mul(i64::from(details.quantity))
            .is_none()
        {
            return Err(DomainError::validation_general("Purchase is too expensive"));
        }
        Ok(Self {
            id,
            seller_id: details.seller_id,
            quantity: details.quantity,
            package_size,
            unit_price: details.unit_price,
            purchase_date: details.purchase_date,
        })
    }

    /// The single pieces bought.
    pub fn pieces(&self) -> i64 {
        i64::from(self.quantity) * i64::from(self.package_size)
    }

    /// The whole amount paid.
    pub fn total_price(&self) -> MonetaryAmount {
        MonetaryAmount::new(
            self.unit_price
                .amount
                .saturating_mul(i64::from(self.quantity)),
            self.unit_price.currency,
        )
    }
}
