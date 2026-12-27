use garde::Validate;
use serde::Deserialize;

use rust_decimal::Decimal;
use rust_decimal::prelude::FromPrimitive;

use crate::catalog::domain::railway_model::validate_description;
use crate::core::domain::LocalizedText;
use crate::{
    catalog::application::{
        AddRollingStockToModelInput, CreateRailwayModelInput, DeleteRollingStockInput,
        PrototypeChange, RailwayModelTextField, SaveRailwayModelInput, SavedRailwayModel,
        SearchRailwayModelsInput, SetRollingStockCouplerInput,
        UpdateRailwayModelClassificationInput, UpdateRailwayModelDeliveryDateInput,
        UpdateRailwayModelTextInput, UpdateRailwayModelTextsInput,
        UpdateRailwayModelTotalLengthInput, UpdateRollingStockDccInput,
        UpdateRollingStockIdentificationInput, UpdateRollingStockInput,
        UpdateRollingStockPrototypeInput, UpdateRollingStockSpecificationsInput,
    },
    catalog::domain::railway_model::{
        AvailabilityStatus, BodyShellType, Category, ChassisType, Control, CouplerTypeId,
        CouplingSocket, DccInterface, DeliveryDate, Epoch, FeatureFlag, LengthOverBuffers,
        PowerMethod, Radius, RailwayModelDetail, RailwayModelId, RollingStockId, RollingStockInput,
        RollingStockSpecPatch, TotalLength,
    },
    catalog::domain::scale::Scale,
    collecting::domain::OwnedRollingStockId,
    core::domain::length::Length,
    core::domain::{Language, domain_error::DomainError},
    prototypes::domain::classification::ServiceLevel,
    prototypes::domain::livery::LiveryId,
    prototypes::domain::prototype::PrototypeId,
};

/// Arguments for creating a new railway model (transport from IPC to application).
#[derive(Debug, Clone, Deserialize, specta::Type, Validate)]
#[garde(allow_unvalidated)]
#[serde(rename_all = "camelCase")]
pub struct CreateRailwayModelArgs {
    /// ID of the manufacturer (non-empty TRN string).
    #[garde(length(min = 1))]
    pub manufacturer_id: String,
    /// Product code of the railway model (1–20 characters).
    #[garde(length(min = 1, max = 20))]
    pub product_code: String,
    /// Description of the railway model, in at least one language (at most 500 characters each).
    #[garde(custom(validate_description))]
    pub description: LocalizedText,
    /// Additional details about the railway model.
    #[serde(default)]
    pub details: LocalizedText,
    /// Power method of the railway model (AC / DC / TRIX_EXPRESS).
    #[garde(custom(crate::catalog::domain::railway_model::power_method::validate_power_method))]
    pub power_method: String,
    /// Scale of the railway model (H0 / N / Z / etc.).
    #[garde(custom(crate::catalog::domain::scale::scale::validate_scale))]
    pub scale: String,
    /// Epoch of the railway model (I / II / IIa / III/IV / Vm / etc.).
    #[garde(length(min = 1, max = 10))]
    pub epoch: String,
    /// Category of the railway model (LOCOMOTIVES / FREIGHT_CARS / etc.).
    #[garde(custom(crate::catalog::domain::railway_model::category::validate_category))]
    pub category: String,
    /// Optional delivery date of the railway model.
    pub delivery_date: Option<String>,
    /// Optional availability status (ANNOUNCED / AVAILABLE / CANCELLED / DISCONTINUED).
    #[garde(custom(crate::catalog::domain::railway_model::availability_status::validate_opt_availability_status))]
    pub availability_status: Option<String>,
    /// Rolling stock items associated with the railway model (at least one required).
    #[garde(length(min = 1))]
    pub rolling_stocks: Vec<RollingStockInput>,
}

impl From<CreateRailwayModelArgs> for CreateRailwayModelInput {
    fn from(args: CreateRailwayModelArgs) -> Self {
        Self {
            manufacturer_id: args.manufacturer_id,
            product_code: args.product_code,
            description: args.description,
            details: args.details,
            power_method: args.power_method,
            scale: args.scale,
            epoch: args.epoch,
            category: args.category,
            delivery_date: args.delivery_date,
            availability_status: args.availability_status,
            rolling_stocks: args.rolling_stocks,
        }
    }
}

