use crate::backup::domain::{ImportWarning, RecordCounts, ValidationError};
use serde::{Deserialize, Serialize};
use specta::Type;

/// Export preview information
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ExportPreview {
    pub railway_model_count: u32,
    pub collection_item_count: u32,
    pub seller_count: u32,
    pub maintenance_log_count: u32,
    pub dcc_roster_count: u32,
    pub train_formation_count: u32,
    pub image_count: u32,
    pub orphaned_image_count: u32,
    pub estimated_size_bytes: u64,
    pub warnings: Vec<String>,
}

impl ExportPreview {
    /// Create a new export preview
    pub fn new() -> Self {
        ExportPreview {
            railway_model_count: 0,
            collection_item_count: 0,
            seller_count: 0,
            maintenance_log_count: 0,
            dcc_roster_count: 0,
            train_formation_count: 0,
            image_count: 0,
            orphaned_image_count: 0,
            estimated_size_bytes: 0,
            warnings: Vec::new(),
        }
    }
}

impl Default for ExportPreview {
    fn default() -> Self {
        Self::new()
    }
}

/// Details of duplicate records found during preview
#[derive(Debug, Clone, Serialize, Deserialize, Type, Default)]
#[serde(rename_all = "camelCase")]
pub struct DuplicateDetails {
    /// Duplicate manufacturer names
    pub manufacturers: Vec<String>,
    /// Duplicate railway model IDs
    pub railway_models: Vec<String>,
    /// Duplicate collection item IDs
    pub collection_items: Vec<String>,
    /// Duplicate seller names
    pub sellers: Vec<String>,
    /// Duplicate track product TRN identifiers
    pub track_products: Vec<String>,
    /// Duplicate track inventory IDs
    pub track_inventories: Vec<String>,
    /// Duplicate scenery product IDs
    pub scenery_products: Vec<String>,
    /// Duplicate scenery inventory IDs
    pub scenery_inventories: Vec<String>,
    /// Duplicate spare product IDs
    pub spare_products: Vec<String>,
    /// Duplicate publication IDs
    pub publications: Vec<String>,
    /// Duplicate train formation names
    pub train_formations: Vec<String>,
    /// Duplicate wishlist names
    pub wishlists: Vec<String>,
    /// Duplicate decoder IDs
    pub decoders: Vec<String>,
    /// Duplicate decoder purchase IDs
    pub decoder_purchases: Vec<String>,
    /// Duplicate digital roster entries (by owned_rolling_stock_id)
    pub digital_rolling_stocks: Vec<String>,
}

/// Preview of import before confirmation.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ImportPreview {
    /// Total records found in manifest
    pub total_records: RecordCounts,
    /// Records that will be imported (new)
    pub new_records: RecordCounts,
    /// Records that will be skipped (duplicates)
    pub duplicate_records: RecordCounts,
    /// Specific duplicate record identifiers
    pub duplicate_details: DuplicateDetails,
    /// Validation errors (blocking)
    pub errors: Vec<ValidationError>,
    /// Warnings (non-blocking)
    pub warnings: Vec<ImportWarning>,
}

impl ImportPreview {
    /// Create a new import preview.
    pub fn new() -> Self {
        Self {
            total_records: RecordCounts::new(),
            new_records: RecordCounts::new(),
            duplicate_records: RecordCounts::new(),
            duplicate_details: DuplicateDetails::default(),
            errors: Vec::new(),
            warnings: Vec::new(),
        }
    }

    /// Check if import can proceed (no blocking errors).
    pub fn can_import(&self) -> bool {
        self.errors.is_empty()
    }

    /// Get the count of blocking errors.
    pub fn error_count(&self) -> usize {
        self.errors.len()
    }

    /// Get the count of warnings.
    pub fn warning_count(&self) -> usize {
        self.warnings.len()
    }
}

impl Default for ImportPreview {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn it_should_allow_the_import_without_errors() {
        let preview = ImportPreview::new();
        assert!(preview.can_import());
    }

    #[test]
    fn it_should_block_the_import_when_there_are_errors() {
        let mut preview = ImportPreview::new();
        preview
            .errors
            .push(ValidationError::new("test", "code", "msg"));
        assert!(!preview.can_import());
    }

    #[test]
    fn it_should_count_preview_warnings() {
        let mut preview = ImportPreview::new();
        preview
            .warnings
            .push(ImportWarning::missing_image("test.jpg"));
        preview
            .warnings
            .push(ImportWarning::missing_image("test2.jpg"));
        assert_eq!(preview.warning_count(), 2);
    }
}
