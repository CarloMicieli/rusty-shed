use super::entities::{
    ProductRow, ProductViewRow, TranslationRow, product_view_columns, shown_language,
};
use super::inventory_repository::SqliteSceneryInventoryRepository;
use super::search_index::rebuild_scenery_search_index;
use crate::catalog::domain::manufacturer::ManufacturerId;
use crate::core::domain::Language;
use crate::core::domain::domain_error::DomainError;
use crate::core::domain::full_text::fts_prefix_term;
use crate::core::domain::identifiers::slugify_entity_name;
use crate::core::infrastructure::unit_of_work::SqliteUnitOfWork;
use crate::scenery_inventory::domain::views::SceneryProductView;
use crate::scenery_inventory::domain::{
    SceneryId, SceneryInventoryRepository, SceneryInventoryUowExt, SceneryProduct,
    SceneryProductRepository,
};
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
            "SELECT id, manufacturer_id, product_code, scale, length_mm, width_mm, height_mm, \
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
             (id, manufacturer_id, product_code, scale, length_mm, width_mm, height_mm, delivery_date) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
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
        .execute(&mut *self.executor)
        .await?;
        self.save_translations(product).await
    }

    async fn update(&mut self, product: &SceneryProduct) -> Result<(), DomainError> {
        let updated = sqlx::query(
            "UPDATE scenery_products \
             SET manufacturer_id = ?2, product_code = ?3, scale = ?4, length_mm = ?5, \
                 width_mm = ?6, height_mm = ?7, delivery_date = ?8, \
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
