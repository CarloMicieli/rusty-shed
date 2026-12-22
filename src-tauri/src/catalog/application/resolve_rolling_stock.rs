use crate::catalog::domain::livery::{Livery, LiveryUowExt};
use crate::catalog::domain::prototype::{
    Prototype, PrototypeId, PrototypeTexts, PrototypeUowExt, comparable, find_matching,
    variant_code_of,
};
use crate::catalog::domain::railway_company::RailwayCompanyId;
use crate::catalog::domain::railway_model::{
    ElectricMultipleUnitType, LengthOverBuffers, LiverySelection, PrototypeDescription,
    PrototypeSelection, RailcarType, RollingStock, RollingStockCategory, RollingStockInput,
    RollingStockOverrides, RollingStockType,
};
use crate::core::domain::LocalizedText;
use crate::core::domain::domain_error::DomainError;

/// Creates a rolling stock out of the input, linked to its prototype and livery.
///
/// The ones that are only described are looked up by company and text, however it is spelled,
/// and added to the custom ones when they are missing.
pub(super) async fn resolve_rolling_stock<U>(
    unit_of_work: &mut U,
    input: RollingStockInput,
) -> Result<RollingStock, DomainError>
where
    U: PrototypeUowExt + LiveryUowExt + Send,
{
    let length_over_buffers = validate_length(input.length_over_buffers)?;
    let is_described = matches!(input.prototype, PrototypeSelection::Described(_));
    let prototype = match &input.prototype {
        PrototypeSelection::Existing { id } => load_prototype(unit_of_work, id).await?,
        PrototypeSelection::Described(description) => {
            find_or_create_prototype(unit_of_work, description, &input).await?
        }
    };
    let livery = resolve_livery(unit_of_work, &prototype.railway_company_id, input.livery).await?;

    let mut rolling_stock = RollingStock::new(&prototype);
    rolling_stock.set_livery(livery.as_ref())?;

    let mut overrides = RollingStockOverrides {
        rolling_stock_type: None,
        service_level: input.service_level,
        friendly_name: own_nickname(&prototype, input.friendly_name),
    };
    match parse_type(prototype.category, input.rolling_stock_type.as_deref()) {
        Ok(value) => overrides.rolling_stock_type = value,
        // The description may see the vehicle in another category: the prototype wins
        Err(_) if is_described => {}
        Err(error) => return Err(error),
    }
    if is_described && !prototype.category.has_service_level() {
        overrides.service_level = None;
    }
    rolling_stock.set_overrides(overrides)?;

    rolling_stock.set_identification(input.road_number, input.depot);
    rolling_stock.length_over_buffers = length_over_buffers;
    rolling_stock.technical_specifications = input.technical_specifications;
    rolling_stock.control = input.control;
    rolling_stock.dcc_interface = input.dcc_interface;
    rolling_stock.is_dummy = input.is_dummy;
    rolling_stock.clear_powered_fields();
    Ok(rolling_stock)
}

pub(super) async fn load_prototype<U: PrototypeUowExt + Send>(
    unit_of_work: &mut U,
    id: &PrototypeId,
) -> Result<Prototype, DomainError> {
    unit_of_work
        .prototype_repository()
        .find_by_id(id)
        .await?
        .ok_or_else(|| DomainError::not_found("Prototype", id.to_string()))
}

pub(super) fn parse_type(
    category: RollingStockCategory,
    value: Option<&str>,
) -> Result<Option<RollingStockType>, DomainError> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| RollingStockType::parse(category, value))
        .transpose()
        .map_err(DomainError::validation)
}

/// Drops a nickname that the prototype has already, in any language.
pub(super) fn own_nickname(prototype: &Prototype, nickname: Option<String>) -> Option<String> {
    nickname.filter(|nickname| {
        !prototype
            .texts
            .friendly_name
            .values()
            .any(|name| comparable(name) == comparable(nickname))
    })
}

