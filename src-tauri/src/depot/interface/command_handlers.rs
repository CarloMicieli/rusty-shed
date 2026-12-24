use crate::core::domain::Language;
use crate::core::infrastructure::error::CommandError;
use crate::depot::application::{DepotView, GetDepot};
use crate::state::AppState;
use tracing::info;

/// Retrieve the depot view in a read-only session.
pub async fn get_depot_inner(state: &AppState, lang: Language) -> Result<DepotView, CommandError> {
    info!("Fetching depot view");

    let mut session = state.read_session().await?;

    Ok(GetDepot::execute(&mut session, lang).await?)
}

/// Tauri command to retrieve the depot: the vehicles the user has at home.
///
/// Parameters:
/// * `state`: Tauri-managed application state which provides a database pool.
/// * `lang`: the language of descriptions, liveries and series.
///
/// Returns:
/// - `Ok(DepotView)` when retrieval succeeds.
/// - `Err(CommandError)` when the use-case returns an error.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_depot(
    state: tauri::State<'_, AppState>,
    lang: Language,
) -> Result<DepotView, CommandError> {
    get_depot_inner(&state, lang).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app_uow::testing::{MockAppUow, OneShotFactory};
    use crate::core::domain::domain_error::DomainError;
    use crate::depot::application::MockDepotReader;
    use mockall::predicate::eq;
    use sqlx::SqlitePool;
    use std::sync::Arc;

    async fn state_with_reader(reader: MockDepotReader) -> AppState {
        let pool = SqlitePool::connect("sqlite::memory:")
            .await
            .expect("in-memory sqlite should connect");
        let uow = MockAppUow::new().with_depot(reader);
        AppState::new_with_factory(pool, Arc::new(OneShotFactory::new(uow)))
    }

    #[tokio::test]
    async fn get_depot_inner_queries_in_the_given_language() {
        let mut reader = MockDepotReader::new();
        reader
            .expect_find_rolling_stocks()
            .with(eq(Language::Italian))
            .once()
            .returning(|_| Ok(vec![]));

        let result = get_depot_inner(&state_with_reader(reader).await, Language::Italian).await;

        assert!(result.is_ok(), "{result:?}");
    }

    #[tokio::test]
    async fn get_depot_inner_maps_domain_infrastructure_error() {
        let mut reader = MockDepotReader::new();
        reader.expect_find_rolling_stocks().once().returning(|_| {
            Err(DomainError::infrastructure(
                "depot query failed".to_string(),
            ))
        });

        let result = get_depot_inner(&state_with_reader(reader).await, Language::English).await;

        assert!(
            matches!(result, Err(CommandError::DatabaseError { message: ref msg, .. }) if msg.contains("depot query failed")),
            "{result:?}"
        );
    }
}
