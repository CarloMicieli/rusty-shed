use crate::catalog::domain::catalogue::{CatalogueLookupError, CatalogueModel, CatalogueSource};
use crate::catalog::domain::manufacturer::ManufacturerId;
use crate::catalog::domain::railway_company::RailwayCompanyUowExt;
use crate::catalog::domain::railway_model::ProductCode;
use crate::core::domain::Language;
use crate::core::domain::domain_error::DomainError;
use crate::core::domain::identifiers::Identifier;
use crate::prototypes::domain::livery::{LiveryUowExt, LiveryView};
use crate::prototypes::domain::prototype::{
    PrototypeUowExt, PrototypeView, find_by_road_number, find_matching,
};

/// Longest product code a railway model can have.
const MAX_PRODUCT_CODE_LENGTH: usize = 20;

/// Input to look up a model in the online catalogue.
#[derive(Debug, Clone)]
pub struct LookupCatalogueModelInput {
    pub manufacturer_id: String,
    pub product_code: String,
}

/// Use case that retrieves a model from the online catalogue, saving nothing.
///
/// It is made of two steps, so that no database transaction is kept open while
/// waiting for the network.
pub struct LookupCatalogueModel;

impl LookupCatalogueModel {
    /// Retrieves the model, making sure it is the one asked for.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn fetch(
        source: &dyn CatalogueSource,
        input: LookupCatalogueModelInput,
    ) -> Result<CatalogueModel, CatalogueLookupError> {
        let slug = manufacturer_slug(&input.manufacturer_id)?;
        let product_code = parse_product_code(&input.product_code)?;

        let model = source.fetch(slug, &product_code).await?;

        if model.manufacturer_id.as_ref() != input.manufacturer_id
            || model.product_code != product_code
        {
            return Err(CatalogueLookupError::invalid_response(format!(
                "asked for {slug}/{product_code}, got {} {}",
                model.manufacturer_id, model.product_code
            )));
        }

        Ok(model)
    }

    /// Makes sure that the application knows every company the model refers to.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn check_railway_companies<U>(
        unit_of_work: &mut U,
        model: &CatalogueModel,
    ) -> Result<(), CatalogueLookupError>
    where
        U: RailwayCompanyUowExt + Send,
    {
        let mut repository = unit_of_work.railway_companies_repo();
        let known = repository
            .find_all()
            .await
            .map_err(|e| CatalogueLookupError::internal(e.to_string()))?;

        for rolling_stock in &model.rolling_stocks {
            let id = &rolling_stock.railway_company_id;
            let company = model
                .railway_companies
                .iter()
                .find(|company| company.id == *id)
                .ok_or_else(|| {
                    CatalogueLookupError::invalid_response(format!("{id} is not described"))
                })?;

            if !known.iter().any(|company| company.id == *id) {
                return Err(CatalogueLookupError::UnknownRailwayCompany {
                    name: company.name.clone(),
                });
            }
        }

        Ok(())
    }

    /// Finds the known prototype and livery of each rolling stock of the model.
    ///
    /// The missing ones are not created here: that happens when the user saves the model.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn match_prototypes<U>(
        unit_of_work: &mut U,
        model: &CatalogueModel,
        lang: Language,
    ) -> Result<Vec<CatalogueMatch>, CatalogueLookupError>
    where
        U: PrototypeUowExt + LiveryUowExt + Send,
    {
        let internal = |error: DomainError| CatalogueLookupError::internal(error.to_string());
        let mut matches = Vec::with_capacity(model.rolling_stocks.len());

        for rolling_stock in &model.rolling_stocks {
            let company = &rolling_stock.railway_company_id;
            let details = &rolling_stock.details;

            let mut prototypes = unit_of_work.prototype_repository();
            let known = prototypes
                .find_by_company(company)
                .await
                .map_err(internal)?;
            let category = rolling_stock.category;
            let series = details.series.as_deref();
            let found = match (&rolling_stock.road_number, &rolling_stock.series_code) {
                (Some(road_number), class) if class.is_empty() => {
                    find_by_road_number(&known, category, road_number, series)
                }
                (_, class) => find_matching(&known, category, class, series),
            };
            let prototype = match found {
                Some(found) => prototypes
                    .find_view_by_id(&found.id, lang)
                    .await
                    .map_err(internal)?,
                None => None,
            };
            drop(prototypes);

            let livery = match &details.livery {
                Some(name) => {
                    let mut liveries = unit_of_work.livery_repository();
                    let known = liveries.find_by_company(company).await.map_err(internal)?;
                    match known.iter().find(|livery| livery.is_called(name)) {
                        Some(found) => liveries
                            .find_view_by_id(&found.id, lang)
                            .await
                            .map_err(internal)?,
                        None => None,
                    }
                }
                None => None,
            };
            matches.push(CatalogueMatch { prototype, livery });
        }
        Ok(matches)
    }
}

