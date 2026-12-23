use crate::core::domain::Language;
use crate::core::domain::domain_error::DomainError;
use crate::core::infrastructure::unit_of_work::SqliteUnitOfWork;
use crate::dashboard::domain::{
    DashboardRecentItem, DashboardRepository, DashboardSummary, DashboardUowExt, QueryParams,
};
use crate::dashboard::infrastructure::entities::{
    DashboardRecentItemRow, DashboardTotalsRow, ModelCardRow, PurchaseGroupRow,
};
use crate::media::domain::ImageError;
use crate::media::infrastructure::ImageRepository;
use sqlx::SqliteConnection;
use std::path::Path;

/// An SQLite-specific implementation of the `DashboardRepository`.
///
/// It holds a mutable reference to a connection, which in this architecture
/// is provided by the `SqliteUnitOfWork`'s active transaction.
pub struct SqliteDashboardRepository<'conn> {
    /// A mutable reference to the database connection/executor.
    executor: &'conn mut SqliteConnection,
}

impl<'conn> SqliteDashboardRepository<'conn> {
    /// Creates a new instance of the `SqliteDashboardRepository`.
    ///
    /// # Arguments
    /// * `executor` - A mutable reference to the database connection/executor.
    ///
    /// # Returns
    /// A new `SqliteDashboardRepository` instance.
    pub fn new(executor: &'conn mut SqliteConnection) -> Self {
        Self { executor }
    }

    /// Fetches aggregated totals for the user's dashboard.
    ///
    /// It retrieves various summary statistics about the user's collection.
    ///
    /// # Returns
    /// - A `DashboardTotalsRow` instance on success.
    /// - A `DomainError` if the query fails.
    async fn find_dashboard_totals(&mut self) -> Result<DashboardTotalsRow, DomainError> {
        let sql = r#"
            SELECT
                locomotives_count
                + passenger_cars_count
                + freight_cars_count 
                + train_sets_count 
                + railcars_count 
                + electric_multiple_units_count AS collection_items,
                0 AS wishlists,
                0 AS maintenance_due,
                c.total_value_amount,
                c.total_value_currency
            FROM collections AS c
        "#;

        let row = sqlx::query_as::<_, DashboardTotalsRow>(sql)
            .fetch_optional(&mut *self.executor)
            .await?;

        Ok(row.unwrap_or_default())
    }

    /// Fetches the most recently added item to the user's depot.
    ///
    /// It retrieves the latest item based on the creation timestamp, limited by the specified number of items.
    ///
    /// # Arguments
    /// * `number_of_items` - The number of recent items to retrieve.
    ///
    /// # Returns
    /// - A vector of `DashboardRecentItemRow` instances on success.
    /// - A `DomainError` if the query fails.
    async fn find_recent_item(
        &mut self,
        number_of_items: u8,
        lang: Language,
    ) -> Result<Vec<DashboardRecentItemRow>, DomainError> {
        let sql = r#"
            SELECT DISTINCT
                rm.id,
                rm.category AS title,
                t.description AS subtitle,
                'COLLECTION' AS source,
                rm.created_at
            FROM railway_models rm
            LEFT JOIN railway_model_translations t ON t.railway_model_id = rm.id AND t.language_code = (
                    SELECT language_code FROM railway_model_translations
                    WHERE railway_model_id = rm.id AND TRIM(COALESCE(description, '')) <> ''
                    ORDER BY language_code <> ?2, language_code <> 'en', language_code
                    LIMIT 1
                )
            JOIN collection_items ci ON ci.railway_model_id = rm.id
            WHERE ci.removed_date IS NULL
            ORDER BY rm.created_at DESC
            LIMIT ?1
        "#;

        let rows = sqlx::query_as::<_, DashboardRecentItemRow>(sql)
            .bind(number_of_items)
            .bind(lang.to_string())
            .fetch_all(&mut *self.executor)
            .await?;

        Ok(rows)
    }

