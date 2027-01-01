use crate::backup::domain::ManifestDto;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use specta::Type;
use std::path::PathBuf;
use std::sync::Arc;
use tempfile::TempPath;
use uuid::Uuid;

/// Represents the state of an import session.
#[derive(Debug, Clone, Serialize, Deserialize, Type, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum ImportState {
    /// Initial state after file selection
    Pending,
    /// Manifest extracted and parsed
    Analyzed,
    /// Schema validation complete
    Validated,
    /// Preview generated with duplicate detection
    Previewed,
    /// Import in progress
    Importing,
    /// Import completed successfully
    Completed,
    /// Import failed or aborted
    Failed { reason: String },
}

/// Archive format detection.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, Type, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum ArchiveFormat {
    Zip,
    TarGz,
}

/// An active import session.
#[derive(Debug, Clone)]
pub struct ImportSession {
    /// Unique session identifier
    pub id: String,
    /// Path to the original archive file
    pub source_path: PathBuf,
    /// Set when `source_path` is a copy made for this import. The file is deleted when the session
    /// no longer needs it.
    pub copy: Option<Arc<TempPath>>,
    /// Archive format detected
    pub format: ArchiveFormat,
    /// Current state of the session
    pub state: ImportState,
    /// Session timestamps
    pub created_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    /// Validated and parsed manifest — cached after `analyze_import_package` to avoid
    /// re-extracting and re-parsing the archive on every subsequent pipeline phase.
    pub validated_manifest: Option<ManifestDto>,
}

impl ImportSession {
    /// Create a new import session.
    pub fn new(source_path: PathBuf, format: ArchiveFormat) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            source_path,
            copy: None,
            format,
            state: ImportState::Pending,
            created_at: Utc::now(),
            completed_at: None,
            validated_manifest: None,
        }
    }

    /// Keep the copy of the archive that `source_path` points to, until the import completes.
    pub fn keep_copy(&mut self, copy: TempPath) {
        self.copy = Some(Arc::new(copy));
    }

    /// Transition to the next state.
    pub fn transition(&mut self, new_state: ImportState) {
        self.state = new_state;
        if matches!(
            self.state,
            ImportState::Completed | ImportState::Failed { .. }
        ) {
            self.completed_at = Some(Utc::now());
        }
        if self.state == ImportState::Completed {
            self.copy = None;
        }
    }

    /// Check if the session is in a terminal state.
    pub fn is_complete(&self) -> bool {
        matches!(
            self.state,
            ImportState::Completed | ImportState::Failed { .. }
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn it_should_create_an_import_session() {
        let path = PathBuf::from("/tmp/test.zip");
        let session = ImportSession::new(path.clone(), ArchiveFormat::Zip);
        assert_eq!(session.source_path, path);
        assert_eq!(session.format, ArchiveFormat::Zip);
        assert_eq!(session.state, ImportState::Pending);
        assert!(session.completed_at.is_none());
    }

    #[test]
    fn it_should_transition_an_import_session() {
        let mut session = ImportSession::new(PathBuf::from("/tmp/test.zip"), ArchiveFormat::Zip);
        session.transition(ImportState::Analyzed);
        assert_eq!(session.state, ImportState::Analyzed);
        assert!(session.completed_at.is_none());
    }

    #[test]
    fn it_should_complete_an_import_session() {
        let mut session = ImportSession::new(PathBuf::from("/tmp/test.zip"), ArchiveFormat::Zip);
        session.transition(ImportState::Completed);
        assert_eq!(session.state, ImportState::Completed);
        assert!(session.completed_at.is_some());
        assert!(session.is_complete());
    }

    #[test]
    fn it_should_fail_an_import_session() {
        let mut session = ImportSession::new(PathBuf::from("/tmp/test.zip"), ArchiveFormat::Zip);
        session.transition(ImportState::Failed {
            reason: "Test error".to_string(),
        });
        assert!(session.is_complete());
    }
}
