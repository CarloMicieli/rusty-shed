use crate::core::domain::domain_error::DomainError;
use crate::search::infrastructure::rebuild_search_index;
use sqlx::SqliteConnection;

/// Rebuilds the search index of the models returned by a query with one parameter.
///
/// The texts of a prototype and of a livery are part of the index of every model with them.
pub(super) async fn reindex_models(
    query: &'static str,
    parameter: &str,
    executor: &mut SqliteConnection,
) -> Result<(), DomainError> {
    let model_ids: Vec<String> = sqlx::query_scalar(query)
        .bind(parameter)
        .fetch_all(&mut *executor)
        .await?;
    for model_id in model_ids {
        rebuild_search_index(&model_id, executor).await?;
    }
    Ok(())
}
