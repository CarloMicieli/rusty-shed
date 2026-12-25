use crate::core::domain::domain_error::DomainError;
use crate::core::domain::monetary_amount::MonetaryAmount;
use crate::core::domain::validation::validate_not_future_date;
use crate::sellers::domain::seller_id::SellerId;
use chrono::NaiveDate;
use garde::Validate;
use serde::{Deserialize, Serialize};

/// How the user bought a publication they own.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type, Validate)]
#[garde(allow_unvalidated)]
#[serde(rename_all = "camelCase")]
pub struct PublicationPurchase {
    pub price: MonetaryAmount,
    pub seller_id: Option<SellerId>,
    #[garde(custom(validate_not_future_date))]
    pub purchase_date: NaiveDate,
}

impl PublicationPurchase {
    pub fn validated(self) -> Result<Self, DomainError> {
        if self.price.amount <= 0 {
            return Err(DomainError::validation_general(
                "Purchase price must be greater than zero",
            ));
        }
        Ok(self)
    }
}

/// A purchase with the name of its seller.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct PublicationPurchaseView {
    pub price: MonetaryAmount,
    pub seller_id: Option<SellerId>,
    pub seller_name: Option<String>,
    pub purchase_date: NaiveDate,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::domain::currency::Currency;
    use pretty_assertions::assert_eq;
    use rstest::rstest;

    #[rstest]
    #[case(1, true)]
    #[case(0, false)]
    #[case(-1, false)]
    fn it_should_only_accept_a_price_above_zero(#[case] amount: i64, #[case] is_valid: bool) {
        let purchase = PublicationPurchase {
            price: MonetaryAmount::new(amount, Currency::EUR),
            seller_id: None,
            purchase_date: NaiveDate::from_ymd_opt(2026, 1, 31).unwrap(),
        };
        assert_eq!(purchase.validated().is_ok(), is_valid);
    }
}
