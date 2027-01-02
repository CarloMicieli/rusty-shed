//! Saves the track and scenery inventories of an archive, and what they have that the ones already
//! here lack.
//!
//! The stock is a quantity apart from the purchases, so the two quantities of a product that is
//! already in the inventory can't be added up: the same pieces would count twice. Its stock only
//! grows by the purchases that are missing here.

use crate::backup::domain::{
    BackupError, DataContainerDto, DuplicateCheckResult, ImportRecordType, MoneyRecord,
};
use crate::backup::infrastructure::import_issues::IssueLog;
use sqlx::SqliteConnection;
use std::collections::{HashMap, HashSet};

/// The type and the statements of a kind of inventory.
struct InventoryKind {
    record_type: ImportRecordType,
    /// The products in the stock
    select_products: &'static str,
    /// The purchases with their product
    select_purchases: &'static str,
    insert: &'static str,
    touch: &'static str,
    insert_item: &'static str,
    insert_purchase: &'static str,
    raise_stock: &'static str,
}

const TRACKS: InventoryKind = InventoryKind {
    record_type: ImportRecordType::TrackInventories,
    select_products: "SELECT track_id FROM track_inventory_items WHERE inventory_id = ?",
    select_purchases: "SELECT id, track_id FROM track_purchases WHERE inventory_id = ?",
    insert: "INSERT INTO track_inventories (id, name, description) VALUES (?, ?, ?)",
    touch: "UPDATE track_inventories SET updated_at = CURRENT_TIMESTAMP WHERE id = ?",
    insert_item: "INSERT INTO track_inventory_items (inventory_id, track_id, quantity, required) \
                  VALUES (?, ?, ?, ?) \
                  ON CONFLICT (inventory_id, track_id) \
                  DO UPDATE SET quantity = quantity + excluded.quantity, \
                                required = MAX(required, excluded.required)",
    insert_purchase: "INSERT INTO track_purchases \
                      (id, inventory_id, track_id, quantity, price_amount, price_currency, \
                       seller_id, purchase_date) \
                      VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
    raise_stock: "INSERT INTO track_inventory_items (inventory_id, track_id, quantity) \
                  VALUES (?, ?, ?) \
                  ON CONFLICT (inventory_id, track_id) \
                  DO UPDATE SET quantity = quantity + excluded.quantity",
};

const SCENERY_STOCK: &str = "INSERT INTO scenery_inventory_items \
                             (inventory_id, scenery_id, quantity) VALUES (?, ?, ?) \
                             ON CONFLICT (inventory_id, scenery_id) \
                             DO UPDATE SET quantity = quantity + excluded.quantity";

const SCENERY: InventoryKind = InventoryKind {
    record_type: ImportRecordType::SceneryInventories,
    select_products: "SELECT scenery_id FROM scenery_inventory_items WHERE inventory_id = ?",
    select_purchases: "SELECT id, scenery_id FROM scenery_purchases WHERE inventory_id = ?",
    insert: "INSERT INTO scenery_inventories (id, name, description) VALUES (?, ?, ?)",
    touch: "UPDATE scenery_inventories SET updated_at = CURRENT_TIMESTAMP WHERE id = ?",
    insert_item: SCENERY_STOCK,
    insert_purchase: "INSERT INTO scenery_purchases \
                      (id, inventory_id, scenery_id, quantity, price_amount, price_currency, \
                       seller_id, purchase_date) \
                      VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
    raise_stock: SCENERY_STOCK,
};

/// An inventory of an archive, whose products have the ids in use here.
struct ArchivedInventory<'a> {
    id: &'a str,
    name: &'a str,
    description: Option<&'a str>,
    items: Vec<ArchivedItem<'a>>,
    purchases: Vec<ArchivedPurchase<'a>>,
}

struct ArchivedItem<'a> {
    product_id: &'a str,
    quantity: i64,
    /// Only for tracks
    required: Option<i64>,
}

struct ArchivedPurchase<'a> {
    id: &'a str,
    product_id: &'a str,
    quantity: i64,
    price: &'a MoneyRecord,
    seller_id: Option<&'a str>,
    purchase_date: &'a str,
}

fn track_inventories(data: &DataContainerDto) -> Vec<ArchivedInventory<'_>> {
    data.track_inventories
        .iter()
        .map(|inventory| ArchivedInventory {
            id: &inventory.id,
            name: &inventory.name,
            description: inventory.description.as_deref(),
            items: inventory
                .items
                .iter()
                .map(|item| ArchivedItem {
                    product_id: &item.track_id,
                    quantity: item.quantity,
                    required: Some(item.required),
                })
                .collect(),
            purchases: inventory
                .purchases
                .iter()
                .map(|purchase| ArchivedPurchase {
                    id: &purchase.id,
                    product_id: &purchase.track_id,
                    quantity: purchase.quantity,
                    price: &purchase.price,
                    seller_id: purchase.seller_id.as_deref(),
                    purchase_date: &purchase.purchase_date,
                })
                .collect(),
        })
        .collect()
}

