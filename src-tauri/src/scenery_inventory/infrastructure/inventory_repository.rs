use super::entities::{
    ItemViewRow, PurchaseRow, PurchaseViewRow, product_view_columns, shown_language,
};
use crate::core::domain::Language;
use crate::core::domain::domain_error::DomainError;
use crate::scenery_inventory::domain::views::{
    SceneryInventoryItemView, SceneryInventoryListItem, SceneryInventoryView, SceneryPurchaseView,
};
use crate::scenery_inventory::domain::{
    SceneryId, SceneryInventory, SceneryInventoryEvent, SceneryInventoryId,
    SceneryInventoryRepository, SceneryPurchase,
};
use sqlx::SqliteConnection;

/// SQLite-backed repository for scenery inventories.
///
/// Changes are stored event by event, so the stock moves with the purchases
/// inside the transaction of the unit of work.
pub struct SqliteSceneryInventoryRepository<'conn> {
    executor: &'conn mut SqliteConnection,
}

impl<'conn> SqliteSceneryInventoryRepository<'conn> {
    pub fn new(executor: &'conn mut SqliteConnection) -> Self {
        Self { executor }
    }

    async fn store(
        &mut self,
        inventory: &SceneryInventory,
        event: &SceneryInventoryEvent,
    ) -> Result<(), DomainError> {
        let id = &inventory.id;
        match event {
            SceneryInventoryEvent::Created => {
                sqlx::query(
                    "INSERT INTO scenery_inventories (id, name, description) VALUES (?1, ?2, ?3)",
                )
                .bind(id)
                .bind(&inventory.name)
                .bind(&inventory.description)
                .execute(&mut *self.executor)
                .await?;
            }
            SceneryInventoryEvent::Renamed => {
                sqlx::query("UPDATE scenery_inventories SET name = ?2 WHERE id = ?1")
                    .bind(id)
                    .bind(&inventory.name)
                    .execute(&mut *self.executor)
                    .await?;
            }
            SceneryInventoryEvent::ItemQuantitySet {
                scenery_id,
                quantity,
            } => self.set_stock(id, scenery_id, *quantity).await?,
            SceneryInventoryEvent::PurchaseAdded { purchase } => {
                sqlx::query(
                    "INSERT INTO scenery_purchases \
                     (id, inventory_id, scenery_id, quantity, price_amount, price_currency, \
                      seller_id, purchase_date) \
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                )
                .bind(&purchase.id)
                .bind(id)
                .bind(&purchase.scenery_id)
                .bind(purchase.quantity)
                .bind(purchase.price.amount)
                .bind(purchase.price.currency.to_code())
                .bind(&purchase.seller_id)
                .bind(purchase.purchase_date)
                .execute(&mut *self.executor)
                .await?;
                self.move_stock(id, &purchase.scenery_id, purchase.quantity)
                    .await?;
            }
            SceneryInventoryEvent::PurchaseUpdated { previous, purchase } => {
                sqlx::query(
                    "UPDATE scenery_purchases \
                     SET scenery_id = ?3, quantity = ?4, price_amount = ?5, price_currency = ?6, \
                         seller_id = ?7, purchase_date = ?8 \
                     WHERE id = ?1 AND inventory_id = ?2",
                )
                .bind(&purchase.id)
                .bind(id)
                .bind(&purchase.scenery_id)
                .bind(purchase.quantity)
                .bind(purchase.price.amount)
                .bind(purchase.price.currency.to_code())
                .bind(&purchase.seller_id)
                .bind(purchase.purchase_date)
                .execute(&mut *self.executor)
                .await?;
                if previous.scenery_id == purchase.scenery_id {
                    // Only the difference moves, so the floor at zero applies to it alone
                    let difference = purchase.quantity - previous.quantity;
                    self.move_stock(id, &purchase.scenery_id, difference)
                        .await?;
                } else {
                    self.move_stock(id, &previous.scenery_id, -previous.quantity)
                        .await?;
                    self.move_stock(id, &purchase.scenery_id, purchase.quantity)
                        .await?;
                }
            }
            SceneryInventoryEvent::PurchaseRemoved { purchase } => {
                sqlx::query("DELETE FROM scenery_purchases WHERE id = ?1 AND inventory_id = ?2")
                    .bind(&purchase.id)
                    .bind(id)
                    .execute(&mut *self.executor)
                    .await?;
                self.move_stock(id, &purchase.scenery_id, -purchase.quantity)
                    .await?;
            }
        }
        Ok(())
    }

    /// Changes the stock of a product by a number of units, stopping at zero.
    async fn move_stock(
        &mut self,
        id: &SceneryInventoryId,
        scenery_id: &SceneryId,
        difference: i64,
    ) -> Result<(), DomainError> {
        if difference == 0 {
            return Ok(());
        }
        let current: Option<i64> = sqlx::query_scalar(
            "SELECT quantity FROM scenery_inventory_items \
             WHERE inventory_id = ?1 AND scenery_id = ?2",
        )
        .bind(id)
        .bind(scenery_id)
        .fetch_optional(&mut *self.executor)
        .await?;
        self.set_stock(id, scenery_id, current.unwrap_or(0) + difference)
            .await
    }

    /// Sets the stock of a product, which leaves the inventory when there is none.
    async fn set_stock(
        &mut self,
        id: &SceneryInventoryId,
        scenery_id: &SceneryId,
        quantity: i64,
    ) -> Result<(), DomainError> {
        if quantity <= 0 {
            sqlx::query(
                "DELETE FROM scenery_inventory_items WHERE inventory_id = ?1 AND scenery_id = ?2",
            )
            .bind(id)
            .bind(scenery_id)
            .execute(&mut *self.executor)
            .await?;
        } else {
            sqlx::query(
                "INSERT INTO scenery_inventory_items (inventory_id, scenery_id, quantity) \
                 VALUES (?1, ?2, ?3) \
                 ON CONFLICT (inventory_id, scenery_id) DO UPDATE SET quantity = excluded.quantity",
            )
            .bind(id)
            .bind(scenery_id)
            .bind(quantity)
            .execute(&mut *self.executor)
            .await?;
        }
        Ok(())
    }
}

#[async_trait::async_trait]
impl SceneryInventoryRepository for SqliteSceneryInventoryRepository<'_> {
    async fn find_by_id(
        &mut self,
        id: &SceneryInventoryId,
    ) -> Result<Option<SceneryInventory>, DomainError> {
        let header: Option<(String, Option<String>)> =
            sqlx::query_as("SELECT name, description FROM scenery_inventories WHERE id = ?1")
                .bind(id)
                .fetch_optional(&mut *self.executor)
                .await?;
        let Some((name, description)) = header else {
            return Ok(None);
        };
        let rows: Vec<PurchaseRow> = sqlx::query_as(
            "SELECT id, scenery_id, quantity, price_amount, price_currency, seller_id, purchase_date \
             FROM scenery_purchases WHERE inventory_id = ?1 ORDER BY purchase_date, created_at",
        )
        .bind(id)
        .fetch_all(&mut *self.executor)
        .await?;
        let purchases = rows
            .into_iter()
            .map(SceneryPurchase::try_from)
            .collect::<Result<_, _>>()?;
        Ok(Some(SceneryInventory::restore(
            id.clone(),
            name,
            description,
            purchases,
        )))
    }

