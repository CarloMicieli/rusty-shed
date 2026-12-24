use crate::catalog::domain::railway_model::{Control, DccInterface};
use crate::collecting::domain::OwnedRollingStockId;
use crate::core::domain::currency::Currency;
use crate::core::domain::domain_error::DomainError;
use crate::core::domain::monetary_amount::MonetaryAmount;
use crate::dcc_management::domain::{
    DecoderId, DecoderPurchase, DecoderPurchaseId, DecoderPurchaseView, DecoderSlot, DecoderStock,
    DecoderStockRepository, DecoderStockView, DecoderType, DecoderView, DigitalProtocol,
};
use crate::dcc_management::infrastructure::database::OWNED_ITEM;
use crate::sellers::domain::seller_id::SellerId;
use chrono::NaiveDate;
use sqlx::{FromRow, SqliteConnection};

/// SQLite implementation of the [`DecoderStockRepository`].
pub struct SqliteDecoderStockRepository<'conn> {
    executor: &'conn mut SqliteConnection,
}

impl<'conn> SqliteDecoderStockRepository<'conn> {
    pub fn new(executor: &'conn mut SqliteConnection) -> Self {
        Self { executor }
    }
}

#[derive(FromRow)]
struct SlotRow {
    control: Option<String>,
    dcc_interface: Option<DccInterface>,
    installed_decoder_id: Option<DecoderId>,
    decoder_from_stock: bool,
}

#[derive(FromRow)]
struct PurchaseRow {
    id: DecoderPurchaseId,
    decoder_id: DecoderId,
    quantity: i64,
    unit_price_amount: i64,
    price_currency: String,
    seller_id: Option<SellerId>,
    purchase_date: NaiveDate,
}

impl TryFrom<PurchaseRow> for DecoderPurchase {
    type Error = DomainError;

    fn try_from(row: PurchaseRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            decoder_id: row.decoder_id,
            quantity: row.quantity,
            unit_price: parse_price(row.unit_price_amount, &row.price_currency)?,
            seller_id: row.seller_id,
            purchase_date: row.purchase_date,
        })
    }
}

/// The columns that describe a decoder, from `decoders d` and `manufacturers m`.
const DECODER_COLUMNS: &str = "d.id AS decoder_id, m.name AS manufacturer, \
     COALESCE(d.product_code, '') AS product_code, \
     d.decoder_type, d.protocol, d.decoder_interface";

#[derive(FromRow)]
struct DecoderColumns {
    decoder_id: DecoderId,
    manufacturer: String,
    product_code: String,
    decoder_type: DecoderType,
    protocol: DigitalProtocol,
    decoder_interface: DccInterface,
}

impl From<DecoderColumns> for DecoderView {
    fn from(row: DecoderColumns) -> Self {
        Self {
            id: row.decoder_id,
            manufacturer: row.manufacturer,
            product_code: row.product_code,
            decoder_type: row.decoder_type,
            protocol: row.protocol,
            decoder_interface: row.decoder_interface,
        }
    }
}

#[derive(FromRow)]
struct StockViewRow {
    #[sqlx(flatten)]
    decoder: DecoderColumns,
    purchased: i64,
    used: i64,
    installed: i64,
}

impl From<StockViewRow> for DecoderStockView {
    fn from(row: StockViewRow) -> Self {
        let available = (row.purchased - row.used).max(0);
        Self {
            decoder: row.decoder.into(),
            available,
            installed: row.installed,
            total: available + row.installed,
        }
    }
}

#[derive(FromRow)]
struct PurchaseViewRow {
    #[sqlx(flatten)]
    decoder: DecoderColumns,
    #[sqlx(flatten)]
    purchase: PurchaseRow,
    seller_name: Option<String>,
}

impl TryFrom<PurchaseViewRow> for DecoderPurchaseView {
    type Error = DomainError;