/// Simplified arguments for creating a railway model and optionally a small set
/// of rolling stocks. This is a lighter-weight payload used by the
/// `add_railway_model_to_collection` and `add_railway_model_to_wish_list` commands.
#[derive(Debug, Clone, Deserialize, specta::Type, Validate)]
#[garde(allow_unvalidated)]
#[serde(rename_all = "camelCase")]
pub struct SimplifiedRailwayModelArgs {
    #[garde(length(min = 1))]
    pub manufacturer_id: String,
    #[garde(length(min = 1, max = 20))]
    pub product_code: String,
    #[garde(custom(validate_description))]
    pub description: LocalizedText,
    #[garde(custom(crate::catalog::domain::railway_model::category::validate_category))]
    pub category: String,
    #[garde(custom(crate::catalog::domain::scale::scale::validate_scale))]
    pub scale: String,
    #[garde(length(min = 1, max = 10))]
    pub epoch: String,
    #[garde(custom(crate::catalog::domain::railway_model::power_method::validate_power_method))]
    pub power_method: String,
    pub rolling_stocks: Vec<RollingStockInput>,
    /// Additional details, when known.
    #[serde(default)]
    pub details: LocalizedText,
    /// Delivery date (`YYYY`, `YYYY/MM` or `YYYY/Qn`), when known.
    #[garde(custom(validate_opt_delivery_date_text))]
    pub delivery_date: Option<String>,
    pub availability_status: Option<AvailabilityStatus>,
}

/// Result returned by `add_railway_model_to_collection` and `add_railway_model_to_wish_list`.
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct AddRailwayModelResult {
    /// The catalog already had this model: the submitted details only filled in what it was missing.
    pub model_already_existed: bool,
    /// The details the stored model was missing, and that were filled in.
    pub filled_details: Vec<RailwayModelDetail>,
}

impl From<SavedRailwayModel> for AddRailwayModelResult {
    fn from(saved: SavedRailwayModel) -> Self {
        Self {
            model_already_existed: saved.already_existed,
            filled_details: saved.filled_details,
        }
    }
}

fn validate_opt_delivery_date_text(value: &Option<String>, _: &()) -> garde::Result {
    match value {
        Some(text) if DeliveryDate::parse(text).is_err() => {
            Err(garde::Error::new("error_invalid_delivery_date"))
        }
        _ => Ok(()),
    }
}

impl TryFrom<SimplifiedRailwayModelArgs> for SaveRailwayModelInput {
    type Error = DomainError;

    fn try_from(args: SimplifiedRailwayModelArgs) -> Result<Self, Self::Error> {
        let delivery_date = args
            .delivery_date
            .as_deref()
            .map(DeliveryDate::parse)
            .transpose()
            .map_err(DomainError::validation)?;

        Ok(SaveRailwayModelInput {
            manufacturer_id: args.manufacturer_id,
            product_code: args.product_code,
            description: args.description,
            category: args.category,
            scale: args.scale,
            epoch: args.epoch,
            power_method: args.power_method,
            rolling_stocks: args.rolling_stocks,
            details: args.details,
            delivery_date,
            availability_status: args.availability_status,
        })
    }
}

// ---------------------------------------------------------------------------
// UpdateRailwayModelText args
// ---------------------------------------------------------------------------

/// Transport args for updating a single free-text field on a `RailwayModel`.
#[derive(Debug, Clone, Deserialize, specta::Type, Validate)]
#[garde(allow_unvalidated)]
#[serde(rename_all = "camelCase")]
pub struct UpdateRailwayModelTextArgs {
    /// The railway model to update.
    pub railway_model_id: RailwayModelId,
    /// Which free-text field to update.
    pub field: RailwayModelTextField,
    /// New value. An empty string for `Details` clears the field; an empty
    /// string for `Description` is rejected by the domain.
    pub value: String,
    /// Language code for the translation to update.
    pub lang: Language,
}

impl From<UpdateRailwayModelTextArgs> for UpdateRailwayModelTextInput {
    fn from(args: UpdateRailwayModelTextArgs) -> Self {
        Self {
            railway_model_id: args.railway_model_id,
            field: args.field,
            value: args.value,
            lang: args.lang,
        }
    }
}

/// Arguments for updating a rolling stock's identification fields (road_number, depot) via an
/// in-place inline edit.
#[derive(Debug, Clone, Deserialize, specta::Type, Validate)]
#[garde(allow_unvalidated)]
#[serde(rename_all = "camelCase")]
pub struct UpdateRollingStockIdentificationArgs {
    /// The parent railway model.
    pub railway_model_id: RailwayModelId,
    /// The rolling stock unit to update.
    pub rolling_stock_id: RollingStockId,
    /// Optional road number; empty string or absent means clear.
    pub road_number: Option<String>,
    /// Optional depot; empty string or absent means clear.
    pub depot: Option<String>,
}

impl From<UpdateRollingStockIdentificationArgs> for UpdateRollingStockIdentificationInput {
    fn from(args: UpdateRollingStockIdentificationArgs) -> Self {
        Self {
            railway_model_id: args.railway_model_id,
            rolling_stock_id: args.rolling_stock_id,
            road_number: args.road_number,
            depot: args.depot,
        }
    }
}

// ---------------------------------------------------------------------------
// UpdateRailwayModelClassification args
// ---------------------------------------------------------------------------