/// Gives a prototype an identifier that no other one of its company has.
///
/// Different names may have the same identifier, as `ALn 668.1` and `ALn 6681`.
pub(super) fn free_id(prototype: &Prototype, others: &[Prototype]) -> PrototypeId {
    let id = |variant: Option<&str>| {
        Prototype::id_for(
            &prototype.railway_company_id,
            &prototype.series_code,
            variant,
        )
    };
    let variant = prototype.variant_code.as_deref();
    let mut free = id(variant);
    let mut attempt = 2;
    while others.iter().any(|other| other.id == free) {
        let suffix = match variant {
            Some(variant) => format!("{variant} {attempt}"),
            None => attempt.to_string(),
        };
        free = id(Some(&suffix));
        attempt += 1;
    }
    free
}

async fn find_or_create_prototype<U: PrototypeUowExt + Send>(
    unit_of_work: &mut U,
    description: &PrototypeDescription,
    input: &RollingStockInput,
) -> Result<Prototype, DomainError> {
    let company = RailwayCompanyId::try_from(description.railway_company_id.as_ref())
        .map_err(|error| DomainError::validation(error.to_string()))?;
    let series = description
        .series
        .as_deref()
        .map(str::trim)
        .filter(|series| !series.is_empty());

    let mut repository = unit_of_work.prototype_repository();
    let prototypes = repository.find_by_company(&company).await?;
    if let Some(prototype) = find_matching(
        &prototypes,
        Some(description.category),
        &description.series_code,
        series,
    ) {
        return Ok(prototype.clone());
    }

    let category = description.category;
    let rolling_stock_type = parse_type(category, input.rolling_stock_type.as_deref())?;
    let mut prototype = Prototype {
        id: Prototype::id_for(&company, &description.series_code, None),
        railway_company_id: company,
        category,
        series_code: description.series_code.clone(),
        variant_code: series.map(variant_code_of),
        rolling_stock_type,
        service_level: input.service_level.filter(|_| category.has_service_level()),
        elements_count: None,
        is_permanently_coupled: None,
        is_motorized: is_motorized(category, rolling_stock_type),
        default_is_dummy: false,
        is_custom: true,
        texts: PrototypeTexts {
            series_label: series
                .map(|series| LocalizedText::in_language(description.language, series))
                .unwrap_or_default(),
            ..Default::default()
        },
    }
    .validated()?;
    prototype.id = free_id(&prototype, &prototypes);
    repository.insert(&prototype).await?;
    Ok(prototype)
}

/// Whether vehicles of this kind usually have a motor.
fn is_motorized(category: RollingStockCategory, value: Option<RollingStockType>) -> bool {
    match category {
        RollingStockCategory::Locomotive => true,
        RollingStockCategory::Railcar | RollingStockCategory::ElectricMultipleUnit => !matches!(
            value,
            Some(
                RollingStockType::Railcar(RailcarType::TrailerCar)
                    | RollingStockType::ElectricMultipleUnit(ElectricMultipleUnitType::TrailerCar)
            )
        ),
        RollingStockCategory::PassengerCar | RollingStockCategory::FreightCar => false,
    }
}

async fn resolve_livery<U: LiveryUowExt + Send>(
    unit_of_work: &mut U,
    company: &RailwayCompanyId,
    selection: Option<LiverySelection>,
) -> Result<Option<Livery>, DomainError> {
    let (name, language) = match selection {
        None => return Ok(None),
        Some(LiverySelection::Existing { id }) => {
            let livery = unit_of_work.livery_repository().find_by_id(&id).await?;
            return livery
                .map(Some)
                .ok_or_else(|| DomainError::not_found("Livery", id.to_string()));
        }
        Some(LiverySelection::Described { name, .. }) if name.trim().is_empty() => {
            return Ok(None);
        }
        Some(LiverySelection::Described { name, language }) => (name, language),
    };

    let mut repository = unit_of_work.livery_repository();
    let known = repository.find_by_company(company).await?;
    if let Some(livery) = known.into_iter().find(|livery| livery.is_called(&name)) {
        return Ok(Some(livery));
    }
    let livery = Livery::create(company.clone(), LocalizedText::in_language(language, name))?;
    repository.insert(&livery).await?;
    Ok(Some(livery))
}

