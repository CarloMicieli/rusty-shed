use serde::{Deserialize, Serialize};
use specta::Type;
use url::Url;

use crate::catalog::domain::railway_model::PowerMethod;
use crate::core::domain::Language;

/// Base URL of the official railway model catalogue.
pub const DEFAULT_CATALOGUE_BASE_URL: &str =
    "https://carlomicieli.github.io/railway-catalogue/models";

/// Longest catalogue base URL accepted by the settings.
const MAX_CATALOGUE_BASE_URL_LENGTH: usize = 500;

/// Measurement system for dimensions
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type, Default)]
pub enum MeasureUnit {
    #[default]
    Metric,
    Imperial,
}

/// Application theme preference
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type, Default)]
#[serde(rename_all = "kebab-case")]
pub enum AppTheme {
    #[default]
    SteampunkDark,
    SteampunkLight,
    System,
}

/// User-configurable application preferences
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase", default)]
pub struct UserSettings {
    /// User's preferred currency for displaying prices (e.g., "EUR", "USD")
    pub currency: String,

    /// Application display language
    pub language: Language,

    /// Application theme preference
    pub theme: AppTheme,

    /// Measurement system for dimensions
    pub measure_unit: MeasureUnit,

    /// User's preferred model railway scale (e.g., "HO", "N", "OO")
    pub favourite_scale: String,

    /// Preferred power method for model railways
    #[serde(alias = "powerSystem")]
    pub power_method: PowerMethod,

    /// Flag indicating onboarding completion status
    #[serde(rename = "has_completed_onboarding")]
    pub has_completed_onboarding: bool,

    /// Base URL of the online railway model catalogue, without a trailing slash
    pub catalogue_base_url: String,

    /// Shows the tools for developers, such as the debug page, in the navigation
    pub developer_mode: bool,
}

impl Default for UserSettings {
    fn default() -> Self {
        UserSettings {
            currency: "EUR".to_string(),
            language: Language::English,
            theme: AppTheme::default(),
            measure_unit: MeasureUnit::Metric,
            favourite_scale: String::new(),
            power_method: PowerMethod::DC,
            has_completed_onboarding: false,
            catalogue_base_url: DEFAULT_CATALOGUE_BASE_URL.to_string(),
            developer_mode: false,
        }
    }
}

impl UserSettings {
    /// Validate currency field
    pub fn validate_currency(currency: &str) -> Result<(), String> {
        if currency.is_empty() {
            return Err("Currency must not be empty".to_string());
        }
        if currency.len() > 10 {
            return Err("Currency must be at most 10 characters".to_string());
        }
        Ok(())
    }

    /// Validate favourite_scale field
    pub fn validate_favourite_scale(scale: &str) -> Result<(), String> {
        if scale.len() > 20 {
            return Err("Favourite scale must be at most 20 characters".to_string());
        }
        Ok(())
    }

    /// Checks a catalogue base URL and returns its normalized form.
    ///
    /// The URL must be an absolute `http` or `https` one, without credentials,
    /// query or fragment, as the manufacturer and product code are appended to
    /// its path. Surrounding spaces and trailing slashes are removed.
    pub fn normalize_catalogue_base_url(value: &str) -> Result<String, String> {
        let value = value.trim();
        if value.len() > MAX_CATALOGUE_BASE_URL_LENGTH {
            return Err(format!(
                "Catalogue URL must be at most {MAX_CATALOGUE_BASE_URL_LENGTH} characters"
            ));
        }

        let url = Url::parse(value).map_err(|e| format!("Catalogue URL is not valid: {e}"))?;
        if !matches!(url.scheme(), "http" | "https") || url.host_str().is_none() {
            return Err("Catalogue URL must start with http:// or https://".to_string());
        }
        if !url.username().is_empty() || url.password().is_some() {
            return Err("Catalogue URL must not contain credentials".to_string());
        }
        if url.query().is_some() || url.fragment().is_some() {
            return Err("Catalogue URL must not contain a query or a fragment".to_string());
        }

        Ok(url.as_str().trim_end_matches('/').to_string())
    }

    /// Set the catalogue base URL, normalized, with validation
    pub fn set_catalogue_base_url(&mut self, value: &str) -> Result<(), String> {
        self.catalogue_base_url = Self::normalize_catalogue_base_url(value)?;
        Ok(())
    }

