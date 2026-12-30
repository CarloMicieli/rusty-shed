use super::entities::RailwayCompanyRow;
use super::entities::{ManufacturerRow, RailwayModelRow, RollingStockRow};
use crate::catalog::domain::manufacturer::Manufacturer;
use crate::catalog::domain::railway_company::PeriodOfActivity;
use crate::catalog::domain::railway_company::RailwayCompany;
use crate::catalog::domain::railway_model::RailwayModel;
use crate::catalog::domain::railway_model::RollingStock;
use crate::catalog::domain::railway_model::localized_field::LocalizedField;
use crate::catalog::domain::railway_model::{
    Coupling, CouplingSocket, FeatureFlag, LengthOverBuffers, OwnValues, Radius,
    RollingStockPrototype, RollingStockRailway, RollingStockView, TechnicalSpecifications,
    TotalLength,
};
use crate::core::domain::{Language, domain_error::DomainError, metadata::Metadata};
use crate::prototypes::domain::classification::RollingStockType;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use rust_decimal::prelude::FromPrimitive;
use std::str::FromStr;
use url::Url;

/// Convert a `ManufacturerRow` (database representation) into the domain
/// `Manufacturer` type.
///
/// # Arguments
///
/// * `row` - The owned `ManufacturerRow` to convert. Fields are validated and
///   transformed into domain types (for example: parsing the ID and status).
///
/// # Returns
///
/// Returns `Ok(Manufacturer)` when conversion and validation succeed, or
/// `Err(DomainError)` when validation fails (invalid id or status).
///
/// # Errors
///
/// Errors produced by underlying parsers/validators are propagated and wrapped
/// into a `DomainError`.
impl TryFrom<ManufacturerRow> for Manufacturer {
    type Error = DomainError;

    fn try_from(row: ManufacturerRow) -> Result<Self, Self::Error> {
        let website_url: Option<Url> = match row.website_url {
            Some(s) => {
                if s.trim().is_empty() {
                    None
                } else {
                    Some(Url::parse(&s).map_err(|e| DomainError::validation(e.to_string()))?)
                }
            }
            None => None,
        };

        // Map DB NaiveDateTime into DateTime<Utc> for Metadata
        let created_at: DateTime<Utc> = DateTime::from_naive_utc_and_offset(row.created_at, Utc);
        let updated_at: DateTime<Utc> = DateTime::from_naive_utc_and_offset(row.updated_at, Utc);

        Ok(Manufacturer {
            id: row.id,
            name: row.name,
            registered_company_name: row.registered_company_name,
            country_code: row.country_code,
            status: row.status,
            website_url,
            is_system_seeded: row.is_system_seeded != 0,
            is_favourite: row.is_favourite,
            metadata: Metadata {
                version: u32::try_from(row.version).map_err(|error| {
                    DomainError::infrastructure(format!(
                        "invalid manufacturer metadata version {}: {error}",
                        row.version
                    ))
                })?,
                created_at,
                updated_at,
            },
        })
    }
}

/// The language a text was found in.
pub(crate) fn resolved_language(code: Option<&str>) -> Language {
    code.and_then(|code| Language::try_from(code).ok())
        .unwrap_or_default()
}

impl TryFrom<RailwayModelRow> for RailwayModel {
    type Error = DomainError;

    fn try_from(row: RailwayModelRow) -> Result<Self, Self::Error> {
        let description = LocalizedField {
            lang: resolved_language(row.description_lang.as_deref()),
            value: row.description.unwrap_or_default(),
        };
        let details_lang = resolved_language(row.details_lang.as_deref());
        let details = row.details.map(|value| LocalizedField {
            lang: details_lang,
            value,
        });
        Ok(RailwayModel {
            id: row.id,
            manufacturer_id: row.manufacturer_id,
            product_code: row.product_code,
            description,
            details,
            power_method: row.power_method,
            scale: row.scale,
            epoch: row.epoch,
            category: row.category,
            delivery_date: row.delivery_date,
            availability_status: row.availability_status,
            total_length: reconstruct_total_length(row.total_length_mm),
            rolling_stocks: Vec::new(),
            pending_events: Vec::new(),
        })
    }
}