/// Arguments for updating the constrained classification fields (scale, epoch, and/or category)
/// of a railway model via a badge picker.
#[derive(Debug, Clone, Deserialize, specta::Type, Validate)]
#[garde(allow_unvalidated)]
#[serde(rename_all = "camelCase")]
pub struct UpdateRailwayModelClassificationArgs {
    /// The railway model to update.
    pub railway_model_id: RailwayModelId,
    /// New scale value, if being updated.
    pub scale: Option<Scale>,
    /// New epoch value, if being updated.
    pub epoch: Option<Epoch>,
    /// New category value, if being updated.
    pub category: Option<Category>,
    /// New power method, if being updated.
    pub power_method: Option<PowerMethod>,
    /// New availability status, if being updated.
    pub availability_status: Option<AvailabilityStatus>,
}

impl From<UpdateRailwayModelClassificationArgs> for UpdateRailwayModelClassificationInput {
    fn from(args: UpdateRailwayModelClassificationArgs) -> Self {
        Self {
            railway_model_id: args.railway_model_id,
            scale: args.scale,
            epoch: args.epoch,
            category: args.category,
            power_method: args.power_method,
            availability_status: args.availability_status,
        }
    }
}

// ---------------------------------------------------------------------------
// UpdateRailwayModelDeliveryDate args
// ---------------------------------------------------------------------------

/// Arguments for updating the delivery date of a railway model.
///
/// Pass `delivery_date` as `None` or an empty string to clear the value;
/// otherwise the string is parsed via [`DeliveryDate::parse`].
#[derive(Debug, Clone, Deserialize, specta::Type, Validate)]
#[garde(allow_unvalidated)]
#[serde(rename_all = "camelCase")]
pub struct UpdateRailwayModelDeliveryDateArgs {
    /// The railway model to update.
    pub railway_model_id: RailwayModelId,
    /// New delivery date string, or `None` / empty string to clear.
    pub delivery_date: Option<String>,
}

impl TryFrom<UpdateRailwayModelDeliveryDateArgs> for UpdateRailwayModelDeliveryDateInput {
    type Error = DomainError;

    fn try_from(args: UpdateRailwayModelDeliveryDateArgs) -> Result<Self, Self::Error> {
        let delivery_date =
            match args.delivery_date.as_deref() {
                None | Some("") => None,
                Some(s) => Some(DeliveryDate::parse(s).map_err(|e| {
                    DomainError::validation(format!("invalid delivery_date: {}", e))
                })?),
            };

        Ok(Self {
            railway_model_id: args.railway_model_id,
            delivery_date,
        })
    }
}

// ---------------------------------------------------------------------------
// UpdateRailwayModelTotalLength args
// ---------------------------------------------------------------------------

/// Arguments for recording the length of a whole set.
///
/// Pass `total_length_millimeters` as `None` to clear the value.
#[derive(Debug, Clone, Deserialize, specta::Type, Validate)]
#[garde(allow_unvalidated)]
#[serde(rename_all = "camelCase")]
pub struct UpdateRailwayModelTotalLengthArgs {
    /// The railway model to update.
    pub railway_model_id: RailwayModelId,
    /// New length in millimeters, which must be positive, or `None` to clear.
    #[garde(custom(validate_opt_total_length))]
    pub total_length_millimeters: Option<f64>,
}

fn validate_opt_total_length(value: &Option<f64>, _: &()) -> garde::Result {
    match value {
        Some(millimeters) if parse_total_length(*millimeters).is_none() => {
            Err(garde::Error::new("error_invalid_total_length"))
        }
        _ => Ok(()),
    }
}

fn parse_total_length(millimeters: f64) -> Option<TotalLength> {
    Decimal::from_f64(millimeters).and_then(|value| TotalLength::from_millimeters(value).ok())
}

impl TryFrom<UpdateRailwayModelTotalLengthArgs> for UpdateRailwayModelTotalLengthInput {
    type Error = DomainError;

    fn try_from(args: UpdateRailwayModelTotalLengthArgs) -> Result<Self, Self::Error> {
        let total_length = args
            .total_length_millimeters
            .map(|millimeters| {
                parse_total_length(millimeters).ok_or_else(|| {
                    DomainError::validation(format!("invalid total length: {millimeters}"))
                })
            })
            .transpose()?;

        Ok(Self {
            railway_model_id: args.railway_model_id,
            total_length,
        })
    }
}

// ---------------------------------------------------------------------------
// UpdateRollingStockPrototype args
// ---------------------------------------------------------------------------

/// Arguments for changing which vehicle a rolling stock reproduces: the prototype, the livery,
/// and what differs from the prototype. They replace the current values.
#[derive(Debug, Clone, Deserialize, specta::Type, Validate)]
#[garde(allow_unvalidated)]
#[serde(rename_all = "camelCase")]
pub struct UpdateRollingStockPrototypeArgs {
    /// The parent railway model.
    pub railway_model_id: RailwayModelId,
    /// The rolling stock unit to update.
    pub rolling_stock_id: RollingStockId,
    #[serde(flatten)]
    #[garde(dive)]
    pub prototype: RollingStockPrototypeArgs,
}

