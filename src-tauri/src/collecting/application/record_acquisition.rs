use crate::catalog::application::{SaveRailwayModel, SaveRailwayModelInput};
use crate::catalog::domain::railway_model::RailwayModelUowExt;
use crate::collecting::domain::{
    BoxCondition, CollectionId, CollectionItemId, CollectionUowExt, ModelCondition,
    NewCollectionItem, PreOrderInfo, PurchaseCondition, PurchaseInfoId,
};
use crate::core::domain::domain_error::DomainError;
use crate::core::domain::{IdProvider, Language, MonetaryAmount};
use crate::prototypes::domain::livery::LiveryUowExt;
use crate::prototypes::domain::prototype::PrototypeUowExt;
use crate::sellers::domain::seller_id::SellerId;
use chrono::NaiveDate;

/// Input for the RecordAcquisition use case.
#[derive(Debug, Clone)]
pub struct RecordAcquisitionInput {
    pub seller_id: Option<SellerId>,
    pub purchase_date: NaiveDate,
    pub items: Vec<AcquisitionItemInput>,
}

/// Input for a single item within a RecordAcquisition operation.
#[derive(Debug, Clone)]
pub struct AcquisitionItemInput {
    pub railway_model: SaveRailwayModelInput,
    /// Zero when it is not known; the total price of a pre-order.
    pub price: MonetaryAmount,
    pub details: AcquisitionDetails,
}

/// What can be told about a single model, all of it optional.
#[derive(Debug, Clone, Default)]
pub struct AcquisitionDetails {
    pub purchase_condition: Option<PurchaseCondition>,
    pub model_condition: Option<ModelCondition>,
    pub box_condition: Option<BoxCondition>,
    pub notes: Option<String>,
    /// Set when the model has not arrived yet.
    pub preorder: Option<PreorderTerms>,
}

/// The terms of a pre-order, besides its total price.
#[derive(Debug, Clone)]
pub struct PreorderTerms {
    pub deposit: MonetaryAmount,
    pub expected_date: Option<NaiveDate>,
}

/// Use case: record a batch acquisition (one or more catalog items + collection items).
pub struct RecordAcquisition;

