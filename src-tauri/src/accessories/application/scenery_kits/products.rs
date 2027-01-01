use crate::accessories::domain::scenery_kits::views::SceneryProductView;
use crate::accessories::domain::scenery_kits::{
    SceneryId, SceneryInventoryUowExt, SceneryProduct, SceneryProductDetails,
    SceneryProductRepository,
};
use crate::core::domain::Language;
use crate::core::domain::domain_error::{DomainError, RefusalReason};

/// Use case to add a scenery product with all its translations.
pub struct CreateSceneryProductUseCase;

impl CreateSceneryProductUseCase {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        details: SceneryProductDetails,
    ) -> Result<SceneryId, DomainError>
    where
        U: SceneryInventoryUowExt,
    {
        let mut repo = unit_of_work.scenery_products_repo();

        let mut attempt = 0;
        let id = loop {
            let id =
                SceneryProduct::id_for(&details.manufacturer_id, &details.product_code, attempt);
            if repo.find_by_id(&id).await?.is_none() {
                break id;
            }
            attempt += 1;
        };

        let product = SceneryProduct::new(id, details)?;
        ensure_code_is_free(repo.as_mut(), &product).await?;
        repo.insert(&product).await?;
        Ok(product.id)
    }
}

/// Use case to change a scenery product, replacing all its translations.
pub struct UpdateSceneryProductUseCase;

impl UpdateSceneryProductUseCase {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        id: SceneryId,
        details: SceneryProductDetails,
    ) -> Result<(), DomainError>
    where
        U: SceneryInventoryUowExt,
    {
        let mut repo = unit_of_work.scenery_products_repo();
        let product = SceneryProduct::new(id, details)?;
        ensure_code_is_free(repo.as_mut(), &product).await?;
        repo.update(&product).await
    }
}

/// A manufacturer has each product code only once.
async fn ensure_code_is_free(
    repo: &mut dyn SceneryProductRepository,
    product: &SceneryProduct,
) -> Result<(), DomainError> {
    match repo
        .find_id_by_code(&product.manufacturer_id, &product.product_code)
        .await?
    {
        Some(id) if id != product.id => Err(DomainError::conflict(
            RefusalReason::DuplicateCode,
            format!(
                "Product code '{}' already exists for this manufacturer",
                product.product_code
            ),
        )),
        _ => Ok(()),
    }
}

/// Query for a product with all its translations, as needed to edit it.
pub struct GetSceneryProductQuery;

impl GetSceneryProductQuery {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        id: &SceneryId,
    ) -> Result<SceneryProduct, DomainError>
    where
        U: SceneryInventoryUowExt,
    {
        unit_of_work
            .scenery_products_repo()
            .find_by_id(id)
            .await?
            .ok_or_else(|| DomainError::not_found("Scenery product", id.to_string()))
    }
}

/// Query for all the products, with their texts in one language.
pub struct GetSceneryProductsQuery;

impl GetSceneryProductsQuery {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        lang: Language,
    ) -> Result<Vec<SceneryProductView>, DomainError>
    where
        U: SceneryInventoryUowExt,
    {
        unit_of_work
            .scenery_products_repo()
            .find_all_views(lang)
            .await
    }
}

/// Query for the products matching a text.
pub struct SearchSceneryProductsQuery;

impl SearchSceneryProductsQuery {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        query: &str,
        lang: Language,
    ) -> Result<Vec<SceneryId>, DomainError>
    where
        U: SceneryInventoryUowExt,
    {
        unit_of_work
            .scenery_products_repo()
            .search(query, lang)
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::accessories::domain::scenery_kits::{
        MockSceneryProductRepository, SceneryScale, SceneryTranslation,
    };
    use crate::app_uow::testing::MockAppUow;
    use crate::catalog::domain::manufacturer::ManufacturerId;
    use crate::core::domain::identifiers::Identifier;
    use pretty_assertions::assert_eq;

    fn details(code: &str) -> SceneryProductDetails {
        SceneryProductDetails {
            manufacturer_id: ManufacturerId::new_from_parts(&["faller"]),
            product_code: code.to_string(),
            category: None,
            scale: SceneryScale::NEUTRAL,
            length_mm: None,
            width_mm: None,
            height_mm: None,
            delivery_date: None,
            translations: vec![SceneryTranslation {
                lang: Language::English,
                description: "Paint".to_string(),
                details: None,
            }],
        }
    }

    #[tokio::test]
    async fn it_should_find_a_free_identifier() {
        let taken = SceneryProduct::new(
            SceneryId::new_from_parts(&["faller", "1"]),
            details("changed since"),
        )
        .unwrap();
        let mut repo = MockSceneryProductRepository::new();
        repo.expect_find_by_id()
            .times(2)
            .returning(move |id| Ok((*id == taken.id).then(|| taken.clone())));
        repo.expect_find_id_by_code().returning(|_, _| Ok(None));
        repo.expect_insert().times(1).returning(|_| Ok(()));
        let mut uow = MockAppUow::new().with_scenery_product(repo);

        let id = CreateSceneryProductUseCase::execute(&mut uow, details("1"))
            .await
            .unwrap();

        assert_eq!(id.as_ref(), "trn:scenery:faller:1-2");
    }

    #[tokio::test]
    async fn it_should_not_store_a_code_already_in_use() {
        let mut repo = MockSceneryProductRepository::new();
        repo.expect_find_id_by_code()
            .returning(|_, _| Ok(Some(SceneryId::new_from_parts(&["faller", "1"]))));
        repo.expect_update().times(0);
        let mut uow = MockAppUow::new().with_scenery_product(repo);

        let other = SceneryId::new_from_parts(&["faller", "2"]);
        let result = UpdateSceneryProductUseCase::execute(&mut uow, other, details("1")).await;

        assert!(matches!(result, Err(DomainError::Conflict { .. })));
    }
}
