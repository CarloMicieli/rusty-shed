use super::entities::{
    ProductRow, ProductViewRow, TranslationRow, product_view_columns, shown_language,
};
use super::inventory_repository::SqliteSceneryInventoryRepository;
use super::search_index::rebuild_scenery_search_index;
use crate::accessories::domain::scenery_kits::views::SceneryProductView;
use crate::accessories::domain::scenery_kits::{
    SceneryCategory, SceneryId, SceneryInventoryRepository, SceneryInventoryUowExt, SceneryProduct,
    SceneryProductRepository,
};
use crate::catalog::domain::manufacturer::ManufacturerId;
use crate::core::domain::Language;
use crate::core::domain::domain_error::DomainError;
use crate::core::domain::full_text::fts_prefix_term;
use crate::core::domain::identifiers::slugify_entity_name;
use crate::core::infrastructure::unit_of_work::SqliteUnitOfWork;
use sqlx::SqliteConnection;
use std::collections::HashSet;

/// SQLite-backed repository for scenery products.
pub struct SqliteSceneryProductRepository<'conn> {
    executor: &'conn mut SqliteConnection,
}

impl<'conn> SqliteSceneryProductRepository<'conn> {
    pub fn new(executor: &'conn mut SqliteConnection) -> Self {
        Self { executor }
    }

    /// Replaces the translations of a product and brings its search rows in line.
    async fn save_translations(&mut self, product: &SceneryProduct) -> Result<(), DomainError> {
        sqlx::query("DELETE FROM scenery_product_translations WHERE scenery_id = ?1")
            .bind(&product.id)
            .execute(&mut *self.executor)
            .await?;
        for translation in &product.translations {
            sqlx::query(
                "INSERT INTO scenery_product_translations \
                 (scenery_id, language_code, description, details) VALUES (?1, ?2, ?3, ?4)",
            )
            .bind(&product.id)
            .bind(translation.lang.to_string())
            .bind(&translation.description)
            .bind(&translation.details)
            .execute(&mut *self.executor)
            .await?;
        }
        rebuild_scenery_search_index(&mut *self.executor, product.id.as_ref()).await?;
        Ok(())
    }
}

