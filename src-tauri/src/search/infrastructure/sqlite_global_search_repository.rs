use async_trait::async_trait;
use sqlx::SqliteConnection;
use std::collections::HashMap;

use crate::catalog::domain::railway_model::RailwayModelId;
use crate::core::domain::Language;
use crate::core::domain::domain_error::DomainError;
use crate::core::infrastructure::unit_of_work::SqliteUnitOfWork;
use crate::search::domain::global_search_result::{GlobalSearchResult, SearchSource};
use crate::search::domain::repository::{GlobalSearchRepository, GlobalSearchUowExt};

/// SQLite implementation of [`GlobalSearchRepository`].
///
/// Executes FTS5 queries against `railway_model_search_idx` and joins the
/// results with `collection_items` and `wishlist_items` to attach source context.
pub struct SqliteGlobalSearchRepository<'conn> {
    executor: &'conn mut SqliteConnection,
}

impl<'conn> SqliteGlobalSearchRepository<'conn> {
    /// Create a new repository bound to the given database connection/executor.
    pub fn new(executor: &'conn mut SqliteConnection) -> Self {
        Self { executor }
    }
}

/// Rebuild the FTS5 search index for a single railway model.
///
/// Runs within the **same transaction** as the caller — no new transaction is started.
/// There is one row for each language of the application, whatever the languages the model is
/// described in: the names of prototypes and liveries are translated anyway. A missing
/// text falls back to English, and then to any other language.
///
/// # Arguments
/// * `model_id` - The string ID of the railway model to rebuild (e.g. a ULID/UUID string).
/// * `executor` - The active database connection / transaction executor.
pub async fn rebuild_search_index(
    model_id: &str,
    executor: &mut SqliteConnection,
) -> Result<(), DomainError> {
    // Step 1: Remove all existing FTS5 rows for this model.
    sqlx::query("DELETE FROM railway_model_search_idx WHERE railway_model_id = ?1")
        .bind(model_id)
        .execute(&mut *executor)
        .await
        .map_err(DomainError::from)?;

    // Step 2: Re-insert one row per language.
    sqlx::query(
        r#"
        INSERT INTO railway_model_search_idx (
            railway_model_id,
            language_code,
            description,
            details,
            manufacturer_name,
            rolling_stocks_text
        )
        WITH lang (code) AS (VALUES ('en'), ('it'), ('de'), ('fr'))
        SELECT
            rm.id,
            lang.code,
            COALESCE(t_description.description, ''),
            COALESCE(t_details.details, ''),
            COALESCE(m.name, ''),
            COALESCE(
                (
                    SELECT group_concat(search_text, ' ')
                    FROM (
                        SELECT concat_ws(' ', d.road_number, d.series_code, d.series_label,
                                         d.friendly_name, d.livery, d.depot) AS search_text
                        FROM rolling_stock_details d
                        WHERE d.railway_model_id = ?1 AND d.language_code = lang.code
                        ORDER BY d.rolling_stock_id
                    )
                ),
                ''
            )
        FROM railway_models rm
        JOIN manufacturers m ON m.id = rm.manufacturer_id
        CROSS JOIN lang
        LEFT JOIN railway_model_translations AS t_description
            ON t_description.railway_model_id = rm.id AND t_description.language_code = (
                SELECT language_code FROM railway_model_translations
                WHERE railway_model_id = rm.id AND TRIM(COALESCE(description, '')) <> ''
                ORDER BY language_code <> lang.code, language_code <> 'en', language_code
                LIMIT 1
            )
        LEFT JOIN railway_model_translations AS t_details
            ON t_details.railway_model_id = rm.id AND t_details.language_code = (
                SELECT language_code FROM railway_model_translations
                WHERE railway_model_id = rm.id AND TRIM(COALESCE(details, '')) <> ''
                ORDER BY language_code <> lang.code, language_code <> 'en', language_code
                LIMIT 1
            )
        WHERE rm.id = ?1
        "#,
    )
    .bind(model_id)
    .execute(&mut *executor)
    .await
    .map_err(DomainError::from)?;

    Ok(())
}

