use crate::core::domain::domain_error::DomainError;
use crate::core::domain::monetary_amount::MonetaryAmount;
use crate::core::domain::validation::ensure_max_count;
use crate::dcc_management::domain::{DecoderId, DecoderPurchaseId};
use crate::sellers::domain::seller_id::SellerId;
use chrono::NaiveDate;

/// A purchase of one or more decoders of the same type.
#[derive(Debug, Clone, PartialEq)]
pub struct DecoderPurchase {
    pub id: DecoderPurchaseId,
    pub decoder_id: DecoderId,
    /// Number of units acquired.
    pub quantity: i64,
    /// Amount paid for each unit.
    pub unit_price: MonetaryAmount,
    /// Missing only when the seller was deleted later.
    pub seller_id: Option<SellerId>,
    pub purchase_date: NaiveDate,
}

impl DecoderPurchase {
    /// Checks the invariants every stored purchase has to satisfy.
    pub fn validate(&self) -> Result<(), DomainError> {
        if self.quantity <= 0 {
            return Err(DomainError::validation_general(
                "Purchase quantity must be greater than zero",
            ));
        }
        ensure_max_count(self.quantity)?;
        if self.unit_price.amount <= 0 {
            return Err(DomainError::validation_general(
                "Purchase price must be greater than zero",
            ));
        }
        self.total().map(|_| ())
    }

    /// The amount paid for all the units.
    pub fn total(&self) -> Result<MonetaryAmount, DomainError> {
        self.unit_price
            .amount
            .checked_mul(self.quantity)
            .map(|amount| MonetaryAmount::new(amount, self.unit_price.currency))
            .ok_or_else(|| DomainError::validation_general("Purchase total is too large"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::domain::currency::Currency;
    use pretty_assertions::assert_eq;
    use rstest::rstest;

    fn purchase(quantity: i64, unit_price: i64) -> DecoderPurchase {
        DecoderPurchase {
            id: DecoderPurchaseId::default(),
            decoder_id: DecoderId::try_from("trn:decoder:acme:d-100").expect("valid id"),
            quantity,
            unit_price: MonetaryAmount::new(unit_price, Currency::EUR),
            seller_id: None,
            purchase_date: NaiveDate::default(),
        }
    }

    #[rstest]
    #[case(3, 2_500, true)]
    #[case(1_000_000, 2_500, true)]
    #[case(1_000_001, 2_500, false)]
    #[case(0, 2_500, false)]
    #[case(-1, 2_500, false)]
    #[case(3, 0, false)]
    #[case(2, i64::MAX, false)]
    fn it_should_check_quantity_and_price(
        #[case] quantity: i64,
        #[case] unit_price: i64,
        #[case] valid: bool,
    ) {
        assert_eq!(purchase(quantity, unit_price).validate().is_ok(), valid);
    }

    #[test]
    fn it_should_count_every_unit_in_the_total() {
        let total = purchase(3, 2_500).total().expect("total");
        assert_eq!(total, MonetaryAmount::new(7_500, Currency::EUR));
    }
}