/// The vehicle that a rolling stock reproduces, and what differs from it.
#[derive(Debug, Clone, Deserialize, specta::Type, Validate)]
#[garde(allow_unvalidated)]
#[serde(rename_all = "camelCase")]
pub struct RollingStockPrototypeArgs {
    pub prototype_id: PrototypeId,
    /// A livery of the company of the prototype.
    pub livery_id: Option<LiveryId>,
    /// The type, such as `ELECTRIC_LOCOMOTIVE`, when it differs from the prototype.
    pub rolling_stock_type: Option<String>,
    /// The service level, when it differs from the prototype.
    pub service_level: Option<ServiceLevel>,
    /// The nickname of this very vehicle, when it has one.
    #[garde(inner(length(max = 100)))]
    pub friendly_name: Option<String>,
}

impl From<UpdateRollingStockPrototypeArgs> for UpdateRollingStockPrototypeInput {
    fn from(args: UpdateRollingStockPrototypeArgs) -> Self {
        Self {
            railway_model_id: args.railway_model_id,
            rolling_stock_id: args.rolling_stock_id,
            change: args.prototype.into(),
        }
    }
}

impl From<RollingStockPrototypeArgs> for PrototypeChange {
    fn from(args: RollingStockPrototypeArgs) -> Self {
        Self {
            prototype_id: args.prototype_id,
            livery_id: args.livery_id,
            rolling_stock_type: args.rolling_stock_type,
            service_level: args.service_level,
            friendly_name: args.friendly_name,
        }
    }
}

/// Arguments for deleting a rolling stock unit from a railway model.
#[derive(Debug, Clone, Deserialize, specta::Type, Validate)]
#[garde(allow_unvalidated)]
#[serde(rename_all = "camelCase")]
pub struct DeleteRollingStockArgs {
    /// The parent railway model.
    pub railway_model_id: RailwayModelId,
    /// The rolling stock unit to delete.
    pub rolling_stock_id: RollingStockId,
}

impl From<DeleteRollingStockArgs> for DeleteRollingStockInput {
    fn from(args: DeleteRollingStockArgs) -> Self {
        Self {
            railway_model_id: args.railway_model_id,
            rolling_stock_id: args.rolling_stock_id,
        }
    }
}

// ---------------------------------------------------------------------------
// UpdateRollingStockSpecifications args
// ---------------------------------------------------------------------------

/// Arguments for replacing the technical specifications of a rolling stock unit.
#[derive(Debug, Clone, Deserialize, specta::Type, Validate)]
#[garde(allow_unvalidated)]
#[serde(rename_all = "camelCase")]
pub struct UpdateRollingStockSpecificationsArgs {
    /// The parent railway model.
    pub railway_model_id: RailwayModelId,
    /// The rolling stock unit to update.
    pub rolling_stock_id: RollingStockId,
    #[serde(flatten)]
    #[garde(dive)]
    pub specifications: RollingStockSpecificationsArgs,
}

/// All the technical specifications of a rolling stock unit. What is `None` is cleared.
#[derive(Debug, Clone, Default, Deserialize, specta::Type, Validate)]
#[garde(allow_unvalidated)]
#[serde(rename_all = "camelCase")]
pub struct RollingStockSpecificationsArgs {
    // ── Identification ─────────────────────────────────────────────────────
    pub road_number: Option<String>,
    pub depot: Option<String>,

    // ── Technical ──────────────────────────────────────────────────────────
    pub flywheel_fitted: Option<bool>,
    pub body_shell: Option<String>,
    pub chassis: Option<String>,
    pub interior_lights: Option<String>,
    pub lights: Option<String>,
    pub sprung_buffers: Option<bool>,

    // ── Control ────────────────────────────────────────────────────────────
    /// Only relevant for motorised rolling stock (Locomotive, EMU, Railcar).
    pub dcc_interface: Option<DccInterface>,
    pub control: Option<Control>,

    // ── Coupling ───────────────────────────────────────────────────────────
    pub coupling_socket: Option<String>,
    pub close_couplers: Option<bool>,
    pub digital_shunting: Option<bool>,
    pub is_dummy: Option<bool>,

    /// Minimum radius in millimeters (must be non-negative); `None` clears the field.
    #[garde(range(min = 0.0))]
    pub minimum_radius: Option<f64>,
}

impl TryFrom<UpdateRollingStockSpecificationsArgs> for UpdateRollingStockSpecificationsInput {
    type Error = DomainError;

    fn try_from(args: UpdateRollingStockSpecificationsArgs) -> Result<Self, Self::Error> {
        Ok(Self {
            railway_model_id: args.railway_model_id,
            rolling_stock_id: args.rolling_stock_id,
            spec: args.specifications.try_into()?,
        })
    }
}

impl TryFrom<RollingStockSpecificationsArgs> for RollingStockSpecPatch {
    type Error = DomainError;

