use crate::core::domain::Language;
use crate::settings::domain::user_settings::UserSettings;

/// Port for settings storage and retrieval
#[async_trait::async_trait]
pub trait SettingsPort: Send + Sync {
    /// Load current settings or return defaults
    async fn load(&self) -> Result<UserSettings, String>;

    /// Save settings to storage
    async fn save(&self, settings: &UserSettings) -> Result<(), String>;
}

/// Port for detecting OS language
pub trait OSLanguageDetector: Send + Sync {
    /// Detect the OS language and return a Language
    fn detect_language(&self) -> Language;
}