/// Remove all FTS5 rows for a railway model within the caller's transaction.
pub async fn remove_search_index(
    model_id: &str,
    executor: &mut SqliteConnection,
) -> Result<(), DomainError> {
    sqlx::query("DELETE FROM railway_model_search_idx WHERE railway_model_id = ?1")
        .bind(model_id)
        .execute(&mut *executor)
        .await
        .map_err(DomainError::from)?;

    Ok(())
}

/// Row type used internally to map the FTS5 search query results.
#[derive(Debug, sqlx::FromRow)]
struct SearchResultRow {
    railway_model_id: String,
    item_id: String,
    wishlist_id: Option<String>,
    display_name: Option<String>,
    manufacturer_name: String,
}

#[derive(Debug, sqlx::FromRow)]
struct MatchedModelRow {
    railway_model_id: String,
    rank: f64,
}

#[async_trait]
impl<'conn> GlobalSearchRepository for SqliteGlobalSearchRepository<'conn> {
    async fn search(
        &mut self,
        query: &str,
        lang: Language,
    ) -> Result<Vec<GlobalSearchResult>, DomainError> {
        let matched_rows = sqlx::query_as::<_, MatchedModelRow>(
            r#"
            SELECT
                si.railway_model_id,
                bm25(railway_model_search_idx) AS rank
            FROM railway_model_search_idx si
            WHERE railway_model_search_idx MATCH ?1
              AND si.language_code IN (?2, 'en')
            "#,
        )
        .bind(query)
        .bind(lang.to_string())
        .fetch_all(&mut *self.executor)
        .await
        .map_err(DomainError::from)?;

        let mut ranks: HashMap<String, f64> = HashMap::new();
        for row in matched_rows {
            ranks
                .entry(row.railway_model_id)
                .and_modify(|rank| {
                    if row.rank < *rank {
                        *rank = row.rank;
                    }
                })
                .or_insert(row.rank);
        }

        if ranks.is_empty() {
            return Ok(Vec::new());
        }

        let model_ids = ranks.keys().cloned().collect::<Vec<_>>();
        let model_ids_json = serde_json::to_string(&model_ids)
            .map_err(|error| DomainError::infrastructure(error.to_string()))?;

        let collection_sql = r#"
            SELECT
                ci.railway_model_id,
                ci.id AS item_id,
                NULL AS wishlist_id,
                COALESCE(
                    (SELECT description
                     FROM railway_model_translations
                     WHERE railway_model_id = ci.railway_model_id
                       AND language_code = ?2
                     LIMIT 1),
                    (SELECT description
                     FROM railway_model_translations
                     WHERE railway_model_id = ci.railway_model_id
                       AND language_code = 'en'
                     LIMIT 1),
                    (SELECT description
                     FROM railway_model_translations
                     WHERE railway_model_id = ci.railway_model_id
                       AND TRIM(COALESCE(description, '')) <> ''
                     ORDER BY language_code
                     LIMIT 1),
                    ''
                ) AS display_name,
                m.name AS manufacturer_name
            FROM collection_items ci
            JOIN railway_models rm ON rm.id = ci.railway_model_id
            JOIN manufacturers m ON m.id = rm.manufacturer_id
            WHERE ci.removed_date IS NULL
              AND ci.railway_model_id IN (SELECT value FROM json_each(?1))
        "#;
        let collection_rows = sqlx::query_as::<_, SearchResultRow>(collection_sql)
            .bind(&model_ids_json)
            .bind(lang.to_string())
            .fetch_all(&mut *self.executor)
            .await
            .map_err(DomainError::from)?;

        let wishlist_sql = r#"
            SELECT
                wi.railway_model_id,
                wi.id AS item_id,
                wi.wishlist_id AS wishlist_id,
                COALESCE(
                    (SELECT description
                     FROM railway_model_translations
                     WHERE railway_model_id = wi.railway_model_id
                       AND language_code = ?2
                     LIMIT 1),
                    (SELECT description
                     FROM railway_model_translations
                     WHERE railway_model_id = wi.railway_model_id
                       AND language_code = 'en'
                     LIMIT 1),
                    (SELECT description
                     FROM railway_model_translations
                     WHERE railway_model_id = wi.railway_model_id
                       AND TRIM(COALESCE(description, '')) <> ''
                     ORDER BY language_code
                     LIMIT 1),
                    ''
                ) AS display_name,
                m.name AS manufacturer_name
            FROM wishlist_items wi
            JOIN railway_models rm ON rm.id = wi.railway_model_id
            JOIN manufacturers m ON m.id = rm.manufacturer_id
            WHERE wi.removed_date IS NULL
              AND wi.railway_model_id IN (SELECT value FROM json_each(?1))
        "#;
        let wishlist_rows = sqlx::query_as::<_, SearchResultRow>(wishlist_sql)
            .bind(&model_ids_json)
            .bind(lang.to_string())
            .fetch_all(&mut *self.executor)
            .await
            .map_err(DomainError::from)?;

        let mut ranked_results = Vec::with_capacity(collection_rows.len() + wishlist_rows.len());
        for row in collection_rows.into_iter().chain(wishlist_rows) {
            let railway_model_id = RailwayModelId::try_from(row.railway_model_id.as_str())
                .map_err(|e| DomainError::validation(format!("invalid railway model id: {e}")))?;
            let rank = ranks
                .get(row.railway_model_id.as_str())
                .copied()
                .unwrap_or(f64::INFINITY);
            let source = if row.wishlist_id.is_some() {
                SearchSource::Wishlist
            } else {
                SearchSource::Collection
            };

            ranked_results.push((
                rank,
                GlobalSearchResult {
                    railway_model_id,
                    source,
                    item_id: row.item_id,
                    parent_id: row.wishlist_id,
                    display_name: row.display_name.unwrap_or_default(),
                    manufacturer_name: row.manufacturer_name,
                },
            ));
        }

        ranked_results.sort_by(|(left_rank, left), (right_rank, right)| {
            left_rank
                .total_cmp(right_rank)
                .then_with(|| {
                    left.railway_model_id
                        .to_string()
                        .cmp(&right.railway_model_id.to_string())
                })
                .then_with(|| left.item_id.cmp(&right.item_id))
        });
        let mut results = ranked_results
            .into_iter()
            .take(50)
            .map(|(_, result)| result)
            .collect::<Vec<_>>();
        results.shrink_to_fit();

        Ok(results)
    }
}

