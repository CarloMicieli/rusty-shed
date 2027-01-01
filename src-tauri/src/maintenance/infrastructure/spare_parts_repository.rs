use crate::catalog::domain::manufacturer::ManufacturerId;
use crate::core::domain::currency::Currency;
use crate::core::domain::domain_error::{DomainError, RefusalReason};
use crate::core::domain::monetary_amount::MonetaryAmount;
use crate::core::infrastructure::unit_of_work::SqliteUnitOfWork;
use crate::maintenance::domain::spare_parts_views::{
    SpareMovementKind, SpareMovementView, SpareProductHistoryView, SpareProductView,
    SparePurchaseView,
};
use crate::maintenance::domain::{
    MaintenanceCardId, MaintenanceEventId, SpareMovementId, SparePartType, SparePartsRepository,
    SparePartsUowExt, SpareProduct, SpareProductDetails, SpareProductEvent, SpareProductId,
    SparePurchase, SparePurchaseId,
};
use crate::sellers::domain::seller_id::SellerId;
use chrono::NaiveDate;
use sqlx::{FromRow, SqliteConnection};
use std::str::FromStr;

/// The products with their stock; a condition can follow.
macro_rules! select_products {
    ($rest:literal) => {
        concat!(
            "SELECT p.id, p.name, p.manufacturer_id, m.name AS manufacturer_name, p.product_code, p.description, \
                    p.part_type, p.package_size, \
                    COALESCE((SELECT SUM(s.quantity) FROM spare_stock_movements s \
                              WHERE s.spare_product_id = p.id), 0) AS stock \
             FROM spare_products p JOIN manufacturers m ON m.id = p.manufacturer_id ",
            $rest
        )
    };
}

#[derive(Debug, FromRow)]
struct ProductRow {
    id: SpareProductId,
    name: String,
    manufacturer_id: String,
    manufacturer_name: String,
    product_code: Option<String>,
    description: Option<String>,
    part_type: String,
    package_size: u32,
    stock: i64,
}

impl TryFrom<ProductRow> for SpareProductView {
    type Error = DomainError;

    fn try_from(row: ProductRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            name: row.name,
            manufacturer_id: ManufacturerId::try_from(row.manufacturer_id)
                .map_err(DomainError::invalid_identifier)?,
            manufacturer_name: row.manufacturer_name,
            product_code: row.product_code,
            description: row.description,
            part_type: SparePartType::from_str(&row.part_type).map_err(|_| {
                DomainError::validation(format!("unknown spare part type: {}", row.part_type))
            })?,
            package_size: row.package_size,
            stock: row.stock,
        })
    }
}

#[derive(Debug, FromRow)]
struct PurchaseRow {
    id: SparePurchaseId,
    quantity: u32,
    package_size: u32,
    unit_price_amount: i64,
    price_currency: String,
    seller_id: Option<SellerId>,
    seller_name: Option<String>,
    purchase_date: NaiveDate,
}

impl PurchaseRow {
    /// The purchase and the name of its seller.
    fn into_purchase(self) -> Result<(SparePurchase, Option<String>), DomainError> {
        let currency = Currency::from_code(&self.price_currency).map_err(|_| {
            DomainError::validation(format!("unknown currency: {}", self.price_currency))
        })?;
        let purchase = SparePurchase {
            id: self.id,
            seller_id: self.seller_id,
            quantity: self.quantity,
            package_size: self.package_size,
            unit_price: MonetaryAmount::new(self.unit_price_amount, currency),
            purchase_date: self.purchase_date,
        };
        Ok((purchase, self.seller_name))
    }
}

#[derive(Debug, FromRow)]
struct MovementRow {
    id: SpareMovementId,
    kind: String,
    quantity: i64,
    movement_date: NaiveDate,
    maintenance_card_id: Option<MaintenanceCardId>,
}

impl TryFrom<MovementRow> for SpareMovementView {
    type Error = DomainError;

    fn try_from(row: MovementRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            kind: SpareMovementKind::from_str(&row.kind).map_err(|_| {
                DomainError::validation(format!("unknown stock movement: {}", row.kind))
            })?,
            quantity: row.quantity,
            date: row.movement_date,
            maintenance_card_id: row.maintenance_card_id,
        })
    }
}

/// SQLite implementation of [`SparePartsRepository`].
struct SqliteSparePartsRepository<'conn> {
    executor: &'conn mut SqliteConnection,
}