/// Reads a type stored for the category of the row.
fn parse_type(
    row: &RollingStockRow,
    value: &Option<String>,
) -> Result<Option<RollingStockType>, DomainError> {
    value
        .as_deref()
        .map(|value| RollingStockType::parse(row.category, value))
        .transpose()
        .map_err(|error| DomainError::infrastructure(format!("{}: {error}", row.id)))
}

impl TryFrom<RollingStockRow> for RollingStock {
    type Error = DomainError;

    fn try_from(row: RollingStockRow) -> Result<Self, Self::Error> {
        Ok(Self {
            type_override: parse_type(&row, &row.type_override)?,
            length_over_buffers: reconstruct_length_over_buffers(&row),
            technical_specifications: reconstruct_technical_specifications(&row),
            prototype: RollingStockPrototype {
                rolling_stock_type: parse_type(&row, &row.prototype_type)?,
                id: row.prototype_id,
                railway_company_id: row.railway_company_id,
                category: row.category,
                series_code: row.series_code,
                service_level: row.prototype_service_level,
            },
            id: row.id,
            livery_id: row.livery_id,
            service_level_override: row.service_level_override,
            friendly_name: row.own_friendly_name,
            road_number: row.road_number,
            depot: row.depot,
            dcc_interface: row.dcc_interface,
            control: row.control,
            is_dummy: row.is_dummy,
        })
    }
}

impl TryFrom<RollingStockRow> for RollingStockView {
    type Error = DomainError;

    fn try_from(row: RollingStockRow) -> Result<Self, Self::Error> {
        let railway = RollingStockRailway {
            railway_company_id: row.railway_company_id.clone(),
            display: row.railway_company_name.clone(),
            country_code: row.railway_company_country_code.clone(),
        };
        let series = row.series.clone();
        let livery = row.livery.clone();
        let friendly_name = row.friendly_name.clone();
        let rolling_stock = RollingStock::try_from(row)?;

        Ok(Self {
            category: rolling_stock.category(),
            rolling_stock_type: rolling_stock.rolling_stock_type(),
            service_level: rolling_stock.service_level(),
            own_values: OwnValues {
                rolling_stock_type: rolling_stock.type_override,
                service_level: rolling_stock.service_level_override,
                friendly_name: rolling_stock.friendly_name,
            },
            id: rolling_stock.id,
            railway,
            prototype_id: rolling_stock.prototype.id,
            series_code: rolling_stock.prototype.series_code,
            series,
            livery_id: rolling_stock.livery_id,
            livery,
            friendly_name,
            road_number: rolling_stock.road_number,
            depot: rolling_stock.depot,
            length_over_buffer: rolling_stock.length_over_buffers,
            technical_specifications: rolling_stock.technical_specifications,
            dcc_interface: rolling_stock.dcc_interface,
            control: rolling_stock.control,
            is_dummy: rolling_stock.is_dummy,
        })
    }
}

/// Convert a `RailwayCompanyRow` (database representation) into the domain
/// `RailwayCompany` type.
///
/// # Arguments
///
/// * `row` - The owned `RailwayCompanyRow` to convert. Fields are validated
///   and transformed into domain types (for example: parsing the ID).
///
/// # Returns
///
/// Returns `Ok(RailwayCompany)` when conversion and validation succeed, or
/// `Err(DomainError)` when validation fails (invalid id or period of activity).
///
/// # Errors
///
/// Errors produced by underlying parsers/validators are propagated and wrapped
/// into a `DomainError`.
impl TryFrom<RailwayCompanyRow> for RailwayCompany {
    type Error = DomainError;