fn scenery_inventories<'a>(
    data: &'a DataContainerDto,
    local_ids: &'a HashMap<&str, String>,
) -> Vec<ArchivedInventory<'a>> {
    let local_id = |id: &'a str| local_ids.get(id).map_or(id, String::as_str);
    data.scenery_inventories
        .iter()
        .map(|inventory| ArchivedInventory {
            id: &inventory.id,
            name: &inventory.name,
            description: inventory.description.as_deref(),
            items: inventory
                .stocked_items()
                .map(|item| ArchivedItem {
                    product_id: local_id(&item.scenery_id),
                    quantity: item.quantity,
                    required: None,
                })
                .collect(),
            purchases: inventory
                .purchases
                .iter()
                .map(|purchase| ArchivedPurchase {
                    id: &purchase.id,
                    product_id: local_id(&purchase.scenery_id),
                    quantity: purchase.quantity,
                    price: &purchase.price,
                    seller_id: purchase.seller_id.as_deref(),
                    purchase_date: &purchase.purchase_date,
                })
                .collect(),
        })
        .collect()
}

/// The ids of the scenery products here, by their id in the archive.
///
/// A product already present may have got another id here.
pub async fn local_scenery_ids<'d>(
    conn: &mut SqliteConnection,
    data: &'d DataContainerDto,
) -> Result<HashMap<&'d str, String>, sqlx::Error> {
    let mut local_ids = HashMap::new();
    for product in &data.scenery_products {
        let local_id: Option<String> = sqlx::query_scalar(
            "SELECT id FROM scenery_products \
             WHERE id = ?1 OR (manufacturer_id = ?2 AND product_code = ?3) \
             ORDER BY product_code = ?3 AND manufacturer_id = ?2 DESC LIMIT 1",
        )
        .bind(&product.id)
        .bind(&product.manufacturer_id)
        .bind(&product.product_code)
        .fetch_optional(&mut *conn)
        .await?;
        if let Some(local_id) = local_id {
            local_ids.insert(product.id.as_str(), local_id);
        }
    }
    Ok(local_ids)
}

/// What an inventory of the archive already has here; nothing when the inventory is new.
struct LocalContents {
    /// The products whose pieces are already accounted for. One that was used up has no stock any
    /// more, but it still has its purchases.
    products: HashSet<String>,
    purchases: HashSet<String>,
}

impl LocalContents {
    async fn find(
        conn: &mut SqliteConnection,
        kind: &InventoryKind,
        inventory: &ArchivedInventory<'_>,
    ) -> Result<Self, sqlx::Error> {
        let mut products: HashSet<String> = sqlx::query_scalar(kind.select_products)
            .bind(inventory.id)
            .fetch_all(&mut *conn)
            .await?
            .into_iter()
            .collect();
        let mut purchases = HashSet::new();
        let rows: Vec<(String, String)> = sqlx::query_as(kind.select_purchases)
            .bind(inventory.id)
            .fetch_all(&mut *conn)
            .await?;
        for (id, product_id) in rows {
            purchases.insert(id);
            products.insert(product_id);
        }
        // The product of a purchase may have been corrected here since the backup
        for purchase in &inventory.purchases {
            if purchases.contains(purchase.id) {
                products.insert(purchase.product_id.to_string());
            }
        }
        Ok(Self {
            products,
            purchases,
        })
    }
}

/// The products and the purchases of the inventories, told apart by whether they are here.
#[derive(Debug, Default)]
pub struct InventoryContentDupes {
    pub items: DuplicateCheckResult,
    pub purchases: DuplicateCheckResult,
}

pub async fn check_inventory_contents(
    conn: &mut SqliteConnection,
    data: &DataContainerDto,
) -> Result<InventoryContentDupes, sqlx::Error> {
    let scenery_ids = local_scenery_ids(conn, data).await?;
    let mut dupes = InventoryContentDupes::default();
    for (kind, inventories) in [
        (TRACKS, track_inventories(data)),
        (SCENERY, scenery_inventories(data, &scenery_ids)),
    ] {
        for inventory in &inventories {
            let local = LocalContents::find(conn, &kind, inventory).await?;
            for item in &inventory.items {
                let ids = match local.products.contains(item.product_id) {
                    true => &mut dupes.items.duplicate_ids,
                    false => &mut dupes.items.new_ids,
                };
                ids.push(format!("{} {}", inventory.id, item.product_id));
            }
            for purchase in &inventory.purchases {
                let ids = match local.purchases.contains(purchase.id) {
                    true => &mut dupes.purchases.duplicate_ids,
                    false => &mut dupes.purchases.new_ids,
                };
                ids.push(purchase.id.to_string());
            }
        }
    }
    Ok(dupes)
}

