//! The JSON format of the catalogue (`catalogue-model-v1.schema.json`).
//!
//! Unknown fields are ignored, so that the catalogue can grow, while unknown
//! enum values make the whole response invalid.

use crate::catalog::domain::catalogue::{
    CatalogueCompany, CatalogueLookupError, CatalogueModel, CatalogueRollingStock, CatalogueText,
};
use crate::catalog::domain::manufacturer::ManufacturerId;
use crate::catalog::domain::railway_company::RailwayCompanyId;
use crate::catalog::domain::railway_model::{
    AvailabilityStatus, BodyShellType, Category, ChassisType, Control, Coupling, CouplingSocket,
    DccInterface, DeliveryDate, Epoch, FeatureFlag, LengthOverBuffers, PowerMethod, ProductCode,
    Radius, RollingStockDetails, TechnicalSpecifications,
};
use crate::catalog::domain::scale::Scale;
use crate::prototypes::domain::classification::{
    ElectricMultipleUnitType, FreightCarType, LocomotiveType, PassengerCarType, RailcarType,
    RollingStockCategory, ServiceLevel,
};
use crate::prototypes::domain::prototype::{comparable, is_series_number};
use rust_decimal::Decimal;
use rust_decimal::prelude::FromPrimitive;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct CatalogueResponse {
    manufacturer: Reference,
    railway_companies: Vec<Reference>,
    railway_model: ModelRecord,
}

#[derive(Debug, Deserialize)]
struct Reference {
    id: String,
    name: String,
}

