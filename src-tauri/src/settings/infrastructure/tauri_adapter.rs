use crate::settings::application::ports::SettingsPort;
use crate::settings::infrastructure::{SettingsRepository, StoreSettingsRepository};
use tauri::AppHandle;

/// Adapter that provides Tauri AppHandle to the SettingsPort
pub struct TauriSettingsAdapter;

impl TauriSettingsAdapter {
    /// Create a settings port for the given AppHandle
    pub fn create_port(app: &AppHandle) -> impl SettingsPort + use<> {
        TauriSettingsPortImpl {
            app: app.clone(),
            repository: StoreSettingsRepository::new(),
        }
    }
}

/// Internal implementation of SettingsPort using Tauri AppHandle
struct TauriSettingsPortImpl {
    app: AppHandle,
    repository: StoreSettingsRepository,
}

#[async_trait::async_trait]
impl SettingsPort for TauriSettingsPortImpl {
    async fn load(&self) -> Result<crate::settings::domain::user_settings::UserSettings, String> {
        self.repository.load(&self.app)
    }

    async fn save(
        &self,
        settings: &crate::settings::domain::user_settings::UserSettings,
    ) -> Result<(), String> {
        self.repository.save(&self.app, settings)
    }
}
