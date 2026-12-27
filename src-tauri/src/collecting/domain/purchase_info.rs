use crate::collecting::domain::PurchaseInfoId;
use crate::core::domain::MonetaryAmount;
use crate::core::domain::domain_error::{DomainError, RefusalReason};
use crate::core::domain::monetary_amount::MonetaryAmountError;
use crate::core::domain::validation::ValidationContext;
use crate::sellers::domain::seller_id::SellerId;
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

/// Purchase information associated with a `CollectionItem`.
///
/// A collection item may have acquisition-related metadata that describes how
/// the user obtained (or intends to obtain) the item. This enum models the
/// three supported acquisition states:
///
/// - `Purchased`: the item was purchased and its value is counted in the
///   collection total (unless explicitly excluded elsewhere).
/// - `Sold`: the item was sold; we keep a record of the original purchase
///   and the sale, but the item is excluded from the collection's monetary
///   total value.
/// - `PreOrdered`: the item is pre-ordered from a seller; the collector may
///   have paid a deposit and the full total price is known as well.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(tag = "kind", content = "data", rename_all = "camelCase")]
pub enum PurchaseInfo {
    /// A standard purchase record.
    Purchased(PurchasedInfo),

    /// A sold item record that preserves original purchase data and the
    /// subsequent sale information.
    Sold(SoldInfo),

    /// A preorder record with deposit and total price information.
    PreOrdered(PreOrderInfo),
}

impl PurchaseInfo {
    /// Return the canonical identifier for this purchase record.
    ///
    /// Always present for all variants.
    pub fn id(&self) -> &str {
        match self {
            PurchaseInfo::Purchased(p) => p.id.as_ref(),
            PurchaseInfo::Sold(s) => s.id.as_ref(),
            PurchaseInfo::PreOrdered(po) => po.id.as_ref(),
        }
    }

    /// Return an optional seller identifier or name for this purchase record.
    ///
    /// Returns `Some(&str)` when a seller is present, otherwise `None`.
    pub fn seller(&self) -> Option<&str> {
        match self {
            PurchaseInfo::Purchased(p) => p.seller.as_ref().map(|s| s.as_ref()),
            PurchaseInfo::Sold(s) => s.seller.as_ref().map(|s| s.as_ref()),
            PurchaseInfo::PreOrdered(po) => po.seller.as_ref().map(|s| s.as_ref()),
        }
    }
}

/// Details for a purchased item.
///
/// This struct holds the canonical purchase identifier and optional price
/// information. `price` is optional to support legacy records where the
/// monetary amount or currency was not stored.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct PurchasedInfo {
    /// Unique identifier for this purchase record (for example a UUID).
    pub id: PurchaseInfoId,

    /// Date when the item was purchased (ISO `YYYY-MM-DD`).
    pub purchase_date: NaiveDate,

    /// The price paid when purchasing the item, if known.
    ///
    /// Represented as a domain `MonetaryAmount` (amount in smallest unit + currency).
    pub price: Option<MonetaryAmount>,

    /// Optional seller identifier or human-friendly name.
    pub seller: Option<SellerId>,
}

/// Details for an item that was sold.
///
/// We keep both the original purchase information and the sale data so the
/// application can show provenance (what was paid originally) together with
/// the sale outcome. The item should be excluded from collection value
/// aggregations once sold.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SoldInfo {
    /// Unique identifier for the original purchase record (or the sale record,
    /// depending on how you model identifiers). This is the canonical id for
    /// the persisted purchase_info row.
    pub id: PurchaseInfoId,

    /// Date when the item was originally purchased (ISO `YYYY-MM-DD`).
    pub purchase_date: NaiveDate,

    /// Original purchase price, if available.
    ///
    /// Use `None` to indicate the original price is unknown or not stored.
    pub purchase_price: Option<MonetaryAmount>,

    /// Date when the item was sold (ISO `YYYY-MM-DD`).
    pub sale_date: NaiveDate,

    /// Price obtained when the item was sold. This value is required for
    /// `Sold` records because a sale without a price is not meaningful for
    /// financial reporting.
    pub sale_price: MonetaryAmount,

    /// Optional buyer identifier (when the buyer is a tracked entity).
    pub buyer: Option<String>,

    /// Optional seller identifier for completeness (may be the shop that
    /// originally sold the item or the intermediary that handled the sale).
    pub seller: Option<SellerId>,
}

