use crate::catalog::application::{
    CreatePrototype, DeletePrototype, GetPrototypes, PrototypeInput, UpdatePrototype,
};
use crate::catalog::domain::prototype::{
    PrototypeId, PrototypeTexts, PrototypeUowExt, PrototypeView,
};
use crate::catalog::domain::railway_company::RailwayCompanyId;
use crate::catalog::domain::railway_model::{RollingStockCategory, ServiceLevel};
use crate::core::domain::Language;
use crate::core::infrastructure::error::CommandError;
use crate::state::AppState;
use garde::Validate;
use serde::Deserialize;
use tracing::info;

/// The data of a prototype, to create or to replace one.
#[derive(Debug, Clone, Deserialize, specta::Type, Validate)]
#[garde(allow_unvalidated)]
#[serde(rename_all = "camelCase")]
pub struct PrototypeArgs {
    pub railway_company_id: RailwayCompanyId,
    pub category: RollingStockCategory,
    /// The class, such as `E.646`.
    #[garde(length(min = 1, max = 50))]
    pub series_code: String,
    /// The code of the sub-series; when missing, it comes from its name.
    #[garde(inner(length(max = 50)))]
    pub variant_code: Option<String>,
    /// The type within the category, such as `ELECTRIC_LOCOMOTIVE`.
    pub rolling_stock_type: Option<String>,
    pub service_level: Option<ServiceLevel>,
    /// Number of vehicles of a multiple unit.
    #[garde(inner(range(min = 1, max = 100)))]
    pub elements_count: Option<i64>,
    pub is_permanently_coupled: Option<bool>,
    pub is_motorized: bool,
    pub default_is_dummy: bool,
    pub texts: PrototypeTexts,
}

impl From<PrototypeArgs> for PrototypeInput {
    fn from(args: PrototypeArgs) -> Self {
        Self {
            railway_company_id: args.railway_company_id,
            category: args.category,
            series_code: args.series_code,
            variant_code: args.variant_code,
            rolling_stock_type: args.rolling_stock_type,
            service_level: args.service_level,
            elements_count: args.elements_count,
            is_permanently_coupled: args.is_permanently_coupled,
            is_motorized: args.is_motorized,
            default_is_dummy: args.default_is_dummy,
            texts: args.texts,
        }
    }
}

/// Lists every prototype, with the texts in the given language.
pub async fn get_prototypes_inner(
    state: &AppState,
    lang: Language,
) -> Result<Vec<PrototypeView>, CommandError> {
    info!("Fetching the prototypes");
    let mut session = state.read_session().await?;
    let prototypes = GetPrototypes::execute(&mut session, lang).await?;
    Ok(prototypes)
}

/// Adds a prototype of the user.
pub async fn create_prototype_inner(
    state: &AppState,
    args: PrototypeArgs,
    lang: Language,
) -> Result<PrototypeView, CommandError> {
    info!("Creating the prototype {}", args.series_code);
    args.validate().map_err(CommandError::from)?;
    let mut uow = state.unit_of_work().await?;
    let id = CreatePrototype::execute(&mut uow, args.into()).await?;
    let prototype = view(&mut uow, &id, lang).await?;
    uow.commit().await?;
    Ok(prototype)
}

/// Replaces the data of a prototype.
pub async fn update_prototype_inner(
    state: &AppState,
    id: PrototypeId,
    args: PrototypeArgs,
    lang: Language,
) -> Result<PrototypeView, CommandError> {
    info!("Updating the prototype {id}");
    args.validate().map_err(CommandError::from)?;
    let mut uow = state.unit_of_work().await?;
    UpdatePrototype::execute(&mut uow, &id, args.into()).await?;
    let prototype = view(&mut uow, &id, lang).await?;
    uow.commit().await?;
    Ok(prototype)
}

/// Deletes a prototype of the user that nothing refers to.
pub async fn delete_prototype_inner(state: &AppState, id: PrototypeId) -> Result<(), CommandError> {
    info!("Deleting the prototype {id}");
    let mut uow = state.unit_of_work().await?;
    DeletePrototype::execute(&mut uow, &id).await?;
    uow.commit().await?;
    Ok(())
}

