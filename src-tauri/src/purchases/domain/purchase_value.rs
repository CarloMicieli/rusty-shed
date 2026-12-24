use super::exchange_rate::{ExchangeRate, PriceConversion};
use crate::core::domain::domain_error::DomainError;
use crate::core::domain::{Currency, MonetaryAmount};
use chrono::NaiveDate;
use serde::Serialize;

/// The kinds of purchase, each with a table of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, sqlx::Type)]
#[sqlx(type_name = "TEXT", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PurchaseKind {
    RailwayModel,
    Track,
    Scenery,
    Decoder,
    SparePart,
    Publication,
}

/// What was paid for a purchase as a whole, and how it was converted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PurchaseValue {
    pub kind: PurchaseKind,
    pub id: String,
    pub purchase_date: NaiveDate,
    /// Missing when the price is not known, and for pre-orders.
    pub paid: Option<MonetaryAmount>,
    /// The rate the price was converted with, if it was.
    pub rate: Option<ExchangeRate>,
}

/// How the purchases relate to the currency of the user.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct PurchaseCurrencyStatus {
    /// Purchases with an amount: while there are any, the currency cannot change.
    pub purchase_count: u32,
    /// Purchases that no total counts, as their value is in another currency.
    pub unconverted_count: u32,
}

/// The values of the purchases of every kind.
///
/// A purchase is known by its id, and that of a railway model by the id of its collection item
/// too.
#[async_trait::async_trait]
pub trait PurchaseValuesRepository: Send {
    async fn find(
        &mut self,
        kind: PurchaseKind,
        id: &str,
    ) -> Result<Option<PurchaseValue>, DomainError>;

    /// The currency a pre-order will be paid in, if its price is known.
    async fn find_preorder_currency(
        &mut self,
        collection_item_id: &str,
    ) -> Result<Option<Currency>, DomainError>;

    /// The purchases whose value is not in the given currency.
    async fn find_unconverted(
        &mut self,
        preferred: Currency,
    ) -> Result<Vec<PurchaseValue>, DomainError>;

    async fn status(&mut self, preferred: Currency) -> Result<PurchaseCurrencyStatus, DomainError>;

    /// Saves the value of a purchase, or removes it.
    async fn set_conversion<'a>(
        &mut self,
        kind: PurchaseKind,
        id: &str,
        conversion: Option<&'a PriceConversion>,
    ) -> Result<(), DomainError>;

    /// Adds up the collection again, in the given currency.
    async fn refresh_collection_total(&mut self, preferred: Currency) -> Result<(), DomainError>;
}

/// Unit-of-work extension that provides access to the values of the purchases.
pub trait PurchaseValuesUowExt: Send {
    fn purchase_values_repo(&mut self) -> Box<dyn PurchaseValuesRepository + '_>;
}
