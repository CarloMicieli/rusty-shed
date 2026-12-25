use crate::catalog::application::resolve_rolling_stock::resolve_rolling_stock;
use crate::catalog::domain::manufacturer::ManufacturerId;
use crate::catalog::domain::railway_model::localized_field::LocalizedField;
use crate::catalog::domain::railway_model::{
    AvailabilityStatus, Category, DeliveryDate, Epoch, PowerMethod, ProductCode, RailwayModel,
    RailwayModelDetail, RailwayModelEvent, RailwayModelId, RailwayModelParams, RailwayModelUowExt,
    RollingStockInput, validate_description,
};
use crate::catalog::domain::scale::Scale;
use crate::core::domain::{Language, LocalizedText, domain_error::DomainError};
use crate::prototypes::domain::livery::LiveryUowExt;
use crate::prototypes::domain::prototype::PrototypeUowExt;
use chrono::Utc;

/// Input for saving a simplified railway model.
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

/// The railway model to use after a [`SaveRailwayModel`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedRailwayModel {
    pub id: RailwayModelId,
    /// The model was in the catalog before, and the input only filled in what it was missing.
    pub already_existed: bool,
    /// The details an existing model was missing, and that were taken from the input.
    pub filled_details: Vec<RailwayModelDetail>,
}

/// Values that can fill in what an existing railway model is missing.
struct OptionalDetails {
    description: LocalizedText,
    details: LocalizedText,
    delivery_date: Option<DeliveryDate>,
    availability_status: Option<AvailabilityStatus>,
    rolling_stocks: Vec<RollingStockInput>,
}

/// Use case that creates a simplified railway model, or completes the one the catalog has.
pub struct SaveRailwayModel;

impl SaveRailwayModel {
    /// Creates a simplified railway model. When the catalog has one with the same
    /// manufacturer and product code, the input only fills in the details it is
    /// missing: the ones it has are never changed.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        input: SaveRailwayModelInput,
    ) -> Result<SavedRailwayModel, DomainError>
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

        let existing = unit_of_work
            .railway_model_repository()
            .find_by_id(&railway_model_id, Language::default())
            .await?;
        if let Some(model) = existing {
            let entered = OptionalDetails {
                description,
                details,
                delivery_date: input.delivery_date,
                availability_status: input.availability_status,
                rolling_stocks: input.rolling_stocks,
            };
            return Ok(SavedRailwayModel {
                id: railway_model_id,
                already_existed: true,
                filled_details: Self::fill_missing(unit_of_work, model, entered).await?,
            });
        }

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
            .map(|_| SavedRailwayModel {
                id: railway_model_id,
                already_existed: false,
                filled_details: Vec::new(),
            })
    }

    /// Saves the entered values the model has none for, and tells which ones they are.
    ///
    /// The texts are compared in each language. The rolling stocks are added only to a model
    /// without any: next to others, there is no telling a new one from a duplicate.
    async fn fill_missing<U>(
        unit_of_work: &mut U,
        mut model: RailwayModel,
        entered: OptionalDetails,
    ) -> Result<Vec<RailwayModelDetail>, DomainError>
    where
        U: RailwayModelUowExt + PrototypeUowExt + LiveryUowExt + Send,
    {
        let stored = unit_of_work
            .railway_model_repository()
            .find_translations(&model.id)
            .await?
            .ok_or_else(|| DomainError::not_found("RailwayModel", model.id.to_string()))?;
        let mut filled = Vec::new();

        let description = missing_texts(&stored.description, &entered.description);
        let details = missing_texts(&stored.details, &entered.details);
        for lang in Language::ALL {
            let description = description.get(lang).map(str::to_string);
            let details = details.get(lang).map(str::to_string);
            if description.is_some() || details.is_some() {
                model.upsert_translation(lang, description, details);
            }
        }
        if !description.is_empty() {
            filled.push(RailwayModelDetail::Description);
        }
        if !details.is_empty() {
            filled.push(RailwayModelDetail::Details);
        }

        if model.delivery_date.is_none() && entered.delivery_date.is_some() {
            model.update_delivery_date(entered.delivery_date);
            filled.push(RailwayModelDetail::DeliveryDate);
        }
        if model.availability_status.is_none() && entered.availability_status.is_some() {
            model.set_availability_status(entered.availability_status);
            filled.push(RailwayModelDetail::AvailabilityStatus);
        }
        if model.rolling_stocks.is_empty() && !entered.rolling_stocks.is_empty() {
            for rolling_stock in entered.rolling_stocks {
                let rolling_stock = resolve_rolling_stock(unit_of_work, rolling_stock).await?;
                model.add_rolling_stock(rolling_stock);
            }
            filled.push(RailwayModelDetail::RollingStocks);
        }

        if !filled.is_empty() {
            unit_of_work
                .railway_model_repository()
                .save(&mut model)
                .await?;
        }
        Ok(filled)
    }
}

