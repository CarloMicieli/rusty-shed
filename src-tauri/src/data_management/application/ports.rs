use crate::data_management::domain::{
    DataContainerDto, DataManagementError, DuplicateCheckResult, ExportEntitySelection,
    ExportPreview, ImageFailure, ImportIssue, ImportWarning, RecordCounts,
};
use async_trait::async_trait;
use serde_json::Value;
use std::path::Path;

/// All duplicate-check results grouped for a single import run.
#[derive(Debug, Clone, Default)]
pub struct AllDuplicates {
    pub manufacturer_dupes: DuplicateCheckResult,
    pub railway_company_dupes: DuplicateCheckResult,
    pub railway_model_dupes: DuplicateCheckResult,
    pub collection_item_dupes: DuplicateCheckResult,
    pub owned_rolling_stock_dupes: DuplicateCheckResult,
    pub seller_dupes: DuplicateCheckResult,
    pub track_product_dupes: DuplicateCheckResult,
    pub track_inventory_dupes: DuplicateCheckResult,
    pub scenery_product_dupes: DuplicateCheckResult,
    pub scenery_inventory_dupes: DuplicateCheckResult,
    pub spare_product_dupes: DuplicateCheckResult,
    pub maintenance_card_dupes: DuplicateCheckResult,
    pub publication_dupes: DuplicateCheckResult,
    pub formation_category_dupes: DuplicateCheckResult,
    pub train_formation_dupes: DuplicateCheckResult,
    pub prototype_dupes: DuplicateCheckResult,
    pub livery_dupes: DuplicateCheckResult,
    pub wishlist_dupes: DuplicateCheckResult,
    pub decoder_dupes: DuplicateCheckResult,
    pub decoder_purchase_dupes: DuplicateCheckResult,
    pub digital_roster_dupes: DuplicateCheckResult,
    pub budget_dupes: DuplicateCheckResult,
    pub extra_budget_dupes: DuplicateCheckResult,
    /// Models repeated in the archive, or sharing a product code
    pub model_warnings: Vec<ImportWarning>,
}

/// Statistics returned after all records have been persisted.
pub struct PersistResult {
    pub added: RecordCounts,
    pub skipped: RecordCounts,
    pub images_imported: u32,
    pub images_failed: Vec<ImageFailure>,
    /// Records that could not be imported as they are
    pub issues: Vec<ImportIssue>,
}

/// Port that abstracts database access for the import use cases.
///
/// Implementations live in the infrastructure layer (e.g., `SqliteImportRepository`).
/// A fake/stub implementation can be provided in tests so use cases run without a real DB.
#[async_trait]
pub trait ImportRepository: Send + Sync {
    /// Run all duplicate checks and return the combined results.
    async fn check_duplicates(
        &self,
        data: &DataContainerDto,
    ) -> Result<AllDuplicates, DataManagementError>;

    /// Persist all new records (using `duplicates` to skip existing ones),
    /// then copy images from the archive.
    ///
    /// The database writes are performed in a single atomic transaction that is committed
    /// before any file I/O begins.
    async fn persist(
        &self,
        data: &DataContainerDto,
        duplicates: &AllDuplicates,
        archive_path: &Path,
        media_dir: &Path,
    ) -> Result<PersistResult, DataManagementError>;
}

/// Port for database export operations.
///
/// Abstracts low-level database access for export and preview operations.
#[async_trait]
pub trait DatabaseExportAccessPort: Send + Sync {
    /// Count records in the database that match the given selection.
    ///
    /// Returns the count for each entity type selected.
    async fn get_export_preview(
        &self,
        selection: &ExportEntitySelection,
    ) -> Result<ExportPreview, DataManagementError>;

    /// Export the entire database to a file using VACUUM INTO.
    ///
    /// # Arguments
    /// * `destination_path` - Target file path for the exported database
    ///
    /// # Returns
    /// A tuple of (file_path, file_size_bytes, duration_ms)
    async fn export_database(
        &self,
        destination_path: &Path,
    ) -> Result<(String, u64, u64), DataManagementError>;
}

/// Port for file-based database import operations.
///
/// Abstracts file system operations for importing databases.
#[async_trait]
pub trait DatabaseImportAccessPort: Send + Sync {
    /// Import (restore) a database from a backup file.
    ///
    /// # Arguments
    /// * `source_path` - Path to the backup file to import
    /// * `destination_path` - Path to overwrite with the backup
    /// * `confirmation` - Confirmation token (must match expected value)
    ///
    /// # Returns
    /// A tuple of (file_path, file_size_bytes, duration_ms, requires_restart)
    async fn import_database(
        &self,
        source_path: &Path,
        destination_path: &Path,
        confirmation: &str,
    ) -> Result<(String, u64, u64, bool), DataManagementError>;
}

/// Port for archive and package manipulation operations.
///
/// Abstracts low-level archive I/O, schema validation, and manifest processing.
#[async_trait]
pub trait PackageManipulationPort: Send + Sync {
    /// Extract the manifest JSON from an archive file.
    ///
    /// Supports both ZIP and tar.gz formats.
    async fn extract_manifest(&self, package_path: &Path) -> Result<Vec<u8>, DataManagementError>;

    /// Normalize manifest values to canonical form.
    ///
    /// Converts old enum formats (SCREAMING_SNAKE_CASE) to expected schema format.
    fn normalize_manifest(&self, manifest: &mut Value) -> Result<(), DataManagementError>;

    /// Validate a manifest against the schema.
    ///
    /// Returns detailed error messages if validation fails.
    async fn validate_manifest(&self, manifest: &Value) -> Result<(), DataManagementError>;

    /// Collect media files from an archive for import.
    ///
    /// Returns paths to all image files in the archive.
    async fn collect_media_files(
        &self,
        package_path: &Path,
        media_entries: &[String],
    ) -> Result<Vec<(String, Vec<u8>)>, DataManagementError>;

    /// Create an export archive with the given manifest and media files.
    ///
    /// Returns the path to the created archive.
    async fn create_archive(
        &self,
        output_dir: &Path,
        manifest: &serde_json::Value,
        media_files: Vec<(String, Vec<u8>)>,
        filename: &str,
    ) -> Result<String, DataManagementError>;

    /// List all files in an archive.
    ///
    /// Returns a vec of file paths within the archive.
    async fn list_archive_files(
        &self,
        archive_path: &Path,
    ) -> Result<Vec<String>, DataManagementError>;

    /// Check if a file has a valid image extension.
    ///
    /// Valid extensions: .png, .jpg, .jpeg
    fn is_valid_image_extension(&self, filename: &str) -> bool;
}
