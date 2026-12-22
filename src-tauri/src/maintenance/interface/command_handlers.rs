use crate::collecting::domain::{CollectionItemId, OwnedRollingStockId};
use crate::core::infrastructure::error::CommandError;
use crate::core::infrastructure::runtime_id_provider::RuntimeIdProvider;
use crate::maintenance::application::AddMaintenanceCard;
use crate::maintenance::application::AddMaintenanceEvent;
use crate::maintenance::application::DeleteMaintenanceEvent;
use crate::maintenance::application::LogMaintenance;
use crate::maintenance::application::add_maintenance_card::AddMaintenanceCardInput;
use crate::maintenance::application::add_maintenance_event::AddMaintenanceEventInput;
use crate::maintenance::domain::MaintenanceCardId;
use crate::maintenance::domain::MaintenanceEventId;
use crate::maintenance::domain::MaintenanceType;
use crate::maintenance::domain::MaintenanceUowExt;
use crate::maintenance::interface::spare_parts_args::LogMaintenanceArgs;
use crate::maintenance::interface::{
    AddMaintenanceArgs, AddMaintenanceEventArgs, MaintenanceCardView,
};
use crate::state::AppState;
use garde::Validate;
use std::convert::TryInto;

pub async fn get_maintenance_card_inner(
    state: &AppState,
    card_id: MaintenanceCardId,
) -> Result<Option<MaintenanceCardView>, CommandError> {
    let mut session = state.read_session().await?;
    let mut repo = session.maintenance_repository();
    let view = repo
        .find_view_by_id(&card_id)
        .await
        .map_err(CommandError::from)?;
    Ok(view)
}

/// Command handler to retrieve a single maintenance card by its ID.
///
/// # Arguments
/// - `state`: The application state.
/// - `card_id`: The ID of the maintenance card to retrieve.
///
/// # Returns
/// The `MaintenanceCardView` if found, or `None`.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_maintenance_card(
    state: tauri::State<'_, AppState>,
    card_id: MaintenanceCardId,
) -> Result<Option<MaintenanceCardView>, CommandError> {
    get_maintenance_card_inner(&state, card_id).await
}

pub async fn get_maintenance_dashboard_inner(
    state: &AppState,
) -> Result<Vec<MaintenanceCardView>, CommandError> {
    let mut session = state.read_session().await?;

    let mut repo = session.maintenance_repository();

    let views = repo
        .list_due_card_views()
        .await
        .map_err(CommandError::from)?;

    Ok(views)
}

/// Command handler to retrieve maintenance cards that are due or overdue.
///
/// # Arguments
/// - `state`: The application state.
///
/// # Returns
/// A vector of `MaintenanceCardView` representing the due maintenance cards.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_maintenance_dashboard(
    state: tauri::State<'_, AppState>,
) -> Result<Vec<MaintenanceCardView>, CommandError> {
    get_maintenance_dashboard_inner(&state).await
}

pub async fn get_maintenance_cards_inner(
    state: &AppState,
) -> Result<Vec<MaintenanceCardView>, CommandError> {
    let mut session = state.read_session().await?;
    let mut repo = session.maintenance_repository();
    let views = repo.list_card_views().await.map_err(CommandError::from)?;
    Ok(views)
}

/// Command handler to retrieve every maintenance card, whether due or not.
///
/// # Arguments
/// - `state`: The application state.
///
/// # Returns
/// All the `MaintenanceCardView`s, earliest next date first and unscheduled ones last.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_maintenance_cards(
    state: tauri::State<'_, AppState>,
) -> Result<Vec<MaintenanceCardView>, CommandError> {
    get_maintenance_cards_inner(&state).await
}

pub async fn get_collection_item_maintenance_inner(
    state: &AppState,
    collection_item_id: CollectionItemId,
) -> Result<Vec<MaintenanceCardView>, CommandError> {
    let mut session = state.read_session().await?;
    let mut repo = session.maintenance_repository();
    let views = repo
        .list_card_views_by_collection_item_id(&collection_item_id)
        .await
        .map_err(CommandError::from)?;
    Ok(views)
}

/// Command handler to retrieve the maintenance history of a collection item.
///
/// # Arguments
/// - `state`: The application state.
/// - `collection_item_id`: The ID of the collection item.
///
/// # Returns
/// One `MaintenanceCardView` for each vehicle of the item that has a maintenance card.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_collection_item_maintenance(
    state: tauri::State<'_, AppState>,
    collection_item_id: CollectionItemId,
) -> Result<Vec<MaintenanceCardView>, CommandError> {
    get_collection_item_maintenance_inner(&state, collection_item_id).await
}

pub async fn add_maintenance_card_inner(
    state: &AppState,
    owned_rolling_stock_id: OwnedRollingStockId,
) -> Result<MaintenanceCardId, CommandError> {
    let mut unit_of_work = state.unit_of_work().await?;

    let input = AddMaintenanceCardInput {
        owned_rolling_stock_id,
    };

    let id_provider = RuntimeIdProvider::new();

    let id = AddMaintenanceCard::execute(&mut unit_of_work, id_provider, input)
        .await
        .map_err(CommandError::from)?;

    unit_of_work.commit().await?;

    Ok(id)
}

