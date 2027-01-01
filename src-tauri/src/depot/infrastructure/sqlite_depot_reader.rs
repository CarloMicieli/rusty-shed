use crate::collecting::domain::CollectionId;
use crate::core::domain::Language;
use crate::core::domain::domain_error::DomainError;
use crate::core::infrastructure::unit_of_work::SqliteUnitOfWork;
use crate::depot::application::{DepotReader, DepotRollingStockView, DepotUowExt};
use crate::depot::infrastructure::entities::DepotRollingStockRow;

/// The vehicles at home of the collection `?1`, in the language `?2`.
///
/// A model without purchase information counts as purchased.
const SELECT_ROLLING_STOCKS: &str = r#"
    SELECT
        ors.id,
        ors.collection_item_id,
        ci.railway_model_id,
        COALESCE(t.description, '') AS description,
        rm.category AS model_category,
        m.name AS manufacturer_name,
        rm.product_code,
        rm.epoch,
        rm.scale,
        rsd.category,
        rsd.series_code,
        rsd.series_label AS series,
        rsd.road_number,
        rsd.depot,
        rsd.livery,
        rsd.railway_company_name,
        rs.control,
        CASE
            WHEN ors.installed_decoder_id IS NOT NULL OR rs.control IN ('DCC_SOUND', 'DCC_FITTED')
            THEN ors.dcc_address
        END AS dcc_address
    FROM owned_rolling_stocks AS ors
    JOIN collection_items AS ci ON ci.id = ors.collection_item_id
    JOIN railway_models AS rm ON rm.id = ci.railway_model_id
    JOIN manufacturers AS m ON m.id = rm.manufacturer_id
    LEFT JOIN purchase_infos AS pi ON pi.collection_item_id = ci.id
    LEFT JOIN rolling_stocks AS rs ON rs.id = ors.rolling_stock_id
    LEFT JOIN rolling_stock_details AS rsd
        ON rsd.rolling_stock_id = ors.rolling_stock_id AND rsd.language_code = ?2
    LEFT JOIN railway_model_translations AS t
        ON t.railway_model_id = rm.id AND t.language_code = (
            SELECT language_code FROM railway_model_translations
            WHERE railway_model_id = rm.id AND TRIM(COALESCE(description, '')) <> ''
            ORDER BY language_code <> ?2, language_code <> 'en', language_code
            LIMIT 1
        )
    WHERE ci.collection_id = ?1
      AND ci.removed_date IS NULL
      AND COALESCE(pi.purchase_type, 'PURCHASED') NOT IN ('SOLD', 'PREORDER')
    ORDER BY ci.rowid, ors.rowid"#;

/// Reads the depot from the SQLite tables owned by the collection and the catalogue.
pub struct SqliteDepotReader<'conn> {
    executor: &'conn mut sqlx::SqliteConnection,
}

impl<'conn> SqliteDepotReader<'conn> {
    /// Creates a reader on the given connection.
    pub fn new(executor: &'conn mut sqlx::SqliteConnection) -> Self {
        Self { executor }
    }
}

impl DepotUowExt for SqliteUnitOfWork {
    fn depot_reader(&mut self) -> Box<dyn DepotReader + '_> {
        Box::new(SqliteDepotReader::new(&mut self.tx))
    }
}