    fn try_from(row: RailwayCompanyRow) -> Result<Self, Self::Error> {
        let has_status = row.status.is_some();
        let has_since = row.operating_since.is_some();
        let has_until = row.operating_until.is_some();

        // 3. Build the period only if at least one field existed in the DB
        let period_of_activity =
            (has_status || has_since || has_until).then_some(PeriodOfActivity {
                status: row.status.unwrap_or_default(),
                operating_since: row.operating_since,
                operating_until: row.operating_until,
            });

        // Map DB NaiveDateTime into DateTime<Utc> for Metadata
        let created_at: DateTime<Utc> = DateTime::from_naive_utc_and_offset(row.created_at, Utc);
        let updated_at: DateTime<Utc> = DateTime::from_naive_utc_and_offset(row.updated_at, Utc);

        Ok(RailwayCompany {
            id: row.id,
            name: row.name,
            registered_company_name: row.registered_company_name,
            country_code: row.country_code,
            metadata: Metadata {
                version: u32::try_from(row.version).map_err(|error| {
                    DomainError::infrastructure(format!(
                        "invalid railway company metadata version {}: {error}",
                        row.version
                    ))
                })?,
                created_at,
                updated_at,
            },
            period_of_activity,
            is_favourite: row.is_favourite,
            is_custom: row.is_custom,
            usage_count: row.usage_count,
        })
    }
}

/// Reads the length of a whole set; the database accepts only positive ones.
pub fn reconstruct_total_length(millimeters: Option<f64>) -> Option<TotalLength> {
    millimeters
        .and_then(Decimal::from_f64)
        .and_then(|value| TotalLength::from_millimeters(value).ok())
}

/// Helper function to reconstruct `LengthOverBuffers` from database columns.
///
/// Returns `None` if both `length_inches` and `length_millimeters` are `None`.
/// If either value is present, attempts to construct a valid `LengthOverBuffers`.
pub fn reconstruct_length_over_buffers(row: &RollingStockRow) -> Option<LengthOverBuffers> {
    length_over_buffers(row.length_inches, row.length_millimeters)
}

/// The length that the two database columns hold, if any.
pub fn length_over_buffers(
    inches: Option<f64>,
    millimeters: Option<f64>,
) -> Option<LengthOverBuffers> {
    let inches = inches.and_then(Decimal::from_f64);
    let millimeters = millimeters.and_then(Decimal::from_f64);

    match (inches, millimeters) {
        (None, None) => None,
        // Lengths that do not match each other: the one in millimeters is what is measured
        _ => LengthOverBuffers::new(inches, millimeters)
            .or_else(|_| LengthOverBuffers::new(None, millimeters))
            .ok(),
    }
}

