use crate::settings::application::ports::SettingsPort;
use crate::settings::infrastructure::{SettingsRepository, StoreSettingsRepository};
use tauri::AppHandle;

/// Adapter that provides Tauri AppHandle to the SettingsPort
pub struct TauriSettingsAdapter;

impl TauriSettingsAdapter {
    /// Create a settings port for the given AppHandle
    pub fn create_port(app: &AppHandle) -> impl SettingsPort + '_ {
        TauriSettingsPortImpl {
            app,
            repository: StoreSettingsRepository::new(),
        }
    }
}

/// Internal implementation of SettingsPort using Tauri AppHandle
struct TauriSettingsPortImpl<'a> {
    app: &'a AppHandle,
    repository: StoreSettingsRepository,
}

#[async_trait::async_trait]
impl<'a> SettingsPort for TauriSettingsPortImpl<'a> {
    async fn load(&self) -> Result<crate::settings::domain::user_settings::UserSettings, String> {
        self.repository.load(self.app)
    }

    async fn save(
        &self,
        settings: &crate::settings::domain::user_settings::UserSettings,
    ) -> Result<(), String> {
        self.repository.save(self.app, settings)
    }
}
