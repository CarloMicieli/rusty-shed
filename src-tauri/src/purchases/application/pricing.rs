use crate::core::domain::domain_error::{DomainError, RefusalReason};
use crate::core::domain::{Currency, MonetaryAmount};
use crate::purchases::domain::{
    ExchangeRate, ExchangeRateProvider, PriceConversion, PurchaseValue,
};
use crate::settings::application::ports::SettingsPort;
use chrono::NaiveDate;
use std::sync::Arc;

/// Obtains what is needed to value purchases in the currency of the user.
///
/// It may ask for an exchange rate over the network, so call it before opening a unit of work,
/// which holds the write lock of the database.
#[derive(Clone)]
pub struct PurchasePricing {
    settings: Arc<dyn SettingsPort>,
    rates: Arc<dyn ExchangeRateProvider>,
}

/// The currency of the user, with the rates to convert the prices of a purchase to it.
#[derive(Debug, Clone)]
pub struct PurchaseQuote {
    preferred: Currency,
    rates: Vec<ExchangeRate>,
}

impl PurchasePricing {
    pub fn new(settings: Arc<dyn SettingsPort>, rates: Arc<dyn ExchangeRateProvider>) -> Self {
        Self { settings, rates }
    }

    /// The currency the user chose in the settings.
    pub async fn preferred_currency(&self) -> Result<Currency, DomainError> {
        let settings = self
            .settings
            .load()
            .await
            .map_err(DomainError::infrastructure)?;
        Currency::from_code(&settings.currency)
            .map_err(|error| DomainError::business_rule(RefusalReason::Other, error.to_string()))
    }

    /// The rate on a day, asking the provider for it.
    pub async fn rate(
        &self,
        base: Currency,
        quote: Currency,
        date: NaiveDate,
    ) -> Result<ExchangeRate, DomainError> {
        self.rates.rate(base, quote, date).await
    }

    /// Prepares the values of prices in the given currencies, paid on a day.
    ///
    /// Nothing is asked for prices already in the currency of the user.
    pub async fn quote(
        &self,
        currencies: impl IntoIterator<Item = Currency> + Send,
        date: NaiveDate,
    ) -> Result<PurchaseQuote, DomainError> {
        let mut quote = PurchaseQuote {
            preferred: self.preferred_currency().await?,
            rates: Vec::new(),
        };
        let currencies: Vec<_> = currencies.into_iter().collect();
        for currency in currencies {
            if !quote.covers(currency) {
                let rate = self.rate(currency, quote.preferred, date).await?;
                quote.rates.push(rate);
            }
        }
        Ok(quote)
    }

    /// Like [`Self::quote`], for a purchase already saved: its rate is used again when neither
    /// the currency nor the date changes.
    pub async fn quote_change(
        &self,
        current: Option<&PurchaseValue>,
        currency: Currency,
        date: NaiveDate,
    ) -> Result<PurchaseQuote, DomainError> {
        let preferred = self.preferred_currency().await?;
        let known = current
            .filter(|current| current.purchase_date == date)
            .and_then(|current| current.rate.as_ref())
            .filter(|rate| rate.base == currency && rate.quote == preferred);
        match known {
            Some(rate) => Ok(PurchaseQuote {
                preferred,
                rates: vec![rate.clone()],
            }),
            None => self.quote([currency], date).await,
        }
    }
}

impl PurchaseQuote {
    pub fn preferred(&self) -> Currency {
        self.preferred
    }

    fn covers(&self, currency: Currency) -> bool {
        currency == self.preferred || self.rates.iter().any(|rate| rate.base == currency)
    }

    /// Converts a price, unless it is already in the currency of the user.
    pub fn conversion_of(
        &self,
        paid: &MonetaryAmount,
    ) -> Result<Option<PriceConversion>, DomainError> {
        if paid.currency == self.preferred {
            return Ok(None);
        }
        self.rates
            .iter()
            .find(|rate| rate.base == paid.currency)
            .ok_or_else(|| {
                DomainError::infrastructure(format!(
                    "No exchange rate was obtained for {}",
                    paid.currency.to_code()
                ))
            })?
            .convert(paid)
            .map(Some)
    }
}

/// Doubles for the tests of the commands that save purchases.
#[cfg(test)]
pub mod testing {
    use super::*;
    use crate::core::domain::domain_error::ExchangeRateFailure;
    use crate::settings::domain::user_settings::UserSettings;
    use parking_lot::Mutex;
    use rust_decimal::Decimal;

    /// Settings kept in memory.
    pub struct FakeSettings(pub Mutex<UserSettings>);

    impl FakeSettings {
        pub fn in_currency(currency: &str) -> Self {
            Self(Mutex::new(UserSettings {
                currency: currency.to_string(),
                ..UserSettings::default()
            }))
        }
    }