impl RecordAcquisition {
    /// Execute the record acquisition use case.
    ///
    /// For each item:
    /// 1. Creates the catalog entry, or fills in what the existing one is missing.
    /// 2. Loads the `RailwayModel` aggregate (needed by `Collection::add_item`).
    /// 3. Adds a new `CollectionItem` (with purchase info) to the default collection.
    ///
    /// A single `save` on the collection repository is performed after all items
    /// are processed so that the whole batch commits atomically.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U, P, Q>(
        unit_of_work: &mut U,
        collection_item_id_provider: P,
        purchase_info_id_provider: Q,
        input: RecordAcquisitionInput,
    ) -> Result<Vec<CollectionItemId>, DomainError>
    where
        U: CollectionUowExt + RailwayModelUowExt + PrototypeUowExt + LiveryUowExt + Send,
        P: IdProvider<CollectionItemId>,
        Q: IdProvider<PurchaseInfoId>,
    {
        // Load (or auto-create) the default collection
        let collection_id = CollectionId::default();
        let mut collection = unit_of_work
            .collections_repository()
            .find_by_id(&collection_id)
            .await?
            .unwrap_or_default();

        let today = chrono::Local::now().date_naive();
        let mut ids: Vec<CollectionItemId> = Vec::with_capacity(input.items.len());
        let mut preorders = Vec::new();

        for item in input.items {
            let AcquisitionDetails {
                purchase_condition,
                model_condition,
                box_condition,
                notes,
                preorder,
            } = item.details;
            if let Some(terms) = &preorder {
                PreOrderInfo::validate_deposit(&terms.deposit, &item.price)?;
            }

            // 1. Create the catalog entry, or complete the one that is there
            let model_id = SaveRailwayModel::execute(unit_of_work, item.railway_model)
                .await?
                .id;

            // 2. Load the full aggregate (required by NewCollectionItem)
            let railway_model = unit_of_work
                .railway_model_repository()
                .find_by_id(&model_id, Language::English)
                .await?
                .ok_or_else(|| DomainError::NotFound {
                    id: crate::core::domain::ErrorId::generate(),
                    resource: "RailwayModel".to_string(),
                    identifier: model_id.to_string(),
                })?;

            // 3. Record the purchase
            let collection_item_id = collection_item_id_provider.next_id();
            let purchase_info_id = purchase_info_id_provider.next_id();

            if let Some(terms) = preorder {
                preorders.push((collection_item_id.clone(), terms, item.price.clone()));
            }

            let new_item = NewCollectionItem {
                collection_item_id: collection_item_id.clone(),
                purchase_info_id,
                railway_model,
                price: item.price,
                seller_id: input.seller_id.clone(),
                added_date: today,
                purchase_date: input.purchase_date,
                purchase_condition,
                model_condition,
                box_condition,
                notes,
            };

            collection.add_item(new_item);
            ids.push(collection_item_id);
        }

        // 4. Persist the collection once for the entire batch
        unit_of_work
            .collections_repository()
            .save(&mut collection)
            .await?;

        // 5. A pre-order replaces the purchase that was just saved
        for (
            id,
            PreorderTerms {
                deposit,
                expected_date,
            },
            total,
        ) in preorders
        {
            unit_of_work
                .collections_repository()
                .convert_to_preorder(
                    &id,
                    deposit.amount,
                    deposit.currency.to_code(),
                    total.amount,
                    total.currency.to_code(),
                    expected_date,
                )
                .await?;
        }

        Ok(ids)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::domain::manufacturer::ManufacturerId;
    use crate::catalog::domain::railway_model::{
        Category, MockRailwayModelRepository, PowerMethod, ProductCode, RailwayModel,
        RailwayModelEvent, RailwayModelId,
    };
    use crate::catalog::domain::scale::Scale;
    use crate::collecting::application::testing::FakeUow;
    use crate::collecting::domain::{Collection, MockCollectionRepository};
    use crate::core::domain::LocalizedField;
    use crate::core::domain::identifiers::Identifier;
    use crate::core::domain::test_utils::SequentialIdProvider;
    use crate::core::domain::{Currency, LocalizedText};
    use pretty_assertions::assert_eq;

    fn manufacturer_id() -> ManufacturerId {
        ManufacturerId::from_string_unchecked("trn:manufacturer:acme".to_string())
    }

    fn railway_model() -> RailwayModel {
        let model_id = RailwayModelId::new(&manufacturer_id(), "60100").expect("valid model id");

        RailwayModel {
            id: model_id,
            manufacturer_id: manufacturer_id(),
            product_code: ProductCode::try_from("60100").expect("valid product code"),
            description: LocalizedField {
                lang: Language::English,
                value: "ACME test model".to_string(),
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
            pending_events: vec![],
        }
    }

    fn input_with_product_code(product_code: &str) -> RecordAcquisitionInput {
        RecordAcquisitionInput {
            seller_id: None,
            purchase_date: NaiveDate::from_ymd_opt(2026, 2, 1).expect("valid date"),
            items: vec![AcquisitionItemInput {
                railway_model: SaveRailwayModelInput {
                    manufacturer_id: manufacturer_id().to_string(),
                    product_code: product_code.to_string(),
                    description: LocalizedText::in_language(Language::Italian, "ACME test model"),
                    category: "LOCOMOTIVES".to_string(),
                    scale: "H0".to_string(),
                    epoch: "IV".to_string(),
                    power_method: "DC".to_string(),
                    rolling_stocks: vec![],
                    details: LocalizedText::default(),
                    delivery_date: None,
                    availability_status: None,
                },
                price: MonetaryAmount::new(12_500, Currency::EUR),
                details: AcquisitionDetails::default(),
            }],
        }
    }

    #[tokio::test]
    async fn it_should_create_missing_catalog_model_and_save_collection() {
        let model = railway_model();

        let mut collections_find = MockCollectionRepository::new();
        collections_find
            .expect_find_by_id()
            .once()
            .returning(|_| Ok(None));

        let mut collections_save = MockCollectionRepository::new();
        collections_save
            .expect_save()
            .once()
            .returning(|collection| {
                assert_eq!(collection.items.len(), 1);
                Ok(())
            });

        let mut railway_find_missing = MockRailwayModelRepository::new();
        railway_find_missing
            .expect_find_by_id()
            .once()
            .returning(|_, _| Ok(None));

        let mut railway_create = MockRailwayModelRepository::new();
        railway_create
            .expect_save()
            .withf(|model| {
                matches!(
                    model.pending_events.as_slice(),
                    [RailwayModelEvent::RailwayModelCreated { params, .. }]
                        if params.description
                            == LocalizedText::in_language(Language::Italian, "ACME test model")
                )
            })
            .once()
            .returning(|_| Ok(()));

        let mut railway_find_created = MockRailwayModelRepository::new();
        railway_find_created
            .expect_find_by_id()
            .once()
            .returning(move |_, _| Ok(Some(model.clone())));

        let mut uow = FakeUow::default()
            .with_collection_repo(collections_find)
            .with_collection_repo(collections_save)
            .with_railway_repo(railway_find_missing)
            .with_railway_repo(railway_create)
            .with_railway_repo(railway_find_created);

        let expected_item_id = CollectionItemId::new_from_parts(&["test-item-id"]);
        let expected_purchase_id = PurchaseInfoId::new_from_parts(&["test-purchase-id"]);

        let item_id_provider = SequentialIdProvider::new(vec![expected_item_id.clone()]);
        let purchase_id_provider = SequentialIdProvider::new(vec![expected_purchase_id]);

        let result = RecordAcquisition::execute(
            &mut uow,
            item_id_provider,
            purchase_id_provider,
            input_with_product_code("60100"),
        )
        .await
        .expect("record acquisition should succeed");

        assert_eq!(result, vec![expected_item_id]);
    }

    #[tokio::test]
    async fn it_should_return_not_found_when_model_is_not_retrievable_after_create() {
        let mut collections_find = MockCollectionRepository::new();
        collections_find
            .expect_find_by_id()
            .once()
            .returning(|_| Ok(Some(Collection::default())));

        let mut railway_find_missing = MockRailwayModelRepository::new();
        railway_find_missing
            .expect_find_by_id()
            .once()
            .returning(|_, _| Ok(None));

        let mut railway_create = MockRailwayModelRepository::new();
        railway_create.expect_save().once().returning(|_| Ok(()));

        let mut railway_find_missing_again = MockRailwayModelRepository::new();
        railway_find_missing_again
            .expect_find_by_id()
            .once()
            .returning(|_, _| Ok(None));

        let mut uow = FakeUow::default()
            .with_collection_repo(collections_find)
            .with_railway_repo(railway_find_missing)
            .with_railway_repo(railway_create)
            .with_railway_repo(railway_find_missing_again);

        let item_id_provider = SequentialIdProvider::new(vec![CollectionItemId::default()]);
        let purchase_id_provider = SequentialIdProvider::new(vec![PurchaseInfoId::default()]);

        let result = RecordAcquisition::execute(
            &mut uow,
            item_id_provider,
            purchase_id_provider,
            input_with_product_code("60100"),
        )
        .await;

        assert!(matches!(result, Err(DomainError::NotFound { .. })));
    }

    #[tokio::test]
    async fn it_should_map_invalid_product_code_to_validation_error() {
        let mut collections_find = MockCollectionRepository::new();
        collections_find
            .expect_find_by_id()
            .once()
            .returning(|_| Ok(Some(Collection::default())));

        let mut uow = FakeUow::default().with_collection_repo(collections_find);

        let item_id_provider = SequentialIdProvider::new(vec![CollectionItemId::default()]);
        let purchase_id_provider = SequentialIdProvider::new(vec![PurchaseInfoId::default()]);

        let result = RecordAcquisition::execute(
            &mut uow,
            item_id_provider,
            purchase_id_provider,
            input_with_product_code(""),
        )
        .await;

        assert!(matches!(result, Err(DomainError::Validation { .. })));
    }
}
