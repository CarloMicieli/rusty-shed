use crate::backup::application::ports::PackageManipulationPort;
use crate::backup::domain::BackupError;
use crate::backup::infrastructure::schema_validator::SchemaValidationError;
use crate::backup::infrastructure::{ArchiveExtractor, Normalizer, SchemaValidator};
use async_trait::async_trait;
use serde_json::Value;
use std::path::Path;

/// Infrastructure implementation of package manipulation operations.
///
/// Wraps archive and schema manipulation utilities to provide a clean interface
/// for the application layer without direct infrastructure imports.
pub struct InfrastructurePackageManipulation;

#[async_trait]
impl PackageManipulationPort for InfrastructurePackageManipulation {
    async fn extract_manifest(&self, package_path: &Path) -> Result<Vec<u8>, BackupError> {
        ArchiveExtractor::extract_manifest(package_path)
            .map_err(|e| BackupError::Unknown(e.to_string()))
    }

    fn normalize_manifest(&self, manifest: &mut Value) -> Result<(), BackupError> {
        Normalizer::normalize_manifest(manifest);
        Ok(())
    }

    async fn validate_manifest(&self, manifest: &Value) -> Result<(), BackupError> {
        let validator = SchemaValidator::new().map_err(|e| BackupError::Unknown(e.to_string()))?;
        validator.validate(manifest).map_err(|e| match e {
            SchemaValidationError::UnsupportedVersion(version) => {
                BackupError::UnsupportedVersion(version)
            }
            e => BackupError::Unknown(e.to_string()),
        })
    }

    async fn list_archive_files(&self, archive_path: &Path) -> Result<Vec<String>, BackupError> {
        ArchiveExtractor::list_files_async(archive_path.to_path_buf())
            .await
            .map_err(|e| BackupError::Unknown(e.to_string()))
    }

    fn is_valid_image_extension(&self, filename: &str) -> bool {
        ArchiveExtractor::is_valid_image_extension(filename)
    }
}
