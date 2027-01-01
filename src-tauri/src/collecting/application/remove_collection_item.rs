use crate::catalog::domain::railway_model::RailwayModelUowExt;
use crate::collecting::domain::{CollectionId, CollectionUowExt};
use crate::collecting::domain::{CollectionItemId, RemoveCollectionItemInput};
use crate::core::domain::domain_error::DomainError;
use crate::core::domain::{ErrorId, Language};
use chrono::NaiveDate;

/// Use case to remove an item from the collection.
pub struct RemoveCollectionItem;

impl RemoveCollectionItem {
    /// Execute the remove collection item use case.
    ///
    /// # Arguments
    /// - `unit_of_work`: transactional unit providing repository access.
    /// - `collection_item_id`: the item to remove.
    /// - `removed_date`: the date the item was removed.
    ///
    /// # Returns
    /// * the `CollectionItemId` of the removed item on success
    ///
    /// # Errors
    /// Returns `DomainError::NotFound` when the collection, the item or its model is missing.
    ///
    /// # Type Parameters
    /// - `U`: Unit of work type implementing `CollectionUowExt`, `RailwayModelUowExt` and `Send`.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        collection_item_id: CollectionItemId,
        removed_date: NaiveDate,
    ) -> Result<CollectionItemId, DomainError>
    where
        U: CollectionUowExt + RailwayModelUowExt + Send,
    {
        let collection_id = CollectionId::default();
        let mut collection = unit_of_work
            .collections_repository()
            .find_by_id(&collection_id)
            .await?
            .ok_or_else(|| not_found("Collection", &collection_id))?;

        let railway_model_id = collection
            .items
            .iter()
            .find(|item| item.id == collection_item_id)
            .map(|item| item.railway_model_id.clone())
            .ok_or_else(|| not_found("CollectionItem", &collection_item_id))?;

        // The collection counts its items by category, which only the catalogue knows
        let railway_model = unit_of_work
            .railway_model_repository()
            .find_by_id(&railway_model_id, Language::English)
            .await?
            .ok_or_else(|| not_found("RailwayModel", &railway_model_id))?;

        collection.remove_item(RemoveCollectionItemInput {
            collection_item_id: collection_item_id.clone(),
            category: railway_model.category,
            removed_date,
        });

        unit_of_work
            .collections_repository()
            .save(&mut collection)
            .await?;

        Ok(collection_item_id)
    }
}

fn not_found(resource: &str, identifier: &impl ToString) -> DomainError {
    DomainError::NotFound {
        id: ErrorId::generate(),
        resource: resource.to_string(),
        identifier: identifier.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::domain::manufacturer::ManufacturerId;
    use crate::catalog::domain::railway_model::{
        Category, MockRailwayModelRepository, PowerMethod, ProductCode, RailwayModel,
        RailwayModelId,
    };
    use crate::catalog::domain::scale::Scale;
    use crate::collecting::application::testing::FakeUow;
    use crate::collecting::domain::{
        Collection, CollectionItem, CollectionSummary, MockCollectionRepository,
    };
    use crate::core::domain::LocalizedField;
    use pretty_assertions::assert_eq;

    fn locomotive() -> RailwayModel {
        RailwayModel {
            id: RailwayModelId::try_from("trn:railway-model:acme:60100").expect("valid id"),
            manufacturer_id: ManufacturerId::try_from("trn:manufacturer:acme").expect("valid id"),
            product_code: ProductCode::try_from("60100").expect("valid code"),
            description: LocalizedField {
                lang: Language::English,
                value: "Tartaruga".to_string(),
            },
            details: None,
            power_method: PowerMethod::DC,
            scale: Scale::H0,
            epoch: "IV".into(),
            category: Category::Locomotives,
            delivery_date: None,
            availability_status: None,
            total_length: None,
            rolling_stocks: vec![],
            pending_events: Vec::new(),
        }
    }

    fn collection_with(item: Option<CollectionItem>) -> Collection {
        Collection {
            summary: CollectionSummary {
                locomotives_count: 1,
                ..CollectionSummary::default()
            },
            items: item.into_iter().collect(),
            ..Collection::default()
        }
    }

    fn item_of(railway_model_id: &RailwayModelId) -> CollectionItem {
        CollectionItem {
            id: CollectionItemId::default(),
            railway_model_id: railway_model_id.clone(),
            added_date: date(),
            removed_date: None,
            purchase_condition: None,
            model_condition: None,
            box_condition: None,
            notes: None,
            rolling_stocks: vec![],
            purchase_info: None,
        }
    }

    fn date() -> NaiveDate {
        NaiveDate::from_ymd_opt(2024, 6, 1).expect("valid date")
    }

    #[tokio::test]
    async fn it_should_remove_the_item_in_the_category_of_its_model() {
        let model = locomotive();
        let item = item_of(&model.id);
        let item_id = item.id.clone();

        let mut reader = MockCollectionRepository::new();
        reader
            .expect_find_by_id()
            .once()
            .returning(move |_| Ok(Some(collection_with(Some(item.clone())))));
        let mut writer = MockCollectionRepository::new();
        writer
            .expect_save()
            .withf(|collection| {
                collection.summary.locomotives_count == 0
                    && collection.items[0].removed_date == Some(date())
            })
            .once()
            .returning(|_| Ok(()));
        let mut models = MockRailwayModelRepository::new();
        models
            .expect_find_by_id()
            .once()
            .returning(move |_, _| Ok(Some(model.clone())));
        let mut unit_of_work = FakeUow::new(reader, models).with_collection_repo(writer);

        let result =
            RemoveCollectionItem::execute(&mut unit_of_work, item_id.clone(), date()).await;

        assert_eq!(result.expect("the item should be removed"), item_id);
    }

    #[tokio::test]
    async fn it_should_save_nothing_when_the_item_is_missing() {
        let mut reader = MockCollectionRepository::new();
        reader
            .expect_find_by_id()
            .once()
            .returning(|_| Ok(Some(collection_with(None))));
        let mut unit_of_work = FakeUow::new(reader, MockRailwayModelRepository::new());

        let result =
            RemoveCollectionItem::execute(&mut unit_of_work, CollectionItemId::default(), date())
                .await;

        assert!(matches!(result, Err(DomainError::NotFound { .. })));
    }
}
