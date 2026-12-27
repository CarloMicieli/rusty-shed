use crate::catalog::domain::railway_company::RailwayCompanyId;
use crate::core::domain::{Language, LocalizedText};
use crate::core::infrastructure::error::CommandError;
use crate::prototypes::application::{CreateLivery, DeleteLivery, GetLiveries, UpdateLivery};
use crate::prototypes::domain::livery::{LiveryId, LiveryUowExt, LiveryView};
use crate::state::AppState;
use tracing::info;

/// Lists every livery, with the names in the given language.
pub async fn get_liveries_inner(
    state: &AppState,
    lang: Language,
) -> Result<Vec<LiveryView>, CommandError> {
    info!("Fetching the liveries");
    let mut session = state.read_session().await?;
    let liveries = GetLiveries::execute(&mut session, lang).await?;
    Ok(liveries)
}

/// Adds a livery to a railway company.
pub async fn create_livery_inner(
    state: &AppState,
    railway_company_id: RailwayCompanyId,
    names: LocalizedText,
    lang: Language,
) -> Result<LiveryView, CommandError> {
    info!("Creating a livery of {railway_company_id}");
    let mut uow = state.unit_of_work().await?;
    let id = CreateLivery::execute(&mut uow, &railway_company_id, names).await?;
    let livery = view(&mut uow, &id, lang).await?;
    uow.commit().await?;
    Ok(livery)
}

/// Changes the names of a livery.
pub async fn update_livery_inner(
    state: &AppState,
    id: LiveryId,
    names: LocalizedText,
    lang: Language,
) -> Result<LiveryView, CommandError> {
    info!("Updating the livery {id}");
    let mut uow = state.unit_of_work().await?;
    UpdateLivery::execute(&mut uow, &id, names).await?;
    let livery = view(&mut uow, &id, lang).await?;
    uow.commit().await?;
    Ok(livery)
}

/// Deletes a livery of the user that no rolling stock has.
pub async fn delete_livery_inner(state: &AppState, id: LiveryId) -> Result<(), CommandError> {
    info!("Deleting the livery {id}");
    let mut uow = state.unit_of_work().await?;
    DeleteLivery::execute(&mut uow, &id).await?;
    uow.commit().await?;
    Ok(())
}

async fn view<U: LiveryUowExt>(
    uow: &mut U,
    id: &LiveryId,
    lang: Language,
) -> Result<LiveryView, CommandError> {
    uow.livery_repository()
        .find_view_by_id(id, lang)
        .await?
        .ok_or_else(|| CommandError::not_found(id.to_string()))
}

/// Tauri command to list every livery.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_liveries(
    state: tauri::State<'_, AppState>,
    lang: Language,
) -> Result<Vec<LiveryView>, CommandError> {
    get_liveries_inner(&state, lang).await
}

/// Tauri command to add a livery to a railway company.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn create_livery(
    state: tauri::State<'_, AppState>,
    railway_company_id: RailwayCompanyId,
    names: LocalizedText,
    lang: Language,
) -> Result<LiveryView, CommandError> {
    create_livery_inner(&state, railway_company_id, names, lang).await
}

/// Tauri command to change the names of a livery.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn update_livery(
    state: tauri::State<'_, AppState>,
    id: LiveryId,
    names: LocalizedText,
    lang: Language,
) -> Result<LiveryView, CommandError> {
    update_livery_inner(&state, id, names, lang).await
}

/// Tauri command to delete a livery.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn delete_livery(
    state: tauri::State<'_, AppState>,
    id: LiveryId,
) -> Result<(), CommandError> {
    delete_livery_inner(&state, id).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;
    use sqlx::SqlitePool;

    fn id(value: &str) -> LiveryId {
        LiveryId::try_from(value).expect("valid id")
    }

    /// How many models the text finds, in any language
    async fn found(pool: &SqlitePool, query: &str) -> i64 {
        sqlx::query_scalar(
            "SELECT COUNT(DISTINCT railway_model_id) FROM railway_model_search_idx
             WHERE railway_model_search_idx MATCH ?1",
        )
        .bind(query)
        .fetch_one(pool)
        .await
        .expect("should search")
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_railway_model.sql")
    )]
    async fn it_should_reach_the_models_in_every_language_on_livery_rename(pool: SqlitePool) {
        let state = AppState::for_test(pool.clone());
        let names = LocalizedText {
            it: Some("Verde vagone".to_string()),
            en: Some("Carriage green".to_string()),
            de: Some("Wagengrün".to_string()),
            fr: None,
        };
        let livery = update_livery_inner(
            &state,
            id("trn:livery:fs-grigio-nebbia-blu-orientale"),
            names,
            Language::French,
        )
        .await
        .expect("should rename");

        assert_eq!(livery.name, "Carriage green", "falls back to English");
        assert_eq!(livery.usage_count, 1);
        for query in ["vagone", "carriage", "wagengrün", "tartaruga"] {
            assert_eq!(found(&pool, query).await, 1, "{query}");
        }
        assert_eq!(found(&pool, "nebbia").await, 0);
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_railway_model.sql")
    )]
    async fn it_should_not_delete_liveries_in_use_or_seeded(pool: SqlitePool) {
        let used = id("trn:livery:fs-grigio-nebbia-blu-orientale");
        let state = AppState::for_test(pool.clone());
        let created = create_livery_inner(
            &state,
            "trn:railway-company:fs".try_into().expect("valid id"),
            LocalizedText::in_language(Language::Italian, "Isabella"),
            Language::Italian,
        )
        .await
        .expect("should create");
        delete_livery_inner(&state, created.id)
            .await
            .expect("unused and custom");

        let refused = |result| matches!(result, Err(CommandError::BusinessRule { .. }));
        assert!(
            refused(delete_livery_inner(&state, used.clone()).await),
            "seeded"
        );
        sqlx::query("UPDATE liveries SET is_custom = 1")
            .execute(&pool)
            .await
            .expect("should update");
        assert!(refused(delete_livery_inner(&state, used).await), "in use");
        assert_eq!(
            get_liveries_inner(&state, Language::Italian)
                .await
                .expect("should list")
                .len(),
            1
        );
    }
}