/// The known prototype and livery of a rolling stock of the catalogue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogueMatch {
    pub prototype: Option<PrototypeView>,
    pub livery: Option<LiveryView>,
}

fn manufacturer_slug(manufacturer_id: &str) -> Result<&str, CatalogueLookupError> {
    manufacturer_id
        .strip_prefix(ManufacturerId::PREFIX)
        .and_then(|rest| rest.strip_prefix(':'))
        .filter(|slug| {
            !slug.is_empty()
                && slug
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        })
        .ok_or_else(|| CatalogueLookupError::invalid_input("invalid manufacturer"))
}

fn parse_product_code(value: &str) -> Result<ProductCode, CatalogueLookupError> {
    let value = value.trim();
    let is_valid = value.chars().count() <= MAX_PRODUCT_CODE_LENGTH
        && value != "."
        && value != ".."
        && !value
            .chars()
            .any(|c| c == '/' || c == '\\' || c.is_control());
    if !is_valid {
        return Err(CatalogueLookupError::invalid_input("invalid product code"));
    }

    ProductCode::try_from(value).map_err(|e| CatalogueLookupError::invalid_input(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::application::testing::FakeUow;
    use crate::catalog::domain::catalogue::{
        CatalogueCompany, CatalogueRollingStock, CatalogueText, MockCatalogueSource,
    };
    use crate::catalog::domain::railway_company::{
        MockRailwayCompanyRepository, RailwayCompany, RailwayCompanyId,
    };
    use crate::catalog::domain::railway_model::{
        Category, Epoch, PowerMethod, RollingStockDetails,
    };
    use crate::catalog::domain::scale::Scale;
    use crate::core::domain::metadata::Metadata;
    use pretty_assertions::assert_eq;
    use rstest::rstest;

    fn company_id(slug: &str) -> RailwayCompanyId {
        RailwayCompanyId::new_from_parts(&[slug])
    }

    fn model(product_code: &str, declared_companies: &[&str]) -> CatalogueModel {
        CatalogueModel {
            manufacturer_id: ManufacturerId::new_from_parts(&["acme"]),
            product_code: ProductCode::try_from(product_code).expect("product code"),
            description: CatalogueText::new(None, Some("Carrozza")).expect("text"),
            details: None,
            scale: Scale::H0,
            epoch: Epoch::from("IV"),
            category: Category::PassengerCars,
            power_method: PowerMethod::DC,
            delivery_date: None,
            availability_status: None,
            railway_companies: declared_companies
                .iter()
                .map(|slug| CatalogueCompany {
                    id: company_id(slug),
                    name: slug.to_uppercase(),
                })
                .collect(),
            rolling_stocks: vec![CatalogueRollingStock {
                railway_company_id: company_id("ns"),
                series_code: "Plan W".to_string(),
                road_number: None,
                category: None,
                subcategory: None,
                details: RollingStockDetails::default(),
            }],
        }
    }

    fn input(manufacturer_id: &str, product_code: &str) -> LookupCatalogueModelInput {
        LookupCatalogueModelInput {
            manufacturer_id: manufacturer_id.to_string(),
            product_code: product_code.to_string(),
        }
    }

    fn uow_knowing(slug: &str) -> FakeUow {
        let company = RailwayCompany {
            id: company_id(slug),
            name: slug.to_uppercase(),
            registered_company_name: None,
            country_code: None,
            period_of_activity: None,
            is_favourite: false,
            is_custom: false,
            usage_count: 0,
            metadata: Metadata::default(),
        };
        let mut repository = MockRailwayCompanyRepository::new();
        repository
            .expect_find_all()
            .returning(move || Ok(vec![company.clone()]));
        FakeUow::with_railway_companies_repo(repository)
    }

    #[tokio::test]
    async fn it_should_fetch_the_model_by_slug_and_trimmed_product_code() {
        let mut source = MockCatalogueSource::new();
        source
            .expect_fetch()
            .withf(|slug, code| slug == "acme" && code.to_string() == "0470.10-(1)")
            .times(1)
            .returning(|_, _| Ok(model("0470.10-(1)", &["ns"])));

        let found =
            LookupCatalogueModel::fetch(&source, input("trn:manufacturer:acme", " 0470.10-(1) "))
                .await
                .expect("model should be found");

        assert_eq!(found.product_code.to_string(), "0470.10-(1)");
    }

    #[rstest]
    #[case("trn:manufacturer:acme", "")]
    #[case("trn:manufacturer:acme", "..")]
    #[case("trn:manufacturer:acme", "../roco/1")]
    #[case("trn:manufacturer:acme", "..\\1")]
    #[case("trn:manufacturer:acme", "123456789012345678901")]
    #[case("trn:manufacturer:../other", "1")]
    #[case("trn:manufacturer:", "1")]
    #[case("trn:seller:acme", "1")]
    #[tokio::test]
    async fn it_should_reject_input_unfit_for_a_url(
        #[case] manufacturer: &str,
        #[case] code: &str,
    ) {
        let source = MockCatalogueSource::new();

        let result = LookupCatalogueModel::fetch(&source, input(manufacturer, code)).await;

        assert!(
            matches!(result, Err(CatalogueLookupError::InvalidInput { .. })),
            "{result:?}"
        );
    }

    #[tokio::test]
    async fn it_should_reject_a_different_model() {
        let mut source = MockCatalogueSource::new();
        source
            .expect_fetch()
            .returning(|_, _| Ok(model("999", &["ns"])));

        let result =
            LookupCatalogueModel::fetch(&source, input("trn:manufacturer:acme", "1680")).await;

        assert!(matches!(
            result,
            Err(CatalogueLookupError::InvalidResponse { .. })
        ));
    }

    #[tokio::test]
    async fn it_should_accept_known_railway_companies() {
        let result = LookupCatalogueModel::check_railway_companies(
            &mut uow_knowing("ns"),
            &model("1", &["ns"]),
        )
        .await;

        assert_eq!(result, Ok(()));
    }

    #[tokio::test]
    async fn it_should_reject_unknown_railway_companies_by_name() {
        let result = LookupCatalogueModel::check_railway_companies(
            &mut uow_knowing("fs"),
            &model("1", &["ns"]),
        )
        .await;

        assert_eq!(
            result,
            Err(CatalogueLookupError::UnknownRailwayCompany {
                name: "NS".to_string()
            })
        );
    }

    #[tokio::test]
    async fn it_should_reject_undeclared_railway_companies() {
        let result =
            LookupCatalogueModel::check_railway_companies(&mut uow_knowing("ns"), &model("1", &[]))
                .await;

        assert!(matches!(
            result,
            Err(CatalogueLookupError::InvalidResponse { .. })
        ));
    }
}
