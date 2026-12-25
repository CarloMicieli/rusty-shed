use super::publication_records::local_publication_ids;
use crate::backup::domain::{BackupError, DataContainerDto};
use crate::backup::domain::{
    BudgetRecord, CollectionItemRecord, DecoderPurchaseRecord, DecoderRecord,
    DigitalRollingStockRecord, DuplicateCheckResult, ExtraBudgetRecord, FormationCategoryRecord,
    LiveryRecord, MaintenanceCardRecord, ManufacturerRecord, OwnedRollingStockRecord,
    PrototypeRecord, RailwayCompanyRecord, RailwayModelRecord, SceneryInventoryRecord,
    SceneryProductRecord, SellerRecord, SpareProductRecord, TrackInventoryRecord,
    TrackProductRecord, TrainFormationRecord, WishlistRecord,
};
use sqlx::SqlitePool;
use std::collections::{HashMap, HashSet};

/// Service for detecting duplicate records in the database before import.
///
/// Uses batch key loading to efficiently check for existing records.
#[derive(Debug, Clone)]
pub struct DuplicateChecker {
    pool: SqlitePool,
}

impl DuplicateChecker {
    /// Create a new duplicate checker with a database connection pool.
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    /// Check for manufacturers already present, by id or by name (unique ignoring case).
    pub async fn check_manufacturers(
        &self,
        manufacturers: &[ManufacturerRecord],
    ) -> Result<DuplicateCheckResult, sqlx::Error> {
        let mut result = DuplicateCheckResult::default();
        for manufacturer in manufacturers {
            let exists: bool = sqlx::query_scalar(
                "SELECT EXISTS (SELECT 1 FROM manufacturers \
                 WHERE id = ?1 OR LOWER(name) = LOWER(?2))",
            )
            .bind(&manufacturer.id)
            .bind(&manufacturer.name)
            .fetch_one(&self.pool)
            .await?;
            let ids = match exists {
                true => &mut result.duplicate_ids,
                false => &mut result.new_ids,
            };
            ids.push(manufacturer.id.clone());
        }
        Ok(result)
    }

    /// Check for railway companies already present, by id or by name (unique ignoring case).
    pub async fn check_railway_companies(
        &self,
        railway_companies: &[RailwayCompanyRecord],
    ) -> Result<DuplicateCheckResult, sqlx::Error> {
        let mut result = DuplicateCheckResult::default();
        for company in railway_companies {
            let exists: bool = sqlx::query_scalar(
                "SELECT EXISTS (SELECT 1 FROM railway_companies \
                 WHERE id = ?1 OR LOWER(name) = LOWER(?2))",
            )
            .bind(&company.id)
            .bind(&company.name)
            .fetch_one(&self.pool)
            .await?;
            let ids = match exists {
                true => &mut result.duplicate_ids,
                false => &mut result.new_ids,
            };
            ids.push(company.id.clone());
        }
        Ok(result)
    }

    /// Check for owned rolling stocks already present, by id.
    pub async fn check_owned_rolling_stocks(
        &self,
        owned_rolling_stocks: &[OwnedRollingStockRecord],
    ) -> Result<DuplicateCheckResult, sqlx::Error> {
        let mut result = DuplicateCheckResult::default();
        for owned in owned_rolling_stocks {
            let exists: bool = sqlx::query_scalar(
                "SELECT EXISTS (SELECT 1 FROM owned_rolling_stocks WHERE id = ?)",
            )
            .bind(&owned.id)
            .fetch_one(&self.pool)
            .await?;
            let ids = match exists {
                true => &mut result.duplicate_ids,
                false => &mut result.new_ids,
            };
            ids.push(owned.id.clone());
        }
        Ok(result)
    }