impl GlobalSearchUowExt for SqliteUnitOfWork {
    fn global_search_repo(&mut self) -> Box<dyn GlobalSearchRepository + '_> {
        Box::new(SqliteGlobalSearchRepository::new(&mut self.tx))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::SqlitePool;

    use crate::core::infrastructure::unit_of_work::SqliteUnitOfWork;
    use crate::search::domain::repository::GlobalSearchUowExt;

    // Helper to insert a manufacturer, railway_model, translation, collection and wishlist
    async fn seed_test_data(pool: &SqlitePool, model_id: &str, manufacturer_id: &str) {
        let mut conn = pool.acquire().await.unwrap();

        // Insert manufacturer
        sqlx::query(
            "INSERT INTO manufacturers (id, name, status, created_at, updated_at, version) \
             VALUES (?1, ?2, 'ACTIVE', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, 1)",
        )
        .bind(manufacturer_id)
        .bind("Test Brand")
        .execute(&mut *conn)
        .await
        .unwrap();

        // Insert railway model
        sqlx::query(
            "INSERT INTO railway_models (id, manufacturer_id, product_code, power_method, scale, \
             epoch, category, created_at, updated_at, version) \
             VALUES (?1, ?2, 'TEST-001', 'DC', 'H0', 'VI', 'LOCOMOTIVES', \
             CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, 1)",
        )
        .bind(model_id)
        .bind(manufacturer_id)
        .execute(&mut *conn)
        .await
        .unwrap();

        // Insert translation
        sqlx::query(
            "INSERT INTO railway_model_translations (railway_model_id, language_code, description, details) \
             VALUES (?1, 'en', 'Test locomotive description', 'Some details')",
        )
        .bind(model_id)
        .execute(&mut *conn)
        .await
        .unwrap();
    }