    /// Fetches purchase groups (models grouped by purchase date + seller).
    ///
    /// This query groups collection items by their purchase date and seller,
    /// limiting to the 3 most recent purchase events.
    ///
    /// # Returns
    /// - A vector of tuples (PurchaseGroupRow, Vec<ModelCardRow>) on success.
    /// - A `DomainError` if the query fails.
    async fn fetch_purchase_groups(
        &mut self,
        models_dir: &Path,
        lang: Language,
    ) -> Result<Vec<(PurchaseGroupRow, Vec<ModelCardRow>)>, DomainError> {
        // First, get the top 3 purchase groups
        let groups_sql = r#"
            SELECT
                pi.purchase_date,
                pi.seller_id,
                s.name AS seller_name,
                COUNT(DISTINCT ci.id) AS model_count
            FROM purchase_infos pi
            JOIN collection_items ci ON pi.collection_item_id = ci.id
            LEFT JOIN sellers s ON pi.seller_id = s.id
            WHERE ci.removed_date IS NULL
            GROUP BY pi.purchase_date, pi.seller_id
            ORDER BY pi.purchase_date DESC
            LIMIT 3
        "#;

        let groups = sqlx::query_as::<
            _,
            crate::dashboard::infrastructure::entities::PurchaseGroupRow,
        >(groups_sql)
        .fetch_all(&mut *self.executor)
        .await?;

        let mut result = Vec::new();

        // For each group, fetch up to 3 model cards
        for group in groups {
            let models_sql = r#"
                SELECT
                    ci.id AS collection_item_id,
                    rm.id AS railway_model_id,
                    m.name AS manufacturer_name,
                    rm.product_code,
                    COALESCE(t.description, '') AS description,
                    NULL AS image_path,
                    ci.purchase_condition,
                    rm.category,
                    rm.power_method,
                    rm.scale,
                    rm.epoch AS era,
                    pi.purchased_price_amount AS price_amount,
                    pi.purchased_price_currency AS price_currency
                FROM purchase_infos pi
                JOIN collection_items ci ON pi.collection_item_id = ci.id
                JOIN railway_models rm ON ci.railway_model_id = rm.id
                JOIN manufacturers m ON rm.manufacturer_id = m.id
                LEFT JOIN railway_model_translations t ON t.railway_model_id = rm.id AND t.language_code = (
                    SELECT language_code FROM railway_model_translations
                    WHERE railway_model_id = rm.id AND TRIM(COALESCE(description, '')) <> ''
                    ORDER BY language_code <> ?3, language_code <> 'en', language_code
                    LIMIT 1
                )
                WHERE pi.purchase_date = ?1
                  AND (
                    (pi.seller_id IS NULL AND ?2 IS NULL)
                    OR (pi.seller_id = ?2)
                  )
                  AND ci.removed_date IS NULL
                ORDER BY ci.added_date DESC
                LIMIT 3
            "#;

            let mut models = sqlx::query_as::<_, ModelCardRow>(models_sql)
                .bind(&group.purchase_date)
                .bind(&group.seller_id)
                .bind(lang.to_string())
                .fetch_all(&mut *self.executor)
                .await?;

            // Resolve images
            let image_repo = ImageRepository;
            for model in &mut models {
                match image_repo
                    .find_image(&model.railway_model_id, models_dir)
                    .await
                {
                    Ok(path) => {
                        model.image_path = match path.to_str() {
                            Some(path) => Some(path.to_owned()),
                            None => {
                                tracing::warn!(
                                    model_id = %model.railway_model_id,
                                    path = %path.display(),
                                    "model image path is not valid UTF-8"
                                );
                                None
                            }
                        };
                    }
                    Err(ImageError::NotFound(_)) => {
                        model.image_path = None;
                    }
                    Err(error) => {
                        tracing::warn!(
                            model_id = %model.railway_model_id,
                            error = %error,
                            "failed to resolve optional model image"
                        );
                        model.image_path = None;
                    }
                }
            }

            result.push((group, models));
        }

        Ok(result)
    }
}