/// Details for a pre-order entry.
///
/// Preorders record at least the deposit paid and the total price expected
/// for the item. Both monetary amounts must use the same currency; use the
/// `validate_currencies_match` helper to assert that condition.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct PreOrderInfo {
    /// Unique identifier for this preorder record.
    pub id: PurchaseInfoId,

    /// Date when the preorder was placed (ISO `YYYY-MM-DD`).
    pub order_date: NaiveDate,

    /// Amount paid as deposit (in smallest unit + currency).
    pub deposit: MonetaryAmount,

    /// Total price for the pre-ordered item (in smallest unit + currency).
    pub total_price: MonetaryAmount,

    /// Optional seller identifier or shop name.
    pub seller: Option<SellerId>,

    /// Optional expected delivery date (ETA) for the preorder.
    pub expected_date: Option<NaiveDate>,
}

impl PreOrderInfo {
    /// Validate that the preorder `deposit` and `total_price` share the same
    /// currency.
    ///
    /// Returns `Ok(())` when currencies match, otherwise returns
    /// `crate::core::domain::error::Error::CurrencyMismatch`.
    pub fn validate_currencies_match(&self) -> Result<(), MonetaryAmountError> {
        if self.deposit.currency != self.total_price.currency {
            return Err(MonetaryAmountError::CurrencyMismatch);
        }
        Ok(())
    }

    /// Checks that the deposit of a new pre-order is not higher than its total price.
    ///
    /// A total of zero is not known, and amounts in different currencies can't be
    /// compared: both are accepted. Stored pre-orders are not checked, so that the
    /// ones saved before this rule can still be loaded and imported.
    ///
    /// # Errors
    ///
    /// Returns [`DomainError::BusinessRule`] when the deposit is higher than the total.
    pub fn validate_deposit(
        deposit: &MonetaryAmount,
        total_price: &MonetaryAmount,
    ) -> Result<(), DomainError> {
        let is_comparable = total_price.amount != 0 && deposit.currency == total_price.currency;
        if is_comparable && deposit.amount > total_price.amount {
            return Err(DomainError::business_rule(
                RefusalReason::DepositTooHigh,
                "The deposit of a pre-order can't be higher than its total price",
            ));
        }
        Ok(())
    }
}

/// When an item was bought and, once it is gone, sold.
///
/// Sales stored before the order was checked may break it, so reading the dates
/// never fails: only a change to one of them is checked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PurchaseDates {
    /// Date when the item was purchased.
    pub purchase_date: NaiveDate,
    /// Date when the item was sold, if it was.
    pub sale_date: Option<NaiveDate>,
}

impl PurchaseDates {
    /// Checks that the item can be sold on `sale_date`, the day of the purchase included.
    pub fn check_sale_date(&self, sale_date: NaiveDate) -> Result<(), DomainError> {
        let mut context = ValidationContext::default();
        if sale_date < self.purchase_date {
            context.push_error(
                "sale_date",
                "before_purchase_date",
                "The sale date can't be before the purchase date",
            );
        }
        context.finish()
    }

    /// Checks that the item can have been bought on `purchase_date`, given when it was sold.
    pub fn check_purchase_date(&self, purchase_date: NaiveDate) -> Result<(), DomainError> {
        let mut context = ValidationContext::default();
        if self.sale_date.is_some_and(|sold| purchase_date > sold) {
            context.push_error(
                "purchase_date",
                "after_sale_date",
                "The purchase date can't be after the sale date",
            );
        }
        context.finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collecting::domain::purchase_info_id::PurchaseInfoId;
    use crate::core::domain::MonetaryAmount;
    use crate::core::domain::currency::Currency;
    use crate::core::domain::identifiers::Identifier;
    use chrono::NaiveDate;
    use pretty_assertions::assert_eq;
    use rstest::rstest;

    #[test]
    fn it_should_purchased_id_and_seller_accessor() {
        let p = PurchasedInfo {
            id: PurchaseInfoId::from_string_unchecked("p1".to_string()),
            purchase_date: NaiveDate::from_ymd_opt(2023, 10, 1).unwrap(),
            price: Some(MonetaryAmount::new(1500, Currency::EUR)),
            seller: Some(SellerId::try_from("trn:seller:shop-1").unwrap()),
        };
        let pi = PurchaseInfo::Purchased(p.clone());
        assert_eq!(pi.id(), "p1");
        assert_eq!(pi.seller(), Some("trn:seller:shop-1"));
    }

    fn day(day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, day).unwrap()
    }