    async fn seed_rolling_stock(pool: &SqlitePool, rs_id: &str, model_id: &str, road_number: &str) {
        let mut conn = pool.acquire().await.unwrap();

        // Ensure railway company exists
        sqlx::query(
            "INSERT OR IGNORE INTO railway_companies (id, name, status, created_at, updated_at) \
             VALUES ('trn:railway-company:trenitalia', 'Trenitalia', 'ACTIVE', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)",
        )
        .execute(&mut *conn)
        .await
        .unwrap();

        sqlx::query(
            "INSERT OR IGNORE INTO prototypes (id, railway_company_id, series_code, specification_type) \
             VALUES ('trn:prototype:trenitalia-e636', 'trn:railway-company:trenitalia', 'E636', 'LOCOMOTIVE')",
        )
        .execute(&mut *conn)
        .await
        .unwrap();

        sqlx::query(
            "INSERT INTO rolling_stocks (id, railway_model_id, prototype_id, road_number) \
             VALUES (?1, ?2, 'trn:prototype:trenitalia-e636', ?3)",
        )
        .bind(rs_id)
        .bind(model_id)
        .bind(road_number)
        .execute(&mut *conn)
        .await
        .unwrap();
    }

    async fn seed_collection(pool: &SqlitePool, item_id: &str, model_id: &str) {
        let collection_id = "trn:collection:1";
        let mut conn = pool.acquire().await.unwrap();

        // Ensure collection exists
        sqlx::query("INSERT OR IGNORE INTO collections (id, name) VALUES (?1, 'My Collection')")
            .bind(collection_id)
            .execute(&mut *conn)
            .await
            .unwrap();

        sqlx::query(
            "INSERT INTO collection_items (id, collection_id, railway_model_id, added_date) \
             VALUES (?1, ?2, ?3, '2024-01-01')",
        )
        .bind(item_id)
        .bind(collection_id)
        .bind(model_id)
        .execute(&mut *conn)
        .await
        .unwrap();
    }