/// How many records were added.
#[derive(Debug, Default)]
pub struct AddedInventories {
    pub inventories: u32,
    pub items: u32,
    pub purchases: u32,
}

pub async fn persist_track_inventories(
    conn: &mut SqliteConnection,
    data: &DataContainerDto,
    new_ids: &HashSet<String>,
    log: &mut IssueLog,
) -> Result<AddedInventories, BackupError> {
    persist_inventories(conn, &TRACKS, &track_inventories(data), new_ids, log).await
}

/// The scenery products must be saved before.
pub async fn persist_scenery_inventories(
    conn: &mut SqliteConnection,
    data: &DataContainerDto,
    new_ids: &HashSet<String>,
    log: &mut IssueLog,
) -> Result<AddedInventories, BackupError> {
    let local_ids = local_scenery_ids(conn, data).await.map_err(db_error)?;
    let inventories = scenery_inventories(data, &local_ids);
    persist_inventories(conn, &SCENERY, &inventories, new_ids, log).await
}

async fn persist_inventories(
    conn: &mut SqliteConnection,
    kind: &InventoryKind,
    inventories: &[ArchivedInventory<'_>],
    new_ids: &HashSet<String>,
    log: &mut IssueLog,
) -> Result<AddedInventories, BackupError> {
    let mut added = AddedInventories::default();
    for inventory in inventories {
        let is_new = new_ids.contains(inventory.id);
        if is_new {
            let result = sqlx::query(kind.insert)
                .bind(inventory.id)
                .bind(inventory.name)
                .bind(inventory.description)
                .execute(&mut *conn)
                .await;
            if !log.saved(kind.record_type, inventory.name, result)? {
                continue;
            }
            added.inventories += 1;
        }

        let local = LocalContents::find(conn, kind, inventory)
            .await
            .map_err(db_error)?;
        let items = add_items(conn, kind, inventory, &local, log).await?;
        let purchases = add_purchases(conn, kind, inventory, &local, log).await?;
        if !is_new && items + purchases > 0 {
            sqlx::query(kind.touch)
                .bind(inventory.id)
                .execute(&mut *conn)
                .await
                .map_err(db_error)?;
        }
        added.items += items;
        added.purchases += purchases;
    }
    Ok(added)
}

/// Adds the products the inventory does not have, with the stock of the archive.
async fn add_items(
    conn: &mut SqliteConnection,
    kind: &InventoryKind,
    inventory: &ArchivedInventory<'_>,
    local: &LocalContents,
    log: &mut IssueLog,
) -> Result<u32, BackupError> {
    let mut added = 0;
    for item in &inventory.items {
        if local.products.contains(item.product_id) {
            continue;
        }
        let mut query = sqlx::query(kind.insert_item)
            .bind(inventory.id)
            .bind(item.product_id)
            .bind(item.quantity);
        if let Some(required) = item.required {
            query = query.bind(required);
        }
        let result = query.execute(&mut *conn).await;
        let label = format!("{}: {}", inventory.name, item.product_id);
        if log.saved(ImportRecordType::InventoryItems, &label, result)? {
            added += 1;
        }
    }
    Ok(added)
}

/// Adds the purchases the inventory does not have, and their pieces to the stock.
///
/// The stock of a product that is new to the inventory already includes them.
async fn add_purchases(
    conn: &mut SqliteConnection,
    kind: &InventoryKind,
    inventory: &ArchivedInventory<'_>,
    local: &LocalContents,
    log: &mut IssueLog,
) -> Result<u32, BackupError> {
    let mut added = 0;
    for purchase in &inventory.purchases {
        if local.purchases.contains(purchase.id) {
            continue;
        }
        let result = sqlx::query(kind.insert_purchase)
            .bind(purchase.id)
            .bind(inventory.id)
            .bind(purchase.product_id)
            .bind(purchase.quantity)
            .bind(purchase.price.amount as i64)
            .bind(&purchase.price.currency)
            .bind(purchase.seller_id)
            .bind(purchase.purchase_date)
            .execute(&mut *conn)
            .await;
        let label = format!(
            "{}: {} ({})",
            inventory.name, purchase.product_id, purchase.purchase_date
        );
        if !log.saved(ImportRecordType::InventoryPurchases, &label, result)? {
            continue;
        }
        added += 1;
        if local.products.contains(purchase.product_id) {
            sqlx::query(kind.raise_stock)
                .bind(inventory.id)
                .bind(purchase.product_id)
                .bind(purchase.quantity)
                .execute(&mut *conn)
                .await
                .map_err(db_error)?;
        }
    }
    Ok(added)
}

fn db_error(error: sqlx::Error) -> BackupError {
    BackupError::DatabaseError(error.to_string())
}
