use crate::core::infrastructure::error::CommandError;
use crate::publications::application::{GetMagazineSeriesQuery, GetPublicationsQuery};
use crate::publications::domain::{MagazineSeriesView, PublicationView};
use crate::state::AppState;
use tracing::info;

pub async fn get_publications_inner(
    state: &AppState,
) -> Result<Vec<PublicationView>, CommandError> {
    info!("get_publications");
    let mut unit_of_work = state.unit_of_work().await?;
    Ok(GetPublicationsQuery::execute(&mut unit_of_work).await?)
}

/// Return all the books and magazine issues.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_publications(
    state: tauri::State<'_, AppState>,
) -> Result<Vec<PublicationView>, CommandError> {
    get_publications_inner(&state).await
}

pub async fn get_magazine_series_inner(
    state: &AppState,
) -> Result<Vec<MagazineSeriesView>, CommandError> {
    info!("get_magazine_series");
    let mut unit_of_work = state.unit_of_work().await?;
    Ok(GetMagazineSeriesQuery::execute(&mut unit_of_work).await?)
}

/// Return the magazines with the numbers missing between their issues.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_magazine_series(
    state: tauri::State<'_, AppState>,
) -> Result<Vec<MagazineSeriesView>, CommandError> {
    get_magazine_series_inner(&state).await
}
