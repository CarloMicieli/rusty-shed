use super::command_args::RecordPurchaseArgs;
use crate::core::infrastructure::error::CommandError;
use crate::core::infrastructure::runtime_id_provider::RuntimeIdProvider;
use crate::purchases::application::{
    ConvertPurchases, PurchaseConversionReport, RecordPurchase, RecordPurchaseInput,
};
use crate::purchases::domain::{PurchaseCurrencyStatus, PurchaseValuesUowExt};
use crate::state::AppState;
use garde::Validate;

pub async fn record_purchase_inner(
    state: &AppState,
    args: RecordPurchaseArgs,
) -> Result<(), CommandError> {
    args.validate()?;
    let input: RecordPurchaseInput = args.try_into()?;
    let quote = state
        .pricing()
        .quote(input.currencies(), input.purchase_date)
        .await?;
    let mut unit_of_work = state.unit_of_work().await?;
    RecordPurchase::execute(&mut unit_of_work, RuntimeIdProvider::new(), input, &quote).await?;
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

pub async fn get_purchase_currency_status_inner(
    state: &AppState,
) -> Result<PurchaseCurrencyStatus, CommandError> {
    let preferred = state.pricing().preferred_currency().await?;
    let mut session = state.read_session().await?;
    let status = session.purchase_values_repo().status(preferred).await?;
    Ok(status)
}

/// Tell how many purchases there are, and how many are not valued in the currency of the user.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_purchase_currency_status(
    state: tauri::State<'_, AppState>,
) -> Result<PurchaseCurrencyStatus, CommandError> {
    get_purchase_currency_status_inner(&state).await
}

pub async fn convert_purchases_inner(
    state: &AppState,
) -> Result<PurchaseConversionReport, CommandError> {
    let pricing = state.pricing();
    let preferred = pricing.preferred_currency().await?;
    let purchases = state
        .read_session()
        .await?
        .purchase_values_repo()
        .find_unconverted(preferred)
        .await?;
    let rates = ConvertPurchases::fetch_rates(pricing, preferred, &purchases).await?;
    let mut unit_of_work = state.unit_of_work().await?;
    let report =
        ConvertPurchases::execute(&mut unit_of_work, preferred, &purchases, &rates).await?;
    unit_of_work.commit().await?;
    Ok(report)
}

/// Convert the purchases that are not valued in the currency of the user.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn convert_purchases(
    state: tauri::State<'_, AppState>,
) -> Result<PurchaseConversionReport, CommandError> {
    convert_purchases_inner(&state).await
}

/// Adds up the collection in the currency of the user. Databases from before purchases were
/// converted may have a total in another one.
pub async fn sync_collection_currency(state: &AppState) -> Result<(), CommandError> {
    let preferred = state.pricing().preferred_currency().await?;
    let mut unit_of_work = state.unit_of_work().await?;
    unit_of_work
        .purchase_values_repo()
        .refresh_collection_total(preferred)
        .await?;
    unit_of_work.commit().await
}