#[derive(Debug, Deserialize)]
struct TextRecord {
    en: Option<String>,
    it: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ModelRecord {
    manufacturer_id: String,
    product_code: String,
    description: TextRecord,
    details: Option<TextRecord>,
    scale: Scale,
    epoch: String,
    category: Category,
    power_method: PowerMethod,
    delivery_date: Option<String>,
    availability_status: Option<AvailabilityStatus>,
    #[serde(default)]
    rolling_stocks: Vec<RollingStockRecord>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RollingStockRecord {
    railway_company_id: String,
    series_code: String,
    road_number: Option<String>,
    livery: Option<String>,
    friendly_name: Option<String>,
    series: Option<String>,
    depot: Option<String>,
    #[serde(alias = "emuType")]
    electric_multiple_unit_type: Option<ElectricMultipleUnitType>,
    freight_car_type: Option<FreightCarType>,
    locomotive_type: Option<LocomotiveType>,
    passenger_car_type: Option<PassengerCarType>,
    railcar_type: Option<RailcarType>,
    service_level: Option<ServiceLevel>,
    #[serde(default)]
    is_dummy: bool,
    length_inches: Option<f64>,
    length_millimeters: Option<f64>,
    technical_minimum_radius_mm: Option<f64>,
    technical_coupling_socket: Option<CouplingSocket>,
    technical_coupling_close_couplers: Option<FeatureFlag>,
    technical_coupling_digital_shunting: Option<FeatureFlag>,
    technical_flywheel_fitted: Option<FeatureFlag>,
    technical_body_shell: Option<BodyShellType>,
    technical_chassis: Option<ChassisType>,
    technical_interior_lights: Option<FeatureFlag>,
    technical_lights: Option<FeatureFlag>,
    technical_sprung_buffers: Option<FeatureFlag>,
    dcc_interface: Option<DccInterface>,
    control: Option<Control>,
}

impl TryFrom<CatalogueResponse> for CatalogueModel {
    type Error = CatalogueLookupError;

    fn try_from(response: CatalogueResponse) -> Result<Self, Self::Error> {
        let model = response.railway_model;
        if response.manufacturer.id != model.manufacturer_id {
            return Err(invalid("the model is of another manufacturer"));
        }
        if model.epoch.trim().is_empty() {
            return Err(invalid("the epoch is empty"));
        }

        let category = model.category;
        Ok(CatalogueModel {
            manufacturer_id: ManufacturerId::try_from(&model.manufacturer_id).map_err(invalid)?,
            product_code: ProductCode::try_from(model.product_code).map_err(invalid)?,
            description: model
                .description
                .into_text()
                .ok_or_else(|| invalid("the description is empty"))?,
            details: model.details.and_then(TextRecord::into_text),
            scale: model.scale,
            epoch: Epoch(model.epoch.trim().to_string()),
            category,
            power_method: model.power_method,
            delivery_date: model
                .delivery_date
                .as_deref()
                .map(parse_delivery_date)
                .transpose()?,
            availability_status: model.availability_status,
            railway_companies: response
                .railway_companies
                .into_iter()
                .map(|company| {
                    Ok(CatalogueCompany {
                        id: RailwayCompanyId::try_from(&company.id).map_err(invalid)?,
                        name: company.name,
                    })
                })
                .collect::<Result<_, CatalogueLookupError>>()?,
            rolling_stocks: model
                .rolling_stocks
                .into_iter()
                .map(|rolling_stock| rolling_stock.into_domain(category))
                .collect::<Result<_, _>>()?,
        })
    }
}

impl TextRecord {
    fn into_text(self) -> Option<CatalogueText> {
        CatalogueText::new(self.en.as_deref(), self.it.as_deref())
    }
}

impl RollingStockRecord {
    fn into_domain(
        self,
        model_category: Category,
    ) -> Result<CatalogueRollingStock, CatalogueLookupError> {
        let (category, subcategory) = self.classify(model_category);
        let length_over_buffers = self.length_over_buffers()?;
        let technical_specifications = self.technical_specifications()?;
        let (series_code, series) = self.class_and_series();

        Ok(CatalogueRollingStock {
            railway_company_id: RailwayCompanyId::try_from(&self.railway_company_id)
                .map_err(invalid)?,
            series_code,
            road_number: non_blank(self.road_number),
            category,
            subcategory,
            details: RollingStockDetails {
                friendly_name: non_blank(self.friendly_name),
                livery: non_blank(self.livery),
                series,
                depot: non_blank(self.depot),
                service_level: self.service_level,
                is_dummy: self.is_dummy,
                length_over_buffers,
                control: self.control,
                dcc_interface: self.dcc_interface,
                technical_specifications,
            },
        })
    }

    /// The class and the sub-series. The class is empty when the catalogue doesn't know it.
    ///
    /// The catalogue often has a single text for both: a class, a series number such as
    /// "5a serie", or a placeholder such as "~".
    fn class_and_series(&self) -> (String, Option<String>) {
        let class = self.series_code.trim();
        let series = non_blank(self.series.clone()).filter(|text| !comparable(text).is_empty());

        if comparable(class).is_empty() {
            (String::new(), series)
        } else if is_series_number(class) {
            (String::new(), series.or_else(|| Some(class.to_string())))
        } else {
            let series = series.filter(|text| comparable(text) != comparable(class));
            (class.to_string(), series)
        }
    }

    /// The category is the one of the given type. Without a type, it follows
    /// from the category of the model, unless that is a set of mixed vehicles.
    fn classify(&self, model_category: Category) -> (Option<RollingStockCategory>, Option<String>) {
        if let Some(value) = self.locomotive_type {
            (
                Some(RollingStockCategory::Locomotive),
                Some(value.to_string()),
            )
        } else if let Some(value) = self.electric_multiple_unit_type {
            (
                Some(RollingStockCategory::ElectricMultipleUnit),
                Some(value.to_string()),
            )
        } else if let Some(value) = self.railcar_type {
            (Some(RollingStockCategory::Railcar), Some(value.to_string()))
        } else if let Some(value) = self.passenger_car_type {
            (
                Some(RollingStockCategory::PassengerCar),
                Some(value.to_string()),
            )
        } else if let Some(value) = self.freight_car_type {
            (
                Some(RollingStockCategory::FreightCar),
                Some(value.to_string()),
            )
        } else {
            let category = match model_category {
                Category::Locomotives => Some(RollingStockCategory::Locomotive),
                Category::ElectricMultipleUnits => Some(RollingStockCategory::ElectricMultipleUnit),
                Category::Railcars => Some(RollingStockCategory::Railcar),
                Category::PassengerCars => Some(RollingStockCategory::PassengerCar),
                Category::FreightCars => Some(RollingStockCategory::FreightCar),
                Category::TrainSets | Category::StarterSets => None,
            };
            (category, None)
        }
    }

    fn length_over_buffers(&self) -> Result<Option<LengthOverBuffers>, CatalogueLookupError> {
        let inches = self.length_inches.map(parse_decimal).transpose()?;
        let millimeters = self.length_millimeters.map(parse_decimal).transpose()?;
        if inches.is_none() && millimeters.is_none() {
            return Ok(None);
        }

        LengthOverBuffers::new(inches, millimeters)
            .map(Some)
            .map_err(invalid)
    }

    fn technical_specifications(
        &self,
    ) -> Result<Option<TechnicalSpecifications>, CatalogueLookupError> {
        let coupling = Coupling {
            socket: self.technical_coupling_socket,
            close_couplers: self.technical_coupling_close_couplers,
            digital_shunting: self.technical_coupling_digital_shunting,
        };
        let specifications = TechnicalSpecifications {
            minimum_radius: self
                .technical_minimum_radius_mm
                .map(|value| Radius::from_millimeters(parse_decimal(value)?).map_err(invalid))
                .transpose()?,
            coupling: (coupling != Coupling::default()).then_some(coupling),
            flywheel_fitted: self.technical_flywheel_fitted,
            body_shell: self.technical_body_shell,
            chassis: self.technical_chassis,
            interior_lights: self.technical_interior_lights,
            lights: self.technical_lights,
            sprung_buffers: self.technical_sprung_buffers,
        };

        Ok((specifications != TechnicalSpecifications::default()).then_some(specifications))
    }
}

fn invalid(error: impl std::fmt::Display) -> CatalogueLookupError {
    CatalogueLookupError::invalid_response(error.to_string())
}

fn parse_decimal(value: f64) -> Result<Decimal, CatalogueLookupError> {
    Decimal::from_f64(value).ok_or_else(|| invalid(format!("{value} is out of range")))
}

fn non_blank(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

/// Parses the date formats of the catalogue, reducing them to the precision of
/// [`DeliveryDate`]: `2024`, `2024/05`, `2024-05`, `2024-05-31`, `2024/Q1` and `Q1 2024`.
fn parse_delivery_date(value: &str) -> Result<DeliveryDate, CatalogueLookupError> {
    let value = value.trim();
    let normalized = match value.split_once(' ') {
        Some((quarter, year)) => format!("{year}/{quarter}"),
        None => value
            .split(['-', '/'])
            .take(2)
            .collect::<Vec<_>>()
            .join("/"),
    };
    DeliveryDate::parse(&normalized).map_err(invalid)
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;
    use rstest::rstest;
    use rust_decimal_macros::dec;
    use serde_json::{Value, json};

    fn response(category: &str, rolling_stock: Value) -> Value {
        let mut rolling_stock = rolling_stock;
        rolling_stock["railwayCompanyId"] = json!("trn:railway-company:fs");
        rolling_stock["seriesCode"] = json!("E.444");
        json!({
            "manufacturer": { "id": "trn:manufacturer:acme", "name": "ACME" },
            "railwayCompanies": [{ "id": "trn:railway-company:fs", "name": "FS" }],
            "railwayModel": {
                "id": "trn:railway-model:acme:60100",
                "manufacturerId": "trn:manufacturer:acme",
                "productCode": "60100",
                "description": { "it": "Locomotiva\nelettrica" },
                "scale": "H0",
                "epoch": "IVb/V",
                "category": category,
                "powerMethod": "DC",
                "rollingStocks": [rolling_stock]
            }
        })
    }

    fn convert(value: Value) -> Result<CatalogueModel, CatalogueLookupError> {
        let response: CatalogueResponse = serde_json::from_value(value).map_err(invalid)?;
        response.try_into()
    }

    #[test]
    fn it_should_convert_a_fully_described_locomotive() {
        let mut value = response(
            "LOCOMOTIVES",
            json!({
                "id": "trn:rolling-stock:66406326-c42f-4419-a744-25d6b5deb62e",
                "roadNumber": "E.444.005",
                "livery": "Blu/grigio",
                "depot": " ",
                "locomotiveType": "ELECTRIC_LOCOMOTIVE",
                "lengthMillimeters": 193.5,
                "technicalMinimumRadiusMm": 360,
                "technicalCouplingSocket": "NEM_362",
                "technicalCouplingCloseCouplers": "YES",
                "technicalFlywheelFitted": "YES",
                "technicalBodyShell": "PLASTIC",
                "technicalChassis": "METAL_DIE_CAST",
                "technicalLights": "YES",
                "technicalInteriorLights": "NO",
                "technicalSprungBuffers": "NOT_APPLICABLE",
                "dccInterface": "PLUX_22",
                "control": "DCC_READY"
            }),
        );
        value["railwayModel"]["availabilityStatus"] = json!("DISCONTINUED");
        value["railwayModel"]["deliveryDate"] = json!("2019-05");

        let model = convert(value).expect("model should be valid");

        assert_eq!(model.epoch.0, "IVb/V");
        assert_eq!(
            model.availability_status,
            Some(AvailabilityStatus::Discontinued)
        );
        assert_eq!(
            model.delivery_date,
            Some(DeliveryDate::YearMonth {
                year: 2019,
                month: 5
            })
        );
        let rolling_stock = &model.rolling_stocks[0];
        assert_eq!(
            rolling_stock.category,
            Some(RollingStockCategory::Locomotive)
        );
        assert_eq!(
            rolling_stock.subcategory.as_deref(),
            Some("ELECTRIC_LOCOMOTIVE")
        );
        let details = &rolling_stock.details;
        assert_eq!(details.livery.as_deref(), Some("Blu/grigio"));
        assert_eq!(details.depot, None);
        assert_eq!(details.control, Some(Control::DccReady));
        assert_eq!(details.dcc_interface, Some(DccInterface::Plux22));
        assert_eq!(
            details.length_over_buffers,
            LengthOverBuffers::new(None, Some(dec!(193.5))).ok()
        );
        let specifications = details
            .technical_specifications
            .as_ref()
            .expect("specifications");
        assert_eq!(specifications.chassis, Some(ChassisType::MetalDieCast));
        assert_eq!(specifications.lights, Some(FeatureFlag::Yes));
        assert_eq!(specifications.interior_lights, Some(FeatureFlag::No));
        assert_eq!(
            specifications.sprung_buffers,
            Some(FeatureFlag::NotApplicable)
        );
    }

    #[rstest]
    #[case("LOCOMOTIVES", Some(RollingStockCategory::Locomotive))]
    #[case("PASSENGER_CARS", Some(RollingStockCategory::PassengerCar))]
    #[case("FREIGHT_CARS", Some(RollingStockCategory::FreightCar))]
    #[case("RAILCARS", Some(RollingStockCategory::Railcar))]
    #[case(
        "ELECTRIC_MULTIPLE_UNITS",
        Some(RollingStockCategory::ElectricMultipleUnit)
    )]
    #[case("TRAIN_SETS", None)]
    #[case("STARTER_SETS", None)]
    fn it_should_derive_the_category_from_the_model_without_a_type(
        #[case] category: &str,
        #[case] expected: Option<RollingStockCategory>,
    ) {
        let model = convert(response(category, json!({}))).expect("model should be valid");

        assert_eq!(model.rolling_stocks[0].category, expected);
        assert_eq!(model.rolling_stocks[0].subcategory, None);
        assert_eq!(
            model.rolling_stocks[0].details,
            RollingStockDetails::default()
        );
    }

    #[rstest]
    #[case("E.646", Some("1a serie"), "E.646", Some("1a serie"))]
    #[case("E.444", Some("E 444"), "E.444", None)]
    #[case("5a serie", Some("5a serie"), "", Some("5a serie"))]
    #[case("5a serie", None, "", Some("5a serie"))]
    #[case("~", Some("~"), "", None)]
    fn it_should_tell_the_class_and_the_series_apart(
        #[case] code: &str,
        #[case] series: Option<&str>,
        #[case] expected_class: &str,
        #[case] expected_series: Option<&str>,
    ) {
        let mut value = response("LOCOMOTIVES", json!({ "series": series }));
        value["railwayModel"]["rollingStocks"][0]["seriesCode"] = json!(code);

        let model = convert(value).expect("model should be valid");

        let rolling_stock = &model.rolling_stocks[0];
        assert_eq!(rolling_stock.series_code, expected_class);
        assert_eq!(rolling_stock.details.series.as_deref(), expected_series);
    }

    #[test]
    fn it_should_prefer_the_type_over_the_model_category() {
        let model = convert(response("TRAIN_SETS", json!({ "emuType": "TRAILER_CAR" })))
            .expect("model should be valid");

        assert_eq!(
            model.rolling_stocks[0].category,
            Some(RollingStockCategory::ElectricMultipleUnit)
        );
    }

    #[test]
    fn it_should_keep_coupling_flags_without_a_socket() {
        let model = convert(response(
            "PASSENGER_CARS",
            json!({ "technicalCouplingCloseCouplers": "YES" }),
        ))
        .expect("model should be valid");

        let coupling = model.rolling_stocks[0]
            .details
            .technical_specifications
            .as_ref()
            .and_then(|specifications| specifications.coupling)
            .expect("coupling");
        assert_eq!(coupling.socket, None);
        assert_eq!(coupling.close_couplers, Some(FeatureFlag::Yes));
    }

    #[rstest]
    #[case("scale", json!("H1"))]
    #[case("category", json!("BUSES"))]
    #[case("epoch", json!(" "))]
    #[case("productCode", json!(""))]
    #[case("description", json!({}))]
    #[case("deliveryDate", json!("soon"))]
    #[case("manufacturerId", json!("trn:manufacturer:roco"))]
    fn it_should_reject_invalid_values(#[case] field: &str, #[case] value: Value) {
        let mut response = response("LOCOMOTIVES", json!({}));
        response["railwayModel"][field] = value;

        assert!(matches!(
            convert(response),
            Err(CatalogueLookupError::InvalidResponse { .. })
        ));
    }

    #[rstest]
    #[case("2024", "2024")]
    #[case("2024/05", "2024/05")]
    #[case("2024-05", "2024/05")]
    #[case("2024-05-31", "2024/05")]
    #[case("2024/q1", "2024/Q1")]
    #[case("Q3 2024", "2024/Q3")]
    fn it_should_read_the_delivery_dates_of_the_catalogue(
        #[case] value: &str,
        #[case] expected: &str,
    ) {
        let date = parse_delivery_date(value).expect("date should be valid");

        assert_eq!(date.to_string(), expected);
    }
}
