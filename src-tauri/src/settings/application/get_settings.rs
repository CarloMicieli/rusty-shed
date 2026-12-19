use crate::settings::application::ports::SettingsPort;
use crate::settings::domain::user_settings::UserSettings;

/// Get current user settings
#[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_settings<P: SettingsPort>(port: P) -> Result<UserSettings, String> {
    port.load().await
}
