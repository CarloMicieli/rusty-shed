use super::entities::{
    ItemViewRow, PurchaseRow, PurchaseViewRow, product_view_columns, shown_language,
};
use crate::accessories::domain::scenery_kits::views::{
    SceneryInventoryItemView, SceneryInventoryListItem, SceneryInventoryView, SceneryPurchaseView,
};
use crate::accessories::domain::scenery_kits::{
    SceneryId, SceneryInventory, SceneryInventoryEvent, SceneryInventoryId,
    SceneryInventoryRepository, SceneryPurchase,
};
use crate::core::domain::Language;
use crate::core::domain::domain_error::DomainError;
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
            SceneryInventoryEvent::ItemAdded {
                scenery_id,
                quantity,
            } => self.move_stock(id, scenery_id, *quantity).await?,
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::accessories::domain::scenery_kits::SceneryPurchaseId;
    use crate::core::domain::Currency;
    use crate::core::domain::monetary_amount::MonetaryAmount;
    use crate::sellers::domain::seller_id::SellerId;
    use chrono::NaiveDate;
    use pretty_assertions::assert_eq;
    use sqlx::SqlitePool;

    const LAYOUT: &str = "trn:scenery-inventory:layout";
    const EMPTY: &str = "trn:scenery-inventory:empty";
    const STATION: &str = "trn:scenery:faller:110113";
    const PLASTER: &str = "trn:scenery:faller:180500";
    const SIGNAL_BOX: &str = "trn:scenery:auhagen:11331";
    const FIRST: &str = "trn:scenery-purchase:first";

    fn id(value: &str) -> SceneryInventoryId {
        SceneryInventoryId::try_from(value).expect("valid id")
    }

    fn scenery(value: &str) -> SceneryId {
        SceneryId::try_from(value).expect("valid id")
    }

    fn purchase(value: &str, scenery_id: &str, quantity: i64) -> SceneryPurchase {
        SceneryPurchase {
            id: SceneryPurchaseId::try_from(value).expect("valid id"),
            scenery_id: scenery(scenery_id),
            quantity,
            price: MonetaryAmount::new(1_250, Currency::GBP),
            seller_id: None,
            purchase_date: NaiveDate::from_ymd_opt(2026, 5, 20).expect("valid date"),
        }
    }

    /// The purchase of the station in the fixture.
    fn first_purchase() -> SceneryPurchase {
        SceneryPurchase {
            price: MonetaryAmount::new(7_999, Currency::EUR),
            seller_id: Some(SellerId::try_from("trn:seller:shop").expect("valid id")),
            purchase_date: NaiveDate::from_ymd_opt(2026, 1, 15).expect("valid date"),
            ..purchase(FIRST, STATION, 2)
        }
    }

    async fn load(
        repository: &mut SqliteSceneryInventoryRepository<'_>,
        value: &str,
    ) -> SceneryInventory {
        repository
            .find_by_id(&id(value))
            .await
            .expect("should run query without errors")
            .expect("should find the inventory")
    }

    /// The products in the inventory with their quantities.
    async fn stock(
        repository: &mut SqliteSceneryInventoryRepository<'_>,
        value: &str,
    ) -> Vec<(String, i64)> {
        repository
            .find_view_by_id(&id(value), Language::English)
            .await
            .expect("should run query without errors")
            .expect("should find the inventory")
            .items
            .into_iter()
            .map(|item| (item.product.id.to_string(), item.quantity))
            .collect()
    }

    fn row(scenery_id: &str, quantity: i64) -> (String, i64) {
        (scenery_id.to_string(), quantity)
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_scenery_inventory.sql")
    )]
    async fn it_should_find_inventory_by_id(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqliteSceneryInventoryRepository::new(&mut conn);

        let inventory = load(&mut repository, LAYOUT).await;

        assert_eq!(inventory.id, id(LAYOUT));
        assert_eq!(inventory.name, "Layout");
        assert_eq!(inventory.description.as_deref(), Some("The main layout"));
        assert_eq!(inventory.pending_events(), []);
        // Oldest first
        let second = SceneryPurchase {
            price: MonetaryAmount::new(4_500, Currency::USD),
            purchase_date: NaiveDate::from_ymd_opt(2026, 3, 2).expect("valid date"),
            ..purchase("trn:scenery-purchase:second", SIGNAL_BOX, 3)
        };
        assert_eq!(inventory.purchases, [first_purchase(), second]);

        let empty = load(&mut repository, EMPTY).await;
        assert_eq!(empty.description, None);
        assert_eq!(empty.purchases, []);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_find_nothing_in_empty_tables(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqliteSceneryInventoryRepository::new(&mut conn);

        let found = repository.find_by_id(&id(LAYOUT)).await.expect("find");
        assert!(found.is_none());
        let view = repository
            .find_view_by_id(&id(LAYOUT), Language::English)
            .await
            .expect("view");
        assert!(view.is_none());
        let summaries = repository.find_all_summaries().await.expect("summaries");
        assert!(summaries.is_empty());
        assert!(!repository.delete(&id(LAYOUT)).await.expect("delete"));
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_scenery_inventory.sql")
    )]
    async fn it_should_find_all_summaries_newest_first(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqliteSceneryInventoryRepository::new(&mut conn);

        let summaries = repository.find_all_summaries().await.expect("summaries");

        let found: Vec<(&str, &str, Option<&str>, i64, i64)> = summaries
            .iter()
            .map(|item| {
                (
                    item.id.as_ref(),
                    item.name.as_str(),
                    item.description.as_deref(),
                    item.total_items,
                    item.total_quantity,
                )
            })
            .collect();
        assert_eq!(
            found,
            [
                (EMPTY, "Empty", None, 0, 0),
                (LAYOUT, "Layout", Some("The main layout"), 2, 7),
            ]
        );
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_scenery_inventory.sql")
    )]
    async fn it_should_find_view_by_id(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqliteSceneryInventoryRepository::new(&mut conn);

        let view = repository
            .find_view_by_id(&id(LAYOUT), Language::Italian)
            .await
            .expect("view")
            .expect("should find the inventory");

        assert_eq!(view.id, id(LAYOUT));
        assert_eq!(view.name, "Layout");
        assert_eq!(view.description.as_deref(), Some("The main layout"));
        let items: Vec<(&str, &str, i64)> = view
            .items
            .iter()
            .map(|item| {
                (
                    item.product.manufacturer_name.as_str(),
                    item.product.description.as_str(),
                    item.quantity,
                )
            })
            .collect();
        assert_eq!(
            items,
            [
                ("Auhagen", "Stellwerk", 5),
                ("Faller", "Stazione di campagna", 2),
            ]
        );

        // Most recent first
        let purchases: Vec<&str> = view.purchases.iter().map(|p| p.id.as_ref()).collect();
        assert_eq!(purchases, ["trn:scenery-purchase:second", FIRST]);
        assert_eq!(view.purchases[0].seller_id, None);
        assert_eq!(view.purchases[0].seller_name, None);
        let expected = first_purchase();
        let first = &view.purchases[1];
        assert_eq!(first.product.id, expected.scenery_id);
        assert_eq!(first.product.description, "Stazione di campagna");
        assert_eq!(first.quantity, expected.quantity);
        assert_eq!(first.price, expected.price);
        assert_eq!(first.seller_id, expected.seller_id);
        assert_eq!(first.seller_name.as_deref(), Some("Shop"));
        assert_eq!(first.purchase_date, expected.purchase_date);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_create_and_rename_inventory(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqliteSceneryInventoryRepository::new(&mut conn);
        let description = Some("In the loft".to_string());
        let mut inventory =
            SceneryInventory::new(id(LAYOUT), "Module", description.clone()).expect("valid");

        repository.save(&mut inventory).await.expect("create");
        assert_eq!(inventory.pending_events(), []);
        let found = load(&mut repository, LAYOUT).await;
        assert_eq!(found.name, "Module");
        assert_eq!(found.description, description);

        inventory.rename("Station module").expect("valid name");
        repository.save(&mut inventory).await.expect("rename");
        let found = load(&mut repository, LAYOUT).await;
        assert_eq!(found.name, "Station module");
        assert_eq!(found.description, description);

        // Nothing left to store
        repository.save(&mut inventory).await.expect("save again");
        let version: i64 = sqlx::query_scalar("SELECT version FROM scenery_inventories")
            .fetch_one(&mut *conn)
            .await
            .expect("version");
        assert_eq!(version, 2);
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_scenery_inventory.sql")
    )]
    async fn it_should_set_item_quantity(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqliteSceneryInventoryRepository::new(&mut conn);
        let mut inventory = load(&mut repository, LAYOUT).await;

        for (scenery_id, quantity) in [(PLASTER, 4), (STATION, 9), (SIGNAL_BOX, 0)] {
            inventory
                .set_item_quantity(scenery(scenery_id), quantity)
                .expect("valid quantity");
        }
        repository.save(&mut inventory).await.expect("save");

        assert_eq!(
            stock(&mut repository, LAYOUT).await,
            [row(STATION, 9), row(PLASTER, 4)]
        );
        assert_eq!(stock(&mut repository, EMPTY).await, []);
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_scenery_inventory.sql")
    )]
    async fn it_should_add_purchase_to_the_stock(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqliteSceneryInventoryRepository::new(&mut conn);
        let mut inventory = load(&mut repository, LAYOUT).await;

        for new in [
            purchase("trn:scenery-purchase:third", STATION, 3),
            purchase("trn:scenery-purchase:fourth", PLASTER, 1),
        ] {
            inventory.add_purchase(new).expect("valid purchase");
        }
        repository.save(&mut inventory).await.expect("save");

        assert_eq!(
            load(&mut repository, LAYOUT).await.purchases,
            inventory.purchases
        );
        assert_eq!(
            stock(&mut repository, LAYOUT).await,
            [row(SIGNAL_BOX, 5), row(STATION, 5), row(PLASTER, 1)]
        );
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_scenery_inventory.sql")
    )]
    async fn it_should_update_purchase_and_move_the_stock(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqliteSceneryInventoryRepository::new(&mut conn);
        let mut inventory = load(&mut repository, LAYOUT).await;

        // More units, and then another product
        for (scenery_id, quantity, expected) in [
            (STATION, 6, vec![row(SIGNAL_BOX, 5), row(STATION, 6)]),
            (PLASTER, 4, vec![row(SIGNAL_BOX, 5), row(PLASTER, 4)]),
        ] {
            let changed = purchase(FIRST, scenery_id, quantity);
            inventory
                .update_purchase(changed.clone())
                .expect("valid purchase");
            repository.save(&mut inventory).await.expect("save");

            let purchases = load(&mut repository, LAYOUT).await.purchases;
            assert_eq!(purchases.len(), 2);
            assert!(purchases.contains(&changed), "{purchases:?}");
            assert_eq!(stock(&mut repository, LAYOUT).await, expected);
        }
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_scenery_inventory.sql")
    )]
    async fn it_should_remove_purchase_without_going_below_zero(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqliteSceneryInventoryRepository::new(&mut conn);
        let mut inventory = load(&mut repository, LAYOUT).await;

        // One of the two units bought is gone already
        inventory
            .set_item_quantity(scenery(STATION), 1)
            .expect("valid quantity");
        let first = SceneryPurchaseId::try_from(FIRST).expect("valid id");
        inventory.remove_purchase(&first).expect("known purchase");
        repository.save(&mut inventory).await.expect("save");

        let purchases = load(&mut repository, LAYOUT).await.purchases;
        assert_eq!(purchases.len(), 1);
        assert!(purchases.iter().all(|purchase| purchase.id != first));
        assert_eq!(stock(&mut repository, LAYOUT).await, [row(SIGNAL_BOX, 5)]);
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_scenery_inventory.sql")
    )]
    async fn it_should_refuse_purchase_of_unknown_product(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqliteSceneryInventoryRepository::new(&mut conn);
        let mut inventory = load(&mut repository, LAYOUT).await;
        inventory
            .add_purchase(purchase(
                "trn:scenery-purchase:third",
                "trn:scenery:faller:0",
                1,
            ))
            .expect("valid purchase");

        assert!(repository.save(&mut inventory).await.is_err());
        assert_eq!(inventory.pending_events().len(), 1, "still to be stored");
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_scenery_inventory.sql")
    )]
    async fn it_should_delete_inventory_with_stock_and_purchases(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqliteSceneryInventoryRepository::new(&mut conn);

        assert!(repository.delete(&id(LAYOUT)).await.expect("delete"));

        let found = repository.find_by_id(&id(LAYOUT)).await.expect("find");
        assert!(found.is_none());
        let left: (i64, i64, i64, i64) = sqlx::query_as(
            "SELECT (SELECT COUNT(*) FROM scenery_inventories), \
                    (SELECT COUNT(*) FROM scenery_inventory_items), \
                    (SELECT COUNT(*) FROM scenery_purchases), \
                    (SELECT COUNT(*) FROM scenery_products)",
        )
        .fetch_one(&mut *conn)
        .await
        .expect("should count");
        assert_eq!(left, (1, 0, 0, 3));
    }
}