/// Helper function to reconstruct `TechnicalSpecifications` from database columns.
///
/// Returns `None` if all technical specification fields are `None`.
pub fn reconstruct_technical_specifications(
    row: &RollingStockRow,
) -> Option<TechnicalSpecifications> {
    // Parse the optional feature flag fields
    let minimum_radius = row
        .technical_minimum_radius_mm
        .and_then(Decimal::from_f64)
        .and_then(|t| Radius::from_millimeters(t).ok());

    let coupling_socket = row
        .technical_coupling_socket
        .as_ref()
        .and_then(|s| CouplingSocket::from_str(s).ok());

    let close_couplers = row
        .technical_coupling_close_couplers
        .as_ref()
        .and_then(|s| FeatureFlag::from_str(s).ok());

    let digital_shunting = row
        .technical_coupling_digital_shunting
        .as_ref()
        .and_then(|s| FeatureFlag::from_str(s).ok());

    let coupling =
        if coupling_socket.is_some() || close_couplers.is_some() || digital_shunting.is_some() {
            Some(Coupling {
                socket: coupling_socket,
                close_couplers,
                digital_shunting,
            })
        } else {
            None
        };

    let flywheel_fitted = row
        .technical_flywheel_fitted
        .as_ref()
        .and_then(|s| FeatureFlag::from_str(s).ok());

    let interior_lights = row
        .technical_interior_lights
        .as_ref()
        .and_then(|s| FeatureFlag::from_str(s).ok());

    let lights = row
        .technical_lights
        .as_ref()
        .and_then(|s| FeatureFlag::from_str(s).ok());

    let sprung_buffers = row
        .technical_sprung_buffers
        .as_ref()
        .and_then(|s| FeatureFlag::from_str(s).ok());

    // Only return Some if at least one field is populated
    if minimum_radius.is_some()
        || coupling.is_some()
        || flywheel_fitted.is_some()
        || row.technical_body_shell.is_some()
        || row.technical_chassis.is_some()
        || interior_lights.is_some()
        || lights.is_some()
        || sprung_buffers.is_some()
    {
        Some(TechnicalSpecifications {
            minimum_radius,
            coupling,
            flywheel_fitted,
            body_shell: row.technical_body_shell,
            chassis: row.technical_chassis,
            interior_lights,
            lights,
            sprung_buffers,
        })
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    mod manufacturer_mapper_tests {
        use super::*;
        use crate::catalog::domain::manufacturer::{ManufacturerId, ManufacturerStatus};
        use crate::catalog::infrastructure::entities::ManufacturerRow;
        use chrono::DateTime;
        use pretty_assertions::assert_eq;
        use std::convert::TryFrom;
        use url::Url;

        #[test]
        fn it_should_convert_row_to_domain() {
            let utc_timestamp = DateTime::from_timestamp(0, 0)
                .expect("invalid timestamp")
                .naive_utc();
            let id =
                ManufacturerId::try_from("trn:manufacturer:mn-1").expect("invalid manufacturer id");
            let row = ManufacturerRow {
                id: id.clone(),
                name: "ACME Models".to_string(),
                registered_company_name: Some("ACME Corporation".to_string()),
                status: ManufacturerStatus::Active,
                country_code: Some("IT".to_string()),
                website_url: Some("https://www.acmetreni.com".to_string()),
                created_at: utc_timestamp,
                updated_at: utc_timestamp,
                version: 256,
                is_system_seeded: 0,
                is_favourite: true,
            };

            let domain = Manufacturer::try_from(row).expect("mapping should succeed");

            assert_eq!(domain.id, id);
            assert_eq!(domain.metadata.version, 256);
            assert_eq!(domain.name, "ACME Models");
            assert!(domain.is_favourite);
            assert_eq!(domain.status, ManufacturerStatus::Active);
            assert_eq!(
                domain.registered_company_name.as_deref(),
                Some("ACME Corporation")
            );
            assert_eq!(
                domain.website_url,
                Some(Url::parse("https://www.acmetreni.com").unwrap())
            );
            assert_eq!(domain.country_code, Some("IT".to_string()));
        }

        mod railway_mapper_tests {
            use super::*;
            use crate::catalog::domain::railway_company::{RailwayCompanyId, RailwayStatus};
            use crate::catalog::infrastructure::entities::RailwayCompanyRow;
            use chrono::{DateTime, NaiveDate};
            use pretty_assertions::assert_eq;
            use std::convert::TryFrom;

            #[test]
            fn it_should_convert_row_to_domain() {
                let utc_timestamp = DateTime::from_timestamp(0, 0)
                    .expect("invalid timestamp")
                    .naive_utc();

                let railway_company_id = RailwayCompanyId::try_from("trn:railway-company:fs")
                    .expect("invalid railway company id");

                let row = RailwayCompanyRow {
                    id: railway_company_id.clone(),
                    name: "Name".to_string(),
                    registered_company_name: Some("Registered Company Name".to_string()),
                    country_code: Some("IT".to_string()),
                    status: Some(RailwayStatus::Merged),
                    operating_since: Some(NaiveDate::from_ymd_opt(1905, 1, 1).unwrap()),
                    operating_until: Some(NaiveDate::from_ymd_opt(1925, 2, 1).unwrap()),
                    created_at: utc_timestamp,
                    updated_at: utc_timestamp,
                    version: 256,
                    is_favourite: true,
                    is_custom: false,
                    usage_count: 0,
                };

                let domain = RailwayCompany::try_from(row).expect("mapping should succeed");

                assert_eq!(domain.id, railway_company_id);
                assert_eq!(domain.metadata.version, 256);
                assert_eq!(domain.name, "Name");
                assert!(domain.is_favourite);
                assert_eq!(
                    domain.registered_company_name.as_deref(),
                    Some("Registered Company Name")
                );
                assert_eq!(
                    domain.period_of_activity,
                    Some(PeriodOfActivity {
                        operating_since: Some(NaiveDate::from_ymd_opt(1905, 1, 1).unwrap()),
                        operating_until: Some(NaiveDate::from_ymd_opt(1925, 2, 1).unwrap()),
                        status: RailwayStatus::Merged,
                    })
                );
                assert_eq!(domain.country_code, Some("IT".to_string()));
            }
        }
    }

    mod railway_model_mapper_tests {
        use super::*;
        use crate::catalog::domain::manufacturer::ManufacturerId;
        use crate::catalog::domain::railway_company::RailwayCompanyId;
        use crate::catalog::domain::railway_model::{
            AvailabilityStatus, Category, DeliveryDate, PowerMethod, ProductCode, RailwayModelId,
            RollingStockId,
        };
        use crate::catalog::domain::scale::Scale;
        use crate::prototypes::domain::classification::{
            PassengerCarType, RollingStockCategory, ServiceLevel,
        };
        use crate::prototypes::domain::livery::LiveryId;
        use crate::prototypes::domain::prototype::PrototypeId;
        use chrono::DateTime;
        use pretty_assertions::assert_eq;

        #[test]
        fn it_should_convert_railway_model_row_to_domain() {
            let utc_timestamp = DateTime::from_timestamp(0, 0)
                .expect("invalid timestamp")
                .naive_utc();

            let id = RailwayModelId::try_from("trn:railway-model:mn-1:ACME-100")
                .expect("invalid railway model id");
            let manufacturer_id =
                ManufacturerId::try_from("trn:manufacturer:acme").expect("invalid manufacturer id");
            let product_code = ProductCode::try_from("ACME-100").expect("invalid product code");
            let row = RailwayModelRow {
                id: id.clone(),
                manufacturer_id: manufacturer_id.clone(),
                manufacturer_name: "ACME Models".to_string(),
                product_code: product_code.clone(),
                description_lang: Some("en".to_string()),
                details_lang: Some("en".to_string()),
                description: Some("Test model".to_string()),
                details: Some("Detailed description".to_string()),
                power_method: PowerMethod::DC,
                scale: Scale::H0,
                epoch: "III".into(),
                category: Category::Locomotives,
                delivery_date: Some(DeliveryDate::Year(2023)),
                availability_status: Some(AvailabilityStatus::Available),
                total_length_mm: Some(919.0),
                created_at: utc_timestamp,
                updated_at: utc_timestamp,
                version: 0,
            };

            let domain = RailwayModel::try_from(row).expect("mapping should succeed");
            assert_eq!(domain.id, id);
            assert_eq!(domain.manufacturer_id, manufacturer_id);
            assert_eq!(domain.product_code, product_code);
            assert_eq!(domain.description.value, "Test model");
            assert_eq!(domain.description.lang, Language::English);
            assert_eq!(
                domain.details.as_ref().map(|d| d.value.as_str()),
                Some("Detailed description")
            );
            assert_eq!(domain.power_method, PowerMethod::DC);
            assert_eq!(domain.scale, Scale::H0);
            assert_eq!(domain.epoch, "III".into());
            assert_eq!(domain.category, Category::Locomotives);
            assert_eq!(domain.delivery_date, Some(DeliveryDate::Year(2023)));
            assert_eq!(
                domain.availability_status,
                Some(AvailabilityStatus::Available)
            );
            assert_eq!(domain.rolling_stocks.len(), 0);
        }

        fn coach_row() -> RollingStockRow {
            RollingStockRow {
                id: RollingStockId::default(),
                railway_model_id: RailwayModelId::try_from("trn:railway-model:mn-1:ACME-100")
                    .expect("valid id"),
                prototype_id: PrototypeId::try_from("trn:prototype:fs-uic-x").expect("valid id"),
                category: RollingStockCategory::PassengerCar,
                railway_company_id: RailwayCompanyId::try_from("trn:railway-company:fs")
                    .expect("valid id"),
                railway_company_name: "FS".to_string(),
                railway_company_country_code: Some("IT".to_string()),
                series_code: "UIC-X".to_string(),
                prototype_type: Some("OPEN_COACH".to_string()),
                prototype_service_level: Some(ServiceLevel::Second),
                type_override: None,
                service_level_override: Some(ServiceLevel::First),
                own_friendly_name: None,
                series: Some("Tipo 1964".to_string()),
                friendly_name: Some("Nickname of the class".to_string()),
                livery: Some("Grigio ardesia".to_string()),
                livery_id: Some(
                    LiveryId::try_from("trn:livery:fs-grigio-ardesia").expect("valid id"),
                ),
                road_number: Some("51 83 21-70 001-1".to_string()),
                depot: None,
                length_inches: None,
                length_millimeters: Some(303.0),
                technical_minimum_radius_mm: Some(360.0),
                technical_coupling_socket: Some("NEM_362".to_string()),
                technical_coupling_close_couplers: None,
                technical_coupling_digital_shunting: None,
                technical_flywheel_fitted: None,
                technical_body_shell: None,
                technical_chassis: None,
                technical_interior_lights: None,
                technical_lights: None,
                technical_sprung_buffers: None,
                dcc_interface: None,
                control: None,
                is_dummy: false,
            }
        }

        #[test]
        fn it_should_convert_rolling_stock_row_to_domain() {
            let rolling_stock = RollingStock::try_from(coach_row()).expect("valid row");

            assert_eq!(rolling_stock.prototype.series_code, "UIC-X");
            assert_eq!(
                rolling_stock.rolling_stock_type(),
                Some(RollingStockType::PassengerCar(PassengerCarType::OpenCoach))
            );
            assert_eq!(rolling_stock.type_override, None);
            assert_eq!(rolling_stock.service_level(), Some(ServiceLevel::First));
            assert_eq!(
                rolling_stock.friendly_name, None,
                "the nickname of the class is not the one of the vehicle"
            );
            assert!(rolling_stock.length_over_buffers.is_some());
            let specifications = rolling_stock
                .technical_specifications
                .expect("specifications");
            assert_eq!(
                specifications.coupling.and_then(|coupling| coupling.socket),
                Some(CouplingSocket::Nem362)
            );
        }

        #[test]
        fn it_should_convert_rolling_stock_row_to_view() {
            let view = RollingStockView::try_from(coach_row()).expect("valid row");

            assert_eq!(view.category, RollingStockCategory::PassengerCar);
            assert_eq!(view.railway.display, "FS");
            assert_eq!(view.series.as_deref(), Some("Tipo 1964"));
            assert_eq!(view.livery.as_deref(), Some("Grigio ardesia"));
            assert_eq!(view.friendly_name.as_deref(), Some("Nickname of the class"));
            assert_eq!(view.service_level, Some(ServiceLevel::First));
            assert_eq!(
                view.own_values,
                OwnValues {
                    service_level: Some(ServiceLevel::First),
                    ..Default::default()
                }
            );
        }

        #[test]
        fn it_should_return_an_error_for_a_type_of_another_category() {
            let mut row = coach_row();
            row.type_override = Some("STEAM_LOCOMOTIVE".to_string());
            assert!(RollingStock::try_from(row).is_err());
        }
    }
}
