use crate::core::domain::domain_error::DomainError;
use crate::core::domain::{Currency, MonetaryAmount};
use crate::core::infrastructure::unit_of_work::SqliteUnitOfWork;
use crate::purchases::domain::{
    ExchangeRate, PriceConversion, PurchaseCurrencyStatus, PurchaseKind, PurchaseValue,
    PurchaseValuesRepository, PurchaseValuesUowExt,
};
use chrono::NaiveDate;
use rust_decimal::Decimal;
use sqlx::SqliteConnection;

/// Reads the `purchase_values` view, and writes to the table of each kind.
pub(crate) struct SqlitePurchaseValuesRepository<'conn> {
    executor: &'conn mut SqliteConnection,
}

impl<'conn> SqlitePurchaseValuesRepository<'conn> {
    pub(crate) fn new(executor: &'conn mut SqliteConnection) -> Self {
        Self { executor }
    }
}

#[derive(sqlx::FromRow)]
struct PurchaseValueRow {
    kind: PurchaseKind,
    purchase_id: String,
    purchase_date: NaiveDate,
    purchase_amount: Option<i64>,
    purchase_currency: Option<Currency>,
    collection_currency: Option<Currency>,
    exchange_rate: Option<String>,
    exchange_rate_date: Option<NaiveDate>,
    exchange_rate_provider: Option<String>,
}

const COLUMNS: &str = "kind, purchase_id, purchase_date, purchase_amount, purchase_currency, \
     collection_currency, exchange_rate, exchange_rate_date, exchange_rate_provider";

impl TryFrom<PurchaseValueRow> for PurchaseValue {
    type Error = DomainError;

    fn try_from(row: PurchaseValueRow) -> Result<Self, Self::Error> {
        let rate = match (
            row.purchase_currency,
            row.collection_currency,
            row.exchange_rate,
            row.exchange_rate_date,
            row.exchange_rate_provider,
        ) {
            (Some(base), Some(quote), Some(rate), Some(date), Some(provider)) => {
                Some(ExchangeRate {
                    base,
                    quote,
                    rate: Decimal::from_str_exact(&rate)
                        .map_err(|error| DomainError::infrastructure(error.to_string()))?,
                    date,
                    provider,
                })
            }
            _ => None,
        };
        Ok(Self {
            kind: row.kind,
            id: row.purchase_id,
            purchase_date: row.purchase_date,
            paid: row
                .purchase_amount
                .zip(row.purchase_currency)
                .map(|(amount, currency)| MonetaryAmount::new(amount, currency)),
            rate,
        })
    }
}

/// The statement that saves a conversion, by the table and the key of the kind.
macro_rules! update_conversion {
    ($table:literal, $key:literal) => {
        concat!(
            "UPDATE ",
            $table,
            " SET normalized_amount = ?2, normalized_currency = ?3, exchange_rate = ?4, \
                 exchange_rate_date = ?5, exchange_rate_provider = ?6 WHERE ",
            $key
        )
    };
}

