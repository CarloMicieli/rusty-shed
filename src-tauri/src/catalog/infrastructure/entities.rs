use crate::catalog::domain::manufacturer::{ManufacturerId, ManufacturerStatus};
use crate::catalog::domain::railway_company::{RailwayCompanyId, RailwayStatus};
use crate::catalog::domain::railway_model::{
    AvailabilityStatus, BodyShellType, Category, ChassisType, Control, DccInterface, DeliveryDate,
    Epoch, PowerMethod, ProductCode, RailwayModelId, RollingStockId,
};
use crate::catalog::domain::scale::Scale;
use crate::prototypes::domain::classification::{RollingStockCategory, ServiceLevel};
use crate::prototypes::domain::livery::LiveryId;
use crate::prototypes::domain::prototype::PrototypeId;
use chrono::{NaiveDate, NaiveDateTime};

/// Row mapping for the `manufacturers` table.
///
/// Represents a single row returned from queries against the `manufacturers`
/// table. Field names correspond to the table columns.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ManufacturerRow {
    /// Primary identifier for the manufacturer (e.g. UUID or database ID).
    pub id: ManufacturerId,

    /// Human-friendly name of the manufacturer.
    pub name: String,

    /// Optional registered (legal) company name, when different from `name`.
    pub registered_company_name: Option<String>,

    /// Status of the manufacturer (for example: "active", "inactive").
    pub status: ManufacturerStatus,

    /// Optional ISO 3166-1 alpha-2 country code for the manufacturer's country.
    pub country_code: Option<String>,

    /// Optional website URL (stored as TEXT in the DB).
    pub website_url: Option<String>,

    /// Timestamp when the row was created.
    pub created_at: NaiveDateTime,

    /// Timestamp when the row was last updated.
    pub updated_at: NaiveDateTime,

    /// Row version for optimistic concurrency control.
    pub version: i64,

    /// Whether this manufacturer is system-seeded (protected from deletion/rename).
    pub is_system_seeded: i64,

    /// Whether the user chose this manufacturer as a favourite.
    pub is_favourite: bool,
}

/// Row mapping for the `railway_companies` table.
///
/// Represents a single row returned from queries against the `railway_companies`
/// table. Field names correspond to the table columns.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct RailwayCompanyRow {
    /// Primary identifier for the railway company.
    pub id: RailwayCompanyId,

    /// Human-friendly name of the railway company.
    pub name: String,

    /// Optional registered (legal) company name, when different from `name`.
    pub registered_company_name: Option<String>,

    /// Optional ISO 3166-1 alpha-2 country code for the company's country.
    pub country_code: Option<String>,

    /// Optional status field (kept as a string in the DB).
    pub status: Option<RailwayStatus>,

    /// Date when the railway began operation (YYYY-MM-DD string).
    pub operating_since: Option<NaiveDate>,

    /// Date when the railway ended operation (YYYY-MM-DD string).
    pub operating_until: Option<NaiveDate>,

    /// Timestamp when the row was created.
    pub created_at: NaiveDateTime,

    /// Timestamp when the row was last updated.
    pub updated_at: NaiveDateTime,
    /// Row version for optimistic concurrency control.
    pub version: i64,

    /// Whether the user chose this railway company as a favourite.
    pub is_favourite: bool,

    /// Whether the user added this railway company.
    pub is_custom: bool,

    /// How many prototypes and liveries it has.
    pub usage_count: i64,
}

/// Row mapping for railway model queries with language-resolved text.
///
/// Returned by COALESCE double-LEFT-JOIN queries that resolve description/details
/// to the requested language with EN fallback.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct RailwayModelRow {
    /// Primary identifier for the railway model.
    pub id: RailwayModelId,

    /// Foreign key to the manufacturer.
    pub manufacturer_id: ManufacturerId,

    /// Denormalized manufacturer display name.
    pub manufacturer_name: String,

    /// Product code assigned by manufacturer (SKU or catalogue code).
    pub product_code: ProductCode,

    /// The language of the description; `None` without a description.
    pub description_lang: Option<String>,

    /// The language of the details; `None` without details.
    pub details_lang: Option<String>,

    /// Short textual description of the model in the resolved language.
    /// `None` if both requested and EN translations are absent.
    pub description: Option<String>,

    /// Extended details or notes about the model in the resolved language.
    pub details: Option<String>,

    /// Power method of the model (e.g., electric, steam, diesel).
    pub power_method: PowerMethod,

    /// Model scale (e.g., H0, N).
    pub scale: Scale,

    /// Historical epoch the model represents.
    pub epoch: Epoch,

    /// Category of the model (e.g., locomotive, passenger, freight).
    pub category: Category,

    /// Expected or actual delivery date, when available.
    pub delivery_date: Option<DeliveryDate>,

    /// Availability status (preorder, discontinued, etc.), optional.
    pub availability_status: Option<AvailabilityStatus>,

    /// Length of the whole set in millimeters, when it was recorded.
    pub total_length_mm: Option<f64>,

    /// Timestamp when the row was created.
    pub created_at: NaiveDateTime,

    /// Timestamp when the row was last updated.
    pub updated_at: NaiveDateTime,
    /// Row version for optimistic concurrency control.
    pub version: i64,
}

/// A rolling stock together with its prototype and the texts of the view `rolling_stock_details`.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct RollingStockRow {
    pub id: RollingStockId,
    pub railway_model_id: RailwayModelId,

    // ── Prototype ──────────────────────────────────────────────────────────
    pub prototype_id: PrototypeId,
    pub category: RollingStockCategory,
    pub railway_company_id: RailwayCompanyId,
    pub railway_company_name: String,
    /// ISO 3166-1 alpha-2 code.
    pub railway_company_country_code: Option<String>,
    pub series_code: String,
    pub prototype_type: Option<String>,
    pub prototype_service_level: Option<ServiceLevel>,

    // ── What differs from the prototype ────────────────────────────────────
    pub type_override: Option<String>,
    pub service_level_override: Option<ServiceLevel>,
    pub own_friendly_name: Option<String>,

    // ── Texts to show, in the language of the query ────────────────────────
    pub series: Option<String>,
    pub friendly_name: Option<String>,
    pub livery: Option<String>,

    // ── The model ──────────────────────────────────────────────────────────
    pub livery_id: Option<LiveryId>,
    pub road_number: Option<String>,
    pub depot: Option<String>,
    pub length_inches: Option<f64>,
    pub length_millimeters: Option<f64>,
    pub technical_minimum_radius_mm: Option<f64>,
    pub technical_coupling_socket: Option<String>,
    pub technical_coupling_close_couplers: Option<String>,
    pub technical_coupling_digital_shunting: Option<String>,
    pub technical_flywheel_fitted: Option<String>,
    pub technical_body_shell: Option<BodyShellType>,
    pub technical_chassis: Option<ChassisType>,
    pub technical_interior_lights: Option<String>,
    pub technical_lights: Option<String>,
    pub technical_sprung_buffers: Option<String>,
    pub dcc_interface: Option<DccInterface>,
    pub control: Option<Control>,
    pub is_dummy: bool,
}
