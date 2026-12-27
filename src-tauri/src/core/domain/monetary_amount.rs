use crate::core::domain::currency::{Currency, CurrencyError};
use garde::Validate;
use serde::{Deserialize, Serialize};
use std::fmt;

/// A monetary amount in the smallest currency unit together with its currency.
///
/// `MonetaryAmount` stores the raw integer amount (e.g. cents) in `amount` and
/// the `currency` that the amount is denominated in. Prefer using the provided
/// constructors rather than populating fields directly.
///
/// `MonetaryAmount` provides helpers to build an instance from database parts
/// (`MonetaryAmount::from_db`), to add values when currencies match
/// (`add_same_currency`) and to format the value for display.
#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize, specta::Type, Validate)]
pub struct MonetaryAmount {
    /// The monetary amount stored in the minor unit of the currency (e.g., cents for USD).
    ///
    /// ### Why i64 over Decimal or Float?
    /// - **Precision**: Prevents floating-point rounding errors inherent in `f64`.
    /// - **Performance**: Integer arithmetic is natively supported and faster than `Numeric` types.
    /// - **Range**: An `i64` handles up to ±92 quadrillion units. In USD, this covers
    ///   amounts up to $922 trillion, exceeding global wealth scales.
    /// - **Compatibility**: Maps directly to SQL `BIGINT` without extra crates or complex logic.
    #[garde(range(min = 1))]
    pub amount: i64,

    /// Currency of the amount.
    #[garde(skip)]
    pub currency: Currency,
}

impl Default for MonetaryAmount {
    fn default() -> Self {
        Self {
            amount: 0,
            currency: Currency::USD,
        }
    }
}

impl MonetaryAmount {
    /// Create a new `MonetaryAmount` from a raw amount and currency.
    ///
    /// # Arguments
    /// * `amount` - The monetary amount in the minor unit of the currency (e.g., cents for USD). Must be non-negative.
    /// * `currency` - The currency that the amount is denominated in.
    pub fn new(amount: i64, currency: Currency) -> Self {
        Self { amount, currency }
    }

    /// Construct a `MonetaryAmount` from DB values.
    ///
    /// Interprets `amount_i64` (signed integer read from the DB) and an
    /// optional `currency_code`. If `currency_code` is `None`, this function
    /// returns `Ok(None)` (the domain field becomes absent). If `currency_code`
    /// is present but unrecognized, or the amount is negative, an error is
    /// returned.
    ///
    /// # Errors
    ///
    /// Returns an error when the currency code is unsupported or the amount is
    /// negative.
    pub fn from_db(
        amount_i64: i64,
        currency_code: Option<&str>,
    ) -> Result<Option<MonetaryAmount>, MonetaryAmountError> {
        match currency_code {
            None => Ok(None),
            Some(code) => {
                if amount_i64 < 0 {
                    return Err(MonetaryAmountError::NegativeAmount(amount_i64));
                }
                let currency = Currency::from_code(code)?;
                Ok(Some(MonetaryAmount::new(amount_i64, currency)))
            }
        }
    }

    /// Add two `MonetaryAmount` values with the same currency.
    ///
    /// Returns an error when the currencies differ or when the addition would
    /// overflow the `u64` range.
    pub fn add_same_currency(
        &self,
        other: &MonetaryAmount,
    ) -> Result<MonetaryAmount, MonetaryAmountError> {
        if self.currency != other.currency {
            return Err(MonetaryAmountError::CurrencyMismatch);
        }
        let sum = self
            .amount
            .checked_add(other.amount)
            .ok_or(MonetaryAmountError::Overflow)?;
        Ok(MonetaryAmount::new(sum, self.currency))
    }

    /// The price of `quantity` pieces that cost this amount each.
    ///
    /// Returns an error when the result would overflow.
    pub fn times(&self, quantity: i64) -> Result<MonetaryAmount, MonetaryAmountError> {
        let total = self
            .amount
            .checked_mul(quantity)
            .ok_or(MonetaryAmountError::Overflow)?;
        Ok(MonetaryAmount::new(total, self.currency))
    }

    /// Convenience helper to combine two optional monetary amounts.
    ///
    /// - If both are `None` -> `Ok(None)`
    /// - If one is `Some` -> clone and return that value
    /// - If both `Some` -> add them if currencies match, otherwise return an error
    pub fn add_optional(
        a: Option<&MonetaryAmount>,
        b: Option<&MonetaryAmount>,
    ) -> Result<Option<MonetaryAmount>, MonetaryAmountError> {
        match (a, b) {
            (None, None) => Ok(None),
            (Some(x), None) => Ok(Some(x.clone())),
            (None, Some(y)) => Ok(Some(y.clone())),
            (Some(x), Some(y)) => Ok(Some(x.add_same_currency(y)?)),
        }
    }
}