    /// Validate all fields
    pub fn validate(&self) -> Result<(), String> {
        Self::validate_currency(&self.currency)?;
        Self::validate_favourite_scale(&self.favourite_scale)?;
        Self::normalize_catalogue_base_url(&self.catalogue_base_url)?;
        Ok(())
    }

    /// Set currency with validation
    pub fn set_currency(&mut self, currency: String) -> Result<(), String> {
        Self::validate_currency(&currency)?;
        self.currency = currency;
        Ok(())
    }

    /// Set favourite scale with validation
    pub fn set_favourite_scale(&mut self, scale: String) -> Result<(), String> {
        Self::validate_favourite_scale(&scale)?;
        self.favourite_scale = scale;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn it_should_have_default_values() {
        let settings = UserSettings::default();
        assert_eq!(settings.currency, "EUR");
        assert_eq!(settings.language, Language::English);
        assert_eq!(settings.theme, AppTheme::SteampunkDark);
        assert_eq!(settings.measure_unit, MeasureUnit::Metric);
        assert_eq!(settings.favourite_scale, "");
        assert_eq!(settings.power_method, PowerMethod::DC);
        assert!(!settings.has_completed_onboarding);
        assert!(!settings.developer_mode);
        assert_eq!(settings.catalogue_base_url, DEFAULT_CATALOGUE_BASE_URL);
    }

    #[test]
    fn it_should_use_the_default_url_for_settings_saved_before_the_catalogue() {
        let settings: UserSettings =
            serde_json::from_str(r#"{"currency": "USD", "has_completed_onboarding": true}"#)
                .expect("older settings should load");

        assert_eq!(settings.currency, "USD");
        assert_eq!(settings.catalogue_base_url, DEFAULT_CATALOGUE_BASE_URL);
    }

    #[test]
    fn it_should_normalize_the_catalogue_base_url() {
        for (input, expected) in [
            (DEFAULT_CATALOGUE_BASE_URL, DEFAULT_CATALOGUE_BASE_URL),
            (
                " https://example.com/models// ",
                "https://example.com/models",
            ),
            ("http://localhost:8080", "http://localhost:8080"),
        ] {
            assert_eq!(
                UserSettings::normalize_catalogue_base_url(input).as_deref(),
                Ok(expected)
            );
        }
    }

    #[test]
    fn it_should_reject_unusable_catalogue_base_urls() {
        for input in [
            "",
            "example.com/models",
            "/models",
            "file:///etc/passwd",
            "ftp://example.com/models",
            "https://user:secret@example.com/models",
            "https://example.com/models?key=1",
            "https://example.com/models#top",
        ] {
            assert!(
                UserSettings::normalize_catalogue_base_url(input).is_err(),
                "{input} should be rejected"
            );
        }
    }

    #[test]
    fn it_should_reject_an_empty_currency() {
        let result = UserSettings::validate_currency("");
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("must not be empty"));
    }

    #[test]
    fn it_should_reject_a_too_long_currency() {
        let result = UserSettings::validate_currency("12345678901"); // 11 chars
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("at most 10 characters"));
    }

    #[test]
    fn it_should_accept_a_valid_currency() {
        assert!(UserSettings::validate_currency("EUR").is_ok());
        assert!(UserSettings::validate_currency("USD").is_ok());
        assert!(UserSettings::validate_currency("1234567890").is_ok()); // Exactly 10
    }

    #[test]
    fn it_should_accept_a_valid_favourite_scale() {
        assert!(UserSettings::validate_favourite_scale("").is_ok()); // Empty allowed
        assert!(UserSettings::validate_favourite_scale("HO").is_ok());
        assert!(UserSettings::validate_favourite_scale("12345678901234567890").is_ok()); // 20 chars
    }

    #[test]
    fn it_should_reject_a_too_long_favourite_scale() {
        let result = UserSettings::validate_favourite_scale("123456789012345678901"); // 21 chars
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("at most 20 characters"));
    }

    #[test]
    fn it_should_validate_all_fields() {
        let mut settings = UserSettings::default();
        assert!(settings.validate().is_ok());

        settings.currency = "".to_string();
        assert!(settings.validate().is_err());

        settings.currency = "EUR".to_string();
        settings.favourite_scale = "x".repeat(21);
        assert!(settings.validate().is_err());
    }
}