    async fn seed_wishlist_and_item(
        pool: &SqlitePool,
        wishlist_id: &str,
        item_id: &str,
        model_id: &str,
    ) {
        let mut conn = pool.acquire().await.unwrap();
        sqlx::query(
            "INSERT INTO wishlists (id, name, is_default, version, created_at, updated_at) \
             VALUES (?1, 'My Wishlist', 0, 1, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)",
        )
        .bind(wishlist_id)
        .execute(&mut *conn)
        .await
        .unwrap();

        sqlx::query(
            "INSERT INTO wishlist_items (id, wishlist_id, railway_model_id, priority, status, \
             added_date) \
             VALUES (?1, ?2, ?3, 'NORMAL', 'WANTED', '2024-01-01')",
        )
        .bind(item_id)
        .bind(wishlist_id)
        .bind(model_id)
        .execute(&mut *conn)
        .await
        .unwrap();
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_match_by_description(pool: SqlitePool) {
        let model_id = "trn:railway-model:testbrand:desc-001";
        let manufacturer_id = "trn:manufacturer:testbrand";

        seed_test_data(&pool, model_id, manufacturer_id).await;
        seed_collection(&pool, "col-item-desc-001", model_id).await;

        // Rebuild FTS5 index
        let mut conn = pool.acquire().await.unwrap();
        rebuild_search_index(model_id, &mut conn).await.unwrap();
        drop(conn);

        let mut uow = SqliteUnitOfWork::new(&pool).await.unwrap();
        let mut repo = uow.global_search_repo();
        let results = repo
            .search("\"Test locomotive\"*", Language::English)
            .await
            .unwrap();

        assert!(!results.is_empty(), "should find at least one result");
        let found = results.iter().any(|r| r.source == SearchSource::Collection);
        assert!(found, "should find a collection result");
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_match_by_manufacturer_name(pool: SqlitePool) {
        let model_id = "trn:railway-model:searchbrand:mfr-001";
        let manufacturer_id = "trn:manufacturer:searchbrand";

        seed_test_data(&pool, model_id, manufacturer_id).await;
        // Override manufacturer name
        let mut conn = pool.acquire().await.unwrap();
        sqlx::query("UPDATE manufacturers SET name = 'SearchBrand GmbH' WHERE id = ?1")
            .bind(manufacturer_id)
            .execute(&mut *conn)
            .await
            .unwrap();
        rebuild_search_index(model_id, &mut conn).await.unwrap();
        drop(conn);

        seed_collection(&pool, "col-item-mfr-001", model_id).await;

        let mut uow = SqliteUnitOfWork::new(&pool).await.unwrap();
        let mut repo = uow.global_search_repo();
        let results = repo
            .search("\"SearchBrand\"*", Language::English)
            .await
            .unwrap();

        assert!(
            !results.is_empty(),
            "should find result by manufacturer name"
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_empty_when_no_collection_or_wishlist_item(pool: SqlitePool) {
        let model_id = "trn:railway-model:noitem:nocol-001";
        let manufacturer_id = "trn:manufacturer:noitem";

        seed_test_data(&pool, model_id, manufacturer_id).await;
        let mut conn = pool.acquire().await.unwrap();
        rebuild_search_index(model_id, &mut conn).await.unwrap();
        drop(conn);

        let mut uow = SqliteUnitOfWork::new(&pool).await.unwrap();
        let mut repo = uow.global_search_repo();
        // Model exists in FTS5 but has no collection/wishlist entry
        let results = repo
            .search("\"Test locomotive\"*", Language::English)
            .await
            .unwrap();

        let matches_this_model = results
            .iter()
            .any(|r| r.railway_model_id.to_string() == model_id);
        assert!(
            !matches_this_model,
            "model without collection/wishlist should not appear"
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_exclude_removed_collection_items(pool: SqlitePool) {
        let model_id = "trn:railway-model:removedbrand:rmv-001";
        let manufacturer_id = "trn:manufacturer:removedbrand";

        seed_test_data(&pool, model_id, manufacturer_id).await;
        seed_collection(&pool, "col-item-rmv-001", model_id).await;

        // Mark item as removed
        let mut conn = pool.acquire().await.unwrap();
        sqlx::query("UPDATE collection_items SET removed_date = '2024-12-01' WHERE id = ?1")
            .bind("col-item-rmv-001")
            .execute(&mut *conn)
            .await
            .unwrap();
        rebuild_search_index(model_id, &mut conn).await.unwrap();
        drop(conn);

        let mut uow = SqliteUnitOfWork::new(&pool).await.unwrap();
        let mut repo = uow.global_search_repo();
        let results = repo
            .search("\"Test locomotive\"*", Language::English)
            .await
            .unwrap();

        let found_removed = results.iter().any(|r| r.item_id == "col-item-rmv-001");
        assert!(
            !found_removed,
            "removed collection items should not appear in results"
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_emit_two_results_when_in_both_collection_and_wishlist(pool: SqlitePool) {
        let model_id = "trn:railway-model:bothbrand:both-001";
        let manufacturer_id = "trn:manufacturer:bothbrand";

        seed_test_data(&pool, model_id, manufacturer_id).await;
        seed_collection(&pool, "col-item-both-001", model_id).await;
        seed_wishlist_and_item(&pool, "wishlist-both-001", "wi-item-both-001", model_id).await;

        let mut conn = pool.acquire().await.unwrap();
        rebuild_search_index(model_id, &mut conn).await.unwrap();
        drop(conn);

        let mut uow = SqliteUnitOfWork::new(&pool).await.unwrap();
        let mut repo = uow.global_search_repo();
        let results = repo
            .search("\"Test locomotive\"*", Language::English)
            .await
            .unwrap();

        let col = results.iter().any(|r| r.source == SearchSource::Collection);
        let wl = results.iter().any(|r| r.source == SearchSource::Wishlist);
        assert!(col, "should have a Collection result");
        assert!(wl, "should have a Wishlist result");
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_match_by_road_number(pool: SqlitePool) {
        let model_id = "trn:railway-model:trenibrand:road-001";
        let manufacturer_id = "trn:manufacturer:trenibrand";

        seed_test_data(&pool, model_id, manufacturer_id).await;
        seed_rolling_stock(&pool, "rs-road-001", model_id, "E636.005").await;
        seed_collection(&pool, "col-item-road-001", model_id).await;

        let mut conn = pool.acquire().await.unwrap();
        rebuild_search_index(model_id, &mut conn).await.unwrap();
        drop(conn);

        let mut uow = SqliteUnitOfWork::new(&pool).await.unwrap();
        let mut repo = uow.global_search_repo();
        let results = repo.search("\"E636\"*", Language::English).await.unwrap();

        let found = results.iter().any(|r| r.item_id == "col-item-road-001");
        assert!(
            found,
            "should find item by road number in rolling_stocks_text"
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_one_result_per_collection_and_wishlist_item(pool: SqlitePool) {
        let model_id = "trn:railway-model:mixed:mixed-001";
        let manufacturer_id = "trn:manufacturer:mixed";

        seed_test_data(&pool, model_id, manufacturer_id).await;
        for index in 1..=2 {
            seed_collection(&pool, &format!("mixed-collection-{index}"), model_id).await;
        }
        for index in 1..=3 {
            let wishlist_id = format!("mixed-wishlist-{index}");
            let item_id = format!("mixed-wishlist-item-{index}");
            seed_wishlist_and_item(&pool, &wishlist_id, &item_id, model_id).await;
        }

        let mut conn = pool.acquire().await.unwrap();
        rebuild_search_index(model_id, &mut conn).await.unwrap();
        drop(conn);

        let mut uow = SqliteUnitOfWork::new(&pool).await.unwrap();
        let mut repo = uow.global_search_repo();
        let results = repo
            .search("\"Test locomotive\"*", Language::English)
            .await
            .unwrap();

        assert_eq!(results.len(), 5);
        assert_eq!(
            results
                .iter()
                .filter(|result| result.source == SearchSource::Collection)
                .count(),
            2
        );
        assert_eq!(
            results
                .iter()
                .filter(|result| result.source == SearchSource::Wishlist)
                .count(),
            3
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_exclude_removed_wishlist_items(pool: SqlitePool) {
        let model_id = "trn:railway-model:removedwishlist:removed-001";
        let manufacturer_id = "trn:manufacturer:removedwishlist";

        seed_test_data(&pool, model_id, manufacturer_id).await;
        seed_wishlist_and_item(&pool, "removed-wishlist", "removed-wishlist-item", model_id).await;

        let mut conn = pool.acquire().await.unwrap();
        sqlx::query("UPDATE wishlist_items SET removed_date = '2024-12-01' WHERE id = ?1")
            .bind("removed-wishlist-item")
            .execute(&mut *conn)
            .await
            .unwrap();
        rebuild_search_index(model_id, &mut conn).await.unwrap();
        drop(conn);

        let mut uow = SqliteUnitOfWork::new(&pool).await.unwrap();
        let mut repo = uow.global_search_repo();
        let results = repo
            .search("\"Test locomotive\"*", Language::English)
            .await
            .unwrap();

        assert!(
            results
                .iter()
                .all(|result| result.item_id != "removed-wishlist-item")
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_match_livery_and_nickname_in_the_selected_language(pool: SqlitePool) {
        let model_id = "trn:railway-model:trenibrand:livery-001";
        seed_test_data(&pool, model_id, "trn:manufacturer:trenibrand").await;
        seed_rolling_stock(&pool, "rs-livery", model_id, "E636.005").await;
        seed_collection(&pool, "col-item-livery", model_id).await;
        let mut conn = pool.acquire().await.unwrap();
        sqlx::raw_sql(
            "INSERT INTO liveries (id, railway_company_id, code) \
             VALUES ('livery', 'trn:railway-company:trenitalia', 'CASTANO'); \
             INSERT INTO livery_translations (livery_id, language_code, name) VALUES \
               ('livery', 'en', 'Brown'), ('livery', 'it', 'Castano'), ('livery', 'de', 'Braun'); \
             UPDATE rolling_stocks SET livery_id = 'livery'; \
             INSERT INTO prototype_translations (prototype_id, language_code, friendly_name) \
             VALUES ('trn:prototype:trenitalia-e636', 'de', 'Lastesel');",
        )
        .execute(&mut *conn)
        .await
        .unwrap();
        rebuild_search_index(model_id, &mut conn).await.unwrap();
        drop(conn);

        let mut uow = SqliteUnitOfWork::new(&pool).await.unwrap();
        for (text, language, found) in [
            ("Castano", Language::Italian, 1),
            ("Braun", Language::German, 1),
            ("Lastesel", Language::German, 1),
            ("Brown", Language::French, 1),
            ("Braun", Language::Italian, 0),
        ] {
            let mut repo = uow.global_search_repo();
            let results = repo
                .search(&format!("\"{text}\"*"), language)
                .await
                .unwrap();
            assert_eq!(results.len(), found, "{text} in {language}");
        }
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_search_english_when_italian_translation_is_missing(pool: SqlitePool) {
        let model_id = "trn:railway-model:fallback:fallback-001";
        let manufacturer_id = "trn:manufacturer:fallback";

        seed_test_data(&pool, model_id, manufacturer_id).await;
        seed_collection(&pool, "fallback-collection-item", model_id).await;

        let mut conn = pool.acquire().await.unwrap();
        rebuild_search_index(model_id, &mut conn).await.unwrap();
        drop(conn);

        let mut uow = SqliteUnitOfWork::new(&pool).await.unwrap();
        let mut repo = uow.global_search_repo();
        let results = repo
            .search("\"Test locomotive\"*", Language::Italian)
            .await
            .unwrap();

        assert_eq!(results.len(), 1);
        assert_eq!(results[0].display_name, "Test locomotive description");
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_prefer_selected_translation_without_duplicate_matches(pool: SqlitePool) {
        let model_id = "trn:railway-model:bilingual:bilingual-001";
        let manufacturer_id = "trn:manufacturer:bilingual";

        seed_test_data(&pool, model_id, manufacturer_id).await;
        let mut conn = pool.acquire().await.unwrap();
        sqlx::query(
            "INSERT INTO railway_model_translations (railway_model_id, language_code, description, details) \
             VALUES (?1, 'it', 'Locomotiva di prova', 'Dettagli di prova')",
        )
        .bind(model_id)
        .execute(&mut *conn)
        .await
        .unwrap();
        rebuild_search_index(model_id, &mut conn).await.unwrap();
        seed_collection(&pool, "bilingual-collection-item", model_id).await;
        drop(conn);

        let mut uow = SqliteUnitOfWork::new(&pool).await.unwrap();
        let mut repo = uow.global_search_repo();
        let results = repo
            .search("\"locomotiva\"*", Language::Italian)
            .await
            .unwrap();

        assert_eq!(results.len(), 1);
        assert_eq!(results[0].display_name, "Locomotiva di prova");
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_limit_complete_domain_results_to_fifty(pool: SqlitePool) {
        let model_id = "trn:railway-model:limit:limit-001";
        let manufacturer_id = "trn:manufacturer:limit";

        seed_test_data(&pool, model_id, manufacturer_id).await;
        for index in 1..=55 {
            seed_collection(&pool, &format!("limit-collection-{index:02}"), model_id).await;
        }

        let mut conn = pool.acquire().await.unwrap();
        rebuild_search_index(model_id, &mut conn).await.unwrap();
        drop(conn);

        let mut uow = SqliteUnitOfWork::new(&pool).await.unwrap();
        let mut repo = uow.global_search_repo();
        let results = repo
            .search("\"Test locomotive\"*", Language::English)
            .await
            .unwrap();

        assert_eq!(results.len(), 50);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_remove_fts5_rows_when_model_is_deleted(pool: SqlitePool) {
        let model_id = "trn:railway-model:delbrand:del-001";
        let manufacturer_id = "trn:manufacturer:delbrand";

        seed_test_data(&pool, model_id, manufacturer_id).await;
        seed_collection(&pool, "col-item-del-001", model_id).await;

        let mut conn = pool.acquire().await.unwrap();
        rebuild_search_index(model_id, &mut conn).await.unwrap();

        // Simulate deletion: remove FTS5 rows before deleting the model
        sqlx::query("DELETE FROM railway_model_search_idx WHERE railway_model_id = ?1")
            .bind(model_id)
            .execute(&mut *conn)
            .await
            .unwrap();
        drop(conn);

        let mut uow = SqliteUnitOfWork::new(&pool).await.unwrap();
        let mut repo = uow.global_search_repo();
        let results = repo
            .search("\"Test locomotive\"*", Language::English)
            .await
            .unwrap();

        let found = results
            .iter()
            .any(|r| r.railway_model_id.to_string() == model_id);
        assert!(!found, "deleted model should not appear in search results");
    }
}
