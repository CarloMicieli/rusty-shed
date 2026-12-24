use crate::core::domain::domain_error::DomainError;
use crate::core::domain::{Currency, MonetaryAmount};
use chrono::NaiveDate;
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::{Decimal, RoundingStrategy};

/// What one unit of a currency was worth in another one on a day.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExchangeRate {
    pub base: Currency,
    pub quote: Currency,
    pub rate: Decimal,
    /// The day the rate was published, which can come before the one asked for.
    pub date: NaiveDate,
    /// Who published the rate.
    pub provider: String,
}

/// An amount in the currency of the user, and the rate it was obtained with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PriceConversion {
    pub amount: MonetaryAmount,
    pub rate: Decimal,
    pub date: NaiveDate,
    pub provider: String,
}

impl ExchangeRate {
    /// Converts an amount in the base currency, rounding halves away from zero.
    ///
    /// Every amount is stored in hundredths, yen included, so the rate applies as it is. Yen
    /// have no hundredths, though, so amounts in yen are rounded to whole ones.
    pub fn convert(&self, paid: &MonetaryAmount) -> Result<PriceConversion, DomainError> {
        if paid.currency != self.base {
            return Err(DomainError::validation_general(format!(
                "A rate from {} cannot convert {}",
                self.base.to_code(),
                paid.currency.to_code()
            )));
        }
        let step = match self.quote {
            Currency::JPY => Decimal::ONE_HUNDRED,
            _ => Decimal::ONE,
        };
        let amount = Decimal::from(paid.amount)
            .checked_mul(self.rate)
            .and_then(|amount| amount.checked_div(step))
            .map(|amount| amount.round_dp_with_strategy(0, RoundingStrategy::MidpointAwayFromZero))
            .and_then(|amount| amount.checked_mul(step))
            .and_then(|amount| amount.to_i64())
            .ok_or_else(|| DomainError::validation_general("The converted price is too large"))?;
        if amount <= 0 {
            return Err(DomainError::validation_general(
                "The price is too small to be converted",
            ));
        }
        Ok(PriceConversion {
            amount: MonetaryAmount::new(amount, self.quote),
            rate: self.rate,
            date: self.date,
            provider: self.provider.clone(),
        })
    }
}

/// Source of the exchange rates of past days.
#[async_trait::async_trait]
pub trait ExchangeRateProvider: Send + Sync {
    /// The rate on a day, or the last one published before it.
    ///
    /// Fails with [`DomainError::ExchangeRateUnavailable`] when there is none.
    async fn rate(
        &self,
        base: Currency,
        quote: Currency,
        date: NaiveDate,
    ) -> Result<ExchangeRate, DomainError>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;
    use rstest::rstest;
    use rust_decimal_macros::dec;

    fn rate(rate: Decimal, quote: Currency) -> ExchangeRate {
        ExchangeRate {
            base: Currency::USD,
            quote,
            rate,
            date: NaiveDate::default(),
            provider: "TEST".to_string(),
        }
    }

    #[rstest]
    #[case(10_000, dec!(0.861), Currency::EUR, 8_610)]
    #[case(1, dec!(0.5), Currency::EUR, 1)]
    #[case(3, dec!(0.5), Currency::EUR, 2)]
    #[case(101, dec!(0.994), Currency::EUR, 100)]
    // Ten dollars at 156.789 are 1567.89 yen
    #[case(1_000, dec!(156.789), Currency::JPY, 156_800)]
    fn it_should_convert_and_round(
        #[case] paid: i64,
        #[case] value: Decimal,
        #[case] quote: Currency,
        #[case] expected: i64,
    ) {
        let converted = rate(value, quote)
            .convert(&MonetaryAmount::new(paid, Currency::USD))
            .expect("a conversion");
        assert_eq!(converted.amount, MonetaryAmount::new(expected, quote));
        assert_eq!(converted.rate, value);
    }

    #[rstest]
    #[case(100, Currency::GBP, dec!(1))]
    #[case(1, Currency::USD, dec!(0.1))]
    #[case(i64::MAX, Currency::USD, dec!(2))]
    fn it_should_refuse_what_it_cannot_convert(
        #[case] amount: i64,
        #[case] currency: Currency,
        #[case] value: Decimal,
    ) {
        let paid = MonetaryAmount::new(amount, currency);
        assert!(rate(value, Currency::EUR).convert(&paid).is_err());
    }
}