/// The entered texts in the languages without a stored one.
fn missing_texts(stored: &LocalizedText, entered: &LocalizedText) -> LocalizedText {
    let mut missing = entered.trimmed();
    for lang in Language::ALL {
        if stored.get(lang).is_some_and(|text| !text.trim().is_empty()) {
            missing.set(lang, None);
        }
    }
    missing
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::application::testing::FakeUow;
    use crate::catalog::domain::railway_company::RailwayCompanyId;
    use crate::catalog::domain::railway_model::{
        MockRailwayModelRepository, PrototypeDescription, PrototypeSelection,
        RailwayModelTranslations, RollingStock,
    };
    use crate::core::domain::identifiers::Identifier;
    use crate::prototypes::domain::classification::RollingStockCategory;
    use crate::prototypes::domain::livery::MockLiveryRepository;
    use crate::prototypes::domain::prototype::{MockPrototypeRepository, Prototype};
    use pretty_assertions::assert_eq;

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

    fn finding(model: Option<RailwayModel>) -> MockRailwayModelRepository {
        let mut repository = MockRailwayModelRepository::new();
        repository
            .expect_find_by_id()
            .times(1)
            .returning(move |_, _| Ok(model.clone()));
        repository
    }

    /// The model of [`base_input`], with an English description and nothing optional.
    fn bare_model() -> RailwayModel {
        let manufacturer_id = ManufacturerId::new_from_parts(&["acme"]);
        RailwayModel {
            id: RailwayModelId::new(&manufacturer_id, "P100").expect("valid id"),
            manufacturer_id,
            product_code: ProductCode::try_from("P100").expect("valid code"),
            description: LocalizedField {
                lang: Language::English,
                value: "Old".to_string(),
            },
            details: None,
            power_method: PowerMethod::AC,
            scale: Scale::N,
            epoch: "III".into(),
            category: Category::FreightCars,
            delivery_date: None,
            availability_status: None,
            total_length: None,
            rolling_stocks: Vec::new(),
            pending_events: Vec::new(),
        }
    }

    /// Has the given model and texts, and nothing else: a save or a new prototype would panic.
    fn uow_with(
        model: RailwayModel,
        description: LocalizedText,
        details: LocalizedText,
    ) -> FakeUow {
        let mut translations = MockRailwayModelRepository::new();
        translations
            .expect_find_translations()
            .times(1)
            .returning(move |id| {
                Ok(Some(RailwayModelTranslations {
                    railway_model_id: id.clone(),
                    description: description.clone(),
                    details: details.clone(),
                }))
            });
        FakeUow::with_railway_models_repo(finding(Some(model))).and_railway_models(translations)
    }

    /// Expects one save, of a model that satisfies the condition.
    fn saving(
        expected: impl Fn(&RailwayModel) -> bool + Send + 'static,
    ) -> MockRailwayModelRepository {
        let mut repository = MockRailwayModelRepository::new();
        repository
            .expect_save()
            .withf(move |model| expected(model))
            .times(1)
            .returning(|_| Ok(()));
        repository
    }

    fn finding_e656() -> MockPrototypeRepository {
        let mut prototypes = MockPrototypeRepository::new();
        prototypes
            .expect_find_by_company()
            .returning(|_| Ok(vec![e656()]));
        prototypes
    }

    #[tokio::test]
    async fn it_should_create_a_new_railway_model_when_missing() {
        let mut input = base_input();
        input.rolling_stocks = vec![rolling_stock("E 656", "1")];
        let save = saving(|model| {
            matches!(
                model.pending_events.as_slice(),
                [RailwayModelEvent::RailwayModelCreated { params, .. }]
                    if params.rolling_stocks.len() == 1
                        && params.rolling_stocks[0].prototype.id == e656().id
            )
        });
        let mut uow = FakeUow::default()
            .and_railway_models(finding(None))
            .and_railway_models(save)
            .and_prototypes(finding_e656())
            .and_liveries(MockLiveryRepository::new());

        let saved = SaveRailwayModel::execute(&mut uow, input)
            .await
            .expect("should create railway model");

        assert!(saved.id.to_string().contains("acme"));
        assert!(!saved.already_existed);
        assert_eq!(saved.filled_details, vec![]);
    }

    #[tokio::test]
    async fn it_should_not_save_an_existing_model_that_misses_nothing() {
        let mut input = base_input();
        input.details = LocalizedText::in_language(Language::Italian, "Nuovi dettagli");
        input.delivery_date = Some(DeliveryDate::parse("2020").expect("valid date"));
        input.availability_status = Some(AvailabilityStatus::Discontinued);
        input.rolling_stocks = vec![rolling_stock("E.656", "E.656.002")];
        let mut model = bare_model();
        model.delivery_date = Some(DeliveryDate::parse("2019").expect("valid date"));
        model.availability_status = Some(AvailabilityStatus::Available);
        model.rolling_stocks = vec![RollingStock::new(&e656())];
        let id = model.id.clone();
        let mut uow = uow_with(
            model,
            LocalizedText::in_language(Language::Italian, "Vecchio"),
            LocalizedText::in_language(Language::Italian, "Vecchi dettagli"),
        );

        let saved = SaveRailwayModel::execute(&mut uow, input)
            .await
            .expect("should use the existing railway model");

        assert_eq!(
            saved,
            SavedRailwayModel {
                id,
                already_existed: true,
                filled_details: vec![],
            }
        );
    }

    #[tokio::test]
    async fn it_should_fill_in_everything_an_existing_model_is_missing() {
        let mut input = base_input();
        input.details = LocalizedText::in_language(Language::Italian, "Dettagli");
        input.delivery_date = Some(DeliveryDate::parse("2020").expect("valid date"));
        input.availability_status = Some(AvailabilityStatus::Discontinued);
        input.rolling_stocks = vec![rolling_stock("E.656", "E.656.001")];
        let mut uow = uow_with(
            bare_model(),
            LocalizedText::default(),
            LocalizedText::default(),
        )
        .and_railway_models(saving(|model| {
            model.delivery_date == DeliveryDate::parse("2020").ok()
                && model.availability_status == Some(AvailabilityStatus::Discontinued)
                && model.rolling_stocks.len() == 1
                && model.power_method == PowerMethod::AC
                && model.scale == Scale::N
                && model.epoch == "III".into()
                && model.category == Category::FreightCars
        }))
        .and_prototypes(finding_e656())
        .and_liveries(MockLiveryRepository::new());

        let saved = SaveRailwayModel::execute(&mut uow, input)
            .await
            .expect("should fill in the existing railway model");

        assert!(saved.already_existed);
        assert_eq!(
            saved.filled_details,
            vec![
                RailwayModelDetail::Description,
                RailwayModelDetail::Details,
                RailwayModelDetail::DeliveryDate,
                RailwayModelDetail::AvailabilityStatus,
                RailwayModelDetail::RollingStocks,
            ]
        );
    }

    #[tokio::test]
    async fn it_should_fill_in_only_the_languages_without_a_text() {
        let mut input = base_input();
        input
            .description
            .set(Language::English, Some("New".to_string()));
        let mut uow = uow_with(
            bare_model(),
            LocalizedText::in_language(Language::English, "Old"),
            LocalizedText::default(),
        )
        .and_railway_models(saving(|model| {
            matches!(
                model.pending_events.as_slice(),
                [RailwayModelEvent::TranslationUpserted {
                    lang: Language::Italian,
                    description: Some(description),
                    details: None,
                    ..
                }] if description == "Un modello"
            )
        }));

        let saved = SaveRailwayModel::execute(&mut uow, input)
            .await
            .expect("should fill in the missing language");

        assert_eq!(saved.filled_details, vec![RailwayModelDetail::Description]);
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
        let mut uow = FakeUow::with_railway_models_repo(finding(None));

        let result = SaveRailwayModel::execute(&mut uow, input).await;

        assert!(
            matches!(result, Err(DomainError::Validation { .. })),
            "{result:?}"
        );
    }
}
