use super::command_args::RecordPurchaseArgs;
use crate::core::infrastructure::error::CommandError;
use crate::core::infrastructure::runtime_id_provider::RuntimeIdProvider;
use crate::purchases::application::RecordPurchase;
use crate::state::AppState;
use garde::Validate;

pub async fn record_purchase_inner(
    state: &AppState,
    args: RecordPurchaseArgs,
) -> Result<(), CommandError> {
    args.validate()?;
    let input = args.try_into()?;
    let mut unit_of_work = state.unit_of_work().await?;
    RecordPurchase::execute(&mut unit_of_work, RuntimeIdProvider::new(), input).await?;
    unit_of_work.commit().await?;
    Ok(())
}

/// Record products of different kinds bought together: all of them, or none when one fails.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn record_purchase(
    state: tauri::State<'_, AppState>,
    args: RecordPurchaseArgs,
) -> Result<(), CommandError> {
    record_purchase_inner(&state, args).await
}
