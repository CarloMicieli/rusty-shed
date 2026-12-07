//! Error adapter for converting domain backup errors to Tauri command responses.
//!
//! This module implements the error conversion between the domain layer's
//! `DatabaseBackupError` and the infrastructure layer's `CommandError`.
//! This conversion lives in the interface layer to maintain clean architecture:
//! the domain layer should not know about infrastructure types like CommandError.

use crate::core::infrastructure::error::CommandError;
use crate::data_management::domain::backup_errors::DatabaseBackupError;

impl From<DatabaseBackupError> for CommandError {
    /// Converts domain backup errors to Tauri command response errors.
    ///
    /// Maps domain-specific error variants to appropriate command error types
    /// that can be serialized and sent to the frontend.
    fn from(err: DatabaseBackupError) -> Self {
        match err {
            DatabaseBackupError::InvalidPath(msg) => {
                CommandError::validation_field("destination_path", msg)
            }
            DatabaseBackupError::InvalidDatabase(msg) => {
                CommandError::validation_field("source_path", msg)
            }
            DatabaseBackupError::IncompatibleSchema(msg) => {
                CommandError::validation_field("source_path", msg)
            }
            DatabaseBackupError::ConfirmationFailed(msg) => {
                CommandError::validation_field("confirmation", msg)
            }
            DatabaseBackupError::PermissionDenied(msg) => CommandError::permission_denied(msg),
            _ => CommandError::unknown(err.to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_path_maps_to_destination_path_validation_error() {
        let msg = "missing folder".to_string();
        let err: CommandError = DatabaseBackupError::InvalidPath(msg.clone()).into();

        match err {
            CommandError::ValidationError { fields, .. } => {
                let errors = fields
                    .get("destination_path")
                    .expect("destination_path field should exist");
                assert_eq!(errors.len(), 1);
                assert_eq!(errors[0].message.as_deref(), Some(msg.as_str()));
            }
            other => panic!("expected ValidationError, got {other:?}"),
        }
    }

    #[test]
    fn invalid_database_maps_to_source_path_validation_error() {
        let msg = "not sqlite".to_string();
        let err: CommandError = DatabaseBackupError::InvalidDatabase(msg.clone()).into();

        match err {
            CommandError::ValidationError { fields, .. } => {
                let errors = fields
                    .get("source_path")
                    .expect("source_path field should exist");
                assert_eq!(errors.len(), 1);
                assert_eq!(errors[0].message.as_deref(), Some(msg.as_str()));
            }
            other => panic!("expected ValidationError, got {other:?}"),
        }
    }

    #[test]
    fn incompatible_schema_maps_to_source_path_validation_error() {
        let msg = "schema mismatch".to_string();
        let err: CommandError = DatabaseBackupError::IncompatibleSchema(msg.clone()).into();

        match err {
            CommandError::ValidationError { fields, .. } => {
                let errors = fields
                    .get("source_path")
                    .expect("source_path field should exist");
                assert_eq!(errors.len(), 1);
                assert_eq!(errors[0].message.as_deref(), Some(msg.as_str()));
            }
            other => panic!("expected ValidationError, got {other:?}"),
        }
    }

    #[test]
    fn confirmation_failed_maps_to_confirmation_validation_error() {
        let msg = "must type CONFIRM".to_string();
        let err: CommandError = DatabaseBackupError::ConfirmationFailed(msg.clone()).into();

        match err {
            CommandError::ValidationError { fields, .. } => {
                let errors = fields
                    .get("confirmation")
                    .expect("confirmation field should exist");
                assert_eq!(errors.len(), 1);
                assert_eq!(errors[0].message.as_deref(), Some(msg.as_str()));
            }
            other => panic!("expected ValidationError, got {other:?}"),
        }
    }

    #[test]
    fn permission_denied_maps_to_permission_denied() {
        let msg = "access denied".to_string();
        let err: CommandError = DatabaseBackupError::PermissionDenied(msg.clone()).into();

        match err {
            CommandError::PermissionDenied {
                message: actual, ..
            } => assert_eq!(actual, msg),
            other => panic!("expected PermissionDenied, got {other:?}"),
        }
    }

    #[test]
    fn fallback_variants_map_to_unknown() {
        let variants = vec![
            DatabaseBackupError::DatabaseError("db failure".to_string()),
            DatabaseBackupError::FileSystemError("io failure".to_string()),
            DatabaseBackupError::OperationInProgress,
        ];

        for variant in variants {
            let err: CommandError = variant.into();
            match err {
                CommandError::Unknown { message, .. } => assert!(!message.is_empty()),
                other => panic!("expected Unknown, got {other:?}"),
            }
        }
    }
}