    fn try_from(args: RollingStockSpecificationsArgs) -> Result<Self, Self::Error> {
        fn bool_to_flag(b: Option<bool>) -> Option<FeatureFlag> {
            b.map(|v| if v { FeatureFlag::Yes } else { FeatureFlag::No })
        }

        fn parse_opt<T: std::str::FromStr>(
            s: Option<String>,
            field: &str,
        ) -> Result<Option<T>, DomainError> {
            match s {
                None => Ok(None),
                Some(ref v) if v.is_empty() => Ok(None),
                Some(v) => v.parse::<T>().map(Some).map_err(|_| {
                    DomainError::validation(format!("invalid value for {field}: {v}"))
                }),
            }
        }

        fn parse_radius(millimeters: f64) -> Result<Radius, DomainError> {
            Decimal::from_f64(millimeters)
                .and_then(|mm| Radius::from_millimeters(mm).ok())
                .ok_or_else(|| {
                    DomainError::validation(format!(
                        "invalid value for minimum_radius: {millimeters}"
                    ))
                })
        }

        Ok(Self {
            road_number: args.road_number,
            depot: args.depot,
            flywheel_fitted: bool_to_flag(args.flywheel_fitted),
            body_shell: parse_opt::<BodyShellType>(args.body_shell, "body_shell")?,
            chassis: parse_opt::<ChassisType>(args.chassis, "chassis")?,
            interior_lights: parse_opt::<FeatureFlag>(args.interior_lights, "interior_lights")?,
            lights: parse_opt::<FeatureFlag>(args.lights, "lights")?,
            sprung_buffers: bool_to_flag(args.sprung_buffers),
            dcc_interface: args.dcc_interface,
            control: args.control,
            coupling_socket: parse_opt::<CouplingSocket>(args.coupling_socket, "coupling_socket")?,
            close_couplers: bool_to_flag(args.close_couplers),
            digital_shunting: bool_to_flag(args.digital_shunting),
            is_dummy: args.is_dummy,
            minimum_radius: args.minimum_radius.map(parse_radius).transpose()?,
        })
    }
}

// ---------------------------------------------------------------------------
// UpdateRollingStock args
// ---------------------------------------------------------------------------

/// Arguments for saving everything that changed of a rolling stock unit, or nothing.
/// The optional parts are left out when they don't change.
#[derive(Debug, Clone, Deserialize, specta::Type, Validate)]
#[garde(allow_unvalidated)]
#[serde(rename_all = "camelCase")]
pub struct UpdateRollingStockArgs {
    /// The parent railway model.
    pub railway_model_id: RailwayModelId,
    /// The rolling stock unit to update.
    pub rolling_stock_id: RollingStockId,
    #[garde(dive)]
    pub prototype: Option<RollingStockPrototypeArgs>,
    #[garde(dive)]
    pub specifications: RollingStockSpecificationsArgs,
    pub length: Option<RollingStockLengthArgs>,
    /// The coupler of the owned vehicle.
    pub coupler: Option<SetRollingStockCouplerArgs>,
}

/// The length over buffers of a rolling stock unit.
#[derive(Debug, Clone, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct RollingStockLengthArgs {
    /// `None` clears the length.
    pub millimeters: Option<f64>,
}

impl TryFrom<UpdateRollingStockArgs> for UpdateRollingStockInput {
    type Error = DomainError;

    fn try_from(args: UpdateRollingStockArgs) -> Result<Self, Self::Error> {
        Ok(Self {
            railway_model_id: args.railway_model_id,
            rolling_stock_id: args.rolling_stock_id,
            prototype: args.prototype.map(Into::into),
            spec: args.specifications.try_into()?,
            length_over_buffers: args
                .length
                .map(|length| length_over_buffers(length.millimeters, None)),
            coupler: args.coupler.map(Into::into),
        })
    }
}

// ---------------------------------------------------------------------------
// UpdateRailwayModelTexts args
// ---------------------------------------------------------------------------

/// Arguments for replacing the texts of a railway model in every language.
#[derive(Debug, Clone, Deserialize, specta::Type, Validate)]
#[serde(rename_all = "camelCase")]
pub struct UpdateRailwayModelTextsArgs {
    /// The railway model to update.
    #[garde(skip)]
    pub railway_model_id: RailwayModelId,
    /// The description, in at least one language.
    #[garde(custom(validate_description))]
    pub description: LocalizedText,
    /// The details; the languages left blank are removed.
    #[garde(skip)]
    pub details: LocalizedText,
}

impl From<UpdateRailwayModelTextsArgs> for UpdateRailwayModelTextsInput {
    fn from(args: UpdateRailwayModelTextsArgs) -> Self {
        Self {
            railway_model_id: args.railway_model_id,
            description: args.description,
            details: args.details,
        }
    }
}

// ---------------------------------------------------------------------------
// SearchRailwayModels args
// ---------------------------------------------------------------------------

/// Arguments for full-text search across railway model translations.
#[derive(Debug, Clone, Deserialize, specta::Type, Validate)]
#[serde(rename_all = "camelCase")]
pub struct SearchRailwayModelsArgs {
    /// Search query. Minimum 2 characters.
    #[garde(length(min = 2, max = 500))]
    pub query: String,
}

