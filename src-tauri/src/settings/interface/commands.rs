use crate::core::domain::Currency;
use crate::core::domain::domain_error::RefusalReason;
use crate::core::infrastructure::error::CommandError;
use crate::purchases::domain::PurchaseValuesUowExt;
use crate::settings::application;
use crate::settings::application::ports::SettingsPort;
use crate::settings::application::update_settings::UpdateSettingsInput;
use crate::settings::domain::user_settings::UserSettings;
use crate::settings::infrastructure::{TauriOSLanguageDetector, TauriSettingsAdapter};
use crate::state::AppState;
use tauri::{AppHandle, command};

/// Get current user settings
#[command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_settings(app: AppHandle) -> Result<UserSettings, String> {
    let port = TauriSettingsAdapter::create_port(&app);
    application::get_settings::get_settings(port).await
}

/// Every purchase keeps its value in the currency of the user, so the currency cannot change
/// while there are any.
pub async fn update_settings_inner<P: SettingsPort>(
    state: &AppState,
    port: P,
    input: UpdateSettingsInput,
) -> Result<UserSettings, CommandError> {
    let current = port.load().await.map_err(CommandError::unknown)?;
    let currency = match &input.currency {
        Some(currency) if *currency != current.currency => Currency::from_code(currency)
            .map_err(|_| CommandError::validation_field("currency", "invalid"))?,
        _ => {
            return application::update_settings::update_settings(port, input)
                .await
                .map_err(|error| CommandError::business_rule(RefusalReason::Other, error));
        }
    };

    // No purchase can be added between the check and the change: this holds the write lock
    let mut unit_of_work = state.unit_of_work().await?;
    let status = unit_of_work.purchase_values_repo().status(currency).await?;
    if status.purchase_count > 0 {
        return Err(CommandError::business_rule(
            RefusalReason::CurrencyLocked,
            "The currency cannot change while there are purchases",
        ));
    }
    unit_of_work
        .purchase_values_repo()
        .refresh_collection_total(currency)
        .await?;
    let settings = application::update_settings::update_settings(port, input)
        .await
        .map_err(|error| CommandError::business_rule(RefusalReason::Other, error))?;
    unit_of_work.commit().await?;
    Ok(settings)
}

/// Update user settings (partial update supported)
#[command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn update_settings(
    app: AppHandle,
    state: tauri::State<'_, AppState>,
    input: UpdateSettingsInput,
) -> Result<UserSettings, CommandError> {
    let port = TauriSettingsAdapter::create_port(&app);
    update_settings_inner(&state, port, input).await
}

/// Initialize settings on first run
#[command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn initialize_settings(app: AppHandle) -> Result<UserSettings, String> {
    let port = TauriSettingsAdapter::create_port(&app);
    let detector = TauriOSLanguageDetector;
    application::initialize_settings::initialize_settings(port, detector).await
}

/// Return the OS system locale as a BCP 47 tag (e.g. "en-US", "it-IT").
#[command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub fn get_locale() -> Option<String> {
    tauri_plugin_os::locale()
}
