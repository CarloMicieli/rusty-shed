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

    // the article of the assigned vehicle, whether the user still has it or not
    pub model_manufacturer: Option<String>,
    pub model_product_code: Option<String>,

    // assigned vehicle columns; all NULL when the user doesn't have it any more
    pub assigned_collection_item_id: Option<String>,
    pub assigned_railway_model_id: Option<String>,
    pub assigned_series_code: Option<String>,
    pub assigned_road_number: Option<String>,
    pub assigned_livery: Option<String>,
}

/// Summary row for the formation list page.
#[derive(Debug, Clone, FromRow)]
pub struct TrainFormationSummaryRow {
    pub id: String,
    pub name: String,
    pub category_id: Option<String>,
    pub category_name: Option<String>,
    pub start_year: Option<i32>,
    pub end_year: Option<i32>,
    pub epoch: Option<String>,
    pub element_count: i64,
    pub owned_count: i64,
    pub version: i64,
    /// Aggregated traction flag (1 = has traction, 0 = none). Computed via SQL SUM/CASE.
    pub has_traction: i64,
}
