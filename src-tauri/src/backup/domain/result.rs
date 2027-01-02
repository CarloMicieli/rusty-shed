use crate::backup::domain::{ImportIssue, ImportWarning, RecordCounts};
use serde::{Deserialize, Serialize};
use specta::Type;

/// Result of a completed import operation.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ImportResult {
    /// Session that was executed
    pub session_id: String,
    /// Records successfully added
    pub added: RecordCounts,
    /// Records skipped (duplicates)
    pub skipped: RecordCounts,
    /// Images successfully imported
    pub images_imported: u32,
    /// Images that failed (with reasons)
    pub images_failed: Vec<ImageFailure>,
    /// Total execution duration in milliseconds
    pub duration_ms: u64,
    /// Any warnings during import
    pub warnings: Vec<ImportWarning>,
    /// Records that could not be imported as they are
    pub issues: Vec<ImportIssue>,
}

/// Details about a failed image import.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ImageFailure {
    pub filename: String,
    pub reason: String,
}

impl ImageFailure {
    /// Create a new image failure.
    pub fn new(filename: impl Into<String>, reason: impl Into<String>) -> Self {
        Self {
            filename: filename.into(),
            reason: reason.into(),
        }
    }
}

/// Result of a completed export operation.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ExportResult {
    /// Path to the created archive
    pub archive_path: String,
    /// File size in bytes
    pub file_size_bytes: u64,
    /// Number of records exported
    pub records_exported: u32,
    /// Any warnings during export
    pub warnings: Vec<String>,
}

impl ExportResult {
    /// Create a new export result
    pub fn new(archive_path: String, file_size_bytes: u64, records_exported: u32) -> Self {
        ExportResult {
            archive_path,
            file_size_bytes,
            records_exported,
            warnings: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn it_should_create_an_image_failure() {
        let failure = ImageFailure::new("test.jpg", "Not found");
        assert_eq!(failure.filename, "test.jpg");
        assert_eq!(failure.reason, "Not found");
    }
}
