use async_trait::async_trait;
use sqlx::SqliteConnection;

use crate::catalog::domain::railway_model::RailwayModelId;
use crate::core::domain::Language;
use crate::core::domain::domain_error::DomainError;
use crate::core::infrastructure::unit_of_work::SqliteUnitOfWork;
use crate::search::domain::global_search_result::{
    GlobalSearchPage, GlobalSearchResult, SearchSource,
};
use crate::search::domain::repository::{GlobalSearchRepository, GlobalSearchUowExt};

/// SQLite implementation of [`GlobalSearchRepository`].
///
/// Executes FTS5 queries against `railway_model_search_idx` and joins the
/// results with `collection_items` and `wishlist_items` to attach source context.
///
/// Only the index row of the language asked for is searched: [`rebuild_search_index`] has already
/// put there the fallback of every missing text, so the matches are on the texts the user sees.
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
    remove_search_index(model_id, &mut *executor).await?;

    // `concat_ws` needs SQLite 3.44: sqlx bundles a later one, and the migrations use it too.
    sqlx::query(
        r#"
        INSERT INTO railway_model_search_idx (
            railway_model_id,
            language_code,
            description,
            details,
            manufacturer_name,
            product_code,
            rolling_stocks_text
        )
        WITH lang (code) AS (VALUES ('en'), ('it'), ('de'), ('fr'))
        SELECT
            rm.id,
            lang.code,
            COALESCE(t_description.description, ''),
            COALESCE(t_details.details, ''),
            COALESCE(m.name, ''),
            rm.product_code,
            COALESCE(
                (
                    SELECT group_concat(search_text, ' ')
                    FROM (
                        SELECT concat_ws(' ', d.road_number, d.series_code, d.series_label,
                                         d.friendly_name, d.livery, d.depot) AS search_text
                        FROM rolling_stock_details d
                        WHERE d.railway_model_id = rm.id AND d.language_code = lang.code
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

/// The most results on one page.
const PAGE_SIZE: i64 = 50;

/// Row type used internally to map the FTS5 search query results.
#[derive(Debug, sqlx::FromRow)]
struct SearchResultRow {
    railway_model_id: String,
    item_id: String,
    wishlist_id: Option<String>,
    display_name: String,
    manufacturer_name: String,
    product_code: String,
}

impl TryFrom<SearchResultRow> for GlobalSearchResult {
    type Error = DomainError;

    fn try_from(row: SearchResultRow) -> Result<Self, Self::Error> {
        // The user never typed this id: when it is not valid, the database is corrupted
        let railway_model_id =
            RailwayModelId::try_from(row.railway_model_id.as_str()).map_err(|e| {
                DomainError::infrastructure(format!(
                    "invalid railway model id in the database: {e}"
                ))
            })?;
        let source = if row.wishlist_id.is_some() {
            SearchSource::Wishlist
        } else {
            SearchSource::Collection
        };

        Ok(Self {
            railway_model_id,
            source,
            item_id: row.item_id,
            parent_id: row.wishlist_id,
            display_name: row.display_name,
            manufacturer_name: row.manufacturer_name,
            product_code: row.product_code,
        })
    }
}

#[async_trait]
impl<'conn> GlobalSearchRepository for SqliteGlobalSearchRepository<'conn> {
    async fn search(
        &mut self,
        query: &str,
        lang: Language,
        offset: u32,
    ) -> Result<GlobalSearchPage, DomainError> {
        // bm25() only works in a query on the FTS5 table itself, hence MATERIALIZED. The best
        // matches have the lowest score.
        let rows = sqlx::query_as::<_, SearchResultRow>(
            r#"
            WITH matches AS MATERIALIZED (
                SELECT railway_model_id, bm25(railway_model_search_idx) AS score
                FROM railway_model_search_idx
                WHERE railway_model_search_idx MATCH ?1 AND language_code = ?2
            ),
            items AS (
                SELECT railway_model_id, id AS item_id, NULL AS wishlist_id
                FROM collection_items
                WHERE removed_date IS NULL
                UNION ALL
                SELECT railway_model_id, id AS item_id, wishlist_id
                FROM wishlist_items
                WHERE removed_date IS NULL
            )
            SELECT
                rm.id AS railway_model_id,
                items.item_id,
                items.wishlist_id,
                COALESCE(
                    (SELECT description
                     FROM railway_model_translations
                     WHERE railway_model_id = rm.id AND TRIM(COALESCE(description, '')) <> ''
                     ORDER BY language_code <> ?2, language_code <> 'en', language_code
                     LIMIT 1),
                    ''
                ) AS display_name,
                m.name AS manufacturer_name,
                rm.product_code
            FROM matches
            JOIN items ON items.railway_model_id = matches.railway_model_id
            JOIN railway_models rm ON rm.id = matches.railway_model_id
            JOIN manufacturers m ON m.id = rm.manufacturer_id
            ORDER BY matches.score, rm.id, items.item_id, items.wishlist_id
            LIMIT ?3 OFFSET ?4
            "#,
        )
        .bind(query)
        .bind(lang.to_string())
        .bind(PAGE_SIZE)
        .bind(offset)
        .fetch_all(&mut *self.executor)
        .await
        .map_err(DomainError::from)?;

        // Not a window function over the page, which has no rows after the last one
        let total: u32 = sqlx::query_scalar(
            r#"
            WITH matches AS MATERIALIZED (
                SELECT railway_model_id
                FROM railway_model_search_idx
                WHERE railway_model_search_idx MATCH ?1 AND language_code = ?2
            )
            SELECT
                (SELECT COUNT(*) FROM collection_items
                 WHERE removed_date IS NULL AND railway_model_id IN matches)
                + (SELECT COUNT(*) FROM wishlist_items
                   WHERE removed_date IS NULL AND railway_model_id IN matches)
            "#,
        )
        .bind(query)
        .bind(lang.to_string())
        .fetch_one(&mut *self.executor)
        .await
        .map_err(DomainError::from)?;

        let results = rows
            .into_iter()
            .map(GlobalSearchResult::try_from)
            .collect::<Result<_, _>>()?;
        Ok(GlobalSearchPage { results, total })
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
    use crate::core::domain::full_text::to_fts_query;
    use pretty_assertions::assert_eq;
    use sqlx::pool::PoolConnection;
    use sqlx::{Sqlite, SqlitePool};

    const MODEL_ID: &str = "trn:railway-model:acme:1";
    const REMOVED: Option<&str> = Some("2024-12-01");

    /// Adds the few records each test is about to those of `test_global_search.sql`.
    struct TestDb {
        conn: PoolConnection<Sqlite>,
    }

    impl TestDb {
        async fn new(pool: &SqlitePool) -> Self {
            Self {
                conn: pool.acquire().await.expect("connection"),
            }
        }

        /// A database with one model, described in English.
        async fn with_model(pool: &SqlitePool) -> Self {
            let mut db = Self::new(pool).await;
            db.add_model(MODEL_ID).await;
            db.describe(MODEL_ID, "en", "Test locomotive", "Some details")
                .await;
            db
        }

        async fn execute(&mut self, sql: &'static str, parameters: &[Option<&str>]) {
            let mut query = sqlx::query(sql);
            for parameter in parameters {
                query = query.bind(*parameter);
            }
            query.execute(&mut *self.conn).await.expect(sql);
        }

        async fn add_model(&mut self, id: &str) {
            self.add_model_with_code(id, id).await;
        }

        async fn add_model_with_code(&mut self, id: &str, product_code: &str) {
            self.execute(
                "INSERT INTO railway_models (id, manufacturer_id, product_code, power_method, scale, epoch, category) \
                 VALUES (?1, 'trn:manufacturer:acme', ?2, 'DC', 'H0', 'VI', 'LOCOMOTIVES')",
                &[Some(id), Some(product_code)],
            )
            .await;
        }

        async fn describe(&mut self, id: &str, lang: &str, description: &str, details: &str) {
            self.execute(
                "INSERT INTO railway_model_translations (railway_model_id, language_code, description, details) \
                 VALUES (?1, ?2, ?3, ?4)",
                &[Some(id), Some(lang), Some(description), Some(details)],
            )
            .await;
        }

        async fn add_rolling_stock(&mut self, id: &str, model_id: &str, road_number: &str) {
            self.execute(
                "INSERT INTO rolling_stocks (id, railway_model_id, prototype_id, livery_id, road_number) \
                 VALUES (?1, ?2, 'trn:prototype:fs-e636', 'trn:livery:fs-castano', ?3)",
                &[Some(id), Some(model_id), Some(road_number)],
            )
            .await;
        }

        async fn collect(&mut self, item_id: &str, model_id: &str, removed_date: Option<&str>) {
            self.execute(
                "INSERT INTO collection_items (id, collection_id, railway_model_id, added_date, removed_date) \
                 VALUES (?1, 'trn:collection:1', ?2, '2024-01-01', ?3)",
                &[Some(item_id), Some(model_id), removed_date],
            )
            .await;
        }

        async fn wish(&mut self, item_id: &str, model_id: &str, removed_date: Option<&str>) {
            self.execute(
                "INSERT INTO wishlist_items (id, wishlist_id, railway_model_id, added_date, removed_date) \
                 VALUES (?1, 'trn:wishlist:1', ?2, '2024-01-01', ?3)",
                &[Some(item_id), Some(model_id), removed_date],
            )
            .await;
        }

        async fn reindex(&mut self, model_id: &str) {
            rebuild_search_index(model_id, &mut self.conn)
                .await
                .expect("the model should be indexed");
        }

        /// Searches a text as the user types it.
        async fn search(&mut self, text: &str, lang: Language) -> Vec<GlobalSearchResult> {
            let page = self.search_from(text, lang, 0).await;
            assert_eq!(page.total as usize, page.results.len(), "{text}");
            page.results
        }

        async fn search_from(
            &mut self,
            text: &str,
            lang: Language,
            offset: u32,
        ) -> GlobalSearchPage {
            SqliteGlobalSearchRepository::new(&mut self.conn)
                .search(&to_fts_query(text), lang, offset)
                .await
                .expect(text)
        }

        async fn reindex_and_search(
            &mut self,
            text: &str,
            lang: Language,
        ) -> Vec<GlobalSearchResult> {
            self.reindex(MODEL_ID).await;
            self.search(text, lang).await
        }
    }

    fn item_ids(results: &[GlobalSearchResult]) -> Vec<&str> {
        results.iter().map(|r| r.item_id.as_str()).collect()
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_global_search.sql")
    )]
    async fn it_should_match_every_indexed_text(pool: SqlitePool) {
        let mut db = TestDb::with_model(&pool).await;
        db.add_rolling_stock("rs-1", MODEL_ID, "E636.005").await;
        db.collect("item", MODEL_ID, None).await;
        db.reindex(MODEL_ID).await;

        for text in ["Test locomotive", "details", "SearchBrand", "E636", "005"] {
            let results = db.search(text, Language::English).await;
            assert_eq!(item_ids(&results), ["item"], "{text}");
            assert_eq!(results[0].source, SearchSource::Collection);
            assert_eq!(results[0].railway_model_id.as_ref(), MODEL_ID);
            assert_eq!(results[0].parent_id, None);
            assert_eq!(results[0].display_name, "Test locomotive");
            assert_eq!(results[0].manufacturer_name, "SearchBrand GmbH");
        }
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_global_search.sql")
    )]
    async fn it_should_find_a_model_by_its_product_code(pool: SqlitePool) {
        let mut db = TestDb::new(&pool).await;
        for (id, product_code) in [
            ("trn:railway-model:acme:1", "QA-1"),
            ("trn:railway-model:acme:2", "73.042/B"),
        ] {
            db.add_model_with_code(id, product_code).await;
            db.collect(product_code, id, None).await;
            db.reindex(id).await;
        }

        for (text, item_id) in [
            ("QA-1", "QA-1"),
            ("qa", "QA-1"),
            ("73.042/B", "73.042/B"),
            ("SearchBrand 73.04", "73.042/B"),
        ] {
            for language in [Language::English, Language::Italian] {
                let results = db.search(text, language).await;
                assert_eq!(item_ids(&results), [item_id], "{text} in {language}");
                // Every item is named after the code of its model
                assert_eq!(results[0].product_code, item_id);
            }
        }
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_global_search.sql")
    )]
    async fn it_should_take_the_query_as_plain_text(pool: SqlitePool) {
        let mut db = TestDb::with_model(&pool).await;
        db.describe(MODEL_ID, "it", "DB 103 foo:bar NOT", "").await;
        db.add_rolling_stock("rs-1", MODEL_ID, "E636.005").await;
        db.collect("item", MODEL_ID, None).await;
        db.reindex(MODEL_ID).await;

        for (text, found) in [
            ("E636 / 005", 1),
            ("DB 103", 1),
            ("foo:bar", 1),
            ("\"DB 103", 1),
            ("DB NOT 103", 1),
            ("(DB* - ^103)", 1),
            ("description:foo", 0),
            ("DB OR missing", 0),
            ("//", 0),
            ("\"\"", 0),
        ] {
            let results = db.search(text, Language::Italian).await;
            assert_eq!(results.len(), found, "{text}");
        }
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_global_search.sql")
    )]
    async fn it_should_return_empty_when_no_collection_or_wishlist_item(pool: SqlitePool) {
        let mut db = TestDb::with_model(&pool).await;

        let results = db
            .reindex_and_search("Test locomotive", Language::English)
            .await;

        assert_eq!(item_ids(&results), [""; 0]);
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_global_search.sql")
    )]
    async fn it_should_exclude_removed_items(pool: SqlitePool) {
        let mut db = TestDb::with_model(&pool).await;
        db.collect("collected", MODEL_ID, None).await;
        db.collect("collected-removed", MODEL_ID, REMOVED).await;
        db.wish("wished", MODEL_ID, None).await;
        db.wish("wished-removed", MODEL_ID, REMOVED).await;

        let results = db
            .reindex_and_search("Test locomotive", Language::English)
            .await;

        assert_eq!(item_ids(&results), ["collected", "wished"]);
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_global_search.sql")
    )]
    async fn it_should_return_one_result_per_collection_and_wishlist_item(pool: SqlitePool) {
        let mut db = TestDb::with_model(&pool).await;
        for index in 1..=2 {
            db.collect(&format!("collected-{index}"), MODEL_ID, None)
                .await;
        }
        for index in 1..=3 {
            db.wish(&format!("wished-{index}"), MODEL_ID, None).await;
        }

        let results = db
            .reindex_and_search("Test locomotive", Language::English)
            .await;

        let (wished, collected): (Vec<_>, Vec<_>) = results
            .into_iter()
            .partition(|r| r.source == SearchSource::Wishlist);
        assert_eq!(item_ids(&collected), ["collected-1", "collected-2"]);
        assert_eq!(item_ids(&wished), ["wished-1", "wished-2", "wished-3"]);
        assert!(collected.iter().all(|r| r.parent_id.is_none()));
        assert!(
            wished
                .iter()
                .all(|r| r.parent_id.as_deref() == Some("trn:wishlist:1"))
        );
        assert!(
            collected
                .iter()
                .chain(&wished)
                .all(|r| r.display_name == "Test locomotive")
        );
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_global_search.sql")
    )]
    async fn it_should_match_livery_and_nickname_in_the_selected_language(pool: SqlitePool) {
        let mut db = TestDb::with_model(&pool).await;
        db.add_rolling_stock("rs-1", MODEL_ID, "E636.005").await;
        db.collect("item", MODEL_ID, None).await;
        db.reindex(MODEL_ID).await;

        for (text, language, found) in [
            ("Castano", Language::Italian, 1),
            ("Braun", Language::German, 1),
            ("Lastesel", Language::German, 1),
            ("Brown", Language::French, 1),
            ("Braun", Language::Italian, 0),
            ("Brown", Language::Italian, 0),
        ] {
            let results = db.search(text, language).await;
            assert_eq!(results.len(), found, "{text} in {language}");
        }
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_global_search.sql")
    )]
    async fn it_should_fall_back_to_english_and_then_to_any_language(pool: SqlitePool) {
        let mut db = TestDb::new(&pool).await;
        for (id, item_id, texts) in [
            (
                "trn:railway-model:acme:1",
                "translated",
                [("en", "Crocodile"), ("it", "Coccodrillo")].as_slice(),
            ),
            (
                "trn:railway-model:acme:2",
                "english",
                [("de", "Krokodil"), ("en", "Crocodile"), ("it", "  ")].as_slice(),
            ),
            (
                "trn:railway-model:acme:3",
                "german",
                [("de", "Krokodil"), ("fr", "Crocodile"), ("en", "")].as_slice(),
            ),
        ] {
            db.add_model(id).await;
            for (lang, description) in texts {
                db.describe(id, lang, description, "").await;
            }
            db.collect(item_id, id, None).await;
            db.reindex(id).await;
        }

        // The name on screen is always the text that matched
        for (text, item_id) in [
            ("Coccodrillo", "translated"),
            ("Crocodile", "english"),
            ("Krokodil", "german"),
        ] {
            let results = db.search(text, Language::Italian).await;
            assert_eq!(item_ids(&results), [item_id], "{text}");
            assert_eq!(results[0].display_name, text);
        }
    }

    /// The best matches come first, then the order is by model and by item.
    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_global_search.sql")
    )]
    async fn it_should_sort_by_relevance_and_then_by_id(pool: SqlitePool) {
        let mut db = TestDb::new(&pool).await;
        for (id, description) in [
            (
                "trn:railway-model:acme:1",
                "Diesel among many other words that make it less relevant",
            ),
            ("trn:railway-model:acme:2", "Diesel"),
            ("trn:railway-model:acme:3", "Diesel"),
        ] {
            db.add_model(id).await;
            db.describe(id, "en", description, "").await;
            db.reindex(id).await;
        }
        db.collect("a", "trn:railway-model:acme:1", None).await;
        db.collect("b", "trn:railway-model:acme:3", None).await;
        db.collect("d", "trn:railway-model:acme:2", None).await;
        db.wish("c", "trn:railway-model:acme:2", None).await;

        let results = db.search("diesel", Language::English).await;

        assert_eq!(item_ids(&results), ["c", "d", "b", "a"]);
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_global_search.sql")
    )]
    async fn it_should_return_fifty_results_at_a_time_and_count_them_all(pool: SqlitePool) {
        let mut db = TestDb::with_model(&pool).await;
        for index in (1..=53).rev() {
            db.collect(&format!("item-{index:02}"), MODEL_ID, None)
                .await;
        }
        db.collect("removed", MODEL_ID, REMOVED).await;
        db.wish("wished-1", MODEL_ID, None).await;
        db.wish("wished-2", MODEL_ID, None).await;
        db.wish("wished-removed", MODEL_ID, REMOVED).await;
        db.reindex(MODEL_ID).await;

        let mut expected: Vec<String> = (1..=53).map(|index| format!("item-{index:02}")).collect();
        expected.extend(["wished-1".to_string(), "wished-2".to_string()]);
        for (offset, found) in [(0, &expected[..50]), (50, &expected[50..]), (55, &[])] {
            let page = db
                .search_from("Test locomotive", Language::English, offset)
                .await;
            assert_eq!(item_ids(&page.results), found, "from {offset}");
            assert_eq!(page.total, 55, "from {offset}");
        }
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_global_search.sql")
    )]
    async fn it_should_remove_only_the_rows_of_the_model(pool: SqlitePool) {
        const OTHER_ID: &str = "trn:railway-model:acme:2";
        let mut db = TestDb::with_model(&pool).await;
        db.add_model(OTHER_ID).await;
        db.describe(OTHER_ID, "en", "Test locomotive", "").await;
        db.collect("removed", MODEL_ID, None).await;
        db.collect("kept", OTHER_ID, None).await;
        db.reindex(MODEL_ID).await;
        db.reindex(OTHER_ID).await;

        remove_search_index(MODEL_ID, &mut db.conn)
            .await
            .expect("the model should be removed");

        let results = db.search("Test locomotive", Language::English).await;
        assert_eq!(item_ids(&results), ["kept"]);
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_global_search.sql")
    )]
    async fn it_should_report_an_invalid_id_as_an_infrastructure_error(pool: SqlitePool) {
        let mut db = TestDb::new(&pool).await;
        db.add_model("corrupted").await;
        db.collect("item", "corrupted", None).await;
        db.reindex("corrupted").await;

        let result = SqliteGlobalSearchRepository::new(&mut db.conn)
            .search(&to_fts_query("SearchBrand"), Language::English, 0)
            .await;

        assert!(
            matches!(result, Err(DomainError::Infrastructure { .. })),
            "{result:?}"
        );
    }
}
