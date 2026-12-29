use crate::core::domain::ErrorId;
use crate::core::domain::identifiers::IdParseError;
use crate::core::domain::validation::ValidationError;
use std::borrow::Cow;
use std::collections::HashMap;

/// Why an exchange rate could not be obtained.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, specta::Type)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ExchangeRateFailure {
    /// The provider did not answer, e.g. because there is no connection.
    Unreachable,
    /// The provider has no rate for the currencies on that day.
    NoRate,
    /// The answer of the provider could not be used.
    InvalidResponse,
}

/// Why a change was refused, for the interface to explain it in the language of the user.
///
/// The message of the error is for the log. A refusal that the user can meet needs a reason here.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, specta::Type)]
#[serde(tag = "code", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RefusalReason {
    /// The record came with the app.
    Protected,
    /// Other records use it.
    InUse,
    /// The name of a record that came with the app cannot change.
    NameLocked,
    DuplicateName,
    /// The manufacturer already has a product with the code.
    DuplicateCode,
    /// The same record exists, whatever makes it the same.
    AlreadyExists,
    /// Two manufacturers cannot be merged, as both have the product.
    SharedProduct {
        product: String,
    },
    /// The livery belongs to another railway company.
    ForeignLivery,
    /// The company and the category of a prototype in use cannot change.
    PrototypeLocked,
    /// Another vehicle has the DCC address.
    AddressInUse,
    OutOfStock,
    /// The purchases of a decoder must cover the units installed.
    DecodersInstalled {
        units: i64,
    },
    DecoderMismatch {
        decoder: String,
        socket: String,
    },
    /// The currency cannot change while there are purchases.
    CurrencyLocked,
    /// The deposit is higher than the total price.
    DepositTooHigh,
    AlreadySold,
    PurchaseRecorded,
    /// The item of the wishlist was already bought, or is ignored.
    ItemNotWanted,
    /// Another change was saved in the meantime.
    ModifiedElsewhere,
    /// The first year comes after the last one.
    InvalidYears,
    /// The vehicle is of another kind than its place in the formation.
    IncompatibleVehicle,
    /// The vehicle already has another place in the same formation.
    VehicleInFormation,
    InvalidImage,
    /// The backup comes from an unsupported version of the app.
    UnsupportedVersion,
    InvalidPackage {
        detail: String,
    },
    /// The cloud backup has no Google account.
    NotConnected,
    Offline,
    /// The user did not finish signing in to Google.
    SignInCancelled,
    SignInTimeout,
    /// Google no longer accepts the sign-in: the account has to be connected again.
    SignInExpired,
    /// The backup has to wait for an import.
    ImportInProgress,
    /// The backup is not a database.
    DamagedBackup,
    /// The platform lacks the feature.
    NotSupported,
    /// Nothing the user can meet or solve.
    Other,
}

/// This enum categorizes errors to help the Interface layer decide
/// how to present failures to the user.
#[derive(thiserror::Error, Debug)]
pub enum DomainError {
    /// Indicates that the input data was structurally or logically invalid.
    ///
    /// **Source:** Usually triggered during the mapping from a Command DTO
    /// to a Domain Params struct (e.g., an invalid email format or empty item list).
    ///
    /// Prefer [`DomainError::validation_general`] for new code, which stores the
    /// message in the structured `ValidationError` map under `_general` and is
    /// consistent with the field-level `ValidationError` shape the frontend expects.
    #[error("Validation failed: {message}")]
    Validation { id: ErrorId, message: String },

    /// Indicates a failure within the persistence or infrastructure layer.
    ///
    /// **Source:** Triggered by the [`InvoiceRepository`] during database
    /// operations like unique constraint violations or connection timeouts.
    ///
    /// *Note:* In production, the raw error should be logged, but a generic
    /// message may be shown to the user for security.
    #[error("Internal persistence error: {message}")]
    Infrastructure { id: ErrorId, message: String },

    /// Indicates that a requested resource was not found.
    ///
    /// **Source:** Triggered by Use Cases or Repositories when a specific
    /// ID does not exist in the system.
    #[error("Resource not found: {resource}")]
    NotFound {
        id: ErrorId,
        /// The type of resource (e.g., "Invoice")
        resource: String,
        /// The identifier that was searched for
        identifier: String,
    },

    /// Indicates a violation of a specific business invariant.
    ///
    /// **Source:** Triggered by Domain Entities or Use Cases (e.g.,
    /// "Cannot cancel an invoice that has already been paid").
    #[error("Business rule violation: {message}")]
    BusinessRule {
        id: ErrorId,
        reason: RefusalReason,
        message: String,
    },

    /// Validation error with field-specific messages.
    ///
    /// The map contains field names as keys and error messages as values.
    /// This allows the frontend to display validation errors next to the appropriate form fields.
    /// Example: `{"email": "Invalid email format", "age": "Must be at least 18"}`
    #[error("validation error: {fields:?}")]
    ValidationError {
        id: ErrorId,
        fields: HashMap<String, Vec<ValidationError>>,
    },

    /// Indicates an invalid identifier format or parsing error.
    ///
    /// **Source:** Triggered when attempting to parse a string into an identifier
    /// and the format is invalid or the prefix doesn't match.
    #[error("Invalid identifier: {error}")]
    InvalidIdentifier { id: ErrorId, error: IdParseError },

    /// Indicates a conflict with existing data (e.g., a unique constraint violation).
    ///
    /// **Source:** Triggered when an operation would produce a duplicate entry.
    #[error("Conflict: {message}")]
    Conflict {
        id: ErrorId,
        reason: RefusalReason,
        message: String,
    },