/// Command handler to create a new maintenance card for the given owned rolling stock.
///
/// # Arguments
/// - `state`: The application state.
/// - `owned_rolling_stock_id`: The ID of the owned rolling stock.
///
/// # Returns
/// The ID of the newly created maintenance card.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn add_maintenance_card(
    state: tauri::State<'_, AppState>,
    owned_rolling_stock_id: OwnedRollingStockId,
) -> Result<MaintenanceCardId, CommandError> {
    add_maintenance_card_inner(&state, owned_rolling_stock_id).await
}

pub async fn delete_maintenance_event_inner(
    state: &AppState,
    event_id: uuid::Uuid,
) -> Result<(), CommandError> {
    let mut unit_of_work = state.unit_of_work().await?;

    let id = MaintenanceEventId::from_uuid(&event_id);

    DeleteMaintenanceEvent::execute(&mut unit_of_work, id)
        .await
        .map_err(CommandError::from)?;

    unit_of_work.commit().await?;
    Ok(())
}

/// Command handler to delete a single maintenance event.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn delete_maintenance_event(
    state: tauri::State<'_, AppState>,
    event_id: uuid::Uuid,
) -> Result<(), CommandError> {
    delete_maintenance_event_inner(&state, event_id).await
}

pub async fn log_maintenance_inner(
    state: &AppState,
    input: LogMaintenanceArgs,
) -> Result<MaintenanceCardId, CommandError> {
    input.validate()?;
    let mut unit_of_work = state.unit_of_work().await?;
    let id = LogMaintenance::execute(
        &mut unit_of_work,
        RuntimeIdProvider::new(),
        RuntimeIdProvider::new(),
        input.into(),
    )
    .await?;
    unit_of_work.commit().await?;
    Ok(id)
}

/// Command handler to log a service of an owned rolling stock and the spare parts it used.
///
/// A vehicle without a maintenance card gets one. Nothing is stored when any part fails.
///
/// # Arguments
/// - `state`: The application state.
/// - `input`: The vehicle, what was done and the spare parts used.
///
/// # Returns
/// The ID of the maintenance card of the vehicle.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn log_maintenance(
    state: tauri::State<'_, AppState>,
    input: LogMaintenanceArgs,
) -> Result<MaintenanceCardId, CommandError> {
    log_maintenance_inner(&state, input).await
}

pub async fn add_maintenance_event_inner(
    state: &AppState,
    input: AddMaintenanceArgs,
) -> Result<(), CommandError> {
    let mut unit_of_work = state.unit_of_work().await?;

    // Inputs already validated/deserialized by Tauri; create an Args instance
    // and convert it into the application input type.
    let date = input.date_performed;

    let maintenance_type = match input.maintenance_type {
        Some(s) => s.parse::<MaintenanceType>().ok(),
        None => None,
    };

    let args = AddMaintenanceEventArgs {
        maintenance_card_id: input.maintenance_card_id.clone(),
        date_performed: date,
        maintenance_type,
        notes: input.notes,
        next_maintenance_date: input.next_maintenance_date,
    };

    args.validate().map_err(CommandError::from)?;

    let app_input: AddMaintenanceEventInput = args.try_into()?;

    let id_provider = RuntimeIdProvider::new();

    AddMaintenanceEvent::execute(&mut unit_of_work, id_provider, app_input)
        .await
        .map_err(CommandError::from)?;
    unit_of_work.commit().await?;
    Ok(())
}

/// Command handler to add a maintenance event and update the card.
///
/// # Arguments
/// - `state`: The application state.
/// - `input`: The arguments required to add a maintenance event.
///
/// # Returns
/// nothing on success.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn add_maintenance_event(
    state: tauri::State<'_, AppState>,
    input: AddMaintenanceArgs,
) -> Result<(), CommandError> {
    add_maintenance_event_inner(&state, input).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;
    use sqlx::SqlitePool;
    use uuid::Uuid;

    fn app_state(pool: SqlitePool) -> AppState {
        AppState::for_test(pool)
    }

    #[sqlx::test]
    async fn add_maintenance_event_invalid_card_id_returns_validation_error(pool: SqlitePool) {
        let state = app_state(pool);
        let args = AddMaintenanceArgs {
            maintenance_card_id: "not-a-maintenance-card-id".to_string(),
            date_performed: NaiveDate::from_ymd_opt(2025, 1, 1).expect("valid date"),
            maintenance_type: Some("LUBRICATION".to_string()),
            notes: None,
            next_maintenance_date: None,
        };

        let result = add_maintenance_event_inner(&state, args).await;
        assert!(matches!(result, Err(CommandError::ValidationError { .. })));
    }

    #[sqlx::test]
    async fn add_maintenance_event_invalid_type_does_not_fail_validation(pool: SqlitePool) {
        let state = app_state(pool);
        let args = AddMaintenanceArgs {
            maintenance_card_id: MaintenanceCardId::from_uuid(&Uuid::new_v4()).to_string(),
            date_performed: NaiveDate::from_ymd_opt(2025, 1, 1).expect("valid date"),
            maintenance_type: Some("NOT_A_MAINTENANCE_TYPE".to_string()),
            notes: None,
            next_maintenance_date: None,
        };

        let result = add_maintenance_event_inner(&state, args).await;
        assert!(!matches!(result, Err(CommandError::ValidationError { .. })));
    }
}
