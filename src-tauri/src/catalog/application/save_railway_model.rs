use crate::catalog::application::resolve_rolling_stock::resolve_rolling_stock;
use crate::catalog::domain::manufacturer::ManufacturerId;
use crate::catalog::domain::railway_model::localized_field::LocalizedField;
use crate::catalog::domain::railway_model::{
    AvailabilityStatus, Category, DeliveryDate, Epoch, PowerMethod, ProductCode, RailwayModel,
    RailwayModelEvent, RailwayModelId, RailwayModelParams, RailwayModelUowExt, RollingStockInput,
    validate_description,
};
use crate::catalog::domain::scale::Scale;
use crate::core::domain::{LocalizedText, domain_error::DomainError};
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
    /// The model was in the catalog before, and the input was not used.
    pub already_existed: bool,
}

/// Use case that creates a simplified railway model, unless the catalog has it.
pub struct SaveRailwayModel;

impl SaveRailwayModel {
    /// Creates a simplified railway model. A model with the same manufacturer
    /// and product code is never changed: it is returned as it is stored.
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

        if unit_of_work
            .railway_model_repository()
            .exists_by_id(&railway_model_id)
            .await?
        {
            return Ok(SavedRailwayModel {
                id: railway_model_id,
                already_existed: true,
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
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::application::testing::FakeUow;
    use crate::catalog::domain::railway_company::RailwayCompanyId;
    use crate::catalog::domain::railway_model::{
        MockRailwayModelRepository, PrototypeDescription, PrototypeSelection,
    };
    use crate::core::domain::Language;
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

    fn repository_with_existing(exists: bool) -> MockRailwayModelRepository {
        let mut repository = MockRailwayModelRepository::new();
        repository
            .expect_exists_by_id()
            .times(1)
            .returning(move |_| Ok(exists));
        repository
    }

    #[tokio::test]
    async fn it_should_create_a_new_railway_model_when_missing() {
        let mut input = base_input();
        input.rolling_stocks = vec![rolling_stock("E 656", "1")];
        let mut save = MockRailwayModelRepository::new();
        save.expect_save()
            .withf(|model| {
                matches!(
                    model.pending_events.as_slice(),
                    [RailwayModelEvent::RailwayModelCreated { params, .. }]
                        if params.rolling_stocks.len() == 1
                            && params.rolling_stocks[0].prototype.id == e656().id
                )
            })
            .times(1)
            .returning(|_| Ok(()));
        let mut prototypes = MockPrototypeRepository::new();
        prototypes
            .expect_find_by_company()
            .returning(|_| Ok(vec![e656()]));
        let mut uow = FakeUow::default()
            .and_railway_models(repository_with_existing(false))
            .and_railway_models(save)
            .and_prototypes(prototypes)
            .and_liveries(MockLiveryRepository::new());

        let saved = SaveRailwayModel::execute(&mut uow, input)
            .await
            .expect("should create railway model");

        assert!(saved.id.to_string().contains("acme"));
        assert!(!saved.already_existed);
    }

    #[tokio::test]
    async fn it_should_use_an_existing_model_without_saving_it() {
        let mut input = base_input();
        input.rolling_stocks = vec![rolling_stock("E.656", "E.656.002")];
        // Nothing else is expected: a save or a new prototype would panic
        let mut uow = FakeUow::with_railway_models_repo(repository_with_existing(true));

        let saved = SaveRailwayModel::execute(&mut uow, input)
            .await
            .expect("should use the existing railway model");

        let manufacturer_id = ManufacturerId::new_from_parts(&["acme"]);
        assert_eq!(
            saved,
            SavedRailwayModel {
                id: RailwayModelId::new(&manufacturer_id, "P100").expect("valid id"),
                already_existed: true,
            }
        );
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
        let mut uow = FakeUow::with_railway_models_repo(repository_with_existing(false));

        let result = SaveRailwayModel::execute(&mut uow, input).await;

        assert!(
            matches!(result, Err(DomainError::Validation { .. })),
            "{result:?}"
        );
    }
}