    fn try_from(row: PurchaseViewRow) -> Result<Self, Self::Error> {
        let purchase = DecoderPurchase::try_from(row.purchase)?;
        Ok(Self {
            decoder: row.decoder.into(),
            total: purchase.total()?,
            id: purchase.id,
            quantity: purchase.quantity,
            unit_price: purchase.unit_price,
            seller_id: purchase.seller_id,
            seller_name: row.seller_name,
            purchase_date: purchase.purchase_date,
        })
    }
}

fn parse_price(amount: i64, currency: &str) -> Result<MonetaryAmount, DomainError> {
    let currency = Currency::from_code(currency)
        .map_err(|_| DomainError::validation(format!("unknown currency: {currency}")))?;
    Ok(MonetaryAmount::new(amount, currency))
}

#[async_trait::async_trait]
impl DecoderStockRepository for SqliteDecoderStockRepository<'_> {
    async fn find_slot(
        &mut self,
        id: &OwnedRollingStockId,
    ) -> Result<Option<DecoderSlot>, DomainError> {
        let row: Option<SlotRow> = sqlx::query_as(
            "SELECT rs.control, rs.dcc_interface, ors.installed_decoder_id, ors.decoder_from_stock \
             FROM owned_rolling_stocks ors \
             LEFT JOIN rolling_stocks rs ON rs.id = ors.rolling_stock_id \
             WHERE ors.id = ?1",
        )
        .bind(id)
        .fetch_optional(&mut *self.executor)
        .await?;
        Ok(row.map(|row| DecoderSlot {
            control: row
                .control
                .as_deref()
                .and_then(|control| control.parse::<Control>().ok()),
            dcc_interface: row.dcc_interface,
            decoder_id: row.installed_decoder_id,
            from_stock: row.decoder_from_stock,
        }))
    }

    async fn find_stock(&mut self, id: &DecoderId) -> Result<Option<DecoderStock>, DomainError> {
        let row: Option<(DccInterface, i64, i64)> = sqlx::query_as(
            "SELECT d.decoder_interface, \
                    (SELECT COALESCE(SUM(p.quantity), 0) FROM decoder_purchases p \
                     WHERE p.decoder_id = d.id), \
                    (SELECT COUNT(*) FROM owned_rolling_stocks ors \
                     WHERE ors.installed_decoder_id = d.id AND ors.decoder_from_stock = 1) \
             FROM decoders d WHERE d.id = ?1",
        )
        .bind(id)
        .fetch_optional(&mut *self.executor)
        .await?;
        Ok(
            row.map(|(decoder_interface, purchased, used)| DecoderStock {
                decoder_id: id.clone(),
                decoder_interface,
                purchased,
                used,
            }),
        )
    }

    async fn find_purchase(
        &mut self,
        id: &DecoderPurchaseId,
    ) -> Result<Option<DecoderPurchase>, DomainError> {
        let row: Option<PurchaseRow> = sqlx::query_as(
            "SELECT id, decoder_id, quantity, unit_price_amount, price_currency, seller_id, \
                    purchase_date \
             FROM decoder_purchases WHERE id = ?1",
        )
        .bind(id)
        .fetch_optional(&mut *self.executor)
        .await?;
        row.map(DecoderPurchase::try_from).transpose()
    }

    async fn insert_purchase(&mut self, purchase: &DecoderPurchase) -> Result<(), DomainError> {
        sqlx::query(
            "INSERT INTO decoder_purchases \
             (id, decoder_id, quantity, unit_price_amount, price_currency, seller_id, \
              purchase_date) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        )
        .bind(&purchase.id)
        .bind(&purchase.decoder_id)
        .bind(purchase.quantity)
        .bind(purchase.unit_price.amount)
        .bind(purchase.unit_price.currency.to_code())
        .bind(&purchase.seller_id)
        .bind(purchase.purchase_date)
        .execute(&mut *self.executor)
        .await?;
        Ok(())
    }

    async fn update_purchase(&mut self, purchase: &DecoderPurchase) -> Result<(), DomainError> {
        sqlx::query(
            "UPDATE decoder_purchases \
             SET decoder_id = ?2, quantity = ?3, unit_price_amount = ?4, price_currency = ?5, \
                 seller_id = ?6, purchase_date = ?7 \
             WHERE id = ?1",
        )
        .bind(&purchase.id)
        .bind(&purchase.decoder_id)
        .bind(purchase.quantity)
        .bind(purchase.unit_price.amount)
        .bind(purchase.unit_price.currency.to_code())
        .bind(&purchase.seller_id)
        .bind(purchase.purchase_date)
        .execute(&mut *self.executor)
        .await?;
        Ok(())
    }

    async fn delete_purchase(&mut self, id: &DecoderPurchaseId) -> Result<(), DomainError> {
        sqlx::query("DELETE FROM decoder_purchases WHERE id = ?1")
            .bind(id)
            .execute(&mut *self.executor)
            .await?;
        Ok(())
    }

    async fn find_all_stock(&mut self) -> Result<Vec<DecoderStockView>, DomainError> {
        let sql = format!(
            "WITH purchased AS ( \
                 SELECT decoder_id, SUM(quantity) AS units FROM decoder_purchases GROUP BY decoder_id \
             ), used AS ( \
                 SELECT ors.installed_decoder_id AS decoder_id, COUNT(*) AS units, \
                        SUM(CASE WHEN {OWNED_ITEM} THEN 1 ELSE 0 END) AS at_home \
                 FROM owned_rolling_stocks ors \
                 JOIN collection_items ci ON ci.id = ors.collection_item_id \
                 WHERE ors.decoder_from_stock = 1 AND ors.installed_decoder_id IS NOT NULL \
                 GROUP BY ors.installed_decoder_id \
             ) \
             SELECT {DECODER_COLUMNS}, COALESCE(purchased.units, 0) AS purchased, \
                    COALESCE(used.units, 0) AS used, COALESCE(used.at_home, 0) AS installed \
             FROM decoders d \
             JOIN manufacturers m ON m.id = d.manufacturer_id \
             LEFT JOIN purchased ON purchased.decoder_id = d.id \
             LEFT JOIN used ON used.decoder_id = d.id \
             WHERE purchased.units IS NOT NULL OR used.units IS NOT NULL \
             ORDER BY m.name, d.product_code"
        );
        let rows: Vec<StockViewRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
            .fetch_all(&mut *self.executor)
            .await?;
        Ok(rows.into_iter().map(DecoderStockView::from).collect())
    }

    async fn find_all_purchases(&mut self) -> Result<Vec<DecoderPurchaseView>, DomainError> {
        let sql = format!(
            "SELECT {DECODER_COLUMNS}, p.id, p.quantity, p.unit_price_amount, p.price_currency, \
                    p.seller_id, p.purchase_date, s.name AS seller_name \
             FROM decoder_purchases p \
             JOIN decoders d ON d.id = p.decoder_id \
             JOIN manufacturers m ON m.id = d.manufacturer_id \
             LEFT JOIN sellers s ON s.id = p.seller_id \
             ORDER BY p.purchase_date DESC, p.rowid DESC"
        );
        let rows: Vec<PurchaseViewRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
            .fetch_all(&mut *self.executor)
            .await?;
        rows.into_iter()
            .map(DecoderPurchaseView::try_from)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;
    use sqlx::SqlitePool;

    const VEHICLE: &str = "trn:owned-rolling-stock:11111111-1111-1111-1111-111111111111";
    const D_100: &str = "trn:decoder:acme:d-100";
    const D_200: &str = "trn:decoder:acme:d-200";
    const FIRST: &str = "trn:decoder-purchase:first";

    fn vehicle(value: &str) -> OwnedRollingStockId {
        OwnedRollingStockId::try_from(value).expect("valid id")
    }

    fn decoder(value: &str) -> DecoderId {
        DecoderId::try_from(value).expect("valid id")
    }

    fn id(value: &str) -> DecoderPurchaseId {
        DecoderPurchaseId::try_from(value).expect("valid id")
    }

    fn purchase(value: &str) -> DecoderPurchase {
        DecoderPurchase {
            id: id(value),
            decoder_id: decoder(D_200),
            quantity: 4,
            unit_price: MonetaryAmount::new(8_000, Currency::GBP),
            seller_id: None,
            purchase_date: NaiveDate::from_ymd_opt(2026, 4, 1).expect("valid date"),
        }
    }

    async fn execute(pool: &SqlitePool, sql: &'static str) {
        sqlx::query(sql).execute(pool).await.expect("should change");
    }

    /// Product code, available, installed and total units of every decoder in the stock.
    async fn stock(pool: &SqlitePool) -> Vec<(String, i64, i64, i64)> {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        SqliteDecoderStockRepository::new(&mut conn)
            .find_all_stock()
            .await
            .expect("should run query without errors")
            .into_iter()
            .map(|view| {
                (
                    view.decoder.product_code,
                    view.available,
                    view.installed,
                    view.total,
                )
            })
            .collect()
    }

    fn row(code: &str, available: i64, installed: i64, total: i64) -> (String, i64, i64, i64) {
        (code.to_string(), available, installed, total)
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures(
            "../../../fixtures/test_dcc_management.sql",
            "../../../fixtures/test_decoder_stock.sql"
        )
    )]
    async fn it_should_find_slot(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqliteDecoderStockRepository::new(&mut conn);

        let slot = repository.find_slot(&vehicle(VEHICLE)).await.expect("slot");
        assert_eq!(
            slot,
            Some(DecoderSlot {
                control: Some(Control::DccReady),
                dcc_interface: None,
                decoder_id: Some(decoder(D_100)),
                from_stock: false,
            })
        );

        let missing = vehicle("trn:owned-rolling-stock:22222222-2222-2222-2222-222222222222");
        assert_eq!(repository.find_slot(&missing).await.expect("slot"), None);
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures(
            "../../../fixtures/test_dcc_management.sql",
            "../../../fixtures/test_decoder_stock.sql"
        )
    )]
    async fn it_should_find_slot_with_decoder_from_stock(pool: SqlitePool) {
        execute(&pool, "UPDATE rolling_stocks SET dcc_interface = 'PLUX_22'").await;
        execute(
            &pool,
            "UPDATE owned_rolling_stocks SET decoder_from_stock = 1",
        )
        .await;
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqliteDecoderStockRepository::new(&mut conn);

        let slot = repository.find_slot(&vehicle(VEHICLE)).await.expect("slot");

        assert_eq!(
            slot,
            Some(DecoderSlot {
                control: Some(Control::DccReady),
                dcc_interface: Some(DccInterface::Plux22),
                decoder_id: Some(decoder(D_100)),
                from_stock: true,
            })
        );
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures(
            "../../../fixtures/test_dcc_management.sql",
            "../../../fixtures/test_decoder_stock.sql"
        )
    )]
    async fn it_should_find_slot_of_vehicle_without_rolling_stock(pool: SqlitePool) {
        execute(
            &pool,
            "UPDATE owned_rolling_stocks SET rolling_stock_id = NULL, installed_decoder_id = NULL",
        )
        .await;
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqliteDecoderStockRepository::new(&mut conn);

        let slot = repository.find_slot(&vehicle(VEHICLE)).await.expect("slot");

        assert_eq!(
            slot,
            Some(DecoderSlot {
                control: None,
                dcc_interface: None,
                decoder_id: None,
                from_stock: false,
            })
        );
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures(
            "../../../fixtures/test_dcc_management.sql",
            "../../../fixtures/test_decoder_stock.sql"
        )
    )]
    async fn it_should_find_stock_of_decoder(pool: SqlitePool) {
        for (from_stock, used) in [(false, 0), (true, 1)] {
            sqlx::query("UPDATE owned_rolling_stocks SET decoder_from_stock = ?1")
                .bind(from_stock)
                .execute(&pool)
                .await
                .expect("should change");
            let mut conn = pool.acquire().await.expect("should acquire connection");
            let mut repository = SqliteDecoderStockRepository::new(&mut conn);

            let found = repository.find_stock(&decoder(D_100)).await.expect("stock");
            assert_eq!(
                found,
                Some(DecoderStock {
                    decoder_id: decoder(D_100),
                    decoder_interface: DccInterface::Plux22,
                    purchased: 5,
                    used,
                })
            );
        }
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures(
            "../../../fixtures/test_dcc_management.sql",
            "../../../fixtures/test_decoder_stock.sql"
        )
    )]
    async fn it_should_find_stock_of_decoder_never_bought(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqliteDecoderStockRepository::new(&mut conn);
        let never_bought = decoder("trn:decoder:acme:d-300");

        let found = repository.find_stock(&never_bought).await.expect("stock");
        assert_eq!(
            found,
            Some(DecoderStock {
                decoder_id: never_bought,
                decoder_interface: DccInterface::Nem651,
                purchased: 0,
                used: 0,
            })
        );

        let unknown = decoder("trn:decoder:acme:unknown");
        assert_eq!(repository.find_stock(&unknown).await.expect("stock"), None);
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures(
            "../../../fixtures/test_dcc_management.sql",
            "../../../fixtures/test_decoder_stock.sql"
        )
    )]
    async fn it_should_find_all_stock(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqliteDecoderStockRepository::new(&mut conn);

        let views = repository.find_all_stock().await.expect("stock");

        let second = &views[1].decoder;
        assert_eq!(second.id, decoder(D_200));
        assert_eq!(second.manufacturer, "ACME");
        assert_eq!(second.decoder_type, DecoderType::Sound);
        assert_eq!(second.protocol, DigitalProtocol::Mfx);
        assert_eq!(second.decoder_interface, DccInterface::Nem652);
        // The decoder in the vehicle was not taken from the stock
        assert_eq!(
            stock(&pool).await,
            [row("D-100", 5, 0, 5), row("D-200", 1, 0, 1)]
        );
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures(
            "../../../fixtures/test_dcc_management.sql",
            "../../../fixtures/test_decoder_stock.sql"
        )
    )]
    async fn it_should_count_installed_units_only_in_vehicles_at_home(pool: SqlitePool) {
        execute(
            &pool,
            "UPDATE owned_rolling_stocks SET decoder_from_stock = 1",
        )
        .await;
        assert_eq!(
            stock(&pool).await,
            [row("D-100", 4, 1, 5), row("D-200", 1, 0, 1)]
        );

        execute(
            &pool,
            "UPDATE collection_items SET removed_date = '2026-04-01'",
        )
        .await;
        assert_eq!(
            stock(&pool).await,
            [row("D-100", 4, 0, 4), row("D-200", 1, 0, 1)]
        );

        // In use without any purchase left
        execute(&pool, "UPDATE collection_items SET removed_date = NULL").await;
        execute(&pool, "DELETE FROM decoder_purchases").await;
        assert_eq!(stock(&pool).await, [row("D-100", 0, 1, 1)]);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_find_nothing_in_empty_tables(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqliteDecoderStockRepository::new(&mut conn);

        assert!(repository.find_all_stock().await.expect("stock").is_empty());
        let purchases = repository.find_all_purchases().await.expect("purchases");
        assert!(purchases.is_empty());
        let found = repository.find_purchase(&id(FIRST)).await.expect("find");
        assert_eq!(found, None);
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures(
            "../../../fixtures/test_dcc_management.sql",
            "../../../fixtures/test_decoder_stock.sql"
        )
    )]
    async fn it_should_find_purchase_by_id(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqliteDecoderStockRepository::new(&mut conn);

        let found = repository.find_purchase(&id(FIRST)).await.expect("find");

        assert_eq!(
            found,
            Some(DecoderPurchase {
                id: id(FIRST),
                decoder_id: decoder(D_100),
                quantity: 3,
                unit_price: MonetaryAmount::new(2_500, Currency::EUR),
                seller_id: Some(SellerId::try_from("trn:seller:shop").expect("valid id")),
                purchase_date: NaiveDate::from_ymd_opt(2026, 1, 5).expect("valid date"),
            })
        );
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures(
            "../../../fixtures/test_dcc_management.sql",
            "../../../fixtures/test_decoder_stock.sql"
        )
    )]
    async fn it_should_find_all_purchases_most_recent_first(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqliteDecoderStockRepository::new(&mut conn);

        let views = repository.find_all_purchases().await.expect("purchases");

        let found: Vec<_> = views
            .iter()
            .map(|view| {
                (
                    view.id.as_ref(),
                    view.decoder.product_code.as_str(),
                    view.quantity,
                    view.unit_price.clone(),
                    view.total.clone(),
                    view.seller_name.as_deref(),
                )
            })
            .collect();
        let eur = |amount| MonetaryAmount::new(amount, Currency::EUR);
        let usd = |amount| MonetaryAmount::new(amount, Currency::USD);
        assert_eq!(
            found,
            [
                (
                    "trn:decoder-purchase:third",
                    "D-100",
                    2,
                    eur(2_600),
                    eur(5_200),
                    Some("Shop")
                ),
                (
                    "trn:decoder-purchase:second",
                    "D-200",
                    1,
                    usd(9_900),
                    usd(9_900),
                    None
                ),
                (FIRST, "D-100", 3, eur(2_500), eur(7_500), Some("Shop")),
            ]
        );
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures(
            "../../../fixtures/test_dcc_management.sql",
            "../../../fixtures/test_decoder_stock.sql"
        )
    )]
    async fn it_should_insert_update_and_delete_purchase(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqliteDecoderStockRepository::new(&mut conn);
        let new = purchase("trn:decoder-purchase:new");

        repository.insert_purchase(&new).await.expect("insert");
        let found = repository.find_purchase(&new.id).await.expect("find");
        assert_eq!(found, Some(new.clone()));

        let changed = DecoderPurchase {
            decoder_id: decoder(D_100),
            quantity: 1,
            unit_price: MonetaryAmount::new(300, Currency::JPY),
            seller_id: Some(SellerId::try_from("trn:seller:shop").expect("valid id")),
            purchase_date: NaiveDate::from_ymd_opt(2026, 4, 2).expect("valid date"),
            ..new
        };
        repository.update_purchase(&changed).await.expect("update");
        let found = repository.find_purchase(&changed.id).await.expect("find");
        assert_eq!(found, Some(changed.clone()));

        repository
            .delete_purchase(&changed.id)
            .await
            .expect("delete");
        let found = repository.find_purchase(&changed.id).await.expect("find");
        assert_eq!(found, None);
        let left = repository.find_all_purchases().await.expect("purchases");
        assert_eq!(left.len(), 3, "the others stay");
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures(
            "../../../fixtures/test_dcc_management.sql",
            "../../../fixtures/test_decoder_stock.sql"
        )
    )]
    async fn it_should_refuse_invalid_purchases(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqliteDecoderStockRepository::new(&mut conn);
        let unknown_decoder = DecoderPurchase {
            decoder_id: decoder("trn:decoder:acme:unknown"),
            ..purchase("trn:decoder-purchase:unknown-decoder")
        };
        let no_units = DecoderPurchase {
            quantity: 0,
            ..purchase("trn:decoder-purchase:no-units")
        };

        for invalid in [purchase(FIRST), unknown_decoder, no_units] {
            let result = repository.insert_purchase(&invalid).await;
            assert!(result.is_err(), "{}", invalid.id);
        }
    }
}