async fn view<U: PrototypeUowExt>(
    uow: &mut U,
    id: &PrototypeId,
    lang: Language,
) -> Result<PrototypeView, CommandError> {
    uow.prototype_repository()
        .find_view_by_id(id, lang)
        .await?
        .ok_or_else(|| CommandError::not_found(id.to_string()))
}

/// Tauri command to list every prototype.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_prototypes(
    state: tauri::State<'_, AppState>,
    lang: Language,
) -> Result<Vec<PrototypeView>, CommandError> {
    get_prototypes_inner(&state, lang).await
}

/// Tauri command to add a prototype.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn create_prototype(
    state: tauri::State<'_, AppState>,
    args: PrototypeArgs,
    lang: Language,
) -> Result<PrototypeView, CommandError> {
    create_prototype_inner(&state, args, lang).await
}

/// Tauri command to change a prototype.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn update_prototype(
    state: tauri::State<'_, AppState>,
    id: PrototypeId,
    args: PrototypeArgs,
    lang: Language,
) -> Result<PrototypeView, CommandError> {
    update_prototype_inner(&state, id, args, lang).await
}

/// Tauri command to delete a prototype.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn delete_prototype(
    state: tauri::State<'_, AppState>,
    id: PrototypeId,
) -> Result<(), CommandError> {
    delete_prototype_inner(&state, id).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::domain::railway_model::{
        PrototypeDescription, PrototypeSelection, RailwayModelId, RollingStockId,
        RollingStockInput, RollingStockView,
    };
    use crate::catalog::interface::command_handlers::{
        add_rolling_stock_to_model_inner, get_railway_model_by_id_inner,
        update_rolling_stock_prototype_inner,
    };
    use crate::catalog::interface::{AddRollingStockToModelArgs, UpdateRollingStockPrototypeArgs};
    use crate::core::domain::LocalizedText;
    use crate::core::infrastructure::unit_of_work::begin_write;
    use pretty_assertions::assert_eq;
    use sqlx::SqlitePool;
    use std::time::Duration;

    const COACH: &str = "trn:prototype:fs-uic-x-1970";
    const LOCOMOTIVE: &str = "trn:prototype:fs-e444";

    fn id(value: &str) -> PrototypeId {
        PrototypeId::try_from(value).expect("valid id")
    }

    fn model_id() -> RailwayModelId {
        RailwayModelId::try_from("trn:railway-model:acme:60100").expect("valid id")
    }

    fn uic_z() -> PrototypeArgs {
        PrototypeArgs {
            railway_company_id: RailwayCompanyId::try_from("trn:railway-company:fs")
                .expect("valid id"),
            category: RollingStockCategory::PassengerCar,
            series_code: "UIC-Z".to_string(),
            variant_code: None,
            rolling_stock_type: Some("COMPARTMENT_COACH".to_string()),
            service_level: Some(ServiceLevel::First),
            elements_count: None,
            is_permanently_coupled: None,
            is_motorized: false,
            default_is_dummy: false,
            texts: PrototypeTexts::default(),
        }
    }

    async fn rolling_stock(state: &AppState) -> RollingStockView {
        get_railway_model_by_id_inner(state, model_id(), Language::Italian)
            .await
            .expect("query should succeed")
            .expect("model should exist")
            .rolling_stock
            .remove(0)
    }

    fn update(id: RollingStockId, prototype: &str) -> UpdateRollingStockPrototypeArgs {
        UpdateRollingStockPrototypeArgs {
            railway_model_id: model_id(),
            rolling_stock_id: id,
            prototype_id: PrototypeId::try_from(prototype).expect("valid id"),
            livery_id: None,
            rolling_stock_type: None,
            service_level: None,
            friendly_name: None,
        }
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_railway_model.sql")
    )]
    async fn prototypes_are_created_changed_and_deleted(pool: SqlitePool) {
        let state = AppState::for_test(pool);
        let mut created = create_prototype_inner(&state, uic_z(), Language::Italian)
            .await
            .expect("should create");
        assert!(created.is_custom);
        assert_eq!(created.usage_count, 0);
        assert_eq!(created.railway_company_name, "FS");
        let again = create_prototype_inner(&state, uic_z(), Language::Italian).await;
        assert!(matches!(again, Err(CommandError::Conflict { .. })));

        let mut args = uic_z();
        args.texts.friendly_name = LocalizedText::in_language(Language::Italian, "Eurofima");
        created = update_prototype_inner(&state, created.id, args, Language::German)
            .await
            .expect("should update");
        assert_eq!(created.friendly_name.as_deref(), Some("Eurofima"));

        delete_prototype_inner(&state, created.id.clone())
            .await
            .expect("should delete");
        let left = get_prototypes_inner(&state, Language::Italian)
            .await
            .expect("should list");
        assert_eq!(left.len(), 2);
        assert!(left.iter().all(|prototype| prototype.id != created.id));
    }

    /// The journal mode of the application, which a database file keeps.
    async fn use_wal(pool: &SqlitePool) {
        let mode: String = sqlx::query_scalar("PRAGMA journal_mode = WAL")
            .fetch_one(pool)
            .await
            .expect("should change the journal mode");
        assert_eq!(mode, "wal");
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_railway_model.sql")
    )]
    async fn a_command_waits_for_another_writer(pool: SqlitePool) {
        use_wal(&pool).await;
        let state = AppState::for_test(pool.clone());
        let created = create_prototype_inner(&state, uic_z(), Language::Italian)
            .await
            .expect("should create");
        let mut writer = begin_write(&pool).await.expect("should take the lock");
        sqlx::query("UPDATE prototypes SET elements_count = NULL")
            .execute(&mut *writer)
            .await
            .expect("should write");

        let release = async {
            tokio::time::sleep(Duration::from_millis(300)).await;
            writer.commit().await.expect("should commit");
        };
        // Reads the prototype before it writes
        let update = update_prototype_inner(&state, created.id, uic_z(), Language::Italian);
        let (updated, ()) = tokio::join!(update, release);

        updated.expect("should wait for the lock");
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_railway_model.sql")
    )]
    async fn a_query_neither_waits_for_a_writer_nor_misses_its_changes(pool: SqlitePool) {
        use_wal(&pool).await;
        let state = AppState::for_test(pool.clone());
        let count = async || {
            tokio::time::timeout(
                Duration::from_secs(2),
                get_prototypes_inner(&state, Language::Italian),
            )
            .await
            .expect("should not wait")
            .expect("should list")
            .len()
        };
        let before = count().await;

        let mut uow = state.unit_of_work().await.expect("unit of work");
        CreatePrototype::execute(&mut uow, uic_z().into())
            .await
            .expect("should create");
        assert_eq!(count().await, before, "not saved yet");
        uow.commit().await.expect("should commit");

        assert_eq!(count().await, before + 1);
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_railway_model.sql")
    )]
    async fn a_read_session_sees_one_state_and_cannot_write(pool: SqlitePool) {
        use_wal(&pool).await;
        let state = AppState::for_test(pool);
        let mut session = state.read_session().await.expect("session");
        let before = GetPrototypes::execute(&mut session, Language::Italian)
            .await
            .expect("should list");

        create_prototype_inner(&state, uic_z(), Language::Italian)
            .await
            .expect("a session should not block a command");
        let after = GetPrototypes::execute(&mut session, Language::Italian)
            .await
            .expect("should list");
        assert_eq!(after.len(), before.len());

        let mut session = state.read_session().await.expect("session");
        let refused = session.prototype_repository().delete(&id(COACH)).await;
        let error = format!("{:?}", refused.expect_err("should be refused"));
        assert!(error.contains("readonly"), "{error}");
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_railway_model.sql")
    )]
    async fn a_prototype_in_use_or_seeded_cannot_be_deleted(pool: SqlitePool) {
        let state = AppState::for_test(pool.clone());
        let refused = |result| matches!(result, Err(CommandError::BusinessRule { .. }));

        assert!(
            refused(delete_prototype_inner(&state, id(COACH)).await),
            "seeded"
        );
        sqlx::query("UPDATE prototypes SET is_custom = 1")
            .execute(&pool)
            .await
            .expect("should update");
        assert!(
            refused(delete_prototype_inner(&state, id(LOCOMOTIVE)).await),
            "in use"
        );
        delete_prototype_inner(&state, id(COACH))
            .await
            .expect("unused");
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_railway_model.sql")
    )]
    async fn rolling_stocks_follow_their_prototype(pool: SqlitePool) {
        let state = AppState::for_test(pool);
        let stock = rolling_stock(&state).await;
        let mut args = update(stock.id.clone(), LOCOMOTIVE);
        args.friendly_name = Some("Pirata".to_string());
        update_rolling_stock_prototype_inner(&state, args)
            .await
            .expect("should set the nickname");
        assert_eq!(
            rolling_stock(&state).await.friendly_name.as_deref(),
            Some("Pirata")
        );

        let mut args = update(stock.id.clone(), COACH);
        args.service_level = Some(ServiceLevel::First);
        update_rolling_stock_prototype_inner(&state, args)
            .await
            .expect("should change the prototype");
        let coach = rolling_stock(&state).await;
        assert_eq!(coach.category, RollingStockCategory::PassengerCar);
        assert_eq!(coach.friendly_name, None);
        assert_eq!(coach.own_values.service_level, Some(ServiceLevel::First));

        // The prototype becomes first class: the coach no longer differs
        let mut prototype = uic_z();
        prototype.series_code = "UIC-X".to_string();
        prototype.variant_code = Some("1970".to_string());
        update_prototype_inner(&state, id(COACH), prototype, Language::Italian)
            .await
            .expect("should update");
        let coach = rolling_stock(&state).await;
        assert_eq!(coach.own_values.service_level, None);
        assert_eq!(coach.service_level, Some(ServiceLevel::First));
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_railway_model.sql")
    )]
    async fn a_livery_of_another_company_is_refused(pool: SqlitePool) {
        for sql in [
            "INSERT INTO railway_companies (id, name) VALUES ('trn:railway-company:db', 'DB')",
            "INSERT INTO liveries (id, railway_company_id, code) VALUES ('trn:livery:db-red', 'trn:railway-company:db', 'red')",
        ] {
            sqlx::query(sql)
                .execute(&pool)
                .await
                .expect("should insert");
        }
        let state = AppState::for_test(pool);
        let mut args = update(rolling_stock(&state).await.id, LOCOMOTIVE);
        args.livery_id = Some("trn:livery:db-red".try_into().expect("valid id"));

        let result = update_rolling_stock_prototype_inner(&state, args).await;

        assert!(matches!(result, Err(CommandError::BusinessRule { .. })));
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_railway_model.sql")
    )]
    async fn adding_a_described_rolling_stock_creates_what_is_missing(pool: SqlitePool) {
        let state = AppState::for_test(pool);
        let input: RollingStockInput = serde_json::from_value(serde_json::json!({
            "prototype": {
                "kind": "described",
                "railwayCompanyId": "trn:railway-company:fs",
                "category": "RAILCAR",
                "seriesCode": "ALn 668",
                "series": "1a serie",
                "language": "it"
            },
            "livery": { "kind": "described", "name": "Verde lichene", "language": "it" },
            "roadNumber": "ALn 668.1001"
        }))
        .expect("valid input");
        assert!(matches!(
            &input.prototype,
            PrototypeSelection::Described(PrototypeDescription {
                series: Some(_),
                ..
            })
        ));

        for _ in 0..2 {
            add_rolling_stock_to_model_inner(
                &state,
                AddRollingStockToModelArgs {
                    railway_model_id: model_id(),
                    rolling_stock: input.clone(),
                },
            )
            .await
            .expect("should add");
        }

        let added = get_prototypes_inner(&state, Language::Italian)
            .await
            .expect("should list")
            .into_iter()
            .filter(|prototype| prototype.is_custom)
            .collect::<Vec<_>>();
        assert_eq!(added.len(), 1, "the second one is linked");
        assert_eq!(added[0].series_label.as_deref(), Some("1a serie"));
        assert_eq!(added[0].usage_count, 2);
    }
}
