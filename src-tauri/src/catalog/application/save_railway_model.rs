use crate::catalog::application::resolve_rolling_stock::resolve_rolling_stock;
use crate::catalog::domain::manufacturer::ManufacturerId;
use crate::catalog::domain::railway_model::localized_field::LocalizedField;
use crate::catalog::domain::railway_model::{
    AvailabilityStatus, Category, DeliveryDate, Epoch, PowerMethod, ProductCode,
    PrototypeSelection, RailwayModel, RailwayModelEvent, RailwayModelId, RailwayModelParams,
    RailwayModelUowExt, RollingStockInput, validate_description,
};
use crate::catalog::domain::scale::Scale;
use crate::core::domain::{Language, LocalizedText, domain_error::DomainError};
use crate::prototypes::domain::livery::LiveryUowExt;
use crate::prototypes::domain::prototype::PrototypeUowExt;
use chrono::Utc;
use serde_json::json;

/// Input for saving (create-or-merge) a simplified railway model.
#[derive(Debug, Clone)]
pub struct SaveRailwayModelInput {
    pub manufacturer_id: String,
    pub product_code: String,
    /// In at least one language.
    pub description: LocalizedText,
    pub category: String,
    pub scale: String,
    pub epoch: String,
    pub power_method: String,
    pub rolling_stocks: Vec<RollingStockInput>,
    pub details: LocalizedText,
    pub delivery_date: Option<DeliveryDate>,
    pub availability_status: Option<AvailabilityStatus>,
}

/// Use case that saves or merges a simplified railway model into the catalog.
pub struct SaveRailwayModel;

