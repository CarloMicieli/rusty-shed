use async_trait::async_trait;
use serde_json::Value;
use std::path::{Path, PathBuf};

use crate::data_management::domain::{ExportEntitySelection, ExportError};

/// Repository contract for export read-model data access.
///
/// The application export use case depends on this abstraction instead of a
/// concrete database implementation.
#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait ExportRepository: Send + Sync {
    /// Build the full export manifest for the selected entities.
    async fn build_manifest(
        &self,
        selection: &ExportEntitySelection,
        media_dir: &Path,
    ) -> Result<Value, ExportError>;

    /// Collect media files that must be included in the exported archive.
    async fn collect_media_files(
        &self,
        selection: &ExportEntitySelection,
        media_dir: &Path,
    ) -> Result<Vec<PathBuf>, ExportError>;

    /// Validate that sufficient disk space is available.
    async fn validate_disk_space(
        &self,
        destination_dir: &Path,
        estimated_size_bytes: u64,
    ) -> Result<(), ExportError>;

    /// Create an archive file containing a manifest and media files.
    async fn create_archive(
        &self,
        dest_dir: &Path,
        manifest: &Value,
        media_files: Vec<PathBuf>,
        filename: &str,
    ) -> Result<PathBuf, ExportError>;
}

/// Unit-of-work extension for export operations.
pub trait ExportUowExt: Send {
    /// Returns an export repository bound to the current unit of work.
    fn export_repo(&mut self) -> Box<dyn ExportRepository + '_>;
}