    #[test]
    fn it_should_refuse_a_sale_before_the_purchase() {
        let dates = PurchaseDates {
            purchase_date: day(24),
            sale_date: None,
        };

        let result = dates.check_sale_date(day(23));

        assert!(
            matches!(&result, Err(DomainError::ValidationError { fields, .. })
                if fields["sale_date"][0].code == "before_purchase_date"),
            "got: {result:?}"
        );
        assert!(dates.check_sale_date(day(24)).is_ok());
        assert!(dates.check_sale_date(day(25)).is_ok());
    }

    #[test]
    fn it_should_refuse_a_purchase_after_the_sale() {
        let dates = PurchaseDates {
            purchase_date: day(1),
            sale_date: Some(day(10)),
        };

        let result = dates.check_purchase_date(day(11));

        assert!(
            matches!(&result, Err(DomainError::ValidationError { fields, .. })
                if fields["purchase_date"][0].code == "after_sale_date"),
            "got: {result:?}"
        );
        assert!(dates.check_purchase_date(day(10)).is_ok());
    }

    #[test]
    fn it_should_accept_any_purchase_date_for_an_unsold_item() {
        let dates = PurchaseDates {
            purchase_date: day(1),
            sale_date: None,
        };

        assert!(dates.check_purchase_date(day(31)).is_ok());
    }

    #[test]
    fn it_should_sold_id_and_seller_accessor() {
        let s = SoldInfo {
            id: PurchaseInfoId::from_string_unchecked("s1".to_string()),
            purchase_date: NaiveDate::from_ymd_opt(2020, 5, 10).unwrap(),
            purchase_price: Some(MonetaryAmount::new(2000, Currency::USD)),
            sale_date: NaiveDate::from_ymd_opt(2024, 1, 15).unwrap(),
            sale_price: MonetaryAmount::new(2500, Currency::USD),
            buyer: Some("buyer-1".to_string()),
            seller: Some(SellerId::try_from("trn:seller:seller-shop").unwrap()),
        };
        let pi = PurchaseInfo::Sold(s.clone());
        assert_eq!(pi.id(), "s1");
        assert_eq!(pi.seller(), Some("trn:seller:seller-shop"));
    }

    #[test]
    fn it_should_preorder_seller_none_and_validate_currency_mismatch() {
        let preorder = PreOrderInfo {
            id: PurchaseInfoId::from_string_unchecked("pre1".to_string()),
            order_date: NaiveDate::from_ymd_opt(2025, 6, 1).unwrap(),
            deposit: MonetaryAmount::new(500, Currency::EUR),
            total_price: MonetaryAmount::new(1000, Currency::USD), // mismatched currency
            seller: None,
            expected_date: None,
        };

        let pi = PurchaseInfo::PreOrdered(preorder.clone());
        // seller is None
        assert_eq!(pi.seller(), None);
        // validate currencies should fail due to mismatch
        assert!(preorder.validate_currencies_match().is_err());
    }

    #[rstest]
    #[case::higher(400, Currency::EUR, 150, false)]
    #[case::one_cent_higher(151, Currency::EUR, 150, false)]
    #[case::equal(150, Currency::EUR, 150, true)]
    #[case::lower(50, Currency::EUR, 150, true)]
    #[case::no_deposit(0, Currency::EUR, 150, true)]
    #[case::unknown_total(400, Currency::EUR, 0, true)]
    #[case::other_currency(20_000, Currency::JPY, 150, true)]
    fn it_should_refuse_only_a_deposit_higher_than_the_total(
        #[case] deposit: i64,
        #[case] deposit_currency: Currency,
        #[case] total: i64,
        #[case] is_valid: bool,
    ) {
        let result = PreOrderInfo::validate_deposit(
            &MonetaryAmount::new(deposit, deposit_currency),
            &MonetaryAmount::new(total, Currency::EUR),
        );

        match result {
            Ok(()) => assert!(is_valid, "the deposit should be refused"),
            Err(DomainError::BusinessRule { .. }) => assert!(!is_valid, "should be accepted"),
            Err(other) => panic!("unexpected error: {other:?}"),
        }
    }
}
