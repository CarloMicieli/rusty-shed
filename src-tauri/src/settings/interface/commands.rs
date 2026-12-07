use crate::settings::application;
use crate::settings::application::update_settings::UpdateSettingsInput;
use crate::settings::domain::user_settings::UserSettings;
use crate::settings::infrastructure::{TauriOSLanguageDetector, TauriSettingsAdapter};
use tauri::{AppHandle, command};

/// Get current user settings
#[command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
#[specta::specta]
pub async fn get_settings(app: AppHandle) -> Result<UserSettings, String> {
    let port = TauriSettingsAdapter::create_port(&app);
    application::get_settings::get_settings(port).await
}

/// Update user settings (partial update supported)
#[command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
#[specta::specta]
pub async fn update_settings(
    app: AppHandle,
    input: UpdateSettingsInput,
) -> Result<UserSettings, String> {
    let port = TauriSettingsAdapter::create_port(&app);
    application::update_settings::update_settings(port, input).await
}

/// Initialize settings on first run
#[command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
#[specta::specta]
pub async fn initialize_settings(app: AppHandle) -> Result<UserSettings, String> {
    let port = TauriSettingsAdapter::create_port(&app);
    let detector = TauriOSLanguageDetector;
    application::initialize_settings::initialize_settings(port, detector).await
}

/// Return the OS system locale as a BCP 47 tag (e.g. "en-US", "it-IT").
#[command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
#[specta::specta]
pub fn get_locale() -> Option<String> {
    tauri_plugin_os::locale()
}
