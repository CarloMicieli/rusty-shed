use serde::{Deserialize, Serialize};
use specta::Type;

/// A validation error that blocks import.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename = "ImportValidationError", rename_all = "camelCase")]
pub struct ImportValidationError {
    /// JSON path to the error (e.g., "data.railwayModels\[3\].productCode")
    pub path: String,
    /// Error code for i18n lookup
    pub code: String,
    /// Human-readable message
    pub message: String,
}

impl ImportValidationError {
    /// Create a new validation error.
    pub fn new(
        path: impl Into<String>,
        code: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            path: path.into(),
            code: code.into(),
            message: message.into(),
        }
    }
}

/// Backward-compatible alias used across the import domain.
pub type ValidationError = ImportValidationError;

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn it_should_create_a_validation_error() {
        let err = ValidationError::new("data.models[0]", "test_code", "Test message");
        assert_eq!(err.path, "data.models[0]");
        assert_eq!(err.code, "test_code");
        assert_eq!(err.message, "Test message");
    }
}