impl SaveRailwayModel {
    /// Save or merge a simplified railway model. If a model already exists
    /// it is patched with the provided values (incoming values win). The
    /// texts, delivery date and availability only fill in missing values.
    /// New rolling stocks are appended.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        input: SaveRailwayModelInput,
    ) -> Result<RailwayModelId, DomainError>
    where
        U: RailwayModelUowExt + PrototypeUowExt + LiveryUowExt + Send,
    {
        // Basic validation / parsing
        let manufacturer_id = ManufacturerId::try_from(&input.manufacturer_id)
            .map_err(|e| DomainError::validation(e.to_string()))?;

        let product_code = ProductCode::try_from(input.product_code.clone())
            .map_err(|e| DomainError::validation(e.to_string()))?;

        let power_method = input
            .power_method
            .parse::<PowerMethod>()
            .map_err(|e| DomainError::validation(e.to_string()))?;

        let scale = Scale::try_from(input.scale.as_str())
            .map_err(|e| DomainError::validation(e.to_string()))?;

        let category = input
            .category
            .parse::<Category>()
            .map_err(|e| DomainError::validation(e.to_string()))?;

        let epoch = Epoch::from(input.epoch.as_str());

        let railway_model_id = RailwayModelId::new(&manufacturer_id, &product_code.to_string())
            .map_err(|e| DomainError::validation(e.to_string()))?;

        let description = input.description.trimmed();
        validate_description(&description, &())
            .map_err(|error| DomainError::validation(error.to_string()))?;
        let details = input.details.trimmed();

        // Try to find an existing aggregate, with its texts in every language
        let existing = {
            let mut repository = unit_of_work.railway_model_repository();
            match repository
                .find_by_id(&railway_model_id, Language::default())
                .await?
            {
                Some(aggregate) => repository
                    .find_translations(&railway_model_id)
                    .await?
                    .map(|texts| (aggregate, texts)),
                None => None,
            }
        };

        if let Some((mut aggregate, texts)) = existing {
            // Merge: incoming wins for main fields
            let mut changed = serde_json::Map::new();

            // power method, scale, category, epoch — treat as replacements
            aggregate.power_method = power_method;
            changed.insert(
                "power_method".to_string(),
                json!(aggregate.power_method.to_string()),
            );

            aggregate.scale = scale;
            changed.insert("scale".to_string(), json!(aggregate.scale.to_string()));

            aggregate.category = category;
            changed.insert(
                "category".to_string(),
                json!(aggregate.category.to_string()),
            );

            aggregate.epoch = epoch;
            changed.insert("epoch".to_string(), json!(aggregate.epoch.0.clone()));

            if !changed.is_empty() {
                let ev = RailwayModelEvent::RailwayModelUpdated {
                    event_id: uuid::Uuid::new_v4(),
                    railway_model_id: railway_model_id.clone(),
                    timestamp: Utc::now().naive_utc(),
                    changed: serde_json::Value::Object(changed),
                };
                aggregate.push_event(ev);
            }

            if aggregate.delivery_date.is_none() && input.delivery_date.is_some() {
                aggregate.update_delivery_date(input.delivery_date);
            }
            if aggregate.availability_status.is_none() && input.availability_status.is_some() {
                aggregate.set_availability_status(input.availability_status);
            }
            for lang in Language::ALL {
                let missing =
                    |known: &LocalizedText, incoming: &LocalizedText| match known.get(lang) {
                        Some(text) if !text.trim().is_empty() => None,
                        _ => incoming.get(lang).map(str::to_string),
                    };
                let new_description = missing(&texts.description, &description);
                let new_details = missing(&texts.details, &details);
                if new_description.is_some() || new_details.is_some() {
                    aggregate.upsert_translation(lang, new_description, new_details);
                }
            }

            // Append rolling stocks (but skip duplicates)
            for rolling_stock in input.rolling_stocks {
                // Looked up first, not to create the prototype of a duplicate
                if let PrototypeSelection::Described(description) = &rolling_stock.prototype
                    && aggregate.rolling_stocks.iter().any(|existing| {
                        description.describes(existing)
                            && existing.road_number == rolling_stock.road_number
                    })
                {
                    continue;
                }

                let rolling_stock = resolve_rolling_stock(unit_of_work, rolling_stock).await?;
                let already_exists = aggregate.rolling_stocks.iter().any(|existing| {
                    existing.prototype.id == rolling_stock.prototype.id
                        && existing.road_number == rolling_stock.road_number
                });
                if !already_exists {
                    aggregate.add_rolling_stock(rolling_stock);
                }
            }

            // Persist
            unit_of_work
                .railway_model_repository()
                .save(&mut aggregate)
                .await?;

            Ok(railway_model_id)
        } else {
            // Create new aggregate (reuse AddRailwayModel style)
            let mut rolling_stocks = Vec::with_capacity(input.rolling_stocks.len());
            for rolling_stock in input.rolling_stocks {
                rolling_stocks.push(resolve_rolling_stock(unit_of_work, rolling_stock).await?);
            }

            let railway_model_params = RailwayModelParams {
                manufacturer_id: manufacturer_id.clone(),
                product_code: product_code.clone(),
                power_method,
                scale,
                category,
                epoch,
                delivery_date: input.delivery_date,
                availability_status: input.availability_status,
                description,
                details,
                rolling_stocks,
            };

            let mut aggregate = RailwayModel {
                id: railway_model_id.clone(),
                manufacturer_id: railway_model_params.manufacturer_id.clone(),
                product_code: railway_model_params.product_code.clone(),
                description: LocalizedField::from_text(&railway_model_params.description)
                    .ok_or_else(|| DomainError::validation("description must not be empty"))?,
                details: LocalizedField::from_text(&railway_model_params.details),
                power_method: railway_model_params.power_method,
                scale: railway_model_params.scale.clone(),
                epoch: railway_model_params.epoch.clone(),
                category: railway_model_params.category,
                delivery_date: railway_model_params.delivery_date.clone(),
                availability_status: railway_model_params.availability_status,
                total_length: None,
                rolling_stocks: Vec::new(),
                pending_events: Vec::new(),
            };

            let created_event = RailwayModelEvent::RailwayModelCreated {
                event_id: uuid::Uuid::new_v4(),
                railway_model_id: railway_model_id.clone(),
                timestamp: Utc::now().naive_utc(),
                params: railway_model_params,
            };

            aggregate.push_event(created_event);

            unit_of_work
                .railway_model_repository()
                .save(&mut aggregate)
                .await
                .map(|_| railway_model_id)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::application::testing::FakeUow;
    use crate::catalog::domain::railway_company::RailwayCompanyId;
    use crate::catalog::domain::railway_model::{
        MockRailwayModelRepository, PrototypeDescription, RailwayModelTranslations, RollingStock,
    };
    use crate::core::domain::identifiers::Identifier;
    use crate::prototypes::domain::classification::RollingStockCategory;
    use crate::prototypes::domain::livery::MockLiveryRepository;
    use crate::prototypes::domain::prototype::{MockPrototypeRepository, Prototype};

    fn base_input() -> SaveRailwayModelInput {
        SaveRailwayModelInput {
            manufacturer_id: "trn:manufacturer:acme".to_string(),
            product_code: "P100".to_string(),
            description: LocalizedText::in_language(Language::Italian, "Un modello"),
            category: "Locomotives".to_string(),
            scale: "H0".to_string(),
            epoch: "IV".to_string(),
            power_method: "DC".to_string(),
            rolling_stocks: vec![],
            details: LocalizedText::default(),
            delivery_date: None,
            availability_status: None,
        }
    }

    fn e656() -> Prototype {
        Prototype::for_test("fs-e656", RollingStockCategory::Locomotive, "E.656")
    }

    fn rolling_stock(series_code: &str, road_number: &str) -> RollingStockInput {
        RollingStockInput {
            prototype: PrototypeSelection::Described(PrototypeDescription {
                railway_company_id: RailwayCompanyId::new_from_parts(&["fs"]),
                category: RollingStockCategory::Locomotive,
                series_code: series_code.to_string(),
                series: None,
                language: Language::Italian,
            }),
            livery: None,
            rolling_stock_type: None,
            service_level: None,
            friendly_name: None,
            road_number: Some(road_number.to_string()),
            depot: None,
            is_dummy: false,
            control: None,
            dcc_interface: None,
            length_over_buffers: None,
            technical_specifications: None,
        }
    }

    /// The model of [`base_input`], with one E.656.
    fn existing_model() -> RailwayModel {
        let manufacturer_id = ManufacturerId::new_from_parts(&["acme"]);
        let mut locomotive = RollingStock::new(&e656());
        locomotive.road_number = Some("E.656.001".to_string());
        RailwayModel {
            id: RailwayModelId::new(&manufacturer_id, "P100").expect("valid id"),
            manufacturer_id,
            product_code: ProductCode::try_from("P100").expect("valid code"),
            description: LocalizedField {
                lang: Language::English,
                value: "Old".to_string(),
            },
            details: None,
            power_method: PowerMethod::DC,
            scale: Scale::H0,
            epoch: "III".into(),
            category: Category::Locomotives,
            delivery_date: None,
            availability_status: None,
            total_length: None,
            rolling_stocks: vec![locomotive],
            pending_events: Vec::new(),
        }
    }

    /// Finds the given model first, and then expects one that satisfies the condition.
    fn uow(
        existing: Option<RailwayModel>,
        expected: impl Fn(&RailwayModel) -> bool + Send + 'static,
    ) -> FakeUow {
        let mut find = MockRailwayModelRepository::new();
        find.expect_find_by_id()
            .times(1)
            .returning(move |_, _| Ok(existing.clone()));
        find.expect_find_translations().returning(|id| {
            Ok(Some(RailwayModelTranslations {
                railway_model_id: id.clone(),
                description: LocalizedText::in_language(Language::English, "Old"),
                details: LocalizedText::default(),
            }))
        });
        let mut save = MockRailwayModelRepository::new();
        save.expect_save()
            .withf(move |model| expected(model))
            .times(1)
            .returning(|_| Ok(()));
        let mut prototypes = MockPrototypeRepository::new();
        prototypes
            .expect_find_by_company()
            .returning(|_| Ok(vec![e656()]));
        FakeUow::default()
            .and_railway_models(find)
            .and_railway_models(save)
            .and_prototypes(prototypes)
            .and_liveries(MockLiveryRepository::new())
    }

    #[tokio::test]
    async fn it_should_create_a_new_railway_model_when_missing() {
        let mut input = base_input();
        input.rolling_stocks = vec![rolling_stock("E 656", "1")];
        let mut uow = uow(None, |model| {
            matches!(
                model.pending_events.as_slice(),
                [RailwayModelEvent::RailwayModelCreated { params, .. }]
                    if params.rolling_stocks.len() == 1
                        && params.rolling_stocks[0].prototype.id == e656().id
            )
        });

        let id = SaveRailwayModel::execute(&mut uow, input)
            .await
            .expect("should create railway model");

        assert!(id.to_string().contains("acme"));
    }

    #[tokio::test]
    async fn it_should_update_an_existing_model_and_append_rolling_stock() {
        let mut input = base_input();
        input.rolling_stocks = vec![rolling_stock("E.656", "E.656.002")];
        let mut uow = uow(Some(existing_model()), |model| {
            model.description.value == "Old" && model.rolling_stocks.len() == 2
        });

        SaveRailwayModel::execute(&mut uow, input)
            .await
            .expect("should update railway model");
    }

    #[tokio::test]
    async fn it_should_fill_in_missing_languages_and_overwrite_nothing() {
        let mut input = base_input();
        input
            .description
            .set(Language::English, Some("New".to_string()));
        let mut uow = uow(Some(existing_model()), |model| {
            let texts: Vec<_> = model
                .pending_events
                .iter()
                .filter_map(|event| match event {
                    RailwayModelEvent::TranslationUpserted {
                        lang, description, ..
                    } => Some((*lang, description.as_deref())),
                    _ => None,
                })
                .collect();
            texts == [(Language::Italian, Some("Un modello"))]
        });

        SaveRailwayModel::execute(&mut uow, input)
            .await
            .expect("should update railway model");
    }

    #[tokio::test]
    async fn it_should_skip_duplicate_rolling_stock_when_merging() {
        let mut input = base_input();
        input.rolling_stocks = vec![rolling_stock("e656", "E.656.001")];
        let mut uow = uow(Some(existing_model()), |model| {
            model.rolling_stocks.len() == 1
        });

        SaveRailwayModel::execute(&mut uow, input)
            .await
            .expect("should update railway model");
    }

    #[tokio::test]
    async fn it_should_reject_an_invalid_railway_company() {
        let mut input = base_input();
        let mut invalid = rolling_stock("E.656", "1");
        if let PrototypeSelection::Described(description) = &mut invalid.prototype {
            description.railway_company_id =
                RailwayCompanyId::from_string_unchecked("invalid".to_string());
        }
        input.rolling_stocks = vec![invalid];
        let mut uow = FakeUow::with_railway_models_repo({
            let mut find = MockRailwayModelRepository::new();
            find.expect_find_by_id().returning(|_, _| Ok(None));
            find
        });

        let result = SaveRailwayModel::execute(&mut uow, input).await;

        assert!(
            matches!(result, Err(DomainError::Validation { .. })),
            "{result:?}"
        );
    }
}