/// Checks a length received from outside the domain, where its invariants may not hold.
fn validate_length(
    length: Option<LengthOverBuffers>,
) -> Result<Option<LengthOverBuffers>, DomainError> {
    length
        .filter(|length| length.inches.is_some() || length.millimeters.is_some())
        .map(|length| {
            LengthOverBuffers::new(
                length.inches.map(|value| value.quantity()),
                length.millimeters.map(|value| value.quantity()),
            )
        })
        .transpose()
        .map_err(|error| DomainError::validation(error.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::application::testing::FakeUow;
    use crate::catalog::domain::livery::{LiveryId, MockLiveryRepository};
    use crate::catalog::domain::prototype::MockPrototypeRepository;
    use crate::catalog::domain::railway_model::{Control, LocomotiveType, ServiceLevel};
    use crate::core::domain::Language;
    use crate::core::domain::identifiers::Identifier;
    use pretty_assertions::assert_eq;

    fn e656() -> Prototype {
        let mut prototype =
            Prototype::for_test("fs-e656", RollingStockCategory::Locomotive, "E.656");
        prototype.rolling_stock_type = Some(RollingStockType::Locomotive(
            LocomotiveType::ElectricLocomotive,
        ));
        prototype.texts.friendly_name = LocalizedText::in_language(Language::Italian, "Caimano");
        prototype
    }

    fn uow(prototypes: MockPrototypeRepository, liveries: MockLiveryRepository) -> FakeUow {
        FakeUow::default()
            .and_prototypes(prototypes)
            .and_liveries(liveries)
    }

    fn knowing(prototype: Prototype) -> MockPrototypeRepository {
        let mut repository = MockPrototypeRepository::new();
        repository
            .expect_find_by_company()
            .returning(move |_| Ok(vec![prototype.clone()]));
        repository
    }

    fn described(
        category: RollingStockCategory,
        code: &str,
        series: Option<&str>,
    ) -> RollingStockInput {
        RollingStockInput {
            prototype: PrototypeSelection::Described(PrototypeDescription {
                railway_company_id: RailwayCompanyId::new_from_parts(&["fs"]),
                category,
                series_code: code.to_string(),
                series: series.map(str::to_string),
                language: Language::Italian,
            }),
            livery: None,
            rolling_stock_type: None,
            service_level: None,
            friendly_name: None,
            road_number: None,
            depot: None,
            is_dummy: false,
            control: None,
            dcc_interface: None,
            length_over_buffers: None,
            technical_specifications: None,
        }
    }

    #[tokio::test]
    async fn links_the_known_prototype_however_it_is_spelled() {
        let mut input = described(RollingStockCategory::Locomotive, "e 656", None);
        input.rolling_stock_type = Some("ELECTRIC_LOCOMOTIVE".to_string());
        input.friendly_name = Some("CAIMANO".to_string());
        input.control = Some(Control::DccReady);

        let mut uow = uow(knowing(e656()), MockLiveryRepository::new());
        let rolling_stock = resolve_rolling_stock(&mut uow, input).await.expect("valid");

        assert_eq!(rolling_stock.prototype.id, e656().id);
        assert_eq!(rolling_stock.type_override, None);
        assert_eq!(
            rolling_stock.friendly_name, None,
            "comes from the prototype"
        );
        assert_eq!(rolling_stock.control, Some(Control::DccReady));
    }

    #[tokio::test]
    async fn creates_a_custom_prototype_when_it_is_missing() {
        let mut repository = knowing(e656());
        repository
            .expect_insert()
            .withf(|prototype| {
                prototype.is_custom
                    && prototype.id.as_ref() == "trn:prototype:fs-uic-z-1"
                    && prototype.variant_code.as_deref() == Some("1")
                    && prototype.texts.series_label.it.as_deref() == Some("1a serie")
                    && prototype.service_level == Some(ServiceLevel::First)
                    && !prototype.is_motorized
            })
            .times(1)
            .returning(|_| Ok(()));

        let mut input = described(
            RollingStockCategory::PassengerCar,
            "UIC-Z",
            Some("1a serie"),
        );
        input.service_level = Some(ServiceLevel::First);
        let mut uow = uow(repository, MockLiveryRepository::new());
        let rolling_stock = resolve_rolling_stock(&mut uow, input).await.expect("valid");

        assert_eq!(rolling_stock.service_level_override, None);
        assert_eq!(rolling_stock.service_level(), Some(ServiceLevel::First));
    }

    #[tokio::test]
    async fn links_or_creates_the_livery() {
        let company = RailwayCompanyId::new_from_parts(&["fs"]);
        let known = Livery::create(
            company,
            LocalizedText::in_language(Language::Italian, "Castano / Isabella"),
        )
        .expect("valid");

        for (name, expected) in [
            ("castano-isabella", "trn:livery:fs-castano-isabella"),
            ("Rosso", "trn:livery:fs-rosso"),
        ] {
            let known = known.clone();
            let mut liveries = MockLiveryRepository::new();
            liveries
                .expect_find_by_company()
                .returning(move |_| Ok(vec![known.clone()]));
            liveries
                .expect_insert()
                .times(usize::from(name == "Rosso"))
                .returning(|_| Ok(()));
            let mut input = described(RollingStockCategory::Locomotive, "E.656", None);
            input.livery = Some(LiverySelection::Described {
                name: name.to_string(),
                language: Language::Italian,
            });

            let mut uow = uow(knowing(e656()), liveries);
            let rolling_stock = resolve_rolling_stock(&mut uow, input).await.expect("valid");
            assert_eq!(
                rolling_stock.livery_id,
                Some(LiveryId::try_from(expected).expect("valid id"))
            );
        }
    }

    #[tokio::test]
    async fn a_picked_prototype_must_exist_and_fit_the_type() {
        let mut input = described(RollingStockCategory::Locomotive, "", None);
        input.prototype = PrototypeSelection::Existing { id: e656().id };
        let mut missing = MockPrototypeRepository::new();
        missing.expect_find_by_id().returning(|_| Ok(None));
        let result = resolve_rolling_stock(
            &mut uow(missing, MockLiveryRepository::new()),
            input.clone(),
        )
        .await;
        assert!(matches!(result, Err(DomainError::NotFound { .. })));

        input.rolling_stock_type = Some("GONDOLA".to_string());
        let mut found = MockPrototypeRepository::new();
        found.expect_find_by_id().returning(|_| Ok(Some(e656())));
        let result =
            resolve_rolling_stock(&mut uow(found, MockLiveryRepository::new()), input).await;
        assert!(matches!(result, Err(DomainError::Validation { .. })));
    }

    #[test]
    fn identifiers_do_not_clash() {
        let known = Prototype {
            id: PrototypeId::new_from_parts(&["fs e656"]),
            ..e656()
        };
        let mut other = e656();
        other.series_code = "E656".to_string();
        assert_eq!(free_id(&other, &[]).as_ref(), "trn:prototype:fs-e656");
        assert_eq!(
            free_id(&other, &[known]).as_ref(),
            "trn:prototype:fs-e656-2"
        );
    }

    #[test]
    fn a_nickname_of_its_own_is_kept() {
        assert_eq!(
            own_nickname(&e656(), Some("Camilla".to_string())).as_deref(),
            Some("Camilla")
        );
    }
}