impl fmt::Display for MonetaryAmount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.currency {
            Currency::JPY => {
                // No decimals for JPY
                write!(f, "{}{}", self.currency.symbol(), self.amount)
            }
            Currency::EUR => {
                // EUR: symbol after with space (e.g. "10.50 €")
                let major = self.amount / 100;
                let minor = self.amount % 100;
                write!(f, "{}.{:02} {}", major, minor, self.currency.symbol())
            }
            Currency::CHF => {
                // The code before, with a space (e.g. "CHF 10.50")
                let major = self.amount / 100;
                let minor = self.amount % 100;
                write!(f, "{} {}.{:02}", self.currency.symbol(), major, minor)
            }
            Currency::USD | Currency::GBP => {
                // symbol before, two decimals
                let major = self.amount / 100;
                let minor = self.amount % 100;
                write!(f, "{}{}.{:02}", self.currency.symbol(), major, minor)
            }
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum MonetaryAmountError {
    /// Unsupported or unknown currency code.
    #[error("{0}")]
    UnsupportedCurrency(#[from] CurrencyError),

    /// Negative amount read from the database where only non-negative values are allowed.
    #[error("Negative monetary amount: {0}")]
    NegativeAmount(i64),

    /// Attempt to combine amounts with different currencies.
    #[error("Cannot add MonetaryAmount with different currencies")]
    CurrencyMismatch,

    /// Arithmetic overflow while adding monetary amounts.
    #[error("Monetary amount overflow when adding")]
    Overflow,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::domain::currency::Currency;
    use pretty_assertions::assert_eq;
    use rstest::rstest;

    #[test]
    fn it_should_multiply_by_a_quantity_unless_it_overflows() {
        let price = MonetaryAmount::new(1234, Currency::CHF);

        assert_eq!(
            price.times(3).expect("no overflow"),
            MonetaryAmount::new(3702, Currency::CHF)
        );
        assert!(matches!(
            price.times(i64::MAX),
            Err(MonetaryAmountError::Overflow)
        ));
    }

    #[rstest]
    #[case(1050, Currency::EUR, "10.50 €")]
    #[case(1234, Currency::USD, "$12.34")]
    #[case(500, Currency::GBP, "£5.00")]
    #[case(1000, Currency::JPY, "¥1000")]
    #[case(1050, Currency::CHF, "CHF 10.50")]
    fn it_should_display_monetary_values(
        #[case] amount: i64,
        #[case] currency: Currency,
        #[case] expected: &str,
    ) {
        let m = MonetaryAmount::new(amount, currency);
        assert_eq!(m.to_string(), expected);
    }

    #[test]
    fn it_should_monetary_from_db_none() {
        let monetary_amount = MonetaryAmount::from_db(0, None).unwrap();
        assert!(monetary_amount.is_none());
    }

    #[test]
    fn it_should_monetary_from_db_negative() {
        let result = MonetaryAmount::from_db(-1, Some("EUR"));
        assert!(result.is_err());
        let err = result.err().unwrap();
        match err {
            MonetaryAmountError::NegativeAmount(_) => {
                assert_eq!(err.to_string(), "Negative monetary amount: -1");
            }
            _ => panic!("Expected UnsupportedCurrency error"),
        }
    }

    #[test]
    fn it_should_monetary_from_db_invalid_currency() {
        let result = MonetaryAmount::from_db(100, Some("INVALID"));
        assert!(result.is_err());

        let err = result.err().unwrap();
        match err {
            MonetaryAmountError::UnsupportedCurrency(ref code) => {
                assert_eq!(err.to_string(), "Unsupported currency code: INVALID");
                assert_eq!(code.to_string(), "Unsupported currency code: INVALID");
            }
            _ => panic!("Expected UnsupportedCurrency error"),
        }
    }

    #[rstest]
    #[case(100, 250, Currency::EUR, 350)]
    fn it_should_add_same_currency_ok(
        #[case] a: i64,
        #[case] b: i64,
        #[case] currency: Currency,
        #[case] expected: i64,
    ) {
        let a = MonetaryAmount::new(a, currency);
        let b = MonetaryAmount::new(b, currency);
        let s = a.add_same_currency(&b).unwrap();
        assert_eq!(s.amount, expected);
        assert_eq!(s.currency, currency);
    }

    #[test]
    fn it_should_add_same_currency_mismatch() {
        let a = MonetaryAmount::new(100, Currency::EUR);
        let b = MonetaryAmount::new(100, Currency::USD);
        assert!(a.add_same_currency(&b).is_err());
    }

    #[test]
    fn it_should_add_optional_none_none() {
        let result = MonetaryAmount::add_optional(None, None).unwrap();
        assert!(result.is_none());
    }

    #[test]
    fn it_should_add_optional_clone_left_when_right_missing() {
        let a = MonetaryAmount::new(150, Currency::EUR);
        let result = MonetaryAmount::add_optional(Some(&a), None).unwrap();

        assert_eq!(result, Some(a));
    }

    #[test]
    fn it_should_add_optional_clone_right_when_left_missing() {
        let b = MonetaryAmount::new(200, Currency::USD);
        let result = MonetaryAmount::add_optional(None, Some(&b)).unwrap();

        assert_eq!(result, Some(b));
    }

    #[test]
    fn it_should_add_optional_sum_same_currency() {
        let a = MonetaryAmount::new(100, Currency::EUR);
        let b = MonetaryAmount::new(250, Currency::EUR);
        let result = MonetaryAmount::add_optional(Some(&a), Some(&b)).unwrap();

        assert_eq!(result, Some(MonetaryAmount::new(350, Currency::EUR)));
    }

    #[test]
    fn it_should_add_optional_reject_currency_mismatch() {
        let a = MonetaryAmount::new(100, Currency::EUR);
        let b = MonetaryAmount::new(250, Currency::USD);
        let result = MonetaryAmount::add_optional(Some(&a), Some(&b));

        assert!(matches!(result, Err(MonetaryAmountError::CurrencyMismatch)));
    }

    #[rstest]
    #[case(100, true)]
    #[case(1, true)]
    #[case(0, false)]
    #[case(-100, false)]
    fn it_should_validate_monetary_amount(#[case] amount: i64, #[case] is_valid: bool) {
        let monetary_amount = MonetaryAmount::new(amount, Currency::EUR);

        let result = monetary_amount.validate();

        assert_eq!(is_valid, result.is_ok());
    }
}