#[async_trait::async_trait]
impl DepotReader for SqliteDepotReader<'_> {
    async fn find_rolling_stocks(
        &mut self,
        lang: Language,
    ) -> Result<Vec<DepotRollingStockView>, DomainError> {
        let rows: Vec<DepotRollingStockRow> = sqlx::query_as(SELECT_ROLLING_STOCKS)
            .bind(CollectionId::default())
            .bind(lang.to_string())
            .fetch_all(&mut *self.executor)
            .await?;

        rows.into_iter().map(TryInto::try_into).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::domain::railway_model::Control;
    use crate::catalog::domain::scale::Scale;
    use crate::prototypes::domain::classification::RollingStockCategory;
    use pretty_assertions::assert_eq;
    use sqlx::SqlitePool;

    async fn find_depot(pool: &SqlitePool, lang: Language) -> Vec<DepotRollingStockView> {
        let mut conn = pool.acquire().await.expect("acquire connection");
        SqliteDepotReader::new(&mut conn)
            .find_rolling_stocks(lang)
            .await
            .expect("should find the rolling stocks")
    }

    async fn execute(pool: &SqlitePool, sql: &'static str) {
        sqlx::query(sql)
            .execute(pool)
            .await
            .expect("change the test data");
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_find_nothing_without_a_collection(pool: SqlitePool) {
        assert!(find_depot(&pool, Language::English).await.is_empty());
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_collection.sql")
    )]
    async fn it_should_describe_the_vehicles_at_home(pool: SqlitePool) {
        let depot = find_depot(&pool, Language::Italian).await;

        assert_eq!(depot.len(), 1);
        let rs = &depot[0];
        assert_eq!(
            rs.id.to_string(),
            "trn:owned-rolling-stock:77122924-783e-4f3c-a6b5-f4caec9e695d"
        );
        assert_eq!(
            rs.collection_item_id.to_string(),
            "trn:collection-item:d20a1a95-1ae4-4970-9e87-b4c84676e730"
        );
        assert_eq!(
            rs.railway_model_id.to_string(),
            "trn:railway-model:acme:60100"
        );
        assert_eq!(rs.description, "Locomotiva elettrica E.444.005 Tartaruga");
        assert_eq!(rs.manufacturer_name, "ACME");
        assert_eq!(rs.product_code.to_string(), "60100");
        assert_eq!(rs.series_code.as_deref(), Some("E.444"));
        assert_eq!(rs.road_number.as_deref(), Some("E.444.005"));
        assert_eq!(rs.category, RollingStockCategory::Locomotive);
        assert_eq!(rs.control, Some(Control::DccReady));
        assert_eq!(rs.livery.as_deref(), Some("Grigio nebbia / Blu orientale"));
        assert_eq!(rs.railway_company_name.as_deref(), Some("FS"));
        assert_eq!(rs.epoch, Some("IV".into()));
        assert_eq!(rs.scale, Scale::H0);
        assert_eq!(rs.dcc_address, None);
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_collection.sql")
    )]
    async fn it_should_leave_out_removed_models(pool: SqlitePool) {
        execute(
            &pool,
            "UPDATE collection_items SET removed_date = '2026-01-01'",
        )
        .await;

        assert!(find_depot(&pool, Language::Italian).await.is_empty());
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_collection.sql")
    )]
    async fn it_should_leave_out_preorders(pool: SqlitePool) {
        execute(
            &pool,
            "UPDATE purchase_infos SET purchase_type = 'PREORDER', \
             deposit_amount = 1000, deposit_currency = 'EUR', \
             preorder_total_amount = 17500, preorder_total_currency = 'EUR'",
        )
        .await;

        assert!(find_depot(&pool, Language::Italian).await.is_empty());
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_collection.sql")
    )]
    async fn it_should_leave_out_sold_models(pool: SqlitePool) {
        execute(
            &pool,
            "UPDATE purchase_infos SET purchase_type = 'SOLD', sale_date = '2026-01-01', \
             sale_price_amount = 10000, sale_price_currency = 'EUR'",
        )
        .await;

        assert!(find_depot(&pool, Language::Italian).await.is_empty());
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_collection.sql")
    )]
    async fn it_should_keep_models_without_purchase_information(pool: SqlitePool) {
        execute(&pool, "UPDATE purchase_infos SET purchase_type = NULL").await;
        assert_eq!(find_depot(&pool, Language::Italian).await.len(), 1);

        execute(&pool, "DELETE FROM purchase_infos").await;
        assert_eq!(find_depot(&pool, Language::Italian).await.len(), 1);
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_collection.sql")
    )]
    async fn it_should_use_the_category_of_the_vehicle_in_a_set(pool: SqlitePool) {
        execute(&pool, "UPDATE railway_models SET category = 'TRAIN_SETS'").await;

        let depot = find_depot(&pool, Language::Italian).await;
        assert_eq!(depot[0].category, RollingStockCategory::Locomotive);
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_collection.sql")
    )]
    async fn it_should_show_the_address_only_with_a_decoder(pool: SqlitePool) {
        execute(&pool, "UPDATE owned_rolling_stocks SET dcc_address = 44").await;
        assert_eq!(
            find_depot(&pool, Language::Italian).await[0].dcc_address,
            None
        );

        // It came with a decoder, even if nobody knows which one
        execute(&pool, "UPDATE rolling_stocks SET control = 'DCC_SOUND'").await;
        assert_eq!(
            find_depot(&pool, Language::Italian).await[0].dcc_address,
            Some(44)
        );
        execute(&pool, "UPDATE rolling_stocks SET control = NULL").await;

        execute(
            &pool,
            "INSERT INTO decoders (id, manufacturer_id, product_code, decoder_type, protocol, decoder_interface)
             VALUES ('trn:decoder:acme:1', 'trn:manufacturer:acme', '1', 'FUNCTION', 'DCC', 'MTC_21')",
        )
        .await;
        execute(
            &pool,
            "UPDATE owned_rolling_stocks SET installed_decoder_id = 'trn:decoder:acme:1'",
        )
        .await;
        assert_eq!(
            find_depot(&pool, Language::Italian).await[0].dcc_address,
            Some(44)
        );
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_collection.sql")
    )]
    async fn it_should_describe_the_model_in_the_given_language(pool: SqlitePool) {
        let english = "Locomotiva elettrica E.444.005 Tartaruga";
        execute(
            &pool,
            "INSERT INTO railway_model_translations (railway_model_id, language_code, description)
             VALUES ('trn:railway-model:acme:60100', 'it', 'Tartaruga')",
        )
        .await;

        for (lang, description) in [
            (Language::Italian, "Tartaruga"),
            (Language::English, english),
            (Language::German, english),
        ] {
            assert_eq!(find_depot(&pool, lang).await[0].description, description);
        }
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_collection.sql")
    )]
    async fn it_should_keep_a_vehicle_that_left_the_catalogue(pool: SqlitePool) {
        execute(
            &pool,
            "UPDATE owned_rolling_stocks SET rolling_stock_id = NULL",
        )
        .await;

        let depot = find_depot(&pool, Language::Italian).await;
        assert_eq!(depot.len(), 1);
        assert_eq!(depot[0].series_code, None);
        assert_eq!(depot[0].category, RollingStockCategory::Locomotive);
        assert_eq!(
            depot[0].description,
            "Locomotiva elettrica E.444.005 Tartaruga"
        );
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_collection.sql")
    )]
    async fn it_should_report_a_failed_query(pool: SqlitePool) {
        execute(&pool, "DROP VIEW rolling_stock_details").await;

        let mut conn = pool.acquire().await.expect("acquire connection");
        let result = SqliteDepotReader::new(&mut conn)
            .find_rolling_stocks(Language::Italian)
            .await;

        assert!(result.is_err());
    }
}