impl From<SearchRailwayModelsArgs> for SearchRailwayModelsInput {
    fn from(args: SearchRailwayModelsArgs) -> Self {
        Self { query: args.query }
    }
}

/// Arguments for adding a new rolling stock variant to an existing Railway Model.
///
/// Follows ADR-8: Args suffix, derives Debug/Clone/Validate/Type/Deserialize.
#[derive(Debug, Clone, Deserialize, specta::Type, Validate)]
#[garde(allow_unvalidated)]
#[serde(rename_all = "camelCase")]
pub struct AddRollingStockToModelArgs {
    /// The parent railway model.
    pub railway_model_id: RailwayModelId,
    pub rolling_stock: RollingStockInput,
}

impl From<AddRollingStockToModelArgs> for AddRollingStockToModelInput {
    fn from(args: AddRollingStockToModelArgs) -> Self {
        Self {
            railway_model_id: args.railway_model_id,
            rolling_stock: args.rolling_stock,
        }
    }
}

// ---------------------------------------------------------------------------
// UpdateRollingStockDcc args
// ---------------------------------------------------------------------------

/// Arguments for updating the control type, DCC interface, and length of a single rolling stock
/// unit. Only these three fields are updated; all other technical specifications remain unchanged.
#[derive(Debug, Clone, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct UpdateRollingStockDccArgs {
    /// The parent railway model.
    pub railway_model_id: RailwayModelId,
    /// The rolling stock unit to update.
    pub rolling_stock_id: RollingStockId,
    /// Optional control type; `None` clears the field.
    pub control: Option<Control>,
    /// Optional DCC interface connector; `None` clears the field.
    pub dcc_interface: Option<DccInterface>,
    /// Optional length in millimeters; takes precedence over inches when both are provided.
    pub length_millimeters: Option<f64>,
    /// Optional length in inches; used only when `length_millimeters` is absent.
    pub length_inches: Option<f64>,
}

/// Millimeters win over inches. A length that isn't positive is no length.
fn length_over_buffers(millimeters: Option<f64>, inches: Option<f64>) -> Option<LengthOverBuffers> {
    match (
        millimeters.and_then(Decimal::from_f64),
        inches.and_then(Decimal::from_f64),
    ) {
        (Some(mm), _) if mm > Decimal::ZERO => {
            Some(LengthOverBuffers::from_millimeters(Length::Millimeters(mm)))
        }
        (_, Some(inches)) if inches > Decimal::ZERO => {
            Some(LengthOverBuffers::from_inches(Length::Inches(inches)))
        }
        _ => None,
    }
}

impl From<UpdateRollingStockDccArgs> for UpdateRollingStockDccInput {
    fn from(args: UpdateRollingStockDccArgs) -> Self {
        Self {
            railway_model_id: args.railway_model_id,
            rolling_stock_id: args.rolling_stock_id,
            control: args.control,
            dcc_interface: args.dcc_interface,
            length_over_buffers: length_over_buffers(args.length_millimeters, args.length_inches),
        }
    }
}

/// Arguments for setting (or clearing) the installed coupler on an owned rolling stock.
#[derive(Debug, Clone, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SetRollingStockCouplerArgs {
    /// The owned rolling stock to update.
    pub owned_rolling_stock_id: OwnedRollingStockId,
    /// The coupler type to install; `None` clears the current value.
    pub coupler_type_id: Option<CouplerTypeId>,
}

impl From<SetRollingStockCouplerArgs> for SetRollingStockCouplerInput {
    fn from(args: SetRollingStockCouplerArgs) -> Self {
        Self {
            owned_rolling_stock_id: args.owned_rolling_stock_id,
            coupler_type_id: args.coupler_type_id,
        }
    }
}

/// Result returned by `add_rolling_stock_to_model`.
///
/// Contains the catalog rolling stock ID and, when the model is part of a
/// collection, the owned rolling stock ID created for that collection item.
/// When the model exists only in a wishlist there is no collection ownership
/// record yet, so `owned_rolling_stock_id` is `None`.
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct AddRollingStockResult {
    /// Catalog rolling stock identifier.
    pub rolling_stock_id: RollingStockId,
    /// The owned rolling stock row created for the collection item, if any.
    pub owned_rolling_stock_id: Option<OwnedRollingStockId>,
}

