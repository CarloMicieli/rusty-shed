use crate::catalog::domain::railway_model::{Control, DccInterface};
use crate::collecting::domain::OwnedRollingStockId;
use crate::core::domain::currency::Currency;
use crate::core::domain::domain_error::DomainError;
use crate::core::domain::monetary_amount::MonetaryAmount;
use crate::dcc_inventory::domain::{
    DecoderId, DecoderPurchase, DecoderPurchaseId, DecoderPurchaseView, DecoderSlot, DecoderStock,
    DecoderStockRepository, DecoderStockView, DecoderType, DecoderView, DigitalProtocol,
};
use crate::dcc_inventory::infrastructure::database::OWNED_ITEM;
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
