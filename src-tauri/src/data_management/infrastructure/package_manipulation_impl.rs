use crate::data_management::application::ports::PackageManipulationPort;
use crate::data_management::domain::DataManagementError;
use crate::data_management::infrastructure::schema_validator::SchemaValidationError;
use crate::data_management::infrastructure::{ArchiveExtractor, Normalizer, SchemaValidator};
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
    async fn extract_manifest(&self, package_path: &Path) -> Result<Vec<u8>, DataManagementError> {
        ArchiveExtractor::extract_manifest(package_path)
            .map_err(|e| DataManagementError::Unknown(e.to_string()))
    }

    fn normalize_manifest(&self, manifest: &mut Value) -> Result<(), DataManagementError> {
        Normalizer::normalize_manifest(manifest);
        Ok(())
    }

    async fn validate_manifest(&self, manifest: &Value) -> Result<(), DataManagementError> {
        let validator =
            SchemaValidator::new().map_err(|e| DataManagementError::Unknown(e.to_string()))?;
        validator.validate(manifest).map_err(|e| match e {
            SchemaValidationError::UnsupportedVersion(version) => {
                DataManagementError::UnsupportedVersion(version)
            }
            e => DataManagementError::Unknown(e.to_string()),
        })
    }

    async fn collect_media_files(
        &self,
        package_path: &Path,
        media_entries: &[String],
    ) -> Result<Vec<(String, Vec<u8>)>, DataManagementError> {
        // This would be implemented by calling infrastructure functions
        // For now, return empty - the actual implementation depends on
        // the media collector infrastructure
        let _ = (package_path, media_entries);
        Ok(Vec::new())
    }

    async fn create_archive(
        &self,
        output_dir: &Path,
        manifest: &serde_json::Value,
        media_files: Vec<(String, Vec<u8>)>,
        filename: &str,
    ) -> Result<String, DataManagementError> {
        // This would be implemented by calling infrastructure functions
        // For now, return a placeholder - the actual implementation depends on
        // the archive writer infrastructure
        let _ = (output_dir, manifest, media_files, filename);
        Ok("archive.zip".to_string())
    }

    async fn list_archive_files(
        &self,
        archive_path: &Path,
    ) -> Result<Vec<String>, DataManagementError> {
        ArchiveExtractor::list_files_async(archive_path.to_path_buf())
            .await
            .map_err(|e| DataManagementError::Unknown(e.to_string()))
    }

    fn is_valid_image_extension(&self, filename: &str) -> bool {
        ArchiveExtractor::is_valid_image_extension(filename)
    }
}