// ---------------------------------------------------------------------------
// Garde validation tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod garde_tests {
    use super::*;
    use garde::Validate;
    use pretty_assertions::assert_eq;

    fn one_locomotive() -> RollingStockInput {
        serde_json::from_value(serde_json::json!({
            "prototype": { "kind": "existing", "id": "trn:prototype:fs-e444" },
        }))
        .expect("the other fields are optional")
    }

    fn valid_create_railway_model() -> CreateRailwayModelArgs {
        CreateRailwayModelArgs {
            manufacturer_id: "trn:manufacturer:acme".to_string(),
            product_code: "60100".to_string(),
            description: LocalizedText::in_language(Language::English, "Steam locomotive"),
            details: LocalizedText::default(),
            power_method: "DC".to_string(),
            scale: "H0".to_string(),
            epoch: "IV".to_string(),
            category: "LOCOMOTIVES".to_string(),
            delivery_date: None,
            availability_status: None,
            rolling_stocks: vec![one_locomotive()],
        }
    }

    // --- CreateRailwayModelArgs ---

    #[test]
    fn it_should_accept_valid_create_railway_model_args() {
        assert!(valid_create_railway_model().validate().is_ok());
    }

    #[test]
    fn it_should_fail_with_an_empty_manufacturer_id() {
        let args = CreateRailwayModelArgs {
            manufacturer_id: "".to_string(),
            ..valid_create_railway_model()
        };
        let report = args.validate().unwrap_err();
        let paths: Vec<_> = report
            .into_inner()
            .into_iter()
            .map(|(p, _)| p.to_string())
            .collect();
        assert!(paths.iter().any(|p| p == "manufacturer_id"), "{paths:?}");
    }

    #[test]
    fn it_should_fail_with_a_too_long_product_code() {
        let args = CreateRailwayModelArgs {
            product_code: "X".repeat(21),
            ..valid_create_railway_model()
        };
        let report = args.validate().unwrap_err();
        let paths: Vec<_> = report
            .into_inner()
            .into_iter()
            .map(|(p, _)| p.to_string())
            .collect();
        assert!(paths.iter().any(|p| p == "product_code"), "{paths:?}");
    }

    #[test]
    fn it_should_fail_with_an_empty_description() {
        let args = CreateRailwayModelArgs {
            description: LocalizedText::default(),
            ..valid_create_railway_model()
        };
        assert!(args.validate().is_err());
    }

    #[test]
    fn it_should_fail_with_an_invalid_power_method() {
        let args = CreateRailwayModelArgs {
            power_method: "STEAM".to_string(),
            ..valid_create_railway_model()
        };
        let report = args.validate().unwrap_err();
        let errors: Vec<_> = report.into_inner();
        assert!(
            errors.iter().any(|(p, e)| p.to_string() == "power_method"
                && e.to_string().contains("error_invalid_power_method")),
            "{errors:?}"
        );
    }

    #[test]
    fn it_should_fail_with_an_invalid_scale() {
        let args = CreateRailwayModelArgs {
            scale: "HO".to_string(), // correct is "H0" (zero, not letter O)
            ..valid_create_railway_model()
        };
        let report = args.validate().unwrap_err();
        let errors: Vec<_> = report.into_inner();
        assert!(
            errors
                .iter()
                .any(|(p, e)| p.to_string() == "scale"
                    && e.to_string().contains("error_invalid_scale")),
            "{errors:?}"
        );
    }

    #[test]
    fn it_should_fail_with_an_invalid_category() {
        let args = CreateRailwayModelArgs {
            category: "TRAINS".to_string(),
            ..valid_create_railway_model()
        };
        let report = args.validate().unwrap_err();
        let errors: Vec<_> = report.into_inner();
        assert!(
            errors.iter().any(|(p, e)| p.to_string() == "category"
                && e.to_string().contains("error_invalid_category")),
            "{errors:?}"
        );
    }

    #[test]
    fn it_should_fail_with_an_invalid_availability_status() {
        let args = CreateRailwayModelArgs {
            availability_status: Some("SOLD_OUT".to_string()),
            ..valid_create_railway_model()
        };
        let report = args.validate().unwrap_err();
        let errors: Vec<_> = report.into_inner();
        assert!(
            errors
                .iter()
                .any(|(p, e)| p.to_string() == "availability_status"
                    && e.to_string().contains("error_invalid_availability_status")),
            "{errors:?}"
        );
    }

    #[test]
    fn it_should_fail_with_no_rolling_stocks() {
        let args = CreateRailwayModelArgs {
            rolling_stocks: vec![],
            ..valid_create_railway_model()
        };
        let report = args.validate().unwrap_err();
        let paths: Vec<_> = report
            .into_inner()
            .into_iter()
            .map(|(p, _)| p.to_string())
            .collect();
        assert!(paths.iter().any(|p| p == "rolling_stocks"), "{paths:?}");
    }

    // --- SimplifiedRailwayModelArgs ---

    fn valid_simplified_model() -> SimplifiedRailwayModelArgs {
        SimplifiedRailwayModelArgs {
            manufacturer_id: "trn:manufacturer:acme".to_string(),
            product_code: "60100".to_string(),
            description: LocalizedText::in_language(Language::English, "Steam locomotive"),
            category: "LOCOMOTIVES".to_string(),
            scale: "H0".to_string(),
            epoch: "IV".to_string(),
            power_method: "DC".to_string(),
            rolling_stocks: vec![],
            details: LocalizedText::default(),
            delivery_date: None,
            availability_status: None,
        }
    }

    #[test]
    fn it_should_accept_a_valid_simplified_model() {
        assert!(valid_simplified_model().validate().is_ok());
    }

    #[test]
    fn it_should_reject_a_simplified_model_with_an_invalid_scale() {
        let args = SimplifiedRailwayModelArgs {
            scale: "HO".to_string(),
            ..valid_simplified_model()
        };
        let report = args.validate().unwrap_err();
        let errors: Vec<_> = report.into_inner();
        assert!(
            errors
                .iter()
                .any(|(p, e)| p.to_string() == "scale"
                    && e.to_string().contains("error_invalid_scale")),
            "{errors:?}"
        );
    }

    #[test]
    fn it_should_reject_a_simplified_model_with_an_invalid_power_method() {
        let args = SimplifiedRailwayModelArgs {
            power_method: "DIESEL".to_string(),
            ..valid_simplified_model()
        };
        let report = args.validate().unwrap_err();
        let errors: Vec<_> = report.into_inner();
        assert!(
            errors.iter().any(|(p, e)| p.to_string() == "power_method"
                && e.to_string().contains("error_invalid_power_method")),
            "{errors:?}"
        );
    }

    #[test]
    fn it_should_map_booleans_and_optionals_of_specifications() {
        let args = UpdateRollingStockSpecificationsArgs {
            railway_model_id: RailwayModelId::try_from("trn:railway-model:acme:rm-1")
                .expect("valid railway model id"),
            rolling_stock_id: RollingStockId::try_from(
                "trn:rolling-stock:3302b9a7-252c-4b41-8de2-eb71efb1888e",
            )
            .expect("valid rolling stock id"),
            specifications: RollingStockSpecificationsArgs {
                road_number: Some("001".to_string()),
                depot: None,
                flywheel_fitted: Some(true),
                body_shell: None,
                chassis: None,
                interior_lights: None,
                lights: None,
                sprung_buffers: Some(false),
                dcc_interface: None,
                control: None,
                coupling_socket: None,
                close_couplers: Some(true),
                digital_shunting: Some(false),
                is_dummy: Some(false),
                minimum_radius: Some(360.0),
            },
        };

        let input =
            UpdateRollingStockSpecificationsInput::try_from(args).expect("conversion should work");

        assert_eq!(input.spec.road_number.as_deref(), Some("001"));
        assert_eq!(input.spec.flywheel_fitted, Some(FeatureFlag::Yes));
        assert_eq!(input.spec.sprung_buffers, Some(FeatureFlag::No));
        assert_eq!(input.spec.close_couplers, Some(FeatureFlag::Yes));
        assert_eq!(input.spec.digital_shunting, Some(FeatureFlag::No));
        assert_eq!(input.spec.is_dummy, Some(false));
        assert_eq!(
            input.spec.minimum_radius,
            Some(Radius::from_millimeters(Decimal::from(360)).expect("valid radius"))
        );
    }

    #[test]
    fn it_should_reject_an_invalid_coupling_socket() {
        let args = UpdateRollingStockSpecificationsArgs {
            railway_model_id: RailwayModelId::try_from("trn:railway-model:acme:rm-1")
                .expect("valid railway model id"),
            rolling_stock_id: RollingStockId::try_from(
                "trn:rolling-stock:3302b9a7-252c-4b41-8de2-eb71efb1888e",
            )
            .expect("valid rolling stock id"),
            specifications: RollingStockSpecificationsArgs {
                road_number: None,
                depot: None,
                flywheel_fitted: None,
                body_shell: None,
                chassis: None,
                interior_lights: None,
                lights: None,
                sprung_buffers: None,
                dcc_interface: None,
                control: None,
                coupling_socket: Some("INVALID_SOCKET".to_string()),
                close_couplers: None,
                digital_shunting: None,
                is_dummy: None,
                minimum_radius: None,
            },
        };

        let err = match UpdateRollingStockSpecificationsInput::try_from(args) {
            Ok(_) => panic!("invalid coupling_socket should fail conversion"),
            Err(err) => err,
        };

        assert!(
            err.to_string().contains("coupling_socket"),
            "unexpected error: {err}"
        );
    }

    #[test]
    fn it_should_reject_a_negative_minimum_radius() {
        let args = UpdateRollingStockSpecificationsArgs {
            railway_model_id: RailwayModelId::try_from("trn:railway-model:acme:rm-1")
                .expect("valid railway model id"),
            rolling_stock_id: RollingStockId::default(),
            specifications: RollingStockSpecificationsArgs {
                road_number: None,
                depot: None,
                flywheel_fitted: None,
                body_shell: None,
                chassis: None,
                interior_lights: None,
                lights: None,
                sprung_buffers: None,
                dcc_interface: None,
                control: None,
                coupling_socket: None,
                close_couplers: None,
                digital_shunting: None,
                is_dummy: None,
                minimum_radius: Some(-1.0),
            },
        };

        assert!(args.validate().is_err());
        assert!(UpdateRollingStockSpecificationsInput::try_from(args).is_err());
    }
}
