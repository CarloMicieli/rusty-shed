use serde::{Deserialize, Serialize};

/// Currency codes supported by the application.
///
/// The enum uses a small, explicit set of currencies for now. Use
/// `Currency::from_code` to obtain a `Currency` value from an ISO-style
/// currency code (case-insensitive).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, sqlx::Type, specta::Type,
)]
#[sqlx(type_name = "TEXT", rename_all = "UPPERCASE")]
pub enum Currency {
    /// Euro
    EUR,
    /// United States Dollar
    USD,
    /// Great Britain Pound
    GBP,
    /// Japanese Yen
    JPY,
    /// Swiss Franc
    CHF,
}

impl Currency {
    /// Parse an ISO-style currency code (case-insensitive) into a `Currency`.
    ///
    /// Returns `Ok(Currency)` for known codes (`"EUR"`, `"USD"`, `"GBP"`,
    /// `"JPY"`, `"CHF"`) or an error for unsupported/unknown codes.
    pub fn from_code(code: &str) -> Result<Currency, CurrencyError> {
        match code.to_uppercase().as_str() {
            "EUR" => Ok(Currency::EUR),
            "USD" => Ok(Currency::USD),
            "GBP" => Ok(Currency::GBP),
            "JPY" => Ok(Currency::JPY),
            "CHF" => Ok(Currency::CHF),
            other => Err(CurrencyError::UnsupportedCurrency(other.to_string())),
        }
    }

    /// Return the Unicode symbol commonly used for this currency.
    ///
    /// Note: this is a simple helper for UI formatting; for full localization
    /// you might want to use a dedicated i18n/locale library.
    pub fn symbol(&self) -> &'static str {
        match self {
            Currency::EUR => "€",
            Currency::USD => "$",
            Currency::GBP => "£",
            Currency::JPY => "¥",
            Currency::CHF => "CHF",
        }
    }

    /// Return the ISO-style code for this currency.
    pub fn to_code(&self) -> &'static str {
        match self {
            Currency::EUR => "EUR",
            Currency::USD => "USD",
            Currency::GBP => "GBP",
            Currency::JPY => "JPY",
            Currency::CHF => "CHF",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CurrencyError {
    #[error("Unsupported currency code: {0}")]
    UnsupportedCurrency(String),
}

/// Garde validator: rejects a `&str` that is not a known currency code.
pub fn validate_currency_code(value: &str, _: &()) -> garde::Result {
    Currency::from_code(value)
        .map(|_| ())
        .map_err(|_| garde::Error::new("error_invalid_currency_code"))
}

/// Garde validator: accepts `None`; rejects a `Some(s)` where `s` is not a known currency code.
pub fn validate_opt_currency_code(value: &Option<String>, _: &()) -> garde::Result {
    match value {
        Some(s) => Currency::from_code(s)
            .map(|_| ())
            .map_err(|_| garde::Error::new("error_invalid_currency_code")),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn it_should_currency_from_code_ok() {
        assert_eq!(Currency::from_code("EUR").unwrap(), Currency::EUR);
        assert_eq!(Currency::from_code("usd").unwrap(), Currency::USD);
        assert_eq!(Currency::from_code("Gbp").unwrap(), Currency::GBP);
        assert_eq!(Currency::from_code("JPY").unwrap(), Currency::JPY);
        assert_eq!(Currency::from_code("chf").unwrap(), Currency::CHF);
    }

    #[test]
    fn it_should_currency_from_code_err() {
        assert!(Currency::from_code("ABC").is_err());
    }

    #[test]
    fn it_should_accept_valid_currency_codes() {
        assert!(validate_currency_code("EUR", &()).is_ok());
        assert!(validate_currency_code("usd", &()).is_ok());
        assert!(validate_currency_code("JPY", &()).is_ok());
    }

    #[test]
    fn it_should_reject_an_unknown_currency_code() {
        let err = validate_currency_code("XYZ", &()).unwrap_err();
        assert_eq!(err.to_string(), "error_invalid_currency_code");
    }

    #[test]
    fn it_should_accept_a_missing_currency_code() {
        assert!(validate_opt_currency_code(&None, &()).is_ok());
    }

    #[test]
    fn it_should_accept_a_valid_optional_currency_code() {
        assert!(validate_opt_currency_code(&Some("EUR".to_string()), &()).is_ok());
    }

    #[test]
    fn it_should_reject_an_invalid_optional_currency_code() {
        let err = validate_opt_currency_code(&Some("FOO".to_string()), &()).unwrap_err();
        assert_eq!(err.to_string(), "error_invalid_currency_code");
    }
}