impl SqliteSparePartsRepository<'_> {
    async fn find_view(
        &mut self,
        id: &SpareProductId,
    ) -> Result<Option<SpareProductView>, DomainError> {
        sqlx::query_as::<_, ProductRow>(select_products!("WHERE p.id = ?1"))
            .bind(id)
            .fetch_optional(&mut *self.executor)
            .await?
            .map(SpareProductView::try_from)
            .transpose()
    }

    /// The purchases of a product with the names of their sellers, most recent first.
    async fn find_purchases(
        &mut self,
        id: &SpareProductId,
    ) -> Result<Vec<(SparePurchase, Option<String>)>, DomainError> {
        let rows: Vec<PurchaseRow> = sqlx::query_as(
            "SELECT p.id, p.quantity, p.package_size, p.unit_price_amount, p.price_currency, \
                    p.seller_id, s.name AS seller_name, p.purchase_date \
             FROM spare_purchases p LEFT JOIN sellers s ON s.id = p.seller_id \
             WHERE p.spare_product_id = ?1 ORDER BY p.purchase_date DESC, p.rowid DESC",
        )
        .bind(id)
        .fetch_all(&mut *self.executor)
        .await?;
        rows.into_iter().map(PurchaseRow::into_purchase).collect()
    }

    async fn store(
        &mut self,
        product: &SpareProduct,
        event: &SpareProductEvent,
    ) -> Result<(), DomainError> {
        let id = &product.id;
        let details = &product.details;
        match event {
            SpareProductEvent::Created => {
                let result = sqlx::query(
                    "INSERT INTO spare_products \
                     (id, name, manufacturer_id, description, part_type, package_size, product_code) \
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                )
                .bind(id)
                .bind(&details.name)
                .bind(details.manufacturer_id.as_ref())
                .bind(&details.description)
                .bind(details.part_type.to_string())
                .bind(details.package_size)
                .bind(&details.product_code)
                .execute(&mut *self.executor)
                .await;
                result.map_err(name_conflict)?;
            }
            SpareProductEvent::DetailsChanged => {
                let result = sqlx::query(
                    "UPDATE spare_products \
                     SET name = ?2, manufacturer_id = ?3, description = ?4, part_type = ?5, \
                         package_size = ?6, product_code = ?7 \
                     WHERE id = ?1",
                )
                .bind(id)
                .bind(&details.name)
                .bind(details.manufacturer_id.as_ref())
                .bind(&details.description)
                .bind(details.part_type.to_string())
                .bind(details.package_size)
                .bind(&details.product_code)
                .execute(&mut *self.executor)
                .await;
                result.map_err(name_conflict)?;
            }
            SpareProductEvent::PurchaseAdded(purchase) => {
                sqlx::query(
                    "INSERT INTO spare_purchases \
                     (id, spare_product_id, seller_id, quantity, package_size, unit_price_amount, \
                      price_currency, purchase_date) \
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                )
                .bind(&purchase.id)
                .bind(id)
                .bind(&purchase.seller_id)
                .bind(purchase.quantity)
                .bind(purchase.package_size)
                .bind(purchase.unit_price.amount)
                .bind(purchase.unit_price.currency.to_code())
                .bind(purchase.purchase_date)
                .execute(&mut *self.executor)
                .await?;
                sqlx::query(
                    "INSERT INTO spare_stock_movements \
                     (id, spare_product_id, kind, quantity, movement_date, purchase_id) \
                     VALUES (?1, ?2, 'PURCHASE', ?3, ?4, ?5)",
                )
                .bind(SpareMovementId::default())
                .bind(id)
                .bind(purchase.pieces())
                .bind(purchase.purchase_date)
                .bind(&purchase.id)
                .execute(&mut *self.executor)
                .await?;
            }
            SpareProductEvent::PurchaseUpdated(purchase) => {
                sqlx::query(
                    "UPDATE spare_purchases \
                     SET seller_id = ?2, quantity = ?3, unit_price_amount = ?4, \
                         price_currency = ?5, purchase_date = ?6 \
                     WHERE id = ?1",
                )
                .bind(&purchase.id)
                .bind(&purchase.seller_id)
                .bind(purchase.quantity)
                .bind(purchase.unit_price.amount)
                .bind(purchase.unit_price.currency.to_code())
                .bind(purchase.purchase_date)
                .execute(&mut *self.executor)
                .await?;
                sqlx::query(
                    "UPDATE spare_stock_movements SET quantity = ?2, movement_date = ?3 \
                     WHERE purchase_id = ?1",
                )
                .bind(&purchase.id)
                .bind(purchase.pieces())
                .bind(purchase.purchase_date)
                .execute(&mut *self.executor)
                .await?;
            }
            // Its movement goes with it
            SpareProductEvent::PurchaseRemoved(purchase_id) => {
                sqlx::query("DELETE FROM spare_purchases WHERE id = ?1")
                    .bind(purchase_id)
                    .execute(&mut *self.executor)
                    .await?;
            }
            SpareProductEvent::Consumed {
                event_id,
                pieces,
                date,
            } => {
                sqlx::query(
                    "INSERT INTO spare_stock_movements \
                     (id, spare_product_id, kind, quantity, movement_date, maintenance_event_id) \
                     VALUES (?1, ?2, 'MAINTENANCE', ?3, ?4, ?5)",
                )
                .bind(SpareMovementId::default())
                .bind(id)
                .bind(-i64::from(*pieces))
                .bind(date)
                .bind(event_id)
                .execute(&mut *self.executor)
                .await?;
            }
        }
        Ok(())
    }
}

fn name_conflict(error: sqlx::Error) -> DomainError {
    match &error {
        sqlx::Error::Database(db_error) if db_error.is_unique_violation() => DomainError::conflict(
            RefusalReason::DuplicateName,
            "The manufacturer already has a spare product with this name",
        ),
        _ => error.into(),
    }
}

#[async_trait::async_trait]
impl SparePartsRepository for SqliteSparePartsRepository<'_> {
    async fn find_by_id(
        &mut self,
        id: &SpareProductId,
    ) -> Result<Option<SpareProduct>, DomainError> {
        let Some(view) = self.find_view(id).await? else {
            return Ok(None);
        };
        let purchases = self.find_purchases(id).await?;
        Ok(Some(SpareProduct::restore(
            view.id,
            SpareProductDetails {
                name: view.name,
                manufacturer_id: view.manufacturer_id,
                product_code: view.product_code,
                description: view.description,
                part_type: view.part_type,
                package_size: view.package_size,
            },
            purchases
                .into_iter()
                .map(|(purchase, _)| purchase)
                .collect(),
            view.stock,
        )))
    }

    async fn save(&mut self, product: &mut SpareProduct) -> Result<(), DomainError> {
        if product.pending_events().is_empty() {
            return Ok(());
        }
        for event in product.pending_events() {
            self.store(product, event).await?;
        }
        sqlx::query(
            "UPDATE spare_products \
             SET updated_at = CURRENT_TIMESTAMP, version = version + 1 WHERE id = ?1",
        )
        .bind(&product.id)
        .execute(&mut *self.executor)
        .await?;
        product.clear_events();
        Ok(())
    }

    async fn has_movements(&mut self, id: &SpareProductId) -> Result<bool, DomainError> {
        Ok(sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM spare_stock_movements WHERE spare_product_id = ?1)",
        )
        .bind(id)
        .fetch_one(&mut *self.executor)
        .await?)
    }

    async fn delete(&mut self, id: &SpareProductId) -> Result<bool, DomainError> {
        let deleted = sqlx::query("DELETE FROM spare_products WHERE id = ?1")
            .bind(id)
            .execute(&mut *self.executor)
            .await?
            .rows_affected();
        Ok(deleted > 0)
    }

    async fn return_pieces(&mut self, event_id: &MaintenanceEventId) -> Result<(), DomainError> {
        sqlx::query("DELETE FROM spare_stock_movements WHERE maintenance_event_id = ?1")
            .bind(event_id)
            .execute(&mut *self.executor)
            .await?;
        Ok(())
    }

    async fn find_all_views(&mut self) -> Result<Vec<SpareProductView>, DomainError> {
        sqlx::query_as::<_, ProductRow>(select_products!("ORDER BY m.name, p.name"))
            .fetch_all(&mut *self.executor)
            .await?
            .into_iter()
            .map(SpareProductView::try_from)
            .collect()
    }

    async fn find_history(
        &mut self,
        id: &SpareProductId,
    ) -> Result<Option<SpareProductHistoryView>, DomainError> {
        let Some(product) = self.find_view(id).await? else {
            return Ok(None);
        };
        let purchases = self
            .find_purchases(id)
            .await?
            .into_iter()
            .map(|(purchase, seller_name)| SparePurchaseView {
                total_price: purchase.total_price(),
                id: purchase.id,
                quantity: purchase.quantity,
                package_size: purchase.package_size,
                unit_price: purchase.unit_price,
                seller_id: purchase.seller_id,
                seller_name,
                purchase_date: purchase.purchase_date,
            })
            .collect();
        let movements: Vec<MovementRow> = sqlx::query_as(
            "SELECT s.id, s.kind, s.quantity, s.movement_date, e.maintenance_card_id \
             FROM spare_stock_movements s \
             LEFT JOIN maintenance_events e ON e.id = s.maintenance_event_id \
             WHERE s.spare_product_id = ?1 ORDER BY s.movement_date DESC, s.rowid DESC",
        )
        .bind(id)
        .fetch_all(&mut *self.executor)
        .await?;
        Ok(Some(SpareProductHistoryView {
            product,
            purchases,
            movements: movements
                .into_iter()
                .map(SpareMovementView::try_from)
                .collect::<Result<_, _>>()?,
        }))
    }
}

impl SparePartsUowExt for SqliteUnitOfWork {
    fn spare_parts_repo(&mut self) -> Box<dyn SparePartsRepository + '_> {
        Box::new(SqliteSparePartsRepository {
            executor: &mut self.tx,
        })
    }
}
