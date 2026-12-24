use super::pricing::PurchasePricing;
use crate::core::domain::domain_error::{DomainError, ExchangeRateFailure};
use crate::core::domain::{Currency, MonetaryAmount};
use crate::purchases::domain::{ExchangeRate, PurchaseValue, PurchaseValuesUowExt};
use chrono::NaiveDate;
use serde::Serialize;
use std::collections::HashMap;

/// How many purchases got a value in the currency of the user.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct PurchaseConversionReport {
    pub converted_count: u32,
    pub failed_count: u32,
}

/// Values the purchases that are in another currency: saved before purchases were converted, or
/// imported from an archive with another currency.
pub struct ConvertPurchases;

type RateKey = (Currency, NaiveDate);

impl ConvertPurchases {
    /// Obtains the rates, one for each currency and day. Those that cannot be had are left out.
    pub async fn fetch_rates(
        pricing: &PurchasePricing,
        preferred: Currency,
        purchases: &[PurchaseValue],
    ) -> Result<HashMap<RateKey, ExchangeRate>, DomainError> {
        let mut rates: HashMap<RateKey, Option<ExchangeRate>> = HashMap::new();
        for purchase in purchases {
            let Some(key) = key_of(purchase) else {
                continue;
            };
            if key.0 == preferred || rates.contains_key(&key) {
                continue;
            }
            let rate = match pricing.rate(key.0, preferred, key.1).await {
                Ok(rate) => Some(rate),
                Err(DomainError::ExchangeRateUnavailable {
                    reason: ExchangeRateFailure::Unreachable,
                    message,
                    ..
                }) => {
                    // The others would only wait for the same timeout
                    tracing::warn!(message, "exchange rates cannot be reached");
                    break;
                }
                Err(error) => {
                    tracing::warn!(%error, "no exchange rate for a purchase");
                    None
                }
            };
            rates.insert(key, rate);
        }
        Ok(rates
            .into_iter()
            .filter_map(|(key, rate)| Some((key, rate?)))
            .collect())
    }

    /// Saves the values, except for the purchases that have changed in the meantime.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        preferred: Currency,
        purchases: &[PurchaseValue],
        rates: &HashMap<RateKey, ExchangeRate>,
    ) -> Result<PurchaseConversionReport, DomainError>
    where
        U: PurchaseValuesUowExt,
    {
        let mut repo = unit_of_work.purchase_values_repo();
        let mut converted_count = 0;
        for purchase in purchases {
            if repo.find(purchase.kind, &purchase.id).await?.as_ref() != Some(purchase) {
                continue;
            }
            let conversion = match (&purchase.paid, key_of(purchase)) {
                // It was converted to another currency than the one it was paid in
                (Some(paid), _) if paid.currency == preferred => None,
                (Some(paid), Some(key)) => match rates.get(&key).map(|rate| rate.convert(paid)) {
                    Some(Ok(conversion)) => Some(conversion),
                    _ => continue,
                },
                _ => continue,
            };
            repo.set_conversion(purchase.kind, &purchase.id, conversion.as_ref())
                .await?;
            converted_count += 1;
        }
        repo.refresh_collection_total(preferred).await?;
        Ok(PurchaseConversionReport {
            converted_count,
            failed_count: u32::try_from(purchases.len())
                .unwrap_or(u32::MAX)
                .saturating_sub(converted_count),
        })
    }
}

fn key_of(purchase: &PurchaseValue) -> Option<RateKey> {
    let MonetaryAmount { currency, .. } = purchase.paid.as_ref()?;
    Some((*currency, purchase.purchase_date))
}