#[async_trait::async_trait]
impl<'conn> DashboardRepository for SqliteDashboardRepository<'conn> {
    async fn find_summary(&mut self, params: QueryParams) -> Result<DashboardSummary, DomainError> {
        let totals = self.find_dashboard_totals().await?.try_into()?;

        let recent_items: Vec<DashboardRecentItem> = self
            .find_recent_item(params.number_of_recent_items, params.lang)
            .await?
            .into_iter()
            .map(|row| row.try_into())
            .collect::<Result<Vec<DashboardRecentItem>, DomainError>>()?;

        let purchase_groups: Vec<crate::dashboard::domain::PurchaseGroup> = self
            .fetch_purchase_groups(&params.models_dir, params.lang)
            .await?
            .into_iter()
            .map(Into::into)
            .collect();

        Ok(DashboardSummary {
            totals,
            recent_items,
            purchase_groups,
        })
    }
}

impl DashboardUowExt for SqliteUnitOfWork {
    /// Links the SQLite-specific repository to the Unit of Work.
    ///
    /// It re-borrows the internal transaction (`&mut *self.tx`) to provide
    /// the repository with a mutable executor without transferring ownership.
    fn dashboard_repository(&mut self) -> Box<dyn DashboardRepository + '_> {
        Box::new(SqliteDashboardRepository::new(&mut self.tx))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collecting::domain::CollectionItemId;
    use crate::core::domain::Currency;
    use pretty_assertions::assert_eq;

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_retrieve_empty_dashboard_summary_when_database_is_empty(
        pool: sqlx::SqlitePool,
    ) {
        let mut conn = pool.acquire().await.expect("should acquire connection");

        let mut repo = SqliteDashboardRepository::new(&mut conn);
        let params = QueryParams {
            number_of_recent_items: 1,
            lang: Language::English,
            models_dir: std::path::PathBuf::from("/tmp"),
        };

        let summary = repo
            .find_summary(params)
            .await
            .expect("should retrieve summary");

        let totals = summary.totals;
        assert_eq!(totals.collection_items, 0);
        assert_eq!(totals.wishlists, 0);
        assert_eq!(totals.maintenance_due, 0);
        assert!(totals.total_value.is_none());

        let recent_items = summary.recent_items;
        assert_eq!(recent_items.len(), 0);
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_dashboard.sql")
    )]
    async fn it_should_retrieve_dashboard_summary(pool: sqlx::SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");

        let mut repo = SqliteDashboardRepository::new(&mut conn);
        let params = QueryParams {
            number_of_recent_items: 1,
            lang: Language::English,
            models_dir: std::path::PathBuf::from("/tmp"),
        };

        let summary = repo
            .find_summary(params)
            .await
            .expect("should retrieve summary");

        let totals = summary.totals;
        assert_eq!(totals.collection_items, 2);
        assert_eq!(totals.wishlists, 0);
        assert_eq!(totals.maintenance_due, 0);
        assert!(totals.total_value.is_some());

        let total_value = totals.total_value.unwrap();
        assert_eq!(total_value.amount, 20000);
        assert_eq!(total_value.currency, Currency::EUR);

        let recent_items = summary.recent_items;
        assert_eq!(recent_items.len(), 1);

        let purchase_groups = summary.purchase_groups;
        assert_eq!(purchase_groups.len(), 2);

        let first_group = &purchase_groups[0];
        assert_eq!(first_group.model_cards.len(), 1);
        assert_eq!(first_group.total_count, 1);
        assert!(first_group.model_cards[0].thumbnail_path.is_none());

        let expected_collection_item_id =
            CollectionItemId::try_from("trn:collection-item:a6d749a5-f3e9-44e1-9963-35ad90d4b83a")
                .expect("fixture should contain a valid collection item id");
        assert_eq!(first_group.model_cards[0].id, expected_collection_item_id);
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_dashboard.sql")
    )]
    async fn purchase_groups_should_group_by_seller_and_limit_cards(pool: sqlx::SqlitePool) {
        sqlx::query("INSERT INTO sellers (id, name, type) VALUES (?1, 'Test Shop', 'SHOP')")
            .bind("trn:seller:test")
            .execute(&pool)
            .await
            .expect("insert seller");

        sqlx::query("UPDATE purchase_infos SET purchase_date = '2025-12-28', seller_id = ?1")
            .bind("trn:seller:test")
            .execute(&pool)
            .await
            .expect("update purchase dates");

        sqlx::query(
            "INSERT INTO collection_items (
                id, collection_id, railway_model_id, added_date, purchase_condition
             ) VALUES
                ('trn:collection-item:preview-1', 'trn:collection:1', 'trn:railway-model:acme:60100', '2025-12-28', 'NEW'),
                ('trn:collection-item:preview-2', 'trn:collection:1', 'trn:railway-model:rivarossi:hr4315', '2025-12-28', 'NEW'),
                ('trn:collection-item:preview-removed', 'trn:collection:1', 'trn:railway-model:acme:60100', '2025-12-28', 'NEW')",
        )
        .execute(&pool)
        .await
        .expect("insert preview collection items");

        sqlx::query(
            "INSERT INTO purchase_infos (
                id, collection_item_id, purchase_type, purchase_date, seller_id
             ) VALUES
                ('trn:purchase:preview-1', 'trn:collection-item:preview-1', 'PURCHASED', '2025-12-28', 'trn:seller:test'),
                ('trn:purchase:preview-2', 'trn:collection-item:preview-2', 'PURCHASED', '2025-12-28', 'trn:seller:test'),
                ('trn:purchase:preview-removed', 'trn:collection-item:preview-removed', 'PURCHASED', '2025-12-28', 'trn:seller:test')",
        )
        .execute(&pool)
        .await
        .expect("insert preview purchase infos");

        sqlx::query(
            "UPDATE collection_items SET removed_date = '2025-12-29'
             WHERE id = 'trn:collection-item:preview-removed'",
        )
        .execute(&pool)
        .await
        .expect("remove preview item");

        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repo = SqliteDashboardRepository::new(&mut conn);
        let summary = repo
            .find_summary(QueryParams {
                number_of_recent_items: 10,
                lang: Language::English,
                models_dir: std::path::PathBuf::from("/tmp"),
            })
            .await
            .expect("retrieve dashboard summary");

        assert_eq!(summary.purchase_groups.len(), 1);
        let group = &summary.purchase_groups[0];
        assert_eq!(group.seller_name.as_deref(), Some("Test Shop"));
        assert_eq!(group.total_count, 4);
        assert_eq!(group.model_cards.len(), 3);
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_dashboard.sql")
    )]
    async fn purchase_groups_should_separate_sellers(pool: sqlx::SqlitePool) {
        sqlx::query("INSERT INTO sellers (id, name, type) VALUES (?1, 'Shop A', 'SHOP')")
            .bind("trn:seller:a")
            .execute(&pool)
            .await
            .expect("insert first seller");
        sqlx::query("INSERT INTO sellers (id, name, type) VALUES (?1, 'Shop B', 'SHOP')")
            .bind("trn:seller:b")
            .execute(&pool)
            .await
            .expect("insert second seller");
        sqlx::query(
            "UPDATE purchase_infos
             SET purchase_date = '2025-12-28',
                 seller_id = CASE
                     WHEN collection_item_id LIKE '%d20a1a95%' THEN 'trn:seller:a'
                     ELSE 'trn:seller:b'
                 END",
        )
        .execute(&pool)
        .await
        .expect("assign sellers");

        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repo = SqliteDashboardRepository::new(&mut conn);
        let summary = repo
            .find_summary(QueryParams {
                number_of_recent_items: 10,
                lang: Language::English,
                models_dir: std::path::PathBuf::from("/tmp"),
            })
            .await
            .expect("retrieve dashboard summary");

        assert_eq!(summary.purchase_groups.len(), 2);
        assert_eq!(summary.totals.collection_items, 2);
        assert!(
            summary
                .purchase_groups
                .iter()
                .all(|group| group.seller_name.as_deref().is_some())
        );
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_dashboard.sql")
    )]
    async fn purchase_groups_should_group_purchases_without_a_seller(pool: sqlx::SqlitePool) {
        sqlx::query("UPDATE purchase_infos SET purchase_date = '2025-12-28', seller_id = NULL")
            .execute(&pool)
            .await
            .expect("remove sellers and align purchase dates");

        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repo = SqliteDashboardRepository::new(&mut conn);
        let summary = repo
            .find_summary(QueryParams {
                number_of_recent_items: 10,
                lang: Language::English,
                models_dir: std::path::PathBuf::from("/tmp"),
            })
            .await
            .expect("retrieve dashboard summary");

        assert_eq!(summary.purchase_groups.len(), 1);
        let group = &summary.purchase_groups[0];
        assert!(group.seller_name.is_none());
        assert_eq!(group.total_count, 2);
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_dashboard.sql")
    )]
    async fn purchase_groups_should_represent_same_model_purchases_as_separate_items(
        pool: sqlx::SqlitePool,
    ) {
        sqlx::query(
            "INSERT INTO collection_items (
                id, collection_id, railway_model_id, added_date, purchase_condition
             ) VALUES (
                'trn:collection-item:duplicate-acme',
                'trn:collection:1',
                'trn:railway-model:acme:60100',
                '2025-12-30',
                'USED'
             )",
        )
        .execute(&pool)
        .await
        .expect("insert second collection item for the same model");

        sqlx::query(
            "INSERT INTO purchase_infos (
                id, collection_item_id, purchase_type, purchase_date,
                purchased_price_amount, purchased_price_currency
             ) VALUES (
                'trn:purchase:duplicate-acme',
                'trn:collection-item:duplicate-acme',
                'PURCHASED',
                '2025-12-30',
                12000,
                'EUR'
             )",
        )
        .execute(&pool)
        .await
        .expect("insert purchase for duplicate model");

        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repo = SqliteDashboardRepository::new(&mut conn);
        let summary = repo
            .find_summary(QueryParams {
                number_of_recent_items: 10,
                lang: Language::English,
                models_dir: std::path::PathBuf::from("/tmp"),
            })
            .await
            .expect("retrieve dashboard summary");

        let group = summary
            .purchase_groups
            .iter()
            .find(|group| group.purchase_date == "2025-12-30")
            .expect("duplicate purchase group should exist");

        assert_eq!(group.total_count, 1);
        assert_eq!(group.model_cards.len(), 1);
        assert_eq!(
            group.model_cards[0].id,
            CollectionItemId::try_from("trn:collection-item:duplicate-acme")
                .expect("valid collection item id")
        );
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_dashboard.sql")
    )]
    async fn purchase_groups_should_be_limited_to_three_most_recent(pool: sqlx::SqlitePool) {
        sqlx::query(
            "UPDATE purchase_infos
             SET purchase_date = CASE
                 WHEN collection_item_id LIKE '%d20a1a95%' THEN '2025-12-26'
                 ELSE '2025-12-27'
             END",
        )
        .execute(&pool)
        .await
        .expect("set first fixture purchase dates");

        sqlx::query(
            "INSERT INTO collection_items (
                id, collection_id, railway_model_id, added_date, purchase_condition
             ) VALUES
                ('trn:collection-item:group-28', 'trn:collection:1', 'trn:railway-model:acme:60100', '2025-12-28', 'NEW'),
                ('trn:collection-item:group-29', 'trn:collection:1', 'trn:railway-model:rivarossi:hr4315', '2025-12-29', 'NEW'),
                ('trn:collection-item:group-30', 'trn:collection:1', 'trn:railway-model:acme:60100', '2025-12-30', 'NEW')",
        )
        .execute(&pool)
        .await
        .expect("insert collection items for additional groups");

        sqlx::query(
            "INSERT INTO purchase_infos (
                id, collection_item_id, purchase_type, purchase_date
             ) VALUES
                ('trn:purchase:group-28', 'trn:collection-item:group-28', 'PURCHASED', '2025-12-28'),
                ('trn:purchase:group-29', 'trn:collection-item:group-29', 'PURCHASED', '2025-12-29'),
                ('trn:purchase:group-30', 'trn:collection-item:group-30', 'PURCHASED', '2025-12-30')",
        )
        .execute(&pool)
        .await
        .expect("insert additional purchase groups");

        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repo = SqliteDashboardRepository::new(&mut conn);
        let summary = repo
            .find_summary(QueryParams {
                number_of_recent_items: 10,
                lang: Language::English,
                models_dir: std::path::PathBuf::from("/tmp"),
            })
            .await
            .expect("retrieve dashboard summary");

        assert_eq!(summary.purchase_groups.len(), 3);
        assert_eq!(summary.purchase_groups[0].purchase_date, "2025-12-30");
        assert_eq!(summary.purchase_groups[1].purchase_date, "2025-12-29");
        assert_eq!(summary.purchase_groups[2].purchase_date, "2025-12-28");
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_dashboard.sql")
    )]
    async fn missing_model_image_should_leave_dashboard_card_without_thumbnail(
        pool: sqlx::SqlitePool,
    ) {
        let temp_dir = tempfile::TempDir::new().expect("create empty image directory");

        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repo = SqliteDashboardRepository::new(&mut conn);
        let summary = repo
            .find_summary(QueryParams {
                number_of_recent_items: 10,
                lang: Language::English,
                models_dir: temp_dir.path().to_path_buf(),
            })
            .await
            .expect("retrieve dashboard summary with missing images");

        assert!(
            summary
                .purchase_groups
                .iter()
                .flat_map(|group| &group.model_cards)
                .all(|card| card.thumbnail_path.is_none())
        );
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_dashboard.sql")
    )]
    async fn descriptions_are_in_the_given_language_when_they_have_it(pool: sqlx::SqlitePool) {
        sqlx::query(
            "INSERT INTO railway_model_translations (railway_model_id, language_code, description)
             VALUES ('trn:railway-model:acme:60100', 'it', 'Tartaruga')",
        )
        .execute(&pool)
        .await
        .expect("add Italian translation");

        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repo = SqliteDashboardRepository::new(&mut conn);
        for (lang, is_italian) in [(Language::Italian, true), (Language::French, false)] {
            let summary = repo
                .find_summary(QueryParams {
                    number_of_recent_items: 10,
                    lang,
                    models_dir: std::path::PathBuf::from("/tmp"),
                })
                .await
                .expect("retrieve dashboard summary");

            let card = summary
                .purchase_groups
                .iter()
                .flat_map(|group| &group.model_cards)
                .find(|card| card.product_code == "60100")
                .expect("card");
            assert_eq!(card.description == "Tartaruga", is_italian);
            assert!(!card.description.is_empty());
        }
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_dashboard.sql")
    )]
    async fn missing_translation_should_return_empty_description(pool: sqlx::SqlitePool) {
        sqlx::query(
            "DELETE FROM railway_model_translations
             WHERE railway_model_id = 'trn:railway-model:acme:60100'
               AND language_code = 'en'",
        )
        .execute(&pool)
        .await
        .expect("remove English translation");

        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repo = SqliteDashboardRepository::new(&mut conn);
        let summary = repo
            .find_summary(QueryParams {
                number_of_recent_items: 10,
                lang: Language::English,
                models_dir: std::path::PathBuf::from("/tmp"),
            })
            .await
            .expect("retrieve dashboard summary");

        let acme_card = summary
            .purchase_groups
            .iter()
            .flat_map(|group| &group.model_cards)
            .find(|card| card.product_code == "60100");

        assert!(acme_card.is_some());
        assert_eq!(acme_card.map(|card| card.description.as_str()), Some(""));
    }
}
