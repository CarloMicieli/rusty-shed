use crate::backup::domain::MANIFEST_VERSION;
use serde_json::Value;

/// Error type for schema validation operations.
#[derive(Debug, Clone, thiserror::Error)]
pub enum SchemaValidationError {
    /// The archive was made with another version of the format
    #[error("Unsupported manifest version: {0}")]
    UnsupportedVersion(String),
    /// Schema validation failed with details
    #[error("Schema validation failed: {0}")]
    Invalid(String),
    /// Schema loading/parsing error
    #[error("Schema load error: {0}")]
    LoadError(String),
}

/// Validates manifest JSON against the embedded schema.
#[derive(Debug, Clone)]
pub struct SchemaValidator {
    schema: Value,
}

impl SchemaValidator {
    /// Create a new schema validator with the embedded manifest schema.
    ///
    /// # Errors
    /// Returns `SchemaValidationError::LoadError` if the embedded schema is invalid.
    pub fn new() -> Result<Self, SchemaValidationError> {
        let schema = Self::load_embedded_schema()?;
        Ok(Self { schema })
    }

    /// Validate a manifest document against the schema.
    ///
    /// # Errors
    /// Returns `SchemaValidationError::Invalid` with the first failing constraint's path and
    /// kind, so callers can log actionable diagnostic information.
    pub fn validate(&self, manifest: &Value) -> Result<(), SchemaValidationError> {
        if let Some(version) = manifest.get("version").and_then(Value::as_str)
            && version != MANIFEST_VERSION
        {
            return Err(SchemaValidationError::UnsupportedVersion(
                version.to_string(),
            ));
        }
        match jsonschema::validate(&self.schema, manifest) {
            Ok(()) => Ok(()),
            Err(error) => {
                let msg = format!(
                    "at '{}' (schema: '{}'): {:?}",
                    error.instance_path(),
                    error.schema_path(),
                    error.kind()
                );
                Err(SchemaValidationError::Invalid(msg))
            }
        }
    }

    /// Load the embedded manifest schema.
    fn load_embedded_schema() -> Result<Value, SchemaValidationError> {
        let schema_str = include_str!("../../../schemas/manifest_schema.json");
        serde_json::from_str(schema_str)
            .map_err(|e| SchemaValidationError::LoadError(format!("Failed to parse schema: {}", e)))
    }
}

impl Default for SchemaValidator {
    fn default() -> Self {
        match Self::new() {
            Ok(validator) => validator,
            Err(_) => Self {
                schema: Value::Null,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;
    use serde_json::json;

    #[test]
    fn it_should_load_the_schema() {
        let result = SchemaValidator::new();
        assert!(result.is_ok(), "Embedded schema should load successfully");
    }

    #[test]
    fn it_should_accept_a_minimal_manifest() {
        let validator = SchemaValidator::new().expect("Schema should load");
        let manifest = json!({
            "version": "2.0",
            "data": {}
        });
        assert!(validator.validate(&manifest).is_ok());
    }

    #[test]
    fn it_should_reject_a_manifest_without_a_version() {
        let validator = SchemaValidator::new().expect("Schema should load");
        let manifest = json!({
            "data": {}
        });
        assert!(validator.validate(&manifest).is_err());
    }

    #[test]
    fn it_should_reject_a_manifest_without_data() {
        let validator = SchemaValidator::new().expect("Schema should load");
        let manifest = json!({
            "version": "2.0"
        });
        assert!(validator.validate(&manifest).is_err());
    }

    #[test]
    fn it_should_reject_an_invalid_version_value() {
        let validator = SchemaValidator::new().expect("Schema should load");
        let manifest = json!({
            "version": "3.0",
            "data": {}
        });
        assert!(validator.validate(&manifest).is_err());
    }

    #[test]
    fn it_should_accept_a_manifest_with_manufacturers() {
        let validator = SchemaValidator::new().expect("Schema should load");
        let manifest = json!({
            "version": "2.0",
            "data": {
                "manufacturers": [
                    {
                        "id": "trn:manufacturer:marklin",
                        "name": "Märklin"
                    }
                ]
            }
        });
        assert!(validator.validate(&manifest).is_ok());
    }

    #[test]
    fn it_should_accept_a_manifest_with_railway_companies() {
        let validator = SchemaValidator::new().expect("Schema should load");
        let manifest = json!({
            "version": "2.0",
            "data": {
                "railwayCompanies": [
                    {
                        "id": "trn:railway-company:deutsche-bahn",
                        "name": "Deutsche Bahn",
                        "countryCode": "DE"
                    }
                ]
            }
        });
        assert!(validator.validate(&manifest).is_ok());
    }

    #[test]
    fn it_should_accept_every_track_measure_that_was_ever_exported() {
        let validator = SchemaValidator::new().expect("the schema should load");
        for measure in [json!(231), json!(111.06), json!(0), json!(-5)] {
            let manifest = json!({
                "version": "2.0",
                "exportDate": "2026-01-15T10:00:00Z",
                "data": {
                    "manufacturers": [{ "id": "trn:manufacturer:acme", "name": "ACME" }],
                    "trackProducts": [{
                        "trackId": "trn:track:acme:1", "manufacturerId": "trn:manufacturer:acme",
                        "productCode": "1", "withRoadbed": false,
                        "length": measure, "radius": measure
                    }]
                }
            });
            assert_eq!(
                validator.validate(&manifest).map_err(|e| e.to_string()),
                Ok(())
            );
        }
    }

    #[test]
    fn it_should_refuse_archives_in_the_old_format() {
        let validator = SchemaValidator::new().expect("Schema should load");
        let result = validator.validate(&json!({ "version": "1.0", "data": {} }));
        assert!(matches!(
            result,
            Err(SchemaValidationError::UnsupportedVersion(version)) if version == "1.0"
        ));
    }

    #[test]
    fn it_should_create_a_default_validator() {
        let validator = SchemaValidator::default();
        let manifest = json!({
            "version": "2.0",
            "data": {}
        });
        assert!(validator.validate(&manifest).is_ok());
    }
}