#[async_trait::async_trait]
impl SceneryProductRepository for SqliteSceneryProductRepository<'_> {
    async fn find_by_id(&mut self, id: &SceneryId) -> Result<Option<SceneryProduct>, DomainError> {
        let row: Option<ProductRow> = sqlx::query_as(
            "SELECT id, manufacturer_id, product_code, category, scale, length_mm, width_mm, height_mm, \
                    delivery_date \
             FROM scenery_products WHERE id = ?1",
        )
        .bind(id)
        .fetch_optional(&mut *self.executor)
        .await?;
        let Some(row) = row else {
            return Ok(None);
        };
        let translations: Vec<TranslationRow> = sqlx::query_as(
            "SELECT language_code, description, details \
             FROM scenery_product_translations WHERE scenery_id = ?1 ORDER BY language_code",
        )
        .bind(id)
        .fetch_all(&mut *self.executor)
        .await?;
        row.into_product(translations).map(Some)
    }

    async fn find_id_by_code(
        &mut self,
        manufacturer_id: &ManufacturerId,
        product_code: &str,
    ) -> Result<Option<SceneryId>, DomainError> {
        let id = sqlx::query_scalar(
            "SELECT id FROM scenery_products WHERE manufacturer_id = ?1 AND product_code = ?2",
        )
        .bind(manufacturer_id.as_ref())
        .bind(product_code)
        .fetch_optional(&mut *self.executor)
        .await?;
        Ok(id)
    }

    async fn insert(&mut self, product: &SceneryProduct) -> Result<(), DomainError> {
        sqlx::query(
            "INSERT INTO scenery_products \
             (id, manufacturer_id, product_code, scale, length_mm, width_mm, height_mm, delivery_date, \
              category) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        )
        .bind(&product.id)
        .bind(product.manufacturer_id.as_ref())
        .bind(&product.product_code)
        .bind(product.scale.as_code())
        .bind(product.length_mm)
        .bind(product.width_mm)
        .bind(product.height_mm)
        // As text: the sqlx encoding of `DeliveryDate` cannot be parsed again
        .bind(product.delivery_date.as_ref().map(ToString::to_string))
        .bind(product.category.map(SceneryCategory::as_code))
        .execute(&mut *self.executor)
        .await?;
        self.save_translations(product).await
    }

    async fn update(&mut self, product: &SceneryProduct) -> Result<(), DomainError> {
        let updated = sqlx::query(
            "UPDATE scenery_products \
             SET manufacturer_id = ?2, product_code = ?3, scale = ?4, length_mm = ?5, \
                 width_mm = ?6, height_mm = ?7, delivery_date = ?8, category = ?9, \
                 updated_at = CURRENT_TIMESTAMP, version = version + 1 \
             WHERE id = ?1",
        )
        .bind(&product.id)
        .bind(product.manufacturer_id.as_ref())
        .bind(&product.product_code)
        .bind(product.scale.as_code())
        .bind(product.length_mm)
        .bind(product.width_mm)
        .bind(product.height_mm)
        .bind(product.delivery_date.as_ref().map(ToString::to_string))
        .bind(product.category.map(SceneryCategory::as_code))
        .execute(&mut *self.executor)
        .await?
        .rows_affected();
        if updated == 0 {
            return Err(DomainError::not_found(
                "Scenery product",
                product.id.to_string(),
            ));
        }
        self.save_translations(product).await
    }

    async fn find_all_views(
        &mut self,
        lang: Language,
    ) -> Result<Vec<SceneryProductView>, DomainError> {
        let rows: Vec<ProductViewRow> = sqlx::query_as(concat!(
            "SELECT ",
            product_view_columns!(),
            " FROM scenery_products sp JOIN manufacturers m ON m.id = sp.manufacturer_id \
             ORDER BY m.name, sp.product_code"
        ))
        .bind(lang.to_string())
        .fetch_all(&mut *self.executor)
        .await?;
        rows.into_iter().map(SceneryProductView::try_from).collect()
    }

    async fn search(&mut self, query: &str, lang: Language) -> Result<Vec<SceneryId>, DomainError> {
        let mut products: Vec<(SceneryId, String, String)> = sqlx::query_as(
            "SELECT sp.id, m.name, sp.product_code \
             FROM scenery_products sp JOIN manufacturers m ON m.id = sp.manufacturer_id \
             ORDER BY m.name, sp.product_code",
        )
        .fetch_all(&mut *self.executor)
        .await?;

        for word in query.split_whitespace() {
            // Only the texts on screen count, or results would seem not to match
            let by_text: HashSet<SceneryId> = sqlx::query_scalar(concat!(
                "SELECT i.scenery_id FROM scenery_product_search_idx i \
                 WHERE scenery_product_search_idx MATCH ?2 AND i.language_code = ",
                shown_language!("i.scenery_id", "description"),
                " UNION SELECT i.scenery_id FROM scenery_product_search_idx i \
                 WHERE scenery_product_search_idx MATCH ?3 AND i.language_code = ",
                shown_language!("i.scenery_id", "details"),
            ))
            .bind(lang.to_string())
            .bind(format!("description : {}", fts_prefix_term(word)))
            .bind(format!("details : {}", fts_prefix_term(word)))
            .fetch_all(&mut *self.executor)
            .await?
            .into_iter()
            .collect();

            products.retain(|(id, manufacturer, code)| {
                by_text.contains(id)
                    || contains_word(manufacturer, word)
                    || contains_word(code, word)
            });
        }

        Ok(products.into_iter().map(|(id, _, _)| id).collect())
    }
}

/// Looks for a word ignoring case and accents, as the search index does.
fn contains_word(text: &str, word: &str) -> bool {
    match slugify_entity_name(word) {
        // Nothing but symbols
        slug if slug.is_empty() => text.contains(word),
        slug => slugify_entity_name(text).contains(&slug),
    }
}