#[async_trait::async_trait]
impl PurchaseValuesRepository for SqlitePurchaseValuesRepository<'_> {
    async fn find(
        &mut self,
        kind: PurchaseKind,
        id: &str,
    ) -> Result<Option<PurchaseValue>, DomainError> {
        let sql = format!(
            "SELECT {COLUMNS} FROM purchase_values \
             WHERE kind = ?1 AND (purchase_id = ?2 OR collection_item_id = ?2)"
        );
        sqlx::query_as::<_, PurchaseValueRow>(sqlx::AssertSqlSafe(sql))
            .bind(kind)
            .bind(id)
            .fetch_optional(&mut *self.executor)
            .await?
            .map(PurchaseValue::try_from)
            .transpose()
    }

    async fn find_preorder_currency(
        &mut self,
        collection_item_id: &str,
    ) -> Result<Option<Currency>, DomainError> {
        // Zero means that the amount is not known, as when the pre-order is received
        let currency: Option<Option<Currency>> = sqlx::query_scalar(
            "SELECT CASE \
                 WHEN preorder_total_amount <> 0 \
                     THEN COALESCE(preorder_total_currency, deposit_currency) \
                 WHEN deposit_amount <> 0 THEN deposit_currency \
             END \
             FROM purchase_infos WHERE collection_item_id = ?1 AND purchase_type = 'PREORDER'",
        )
        .bind(collection_item_id)
        .fetch_optional(&mut *self.executor)
        .await?;
        Ok(currency.flatten())
    }

    async fn find_unconverted(
        &mut self,
        preferred: Currency,
    ) -> Result<Vec<PurchaseValue>, DomainError> {
        let sql = format!(
            "SELECT {COLUMNS} FROM purchase_values \
             WHERE collection_currency <> ?1 AND purchase_amount IS NOT NULL \
             ORDER BY purchase_date"
        );
        sqlx::query_as::<_, PurchaseValueRow>(sqlx::AssertSqlSafe(sql))
            .bind(preferred)
            .fetch_all(&mut *self.executor)
            .await?
            .into_iter()
            .map(PurchaseValue::try_from)
            .collect()
    }

    async fn status(&mut self, preferred: Currency) -> Result<PurchaseCurrencyStatus, DomainError> {
        // The amounts of pre-orders and sales are in a currency too, unless the model was deleted
        let (purchase_count, unconverted_count) = sqlx::query_as(
            "SELECT (SELECT COUNT(*) FROM purchase_values WHERE purchase_amount IS NOT NULL) \
                  + (SELECT COUNT(*) FROM purchase_infos pi \
                     JOIN collection_items ci ON ci.id = pi.collection_item_id \
                     WHERE (ci.removed_date IS NULL OR pi.purchase_type = 'SOLD') \
                       AND purchased_price_amount IS NULL \
                       AND (deposit_amount > 0 OR preorder_total_amount > 0 \
                            OR sale_price_amount > 0)), \
                 (SELECT COUNT(*) FROM purchase_values \
                  WHERE purchase_amount IS NOT NULL AND collection_currency <> ?1)",
        )
        .bind(preferred)
        .fetch_one(&mut *self.executor)
        .await?;
        Ok(PurchaseCurrencyStatus {
            purchase_count,
            unconverted_count,
        })
    }

    async fn set_conversion<'a>(
        &mut self,
        kind: PurchaseKind,
        id: &str,
        conversion: Option<&'a PriceConversion>,
    ) -> Result<(), DomainError> {
        let sql = match kind {
            PurchaseKind::RailwayModel => {
                update_conversion!("purchase_infos", "id = ?1 OR collection_item_id = ?1")
            }
            PurchaseKind::Track => update_conversion!("track_purchases", "id = ?1"),
            PurchaseKind::Scenery => update_conversion!("scenery_purchases", "id = ?1"),
            PurchaseKind::Decoder => update_conversion!("decoder_purchases", "id = ?1"),
            PurchaseKind::SparePart => update_conversion!("spare_purchases", "id = ?1"),
            PurchaseKind::Publication => {
                update_conversion!("publication_purchases", "publication_id = ?1")
            }
        };
        sqlx::query(sql)
            .bind(id)
            .bind(conversion.map(|conversion| conversion.amount.amount))
            .bind(conversion.map(|conversion| conversion.amount.currency))
            .bind(conversion.map(|conversion| conversion.rate.to_string()))
            .bind(conversion.map(|conversion| conversion.date))
            .bind(conversion.map(|conversion| conversion.provider.as_str()))
            .execute(&mut *self.executor)
            .await?;
        Ok(())
    }

    async fn refresh_collection_total(&mut self, preferred: Currency) -> Result<(), DomainError> {
        sqlx::query("UPDATE collections SET total_value_currency = ?1")
            .bind(preferred)
            .execute(&mut *self.executor)
            .await?;
        sqlx::query(REFRESH_COLLECTION_TOTALS)
            .execute(&mut *self.executor)
            .await?;
        Ok(())
    }
}

/// Adds up what the models owned are worth, in the currency each collection already has.
///
/// Purchases valued in another currency are left out. A price without a currency, which only old
/// databases have, counts as one in that of the collection.
pub(crate) const REFRESH_COLLECTION_TOTALS: &str = "UPDATE collections SET total_value_amount = COALESCE(( \
         SELECT SUM(v.collection_value) \
         FROM collection_items ci \
         JOIN purchase_infos pi ON pi.collection_item_id = ci.id \
         JOIN purchase_values v ON v.kind = 'RAILWAY_MODEL' AND v.purchase_id = pi.id \
         WHERE ci.collection_id = collections.id \
           AND ci.removed_date IS NULL \
           AND pi.purchase_type = 'PURCHASED' \
           AND COALESCE(v.collection_currency, collections.total_value_currency) \
               = collections.total_value_currency \
     ), 0)";

impl PurchaseValuesUowExt for SqliteUnitOfWork {
    fn purchase_values_repo(&mut self) -> Box<dyn PurchaseValuesRepository + '_> {
        Box::new(SqlitePurchaseValuesRepository::new(&mut self.tx))
    }
}
