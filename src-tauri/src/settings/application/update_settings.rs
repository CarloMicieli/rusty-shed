use crate::catalog::domain::railway_model::PowerMethod;
use crate::core::domain::Language;
use crate::settings::application::ports::SettingsPort;
use crate::settings::domain::user_settings::{AppTheme, MeasureUnit, UserSettings};
use serde::{Deserialize, Serialize};
use specta::Type;

/// Input for partial settings updates
#[derive(Debug, Clone, Default, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase", default)]
pub struct UpdateSettingsInput {
    pub currency: Option<String>,
    pub language: Option<Language>,
    pub measure_unit: Option<MeasureUnit>,
    pub favourite_scale: Option<String>,
    pub power_method: Option<PowerMethod>,
    pub theme: Option<AppTheme>,
    pub has_completed_onboarding: Option<bool>,
    pub catalogue_base_url: Option<String>,
    pub developer_mode: Option<bool>,
}

/// Update user settings (partial update supported)
#[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn update_settings<P: SettingsPort>(
    port: P,
    input: UpdateSettingsInput,
) -> Result<UserSettings, String> {
    update_settings_with_port(input, port).await
}

async fn update_settings_with_port<P: SettingsPort>(
    input: UpdateSettingsInput,
    port: P,
) -> Result<UserSettings, String> {
    let current = port.load().await?;
    let updated = apply_settings_update(current, input)?;
    port.save(&updated).await?;
    Ok(updated)
}

fn apply_settings_update(
    mut current: UserSettings,
    input: UpdateSettingsInput,
) -> Result<UserSettings, String> {
    apply_optional_updates(&mut current, input)?;
    current.validate()?;
    Ok(current)
}

fn apply_optional_updates(
    current: &mut UserSettings,
    input: UpdateSettingsInput,
) -> Result<(), String> {
    // Apply updates (only update provided fields)
    if let Some(currency) = input.currency {
        current.set_currency(currency)?;
    }
    if let Some(language) = input.language {
        current.language = language;
    }
    if let Some(measure_unit) = input.measure_unit {
        current.measure_unit = measure_unit;
    }
    if let Some(favourite_scale) = input.favourite_scale {
        current.set_favourite_scale(favourite_scale)?;
    }
    if let Some(power_method) = input.power_method {
        current.power_method = power_method;
    }
    if let Some(theme) = input.theme {
        current.theme = theme;
    }
    if let Some(has_completed_onboarding) = input.has_completed_onboarding {
        current.has_completed_onboarding = has_completed_onboarding;
    }
    if let Some(catalogue_base_url) = input.catalogue_base_url {
        current.set_catalogue_base_url(&catalogue_base_url)?;
    }
    if let Some(developer_mode) = input.developer_mode {
        current.developer_mode = developer_mode;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::domain::railway_model::PowerMethod;
    use crate::core::domain::Language;
    use pretty_assertions::assert_eq;

    #[test]
    fn it_should_provide_a_default_update_input() {
        let input = UpdateSettingsInput::default();
        assert!(input.currency.is_none());
        assert!(input.language.is_none());
    }

    #[test]
    fn it_should_update_multiple_fields() {
        let current = UserSettings::default();
        let input = UpdateSettingsInput {
            currency: Some("USD".to_string()),
            language: Some(Language::Italian),
            measure_unit: Some(MeasureUnit::Imperial),
            favourite_scale: Some("N".to_string()),
            power_method: Some(PowerMethod::AC),
            theme: Some(AppTheme::System),
            has_completed_onboarding: Some(true),
            catalogue_base_url: Some("https://example.com/models/".to_string()),
            developer_mode: Some(true),
        };

        let updated = apply_settings_update(current, input).expect("update should succeed");
        assert_eq!(updated.currency, "USD");
        assert_eq!(updated.language, Language::Italian);
        assert_eq!(updated.measure_unit, MeasureUnit::Imperial);
        assert_eq!(updated.favourite_scale, "N");
        assert_eq!(updated.power_method, PowerMethod::AC);
        assert_eq!(updated.theme, AppTheme::System);
        assert!(updated.has_completed_onboarding);
        assert_eq!(updated.catalogue_base_url, "https://example.com/models");
        assert!(updated.developer_mode);
    }

    #[test]
    fn it_should_reject_an_invalid_catalogue_url() {
        let input = UpdateSettingsInput {
            catalogue_base_url: Some("not a url".to_string()),
            ..UpdateSettingsInput::default()
        };

        let error = apply_settings_update(UserSettings::default(), input)
            .expect_err("invalid catalogue url expected");
        assert!(error.contains("Catalogue URL"));
    }

    #[test]
    fn it_should_reject_an_invalid_currency_before_save() {
        let current = UserSettings::default();
        let input = UpdateSettingsInput {
            currency: Some(String::new()),
            ..UpdateSettingsInput::default()
        };

        let error = apply_settings_update(current, input).expect_err("invalid currency expected");
        assert!(error.contains("Currency must not be empty"));
    }

    #[test]
    fn it_should_reject_an_invalid_favourite_scale() {
        let current = UserSettings::default();
        let input = UpdateSettingsInput {
            favourite_scale: Some("x".repeat(21)),
            ..UpdateSettingsInput::default()
        };

        let error = apply_settings_update(current, input).expect_err("invalid scale expected");
        assert!(error.contains("Favourite scale must be at most 20 characters"));
    }

    #[tokio::test]
    async fn it_should_propagate_a_load_failure() {
        // Compile-time port stub for testing
        struct FailingPort;

        #[async_trait::async_trait]
        impl SettingsPort for FailingPort {
            async fn load(&self) -> Result<UserSettings, String> {
                Err("load failed".to_string())
            }

            async fn save(&self, _: &UserSettings) -> Result<(), String> {
                Ok(())
            }
        }

        let error = update_settings(FailingPort, UpdateSettingsInput::default())
            .await
            .expect_err("load failure should propagate");
        assert_eq!(error, "load failed");
    }

    #[tokio::test]
    async fn it_should_propagate_a_save_failure() {
        // Compile-time port stub for testing
        struct SaveFailingPort;

        #[async_trait::async_trait]
        impl SettingsPort for SaveFailingPort {
            async fn load(&self) -> Result<UserSettings, String> {
                Ok(UserSettings::default())
            }

            async fn save(&self, _: &UserSettings) -> Result<(), String> {
                Err("save failed".to_string())
            }
        }

        let error = update_settings(SaveFailingPort, UpdateSettingsInput::default())
            .await
            .expect_err("save failure should propagate");
        assert_eq!(error, "save failed");
    }

    #[test]
    fn it_should_preserve_existing_values_without_input() {
        let existing = UserSettings {
            currency: "CHF".to_string(),
            language: Language::Italian,
            developer_mode: true,
            ..UserSettings::default()
        };

        let updated = apply_settings_update(existing.clone(), UpdateSettingsInput::default())
            .expect("update should succeed");

        assert_eq!(updated.currency, "CHF");
        assert_eq!(updated.language, Language::Italian);
        assert!(updated.developer_mode);
    }
}