impl SceneryInventoryUowExt for SqliteUnitOfWork {
    fn scenery_products_repo(&mut self) -> Box<dyn SceneryProductRepository + '_> {
        Box::new(SqliteSceneryProductRepository::new(&mut self.tx))
    }

    fn scenery_inventories_repo(&mut self) -> Box<dyn SceneryInventoryRepository + '_> {
        Box::new(SqliteSceneryInventoryRepository::new(&mut self.tx))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::accessories::domain::scenery_kits::{SceneryScale, SceneryTranslation};
    use crate::catalog::domain::railway_model::DeliveryDate;
    use crate::catalog::domain::scale::Scale;
    use pretty_assertions::assert_eq;
    use sqlx::SqlitePool;

    const STATION: &str = "trn:scenery:faller:110113";
    const PLASTER: &str = "trn:scenery:faller:180500";
    const SIGNAL_BOX: &str = "trn:scenery:auhagen:11331";

    fn id(value: &str) -> SceneryId {
        SceneryId::try_from(value).expect("valid id")
    }

    fn manufacturer(value: &str) -> ManufacturerId {
        ManufacturerId::try_from(value).expect("valid id")
    }

    fn translation(lang: Language, description: &str, details: Option<&str>) -> SceneryTranslation {
        SceneryTranslation {
            lang,
            description: description.to_string(),
            details: details.map(ToString::to_string),
        }
    }

    fn station() -> SceneryProduct {
        SceneryProduct {
            id: id(STATION),
            manufacturer_id: manufacturer("trn:manufacturer:faller"),
            product_code: "110113".to_string(),
            category: Some(SceneryCategory::Stations),
            scale: SceneryScale::Scale(Scale::H0),
            length_mm: Some(360),
            width_mm: Some(150),
            height_mm: Some(170),
            delivery_date: Some(DeliveryDate::parse("2024/Q3").expect("valid date")),
            translations: vec![
                translation(Language::English, "Country station", Some("With platform")),
                translation(Language::Italian, "Stazione di campagna", None),
            ],
        }
    }

    fn water_tower(value: &str) -> SceneryProduct {
        SceneryProduct {
            id: id(value),
            manufacturer_id: manufacturer("trn:manufacturer:auhagen"),
            product_code: "11335".to_string(),
            category: None,
            scale: SceneryScale::NEUTRAL,
            length_mm: None,
            width_mm: Some(70),
            height_mm: None,
            delivery_date: Some(DeliveryDate::parse("2025/04").expect("valid date")),
            translations: vec![translation(Language::German, "Wasserturm", Some("Bausatz"))],
        }
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_scenery_inventory.sql")
    )]
    async fn it_should_find_product_by_id(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqliteSceneryProductRepository::new(&mut conn);

        let found = repository.find_by_id(&id(STATION)).await.expect("find");
        assert_eq!(found, Some(station()));

        let missing = repository.find_by_id(&id("trn:scenery:faller:0")).await;
        assert_eq!(missing.expect("find"), None);
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_scenery_inventory.sql")
    )]
    async fn it_should_find_id_by_code(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqliteSceneryProductRepository::new(&mut conn);

        for (manufacturer_id, code, expected) in [
            ("trn:manufacturer:faller", "110113", Some(id(STATION))),
            ("trn:manufacturer:auhagen", "110113", None),
            ("trn:manufacturer:faller", "11011", None),
        ] {
            let found = repository
                .find_id_by_code(&manufacturer(manufacturer_id), code)
                .await
                .expect("find");
            assert_eq!(found, expected, "{manufacturer_id} {code}");
        }
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_find_nothing_in_empty_tables(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqliteSceneryProductRepository::new(&mut conn);

        let views = repository.find_all_views(Language::English).await;
        assert!(views.expect("views").is_empty());
        let found = repository.search("station", Language::English).await;
        assert_eq!(found.expect("search"), []);
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_scenery_inventory.sql")
    )]
    async fn it_should_find_all_views_with_the_best_texts(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqliteSceneryProductRepository::new(&mut conn);

        let views = repository
            .find_all_views(Language::Italian)
            .await
            .expect("views");

        // By manufacturer and code; missing texts are in English, or else in any language
        let texts: Vec<(&str, &str, &str, Option<&str>)> = views
            .iter()
            .map(|view| {
                (
                    view.id.as_ref(),
                    view.manufacturer_name.as_str(),
                    view.description.as_str(),
                    view.details.as_deref(),
                )
            })
            .collect();
        assert_eq!(
            texts,
            [
                (SIGNAL_BOX, "Auhagen", "Stellwerk", None),
                (
                    STATION,
                    "Faller",
                    "Stazione di campagna",
                    Some("With platform")
                ),
                (PLASTER, "Faller", "Rock plaster", None),
            ]
        );

        let expected = station();
        let view = &views[1];
        assert_eq!(view.manufacturer_id, expected.manufacturer_id);
        assert_eq!(view.product_code, expected.product_code);
        assert_eq!(view.category, expected.category);
        assert_eq!(views[2].category, None);
        assert_eq!(view.scale, expected.scale);
        assert_eq!(view.length_mm, expected.length_mm);
        assert_eq!(view.width_mm, expected.width_mm);
        assert_eq!(view.height_mm, expected.height_mm);
        assert_eq!(view.delivery_date, expected.delivery_date);
        assert_eq!(views[2].scale, SceneryScale::NEUTRAL);
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_scenery_inventory.sql")
    )]
    async fn it_should_insert_product(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqliteSceneryProductRepository::new(&mut conn);
        let product = water_tower("trn:scenery:auhagen:11335");

        repository.insert(&product).await.expect("insert");

        let found = repository.find_by_id(&product.id).await.expect("find");
        assert_eq!(found, Some(product.clone()));
        let found = repository.search("wasserturm", Language::German).await;
        assert_eq!(found.expect("search"), [product.id]);
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_scenery_inventory.sql")
    )]
    async fn it_should_refuse_duplicates_and_unknown_manufacturers(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqliteSceneryProductRepository::new(&mut conn);
        let mut same_code = water_tower("trn:scenery:auhagen:other");
        same_code.product_code = "11331".to_string();
        let mut unknown_manufacturer = water_tower("trn:scenery:unknown:11335");
        unknown_manufacturer.manufacturer_id = manufacturer("trn:manufacturer:unknown");

        for product in [water_tower(STATION), same_code, unknown_manufacturer] {
            let result = repository.insert(&product).await;
            assert!(result.is_err(), "{}", product.id);
        }
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_scenery_inventory.sql")
    )]
    async fn it_should_update_product_translations_and_search_index(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqliteSceneryProductRepository::new(&mut conn);
        let product = water_tower(STATION);

        repository.update(&product).await.expect("update");

        let found = repository.find_by_id(&product.id).await.expect("find");
        assert_eq!(found, Some(product));
        for (query, expected) in [("station", vec![]), ("wasserturm", vec![id(STATION)])] {
            let found = repository.search(query, Language::English).await;
            assert_eq!(found.expect("search"), expected, "{query}");
        }
        let version: i64 = sqlx::query_scalar("SELECT version FROM scenery_products WHERE id = ?1")
            .bind(STATION)
            .fetch_one(&mut *conn)
            .await
            .expect("version");
        assert_eq!(version, 1);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_not_update_a_missing_product(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqliteSceneryProductRepository::new(&mut conn);

        let result = repository.update(&station()).await;

        assert!(matches!(result, Err(DomainError::NotFound { .. })));
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_scenery_inventory.sql")
    )]
    async fn it_should_search_every_word_in_the_texts_on_screen(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqliteSceneryProductRepository::new(&mut conn);

        for (query, lang, expected) in [
            ("stat", Language::English, vec![STATION]),
            ("STAZIONE", Language::Italian, vec![STATION]),
            // Shown in Italian, while the details are in English only
            ("country", Language::Italian, vec![]),
            ("platform", Language::Italian, vec![STATION]),
            ("faller", Language::English, vec![STATION, PLASTER]),
            ("faller plaster", Language::English, vec![PLASTER]),
            ("auhagen plaster", Language::English, vec![]),
            ("11331", Language::English, vec![SIGNAL_BOX]),
            // No words: nothing to leave out
            ("  ", Language::English, vec![SIGNAL_BOX, STATION, PLASTER]),
        ] {
            let found = repository.search(query, lang).await.expect("search");
            let found: Vec<&str> = found.iter().map(AsRef::as_ref).collect();
            assert_eq!(found, expected, "{query} in {lang}");
        }
    }
}