    #[async_trait::async_trait]
    impl SettingsPort for FakeSettings {
        async fn load(&self) -> Result<UserSettings, String> {
            Ok(self.0.lock().clone())
        }

        async fn save(&self, settings: &UserSettings) -> Result<(), String> {
            *self.0.lock() = settings.clone();
            Ok(())
        }
    }

    /// The same rate for all currencies, published the day before; none stands for no connection.
    #[derive(Default)]
    pub struct FakeRates {
        pub rate: Mutex<Option<Decimal>>,
        pub asked: Mutex<Vec<(Currency, NaiveDate)>>,
        /// A currency the provider has no rates for.
        pub unknown: Mutex<Option<Currency>>,
    }

    #[async_trait::async_trait]
    impl ExchangeRateProvider for FakeRates {
        async fn rate(
            &self,
            base: Currency,
            quote: Currency,
            date: NaiveDate,
        ) -> Result<ExchangeRate, DomainError> {
            self.asked.lock().push((base, date));
            if *self.unknown.lock() == Some(base) {
                return Err(DomainError::exchange_rate(
                    ExchangeRateFailure::NoRate,
                    "no rate",
                ));
            }
            let rate = (*self.rate.lock()).ok_or_else(|| {
                DomainError::exchange_rate(ExchangeRateFailure::Unreachable, "offline")
            })?;
            Ok(ExchangeRate {
                base,
                quote,
                rate,
                date: date.pred_opt().unwrap_or(date),
                provider: "TEST".to_string(),
            })
        }
    }

    /// Pricing in euros with the given rate, and the double that counts the requests.
    pub fn pricing_with(rate: Option<Decimal>) -> (PurchasePricing, Arc<FakeRates>) {
        let rates = Arc::new(FakeRates {
            rate: Mutex::new(rate),
            ..FakeRates::default()
        });
        let settings = Arc::new(FakeSettings(Mutex::new(UserSettings::default())));
        (PurchasePricing::new(settings, rates.clone()), rates)
    }
}

#[cfg(test)]
mod tests {
    use super::testing::pricing_with;
    use super::*;
    use crate::purchases::domain::PurchaseKind;
    use pretty_assertions::assert_eq;
    use rstest::rstest;
    use rust_decimal_macros::dec;

    fn day(day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 1, day).expect("valid date")
    }

    #[tokio::test]
    async fn it_should_not_ask_for_the_currency_of_the_user() {
        let (pricing, rates) = pricing_with(None);
        let quote = pricing
            .quote([Currency::EUR], day(15))
            .await
            .expect("quote");

        let conversion = quote.conversion_of(&MonetaryAmount::new(100, Currency::EUR));

        assert_eq!(conversion.expect("a result"), None);
        assert!(rates.asked.lock().is_empty());
    }

    #[tokio::test]
    async fn it_should_ask_once_for_each_currency() {
        let (pricing, rates) = pricing_with(Some(dec!(0.5)));
        let quote = pricing
            .quote([Currency::USD, Currency::EUR, Currency::USD], day(15))
            .await
            .expect("quote");

        let conversion = quote
            .conversion_of(&MonetaryAmount::new(100, Currency::USD))
            .expect("a result")
            .expect("a conversion");

        assert_eq!(conversion.amount, MonetaryAmount::new(50, Currency::EUR));
        assert_eq!(conversion.date, day(14));
        assert_eq!(*rates.asked.lock(), vec![(Currency::USD, day(15))]);
        assert!(
            quote
                .conversion_of(&MonetaryAmount::new(100, Currency::GBP))
                .is_err()
        );
    }

    #[rstest]
    #[case::unchanged(Currency::USD, 15, 0)]
    #[case::other_day(Currency::USD, 16, 1)]
    #[case::other_currency(Currency::GBP, 15, 1)]
    #[tokio::test]
    async fn it_should_use_a_known_rate_again(
        #[case] currency: Currency,
        #[case] on: u32,
        #[case] requests: usize,
    ) {
        let (pricing, rates) = pricing_with(Some(dec!(0.5)));
        let current = PurchaseValue {
            kind: PurchaseKind::Track,
            id: "p".to_string(),
            purchase_date: day(15),
            paid: Some(MonetaryAmount::new(100, Currency::USD)),
            rate: Some(ExchangeRate {
                base: Currency::USD,
                quote: Currency::EUR,
                rate: dec!(0.9),
                date: day(15),
                provider: "TEST".to_string(),
            }),
        };

        pricing
            .quote_change(Some(&current), currency, day(on))
            .await
            .expect("quote");

        assert_eq!(rates.asked.lock().len(), requests);
    }
}
