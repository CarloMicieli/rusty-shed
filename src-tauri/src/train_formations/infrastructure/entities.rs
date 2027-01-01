use crate::catalog::domain::railway_company::RailwayCompanyId;
use crate::catalog::domain::scale::Scale;
use crate::prototypes::domain::classification::{RollingStockCategory, ServiceLevel};
use crate::prototypes::domain::livery::LiveryId;
use crate::prototypes::domain::prototype::PrototypeId;
use crate::train_formations::domain::formation::matching::MatchRule;
use crate::train_formations::domain::formation::place_details::PlaceDetails;
use crate::train_formations::domain::formation::train_route::TrainRoute;
use crate::train_formations::domain::formation::wagon_load::WagonLoad;
use sqlx::FromRow;

/// Row representation for `train_formations`.
#[derive(Debug, Clone, FromRow)]
pub struct TrainFormationRow {
    pub id: String,
    pub name: String,
    pub category_id: Option<String>,
    pub start_year: Option<i32>,
    pub end_year: Option<i32>,
    pub epoch: Option<String>,
    pub notes: Option<String>,
    #[sqlx(flatten)]
    pub route: TrainRoute,
    pub created_at: String,
    pub updated_at: String,
    pub version: i64,
}

/// Row representation for `formation_elements`.
#[derive(Debug, Clone, FromRow)]
pub struct FormationElementRow {
    pub id: String,
    pub formation_id: String,
    pub prototype_id: String,
    pub owned_rolling_stock_id: Option<String>,
    pub snapshot_series_code: Option<String>,
    pub snapshot_company_name: Option<String>,
    pub position_order: i32,
    pub traction_override: i32,
    pub match_rule: MatchRule,
    #[sqlx(flatten)]
    pub details: PlaceDetails,
    pub created_at: String,
    pub updated_at: String,
}

/// Row representation for `formation_categories`.
#[derive(Debug, Clone, FromRow)]
pub struct FormationCategoryRow {
    pub id: String,
    pub name: String,
    pub is_custom: i64,
}

/// Extended element row that joins the assigned vehicle.
#[derive(Debug, Clone, FromRow)]
pub struct FormationElementDetailRow {
    // element columns
    pub id: String,
    pub formation_id: String,
    pub prototype_id: String,
    pub owned_rolling_stock_id: Option<String>,
    pub snapshot_series_code: Option<String>,
    pub snapshot_company_name: Option<String>,
    pub position_order: i32,
    pub traction_override: i32,
    pub match_rule: MatchRule,
    #[sqlx(flatten)]
    pub details: PlaceDetails,
    pub livery: Option<String>,

    // the scale and the length of the assigned vehicle
    pub model_scale: Option<Scale>,
    pub length_inches: Option<f64>,
    pub length_millimeters: Option<f64>,

    // the article of the assigned vehicle, whether the user still has it or not
    pub model_manufacturer: Option<String>,
    pub model_product_code: Option<String>,

    // assigned vehicle columns; all NULL when the user doesn't have it any more
    pub assigned_collection_item_id: Option<String>,
    pub assigned_railway_model_id: Option<String>,
    pub assigned_series_code: Option<String>,
    pub assigned_road_number: Option<String>,
    pub assigned_livery_id: Option<LiveryId>,
    pub assigned_livery: Option<String>,
    pub assigned_epoch: Option<String>,
}

/// Row representation for `formation_element_loads`.
#[derive(Debug, Clone, FromRow)]
pub struct WagonLoadRow {
    pub element_id: String,
    #[sqlx(flatten)]
    pub load: WagonLoad,
}

/// A vehicle the user has at home, with what is compared with a slot.
#[derive(Debug, Clone, FromRow)]
pub struct OwnedVehicleRow {
    pub id: String,
    pub prototype_id: PrototypeId,
    pub railway_company_id: RailwayCompanyId,
    pub railway_company_name: String,
    pub category: RollingStockCategory,
    pub series_code: String,
    pub variant_code: Option<String>,
    pub series_label: Option<String>,
    pub family_code: Option<String>,
    pub is_custom: bool,
    pub rolling_stock_type: Option<String>,
    pub service_level: Option<ServiceLevel>,
    pub livery_id: Option<LiveryId>,
    pub livery: Option<String>,
    pub road_number: Option<String>,
}

/// Summary row for the formation list page.
#[derive(Debug, Clone, FromRow)]
pub struct TrainFormationSummaryRow {
    pub id: String,
    pub name: String,
    pub category_id: Option<String>,
    pub category_name: Option<String>,
    pub category_is_custom: Option<bool>,
    pub start_year: Option<i32>,
    pub end_year: Option<i32>,
    pub epoch: Option<String>,
    #[sqlx(flatten)]
    pub route: TrainRoute,
    pub element_count: i64,
    pub owned_count: i64,
    pub version: i64,
    /// Aggregated traction flag (1 = has traction, 0 = none). Computed via SQL SUM/CASE.
    pub has_traction: i64,
}
