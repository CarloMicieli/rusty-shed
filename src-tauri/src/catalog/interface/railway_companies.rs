use crate::catalog::application::GetRailwayCompanies;
use crate::catalog::domain::railway_company::RailwayCompany;
use crate::core::infrastructure::error::CommandError;
use crate::state::AppState;
use tracing::info;

/// Retrieve all railway companies from the database.
pub async fn get_railway_companies_inner(
    state: &AppState,
) -> Result<Vec<RailwayCompany>, CommandError> {
    info!("Fetching all railway companies from the database.");
    let mut session = state.read_session().await?;
    let railway_companies = GetRailwayCompanies::execute(&mut session).await?;
    Ok(railway_companies)
}

/// Tauri command to retrieve all railway companies.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_railway_companies(
    state: tauri::State<'_, AppState>,
) -> Result<Vec<RailwayCompany>, CommandError> {
    get_railway_companies_inner(&state).await
}