    async fn save(&mut self, inventory: &mut SceneryInventory) -> Result<(), DomainError> {
        if inventory.pending_events().is_empty() {
            return Ok(());
        }
        for event in inventory.pending_events() {
            self.store(inventory, event).await?;
        }
        sqlx::query(
            "UPDATE scenery_inventories \
             SET updated_at = CURRENT_TIMESTAMP, version = version + 1 WHERE id = ?1",
        )
        .bind(&inventory.id)
        .execute(&mut *self.executor)
        .await?;
        inventory.clear_events();
        Ok(())
    }

    async fn delete(&mut self, id: &SceneryInventoryId) -> Result<bool, DomainError> {
        let deleted = sqlx::query("DELETE FROM scenery_inventories WHERE id = ?1")
            .bind(id)
            .execute(&mut *self.executor)
            .await?
            .rows_affected();
        Ok(deleted > 0)
    }

    async fn find_all_summaries(&mut self) -> Result<Vec<SceneryInventoryListItem>, DomainError> {
        let rows: Vec<(SceneryInventoryId, String, Option<String>, i64, i64)> = sqlx::query_as(
            "SELECT i.id, i.name, i.description, COUNT(it.scenery_id), \
                    COALESCE(SUM(it.quantity), 0) \
             FROM scenery_inventories i \
             LEFT JOIN scenery_inventory_items it ON it.inventory_id = i.id \
             GROUP BY i.id ORDER BY i.created_at DESC, i.rowid DESC",
        )
        .fetch_all(&mut *self.executor)
        .await?;
        Ok(rows
            .into_iter()
            .map(
                |(id, name, description, total_items, total_quantity)| SceneryInventoryListItem {
                    id,
                    name,
                    description,
                    total_items,
                    total_quantity,
                },
            )
            .collect())
    }

    async fn find_view_by_id(
        &mut self,
        id: &SceneryInventoryId,
        lang: Language,
    ) -> Result<Option<SceneryInventoryView>, DomainError> {
        let header: Option<(String, Option<String>)> =
            sqlx::query_as("SELECT name, description FROM scenery_inventories WHERE id = ?1")
                .bind(id)
                .fetch_optional(&mut *self.executor)
                .await?;
        let Some((name, description)) = header else {
            return Ok(None);
        };
        let items: Vec<ItemViewRow> = sqlx::query_as(concat!(
            "SELECT it.quantity, ",
            product_view_columns!(),
            " FROM scenery_inventory_items it \
             JOIN scenery_products sp ON sp.id = it.scenery_id \
             JOIN manufacturers m ON m.id = sp.manufacturer_id \
             WHERE it.inventory_id = ?2 ORDER BY m.name, sp.product_code"
        ))
        .bind(lang.to_string())
        .bind(id)
        .fetch_all(&mut *self.executor)
        .await?;
        let purchases: Vec<PurchaseViewRow> = sqlx::query_as(concat!(
            "SELECT p.id, p.quantity, p.price_amount, p.price_currency, p.purchase_date, \
                    p.seller_id, s.name AS seller_name, ",
            product_view_columns!(),
            " FROM scenery_purchases p \
             JOIN scenery_products sp ON sp.id = p.scenery_id \
             JOIN manufacturers m ON m.id = sp.manufacturer_id \
             LEFT JOIN sellers s ON s.id = p.seller_id \
             WHERE p.inventory_id = ?2 ORDER BY p.purchase_date DESC, p.rowid DESC"
        ))
        .bind(lang.to_string())
        .bind(id)
        .fetch_all(&mut *self.executor)
        .await?;
        Ok(Some(SceneryInventoryView {
            id: id.clone(),
            name,
            description,
            items: items
                .into_iter()
                .map(SceneryInventoryItemView::try_from)
                .collect::<Result<_, _>>()?,
            purchases: purchases
                .into_iter()
                .map(SceneryPurchaseView::try_from)
                .collect::<Result<_, _>>()?,
        }))
    }
}
