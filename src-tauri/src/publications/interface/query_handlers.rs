use crate::core::domain::Language;
use crate::core::infrastructure::error::CommandError;
use crate::publications::application::{GetMagazineSeriesQuery, GetPublicationsQuery};
use crate::publications::domain::{MagazineSeriesView, PublicationView};
use crate::state::AppState;
use tracing::info;

pub async fn get_publications_inner(
    state: &AppState,
    lang: Language,
) -> Result<Vec<PublicationView>, CommandError> {
    info!("get_publications");
    let mut session = state.read_session().await?;
    Ok(GetPublicationsQuery::execute(&mut session, lang).await?)
}

/// Return all the books and magazine issues, with their description in a language.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_publications(
    state: tauri::State<'_, AppState>,
    lang: Language,
) -> Result<Vec<PublicationView>, CommandError> {
    get_publications_inner(&state, lang).await
}

pub async fn get_magazine_series_inner(
    state: &AppState,
) -> Result<Vec<MagazineSeriesView>, CommandError> {
    info!("get_magazine_series");
    let mut session = state.read_session().await?;
    Ok(GetMagazineSeriesQuery::execute(&mut session).await?)
}

/// Return the magazines with the numbers missing between their issues.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_magazine_series(
    state: tauri::State<'_, AppState>,
) -> Result<Vec<MagazineSeriesView>, CommandError> {
    get_magazine_series_inner(&state).await
}