    /// Check for maintenance cards already present, by id.
    pub async fn check_maintenance_cards(
        &self,
        maintenance_cards: &[MaintenanceCardRecord],
    ) -> Result<DuplicateCheckResult, sqlx::Error> {
        let mut result = DuplicateCheckResult::default();
        for card in maintenance_cards {
            let exists: bool =
                sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM maintenance_cards WHERE id = ?)")
                    .bind(&card.id)
                    .fetch_one(&self.pool)
                    .await?;
            let ids = match exists {
                true => &mut result.duplicate_ids,
                false => &mut result.new_ids,
            };
            ids.push(card.id.clone());
        }
        Ok(result)
    }

    /// Check for railway models already present, by id.
    ///
    /// The models known here under another id must have been given the local one before:
    /// the product code alone does not tell, as different products may share it by mistake.
    pub async fn check_railway_models(
        &self,
        models: &[RailwayModelRecord],
    ) -> Result<DuplicateCheckResult, sqlx::Error> {
        let mut result = DuplicateCheckResult::default();
        for model in models {
            let exists: bool =
                sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM railway_models WHERE id = ?)")
                    .bind(&model.id)
                    .fetch_one(&self.pool)
                    .await?;
            let ids = match exists {
                true => &mut result.duplicate_ids,
                false => &mut result.new_ids,
            };
            ids.push(model.id.clone());
        }
        Ok(result)
    }

    /// Check for collection items already present, by id or by railway model and added date.
    ///
    /// The id alone is enough: the added date may have been edited here since the export.
    /// Several copies of a model can be added on the same day, so an item here stands for
    /// one item of the archive only.
    pub async fn check_collection_items(
        &self,
        items: &[CollectionItemRecord],
    ) -> Result<DuplicateCheckResult, sqlx::Error> {
        let mut result = DuplicateCheckResult::default();
        let archive_ids: HashSet<&str> = items.iter().map(|item| item.id.as_str()).collect();
        let local: Vec<(String, String, String)> =
            sqlx::query_as("SELECT id, railway_model_id, added_date FROM collection_items")
                .fetch_all(&self.pool)
                .await?;
        let local_ids: HashSet<&str> = local.iter().map(|(id, ..)| id.as_str()).collect();
        let mut copies: HashMap<(&str, &str), u32> = HashMap::new();
        for (id, model, date) in &local {
            if !archive_ids.contains(id.as_str()) {
                *copies.entry((model, date)).or_default() += 1;
            }
        }

        for item in items {
            let copy = copies.get_mut(&(item.railway_model_id.as_str(), item.added_date.as_str()));
            let exists = local_ids.contains(item.id.as_str())
                || copy.is_some_and(|count| match count {
                    0 => false,
                    _ => {
                        *count -= 1;
                        true
                    }
                });
            let ids = match exists {
                true => &mut result.duplicate_ids,
                false => &mut result.new_ids,
            };
            ids.push(item.id.clone());
        }
        Ok(result)
    }

    /// Check whether a budget is already set: there is only one, and the local one stays.
    pub async fn check_budget(
        &self,
        budget: Option<&BudgetRecord>,
    ) -> Result<DuplicateCheckResult, sqlx::Error> {
        let mut result = DuplicateCheckResult::default();
        if let Some(budget) = budget {
            let exists: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM budget_config)")
                .fetch_one(&self.pool)
                .await?;
            let ids = match exists {
                true => &mut result.duplicate_ids,
                false => &mut result.new_ids,
            };
            ids.push(budget.mode.clone());
        }
        Ok(result)
    }

    /// Check for amounts added to the budget already present, by id.
    pub async fn check_extra_budgets(
        &self,
        extra_budgets: &[ExtraBudgetRecord],
    ) -> Result<DuplicateCheckResult, sqlx::Error> {
        let mut result = DuplicateCheckResult::default();
        for extra in extra_budgets {
            let exists: bool =
                sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM extra_budgets WHERE id = ?)")
                    .bind(&extra.id)
                    .fetch_one(&self.pool)
                    .await?;
            let ids = match exists {
                true => &mut result.duplicate_ids,
                false => &mut result.new_ids,
            };
            ids.push(extra.id.clone());
        }
        Ok(result)
    }

    /// Check for duplicate sellers by id.
    ///
    /// Returns which seller IDs already exist in the database.
    pub async fn check_sellers(
        &self,
        sellers: &[SellerRecord],
    ) -> Result<DuplicateCheckResult, sqlx::Error> {
        if sellers.is_empty() {
            return Ok(DuplicateCheckResult::default());
        }

        // Extract ids for lookup
        let ids: Vec<String> = sellers.iter().map(|s| s.id.clone()).collect();

        // Query existing sellers by id
        let query = format!(
            "SELECT id FROM sellers WHERE id IN ({})",
            ids.iter().map(|_| "?").collect::<Vec<_>>().join(", ")
        );

        let mut query_builder = sqlx::query_scalar::<_, String>(sqlx::AssertSqlSafe(query));
        for id in &ids {
            query_builder = query_builder.bind(id);
        }

        let existing_ids: HashSet<String> = query_builder
            .fetch_all(&self.pool)
            .await?
            .into_iter()
            .collect();

        // Partition into duplicates and new records
        let mut duplicate_ids = Vec::new();
        let mut new_ids = Vec::new();

        for seller in sellers {
            if existing_ids.contains(&seller.id) {
                duplicate_ids.push(seller.id.clone());
            } else {
                new_ids.push(seller.id.clone());
            }
        }

        Ok(DuplicateCheckResult {
            duplicate_ids,
            new_ids,
        })
    }

    /// Check for duplicate track products by track_id (canonical TRN identifier).
    pub async fn check_track_products(
        &self,
        products: &[TrackProductRecord],
    ) -> Result<DuplicateCheckResult, sqlx::Error> {
        if products.is_empty() {
            return Ok(DuplicateCheckResult::default());
        }

        let track_ids: Vec<String> = products.iter().map(|p| p.track_id.clone()).collect();

        let query = format!(
            "SELECT track_id FROM track_products WHERE track_id IN ({})",
            track_ids.iter().map(|_| "?").collect::<Vec<_>>().join(", ")
        );

        let mut query_builder = sqlx::query_scalar::<_, String>(sqlx::AssertSqlSafe(query));
        for id in &track_ids {
            query_builder = query_builder.bind(id);
        }

        let existing_ids: HashSet<String> = query_builder
            .fetch_all(&self.pool)
            .await?
            .into_iter()
            .collect();

        let mut duplicate_ids = Vec::new();
        let mut new_ids = Vec::new();

        for product in products {
            if existing_ids.contains(&product.track_id) {
                duplicate_ids.push(product.track_id.clone());
            } else {
                new_ids.push(product.track_id.clone());
            }
        }

        Ok(DuplicateCheckResult {
            duplicate_ids,
            new_ids,
        })
    }

    /// Check for scenery products already present, by id or by manufacturer and product code.
    pub async fn check_scenery_products(
        &self,
        products: &[SceneryProductRecord],
    ) -> Result<DuplicateCheckResult, sqlx::Error> {
        let mut result = DuplicateCheckResult::default();
        for product in products {
            let exists: bool = sqlx::query_scalar(
                "SELECT EXISTS (SELECT 1 FROM scenery_products \
                 WHERE id = ?1 OR (manufacturer_id = ?2 AND product_code = ?3))",
            )
            .bind(&product.id)
            .bind(&product.manufacturer_id)
            .bind(&product.product_code)
            .fetch_one(&self.pool)
            .await?;
            let ids = match exists {
                true => &mut result.duplicate_ids,
                false => &mut result.new_ids,
            };
            ids.push(product.id.clone());
        }
        Ok(result)
    }

    /// Check for spare products already present, by id or by manufacturer and name.
    pub async fn check_spare_products(
        &self,
        products: &[SpareProductRecord],
    ) -> Result<DuplicateCheckResult, sqlx::Error> {
        let mut result = DuplicateCheckResult::default();
        for product in products {
            let exists: bool = sqlx::query_scalar(
                "SELECT EXISTS (SELECT 1 FROM spare_products \
                 WHERE id = ?1 OR (manufacturer_id = ?2 AND name = ?3))",
            )
            .bind(&product.id)
            .bind(&product.manufacturer_id)
            .bind(&product.name)
            .fetch_one(&self.pool)
            .await?;
            let ids = match exists {
                true => &mut result.duplicate_ids,
                false => &mut result.new_ids,
            };
            ids.push(product.id.clone());
        }
        Ok(result)
    }

    /// Check for duplicate scenery inventories by id.
    pub async fn check_scenery_inventories(
        &self,
        inventories: &[SceneryInventoryRecord],
    ) -> Result<DuplicateCheckResult, sqlx::Error> {
        let mut result = DuplicateCheckResult::default();
        for inventory in inventories {
            let exists: bool = sqlx::query_scalar(
                "SELECT EXISTS (SELECT 1 FROM scenery_inventories WHERE id = ?)",
            )
            .bind(&inventory.id)
            .fetch_one(&self.pool)
            .await?;
            let ids = match exists {
                true => &mut result.duplicate_ids,
                false => &mut result.new_ids,
            };
            ids.push(inventory.id.clone());
        }
        Ok(result)
    }

    /// Check for publications already present, by id, by ISBN or by magazine, number and year.
    pub async fn check_publications(
        &self,
        data: &DataContainerDto,
    ) -> Result<DuplicateCheckResult, BackupError> {
        let mut result = DuplicateCheckResult::default();
        if data.publications.is_empty() {
            return Ok(result);
        }
        let mut connection = self
            .pool
            .acquire()
            .await
            .map_err(|e| BackupError::DatabaseError(e.to_string()))?;
        let local_ids = local_publication_ids(&mut connection, data).await?;
        for publication in &data.publications {
            let ids = match local_ids.contains_key(publication.id.as_str()) {
                true => &mut result.duplicate_ids,
                false => &mut result.new_ids,
            };
            ids.push(publication.id.clone());
        }
        Ok(result)
    }

    /// Check for duplicate track inventories by id.
    pub async fn check_track_inventories(
        &self,
        inventories: &[TrackInventoryRecord],
    ) -> Result<DuplicateCheckResult, sqlx::Error> {
        if inventories.is_empty() {
            return Ok(DuplicateCheckResult::default());
        }

        let ids: Vec<String> = inventories.iter().map(|inv| inv.id.clone()).collect();

        let query = format!(
            "SELECT id FROM track_inventories WHERE id IN ({})",
            ids.iter().map(|_| "?").collect::<Vec<_>>().join(", ")
        );

        let mut query_builder = sqlx::query_scalar::<_, String>(sqlx::AssertSqlSafe(query));
        for id in &ids {
            query_builder = query_builder.bind(id);
        }

        let existing_ids: HashSet<String> = query_builder
            .fetch_all(&self.pool)
            .await?
            .into_iter()
            .collect();

        let mut duplicate_ids = Vec::new();
        let mut new_ids = Vec::new();

        for inv in inventories {
            if existing_ids.contains(&inv.id) {
                duplicate_ids.push(inv.id.clone());
            } else {
                new_ids.push(inv.id.clone());
            }
        }

        Ok(DuplicateCheckResult {
            duplicate_ids,
            new_ids,
        })
    }

    /// Check for formation categories already present, by id or by name (case-sensitive).
    pub async fn check_formation_categories(
        &self,
        categories: &[FormationCategoryRecord],
    ) -> Result<DuplicateCheckResult, sqlx::Error> {
        let mut result = DuplicateCheckResult::default();
        for category in categories {
            let exists: bool = sqlx::query_scalar(
                "SELECT EXISTS (SELECT 1 FROM formation_categories WHERE id = ?1 OR name = ?2)",
            )
            .bind(&category.id)
            .bind(&category.name)
            .fetch_one(&self.pool)
            .await?;
            let ids = match exists {
                true => &mut result.duplicate_ids,
                false => &mut result.new_ids,
            };
            ids.push(category.id.clone());
        }
        Ok(result)
    }

    /// Check for duplicate train formations by name.
    pub async fn check_train_formations(
        &self,
        formations: &[TrainFormationRecord],
    ) -> Result<DuplicateCheckResult, sqlx::Error> {
        if formations.is_empty() {
            return Ok(DuplicateCheckResult::default());
        }

        let names: Vec<String> = formations.iter().map(|f| f.name.clone()).collect();

        let query = format!(
            "SELECT name FROM train_formations WHERE name IN ({})",
            names.iter().map(|_| "?").collect::<Vec<_>>().join(", ")
        );

        let mut query_builder = sqlx::query_scalar::<_, String>(sqlx::AssertSqlSafe(query));
        for name in &names {
            query_builder = query_builder.bind(name);
        }

        let existing_names: HashSet<String> = query_builder
            .fetch_all(&self.pool)
            .await?
            .into_iter()
            .collect();

        let mut duplicate_ids = Vec::new();
        let mut new_ids = Vec::new();

        for formation in formations {
            if existing_names.contains(&formation.name) {
                duplicate_ids.push(formation.id.clone());
            } else {
                new_ids.push(formation.id.clone());
            }
        }

        Ok(DuplicateCheckResult {
            duplicate_ids,
            new_ids,
        })
    }

    /// Check for duplicate wishlists by name (case-sensitive).
    pub async fn check_wishlists(
        &self,
        wishlists: &[WishlistRecord],
    ) -> Result<DuplicateCheckResult, sqlx::Error> {
        if wishlists.is_empty() {
            return Ok(DuplicateCheckResult::default());
        }

        let names: Vec<String> = wishlists.iter().map(|w| w.name.clone()).collect();

        let query = format!(
            "SELECT name FROM wishlists WHERE name IN ({})",
            names.iter().map(|_| "?").collect::<Vec<_>>().join(", ")
        );

        let mut query_builder = sqlx::query_scalar::<_, String>(sqlx::AssertSqlSafe(query));
        for name in &names {
            query_builder = query_builder.bind(name);
        }

        let existing_names: HashSet<String> = query_builder
            .fetch_all(&self.pool)
            .await?
            .into_iter()
            .collect();

        let mut duplicate_ids = Vec::new();
        let mut new_ids = Vec::new();

        for wishlist in wishlists {
            if existing_names.contains(&wishlist.name) {
                duplicate_ids.push(wishlist.id.clone());
            } else {
                new_ids.push(wishlist.id.clone());
            }
        }

        Ok(DuplicateCheckResult {
            duplicate_ids,
            new_ids,
        })
    }

    /// Check for duplicate prototypes by id, or by company, class, sub-series and category.
    pub async fn check_prototypes(
        &self,
        prototypes: &[PrototypeRecord],
    ) -> Result<DuplicateCheckResult, sqlx::Error> {
        let keys = prototypes.iter().map(|prototype| {
            let key = [
                prototype.railway_company_id.as_str(),
                prototype.series_code.as_str(),
                prototype.variant_code.as_deref().unwrap_or_default(),
                prototype.specification_type.as_str(),
            ]
            .join("|");
            (prototype.id.as_str(), key)
        });
        let query = "SELECT id, railway_company_id || '|' || series_code || '|' || \
                     COALESCE(variant_code, '') || '|' || specification_type FROM prototypes";
        self.check_by_id_or_key(query, keys).await
    }

    /// Check for duplicate liveries by id, or by company and code.
    pub async fn check_liveries(
        &self,
        liveries: &[LiveryRecord],
    ) -> Result<DuplicateCheckResult, sqlx::Error> {
        let keys = liveries.iter().map(|livery| {
            let key = format!("{}|{}", livery.railway_company_id, livery.code);
            (livery.id.as_str(), key)
        });
        let query = "SELECT id, railway_company_id || '|' || code FROM liveries";
        self.check_by_id_or_key(query, keys).await
    }

    /// The query returns the ids and keys of all the records here.
    async fn check_by_id_or_key<'a>(
        &self,
        query: &'static str,
        records: impl ExactSizeIterator<Item = (&'a str, String)>,
    ) -> Result<DuplicateCheckResult, sqlx::Error> {
        let mut result = DuplicateCheckResult::default();
        if records.len() == 0 {
            return Ok(result);
        }
        let existing: Vec<(String, String)> = sqlx::query_as(query).fetch_all(&self.pool).await?;
        let (ids, keys): (HashSet<String>, HashSet<String>) = existing.into_iter().unzip();
        for (id, key) in records {
            if ids.contains(id) || keys.contains(&key) {
                result.duplicate_ids.push(id.to_string());
            } else {
                result.new_ids.push(id.to_string());
            }
        }
        Ok(result)
    }

    /// Check for duplicate decoders by primary key (URN id).
    pub async fn check_decoders(
        &self,
        decoders: &[DecoderRecord],
    ) -> Result<DuplicateCheckResult, sqlx::Error> {
        if decoders.is_empty() {
            return Ok(DuplicateCheckResult::default());
        }

        let ids: Vec<String> = decoders.iter().map(|d| d.id.clone()).collect();

        let query = format!(
            "SELECT id FROM decoders WHERE id IN ({})",
            ids.iter().map(|_| "?").collect::<Vec<_>>().join(", ")
        );

        let mut query_builder = sqlx::query_scalar::<_, String>(sqlx::AssertSqlSafe(query));
        for id in &ids {
            query_builder = query_builder.bind(id);
        }

        let existing_ids: HashSet<String> = query_builder
            .fetch_all(&self.pool)
            .await?
            .into_iter()
            .collect();

        let mut duplicate_ids = Vec::new();
        let mut new_ids = Vec::new();

        for decoder in decoders {
            if existing_ids.contains(&decoder.id) {
                duplicate_ids.push(decoder.id.clone());
            } else {
                new_ids.push(decoder.id.clone());
            }
        }

        Ok(DuplicateCheckResult {
            duplicate_ids,
            new_ids,
        })
    }

    /// Check for duplicate decoder purchases by id.
    pub async fn check_decoder_purchases(
        &self,
        purchases: &[DecoderPurchaseRecord],
    ) -> Result<DuplicateCheckResult, sqlx::Error> {
        let mut result = DuplicateCheckResult::default();
        for purchase in purchases {
            let exists: bool =
                sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM decoder_purchases WHERE id = ?)")
                    .bind(&purchase.id)
                    .fetch_one(&self.pool)
                    .await?;
            if exists {
                result.duplicate_ids.push(purchase.id.clone());
            } else {
                result.new_ids.push(purchase.id.clone());
            }
        }
        Ok(result)
    }

    /// Check for duplicate digital roster entries by `owned_rolling_stock_id`.
    ///
    /// A vehicle has at most one roster entry, so `owned_rolling_stock_id` is the natural
    /// uniqueness key. One that is already here is never changed, even when it has no decoder:
    /// it may have been removed after the export.
    pub async fn check_digital_roster(
        &self,
        items: &[DigitalRollingStockRecord],
    ) -> Result<DuplicateCheckResult, sqlx::Error> {
        if items.is_empty() {
            return Ok(DuplicateCheckResult::default());
        }

        let owned_ids: Vec<String> = items
            .iter()
            .map(|i| i.owned_rolling_stock_id.clone())
            .collect();

        let query = format!(
            "SELECT id FROM owned_rolling_stocks \
             WHERE id IN ({})",
            owned_ids.iter().map(|_| "?").collect::<Vec<_>>().join(", ")
        );

        let mut query_builder = sqlx::query_scalar::<_, String>(sqlx::AssertSqlSafe(query));
        for oid in &owned_ids {
            query_builder = query_builder.bind(oid);
        }

        let existing_owned_ids: HashSet<String> = query_builder
            .fetch_all(&self.pool)
            .await?
            .into_iter()
            .collect();

        let mut duplicate_ids = Vec::new();
        let mut new_ids = Vec::new();

        for item in items {
            if existing_owned_ids.contains(&item.owned_rolling_stock_id) {
                duplicate_ids.push(item.id.clone());
            } else {
                new_ids.push(item.id.clone());
            }
        }

        Ok(DuplicateCheckResult {
            duplicate_ids,
            new_ids,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backup::domain::LocalizedTextRecord;
    use pretty_assertions::assert_eq;

    async fn test_pool() -> sqlx::SqlitePool {
        let pool = sqlx::SqlitePool::connect(":memory:").await.expect("pool");
        sqlx::query("PRAGMA foreign_keys = ON")
            .execute(&pool)
            .await
            .expect("enable foreign keys");
        pool
    }

    #[test]
    fn it_should_count_duplicate_check_results() {
        let result = DuplicateCheckResult {
            duplicate_ids: vec!["dup1".to_string(), "dup2".to_string()],
            new_ids: vec!["new1".to_string(), "new2".to_string(), "new3".to_string()],
        };

        assert_eq!(result.duplicate_count(), 2);
        assert_eq!(result.new_count(), 3);
        assert_eq!(result.total_count(), 5);
    }

    #[test]
    fn it_should_report_an_empty_duplicate_check_result() {
        let result = DuplicateCheckResult::default();

        assert_eq!(result.duplicate_count(), 0);
        assert_eq!(result.new_count(), 0);
        assert_eq!(result.total_count(), 0);
    }

    #[tokio::test]
    async fn it_should_accept_empty_formation_categories() {
        let pool = test_pool().await;
        sqlx::query(
            "CREATE TABLE formation_categories (id TEXT PRIMARY KEY, name TEXT NOT NULL UNIQUE, is_custom INTEGER NOT NULL DEFAULT 0)",
        )
        .execute(&pool)
        .await
        .expect("create table");
        let checker = DuplicateChecker::new(pool);
        let result = checker
            .check_formation_categories(&[])
            .await
            .expect("check");
        assert_eq!(result.total_count(), 0);
    }

    #[tokio::test]
    async fn it_should_detect_a_duplicate_train_formation_name() {
        let pool = test_pool().await;
        sqlx::query(
            "CREATE TABLE train_formations (id TEXT PRIMARY KEY, name TEXT NOT NULL UNIQUE)",
        )
        .execute(&pool)
        .await
        .expect("create table");
        sqlx::query("INSERT INTO train_formations (id, name) VALUES ('existing-id', 'Express')")
            .execute(&pool)
            .await
            .expect("insert");

        let checker = DuplicateChecker::new(pool);
        let formations = vec![
            TrainFormationRecord {
                id: "existing-id".to_string(),
                name: "Express".to_string(),
                ..Default::default()
            },
            TrainFormationRecord {
                id: "new-id".to_string(),
                name: "Local".to_string(),
                ..Default::default()
            },
        ];

        let result = checker
            .check_train_formations(&formations)
            .await
            .expect("check");

        assert_eq!(result.duplicate_count(), 1);
        assert_eq!(result.new_count(), 1);
        assert!(result.duplicate_ids.contains(&"existing-id".to_string()));
        assert!(result.new_ids.contains(&"new-id".to_string()));
    }

    #[tokio::test]
    async fn it_should_detect_a_duplicate_wishlist_name() {
        let pool = test_pool().await;
        sqlx::query(
            "CREATE TABLE wishlists (id TEXT PRIMARY KEY, name TEXT NOT NULL UNIQUE, \
             notes TEXT, is_default INTEGER NOT NULL DEFAULT 0, version INTEGER NOT NULL DEFAULT 0, \
             created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP, updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP)",
        )
        .execute(&pool)
        .await
        .expect("create table");
        sqlx::query("INSERT INTO wishlists (id, name) VALUES ('w1', 'My Wishlist')")
            .execute(&pool)
            .await
            .expect("insert");

        let checker = DuplicateChecker::new(pool);
        let wishlists = vec![
            WishlistRecord {
                id: "w1".to_string(),
                name: "My Wishlist".to_string(),
                ..Default::default()
            },
            WishlistRecord {
                id: "w2".to_string(),
                name: "New Wishlist".to_string(),
                ..Default::default()
            },
        ];

        let result = checker.check_wishlists(&wishlists).await.expect("check");

        assert_eq!(result.duplicate_count(), 1);
        assert_eq!(result.new_count(), 1);
        assert!(result.duplicate_ids.contains(&"w1".to_string()));
        assert!(result.new_ids.contains(&"w2".to_string()));
    }

    #[tokio::test]
    async fn it_should_accept_empty_track_products() {
        let pool = test_pool().await;
        sqlx::query(
            "CREATE TABLE track_products (track_id TEXT PRIMARY KEY, product_name TEXT NOT NULL)",
        )
        .execute(&pool)
        .await
        .expect("create table");

        let checker = DuplicateChecker::new(pool);
        let result = checker.check_track_products(&[]).await.expect("check");

        assert_eq!(result.total_count(), 0);
        assert_eq!(result.duplicate_count(), 0);
        assert_eq!(result.new_count(), 0);
    }

    #[tokio::test]
    async fn it_should_detect_a_duplicate_track_id() {
        let pool = test_pool().await;
        sqlx::query(
            "CREATE TABLE track_products (track_id TEXT PRIMARY KEY, product_name TEXT NOT NULL)",
        )
        .execute(&pool)
        .await
        .expect("create table");
        sqlx::query(
            "INSERT INTO track_products (track_id, product_name) VALUES ('trn:track:r1', 'R1 Curve')",
        )
        .execute(&pool)
        .await
        .expect("insert");

        let checker = DuplicateChecker::new(pool);
        let products = vec![
            TrackProductRecord {
                track_id: "trn:track:r1".to_string(),
                manufacturer_id: "trn:manufacturer:acme".to_string(),
                product_code: "R1".to_string(),
                description: LocalizedTextRecord {
                    en: Some("R1 Curve".to_string()),
                    ..Default::default()
                },
                details: None,
                track_type: Some("CURVE".to_string()),
                track_code: Some("CODE_100".to_string()),
                with_roadbed: false,
                length: None,
                radius: Some(360),
                image: None,
            },
            TrackProductRecord {
                track_id: "trn:track:r2".to_string(),
                manufacturer_id: "trn:manufacturer:acme".to_string(),
                product_code: "R2".to_string(),
                description: LocalizedTextRecord {
                    en: Some("R2 Curve".to_string()),
                    ..Default::default()
                },
                details: None,
                track_type: Some("CURVE".to_string()),
                track_code: Some("CODE_100".to_string()),
                with_roadbed: false,
                length: None,
                radius: Some(420),
                image: None,
            },
        ];

        let result = checker
            .check_track_products(&products)
            .await
            .expect("check");

        assert_eq!(result.duplicate_count(), 1);
        assert_eq!(result.new_count(), 1);
        assert!(result.duplicate_ids.contains(&"trn:track:r1".to_string()));
        assert!(result.new_ids.contains(&"trn:track:r2".to_string()));
    }

    #[tokio::test]
    async fn it_should_accept_empty_track_inventories() {
        let pool = test_pool().await;
        sqlx::query("CREATE TABLE track_inventories (id TEXT PRIMARY KEY, name TEXT NOT NULL)")
            .execute(&pool)
            .await
            .expect("create table");

        let checker = DuplicateChecker::new(pool);
        let result = checker.check_track_inventories(&[]).await.expect("check");

        assert_eq!(result.total_count(), 0);
        assert_eq!(result.duplicate_count(), 0);
        assert_eq!(result.new_count(), 0);
    }

    #[tokio::test]
    async fn it_should_detect_a_duplicate_track_inventory_id() {
        let pool = test_pool().await;
        sqlx::query("CREATE TABLE track_inventories (id TEXT PRIMARY KEY, name TEXT NOT NULL)")
            .execute(&pool)
            .await
            .expect("create table");
        sqlx::query(
            "INSERT INTO track_inventories (id, name) VALUES ('trn:track-inventory:main', 'Main Layout')",
        )
        .execute(&pool)
        .await
        .expect("insert");

        let checker = DuplicateChecker::new(pool);
        let inventories = vec![
            TrackInventoryRecord {
                id: "trn:track-inventory:main".to_string(),
                name: "Main Layout".to_string(),
                description: None,
                items: Vec::new(),
                purchases: Vec::new(),
            },
            TrackInventoryRecord {
                id: "trn:track-inventory:branch".to_string(),
                name: "Branch Layout".to_string(),
                description: None,
                items: Vec::new(),
                purchases: Vec::new(),
            },
        ];

        let result = checker
            .check_track_inventories(&inventories)
            .await
            .expect("check");

        assert_eq!(result.duplicate_count(), 1);
        assert_eq!(result.new_count(), 1);
        assert!(
            result
                .duplicate_ids
                .contains(&"trn:track-inventory:main".to_string())
        );
        assert!(
            result
                .new_ids
                .contains(&"trn:track-inventory:branch".to_string())
        );
    }

    #[tokio::test]
    async fn it_should_use_a_composite_key_for_prototypes() {
        let pool = test_pool().await;
        sqlx::query(
            "CREATE TABLE prototypes (id TEXT PRIMARY KEY, railway_company_id TEXT NOT NULL, series_code TEXT NOT NULL, variant_code TEXT, specification_type TEXT NOT NULL, is_custom INTEGER NOT NULL DEFAULT 0)",
        )
        .execute(&pool)
        .await
        .expect("create table");
        sqlx::query(
            "INSERT INTO prototypes (id, railway_company_id, series_code, specification_type, is_custom) VALUES ('p1', 'rc1', 'BR 01', 'LOCOMOTIVE', 0)",
        )
        .execute(&pool)
        .await
        .expect("insert");

        let checker = DuplicateChecker::new(pool);
        let prototypes = vec![
            PrototypeRecord {
                id: "p1".to_string(),
                railway_company_id: "rc1".to_string(),
                series_code: "BR 01".to_string(),
                specification_type: "LOCOMOTIVE".to_string(),
                ..Default::default()
            },
            PrototypeRecord {
                id: "p2".to_string(),
                railway_company_id: "rc1".to_string(),
                series_code: "BR 50".to_string(),
                specification_type: "LOCOMOTIVE".to_string(),
                ..Default::default()
            },
            PrototypeRecord {
                id: "p3".to_string(),
                railway_company_id: "rc1".to_string(),
                series_code: "BR 01".to_string(),
                variant_code: Some("10".to_string()),
                specification_type: "LOCOMOTIVE".to_string(),
                ..Default::default()
            },
        ];

        let result = checker.check_prototypes(&prototypes).await.expect("check");

        assert_eq!(result.duplicate_count(), 1);
        assert_eq!(result.new_count(), 2);
        assert!(result.duplicate_ids.contains(&"p1".to_string()));
        assert!(result.new_ids.contains(&"p2".to_string()));
    }

    #[tokio::test]
    async fn it_should_accept_empty_decoders() {
        let pool = test_pool().await;
        sqlx::query(
            "CREATE TABLE decoders (id TEXT PRIMARY KEY, manufacturer_id TEXT NOT NULL, \
             product_code TEXT, decoder_type TEXT NOT NULL, protocol TEXT NOT NULL, \
             decoder_interface TEXT NOT NULL)",
        )
        .execute(&pool)
        .await
        .expect("create table");
        let checker = DuplicateChecker::new(pool);
        let result = checker.check_decoders(&[]).await.expect("check");
        assert_eq!(result.total_count(), 0);
    }

    #[tokio::test]
    async fn it_should_detect_a_duplicate_decoder_id() {
        let pool = test_pool().await;
        sqlx::query(
            "CREATE TABLE decoders (id TEXT PRIMARY KEY, manufacturer_id TEXT NOT NULL, \
             product_code TEXT, decoder_type TEXT NOT NULL, protocol TEXT NOT NULL, \
             decoder_interface TEXT NOT NULL)",
        )
        .execute(&pool)
        .await
        .expect("create table");
        sqlx::query(
            "INSERT INTO decoders (id, manufacturer_id, product_code, decoder_type, protocol, decoder_interface) \
             VALUES ('trn:decoder:marklin:d100', 'marklin', 'D-100', 'PLAIN', 'DCC', 'NEM651')",
        )
        .execute(&pool)
        .await
        .expect("insert");

        let checker = DuplicateChecker::new(pool);
        let decoders = vec![
            DecoderRecord {
                id: "trn:decoder:marklin:d100".to_string(),
                manufacturer_id: "marklin".to_string(),
                product_code: "D-100".to_string(),
                decoder_type: "PLAIN".to_string(),
                protocol: "DCC".to_string(),
                decoder_interface: "NEM651".to_string(),
            },
            DecoderRecord {
                id: "trn:decoder:marklin:d200".to_string(),
                manufacturer_id: "marklin".to_string(),
                product_code: "D-200".to_string(),
                decoder_type: "SOUND".to_string(),
                protocol: "DCC".to_string(),
                decoder_interface: "NEM651".to_string(),
            },
        ];

        let result = checker.check_decoders(&decoders).await.expect("check");

        assert_eq!(result.duplicate_count(), 1);
        assert_eq!(result.new_count(), 1);
        assert!(
            result
                .duplicate_ids
                .contains(&"trn:decoder:marklin:d100".to_string())
        );
        assert!(
            result
                .new_ids
                .contains(&"trn:decoder:marklin:d200".to_string())
        );
    }

    #[tokio::test]
    async fn it_should_accept_an_empty_digital_roster() {
        let pool = test_pool().await;
        sqlx::query(
            "CREATE TABLE digital_rolling_stocks (id TEXT PRIMARY KEY, \
             owned_rolling_stock_id TEXT NOT NULL, dcc_address INTEGER NOT NULL, \
             installed_decoder_id TEXT)",
        )
        .execute(&pool)
        .await
        .expect("create table");
        let checker = DuplicateChecker::new(pool);
        let result = checker.check_digital_roster(&[]).await.expect("check");
        assert_eq!(result.total_count(), 0);
    }

    #[tokio::test]
    async fn it_should_detect_a_duplicate_digital_roster_entry_by_owned_id() {
        let pool = test_pool().await;
        sqlx::query(
            "CREATE TABLE owned_rolling_stocks (id TEXT PRIMARY KEY, dcc_address INTEGER, installed_decoder_id TEXT)",
        )
        .execute(&pool)
        .await
        .expect("create table");
        sqlx::query("INSERT INTO owned_rolling_stocks (id, dcc_address) VALUES ('ors-abc', 3)")
            .execute(&pool)
            .await
            .expect("insert");

        let checker = DuplicateChecker::new(pool);
        let items = vec![
            DigitalRollingStockRecord {
                id: "drs-1".to_string(),
                owned_rolling_stock_id: "ors-abc".to_string(),
                dcc_address: 3,
                decoder_id: None,
                decoder_from_stock: false,
            },
            DigitalRollingStockRecord {
                id: "drs-2".to_string(),
                owned_rolling_stock_id: "ors-xyz".to_string(),
                dcc_address: 7,
                decoder_id: None,
                decoder_from_stock: false,
            },
        ];

        let result = checker.check_digital_roster(&items).await.expect("check");

        assert_eq!(result.duplicate_count(), 1);
        assert_eq!(result.new_count(), 1);
        assert!(result.duplicate_ids.contains(&"drs-1".to_string()));
        assert!(result.new_ids.contains(&"drs-2".to_string()));
    }
}