    /// The exchange rate needed to value a purchase could not be obtained.
    #[error("Exchange rate unavailable: {message}")]
    ExchangeRateUnavailable {
        id: ErrorId,
        reason: ExchangeRateFailure,
        message: String,
    },
}

impl DomainError {
    /// Return the identifier associated with this error occurrence.
    pub fn error_id(&self) -> ErrorId {
        match self {
            Self::Validation { id, .. }
            | Self::Infrastructure { id, .. }
            | Self::NotFound { id, .. }
            | Self::BusinessRule { id, .. }
            | Self::ValidationError { id, .. }
            | Self::InvalidIdentifier { id, .. }
            | Self::Conflict { id, .. }
            | Self::ExchangeRateUnavailable { id, .. } => id.clone(),
        }
    }

    /// Create a general validation error.
    pub fn validation(message: impl Into<String>) -> Self {
        Self::Validation {
            id: ErrorId::generate(),
            message: message.into(),
        }
    }

    /// Create an infrastructure error.
    pub fn infrastructure(message: impl Into<String>) -> Self {
        Self::Infrastructure {
            id: ErrorId::generate(),
            message: message.into(),
        }
    }

    /// Create a not-found error.
    pub fn not_found(resource: impl Into<String>, identifier: impl Into<String>) -> Self {
        Self::NotFound {
            id: ErrorId::generate(),
            resource: resource.into(),
            identifier: identifier.into(),
        }
    }

    /// Create a business-rule violation.
    pub fn business_rule(reason: RefusalReason, message: impl Into<String>) -> Self {
        Self::BusinessRule {
            reason,
            id: ErrorId::generate(),
            message: message.into(),
        }
    }

    /// Create a conflict error.
    pub fn conflict(reason: RefusalReason, message: impl Into<String>) -> Self {
        Self::Conflict {
            reason,
            id: ErrorId::generate(),
            message: message.into(),
        }
    }

    /// Create an error for an exchange rate that could not be obtained.
    pub fn exchange_rate(reason: ExchangeRateFailure, message: impl Into<String>) -> Self {
        Self::ExchangeRateUnavailable {
            id: ErrorId::generate(),
            reason,
            message: message.into(),
        }
    }

    /// Create field-specific validation errors.
    pub fn validation_fields(fields: HashMap<String, Vec<ValidationError>>) -> Self {
        Self::ValidationError {
            id: ErrorId::generate(),
            fields,
        }
    }

    /// Create an invalid-identifier error.
    pub fn invalid_identifier(error: IdParseError) -> Self {
        Self::InvalidIdentifier {
            id: ErrorId::generate(),
            error,
        }
    }

    /// Creates a structured validation error with a single general message stored
    /// under the `_general` sentinel key.
    ///
    /// Prefer this over `DomainError::Validation { message: msg, .. }` for new code: it produces
    /// a `ValidationError` map that the frontend can display consistently alongside
    /// field-specific validation errors.
    pub fn validation_general(msg: impl Into<String>) -> Self {
        let mut map = HashMap::new();
        map.insert(
            "_general".to_string(),
            vec![ValidationError {
                code: Cow::Borrowed("invalid"),
                message: Some(Cow::Owned(msg.into())),
                params: HashMap::new(),
            }],
        );
        DomainError::ValidationError {
            id: ErrorId::generate(),
            fields: map,
        }
    }
}

impl From<garde::Report> for DomainError {
    fn from(report: garde::Report) -> Self {
        let mut fields: HashMap<String, Vec<ValidationError>> = HashMap::new();

        for (path, error) in report.into_inner() {
            let raw = error.to_string();
            let code = extract_machine_validation_code(&raw)
                .map(Cow::Owned)
                .unwrap_or(Cow::Borrowed("invalid"));

            let message = if code.as_ref() == raw {
                None
            } else {
                Some(Cow::Owned(raw))
            };

            fields
                .entry(path.to_string())
                .or_default()
                .push(ValidationError {
                    code,
                    message,
                    params: HashMap::new(),
                });
        }

        DomainError::ValidationError {
            id: ErrorId::generate(),
            fields,
        }
    }
}

fn extract_machine_validation_code(input: &str) -> Option<String> {
    let candidate = input.trim();
    if candidate.starts_with("error_")
        && candidate
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
    {
        Some(candidate.to_string())
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use garde::Validate;
    use pretty_assertions::assert_eq;

    fn validate_magic(value: &str, _: &()) -> garde::Result {
        if value == "ok" {
            Ok(())
        } else {
            Err(garde::Error::new("error_invalid_magic"))
        }
    }

    #[derive(Validate)]
    struct InvalidFixture {
        #[garde(custom(validate_magic))]
        coded: String,
        #[garde(length(min = 3))]
        generic: String,
    }

    #[test]
    fn it_should_map_a_garde_report_to_a_structured_validation_error() {
        let fixture = InvalidFixture {
            coded: "bad".to_string(),
            generic: "x".to_string(),
        };

        let report = fixture.validate().expect_err("fixture should be invalid");
        let err = DomainError::from(report);

        match err {
            DomainError::ValidationError { fields, .. } => {
                assert_eq!(fields["coded"][0].code, "error_invalid_magic");
                assert!(fields["coded"][0].message.is_none());

                assert_eq!(fields["generic"][0].code, "invalid");
                assert!(fields["generic"][0].message.is_some());
            }
            other => panic!("expected ValidationError, got {other:?}"),
        }
    }
}
