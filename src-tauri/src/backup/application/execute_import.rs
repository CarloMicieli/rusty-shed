use crate::backup::application::ports::{ImportRepository, ImportedRecords};
use crate::backup::domain::{BackupError, ImportMode, ImportResult, ImportSession, ManifestDto};
use std::path::Path;
use std::sync::Arc;

/// Executes the import of validated package data into the database.
///
/// Delegates all duplicate checking and persistence to the injected `ImportRepository`.
/// This use case contains only orchestration logic — no raw SQL.
pub struct ExecuteImportUseCase {
    repo: Arc<dyn ImportRepository>,
}

impl ExecuteImportUseCase {
    pub fn new(repo: Arc<dyn ImportRepository>) -> Self {
        Self { repo }
    }

    /// Execute the import use case.
    ///
    /// # Returns
    /// An `ImportResult` with counts of added records, skipped duplicates, and image statistics.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute(
        &self,
        session: &ImportSession,
        manifest: &ManifestDto,
        archive_path: &Path,
        media_dir: &Path,
        mode: ImportMode,
    ) -> Result<ImportResult, BackupError> {
        let start = std::time::Instant::now();

        let ImportedRecords {
            persisted: stats,
            model_warnings,
        } = match mode {
            ImportMode::Merge => {
                let duplicates = self.repo.check_duplicates(&manifest.data).await?;
                let persisted = self
                    .repo
                    .persist(&manifest.data, &duplicates, archive_path, media_dir)
                    .await?;
                ImportedRecords {
                    persisted,
                    model_warnings: duplicates.model_warnings,
                }
            }
            ImportMode::Replace => {
                self.repo
                    .replace(&manifest.data, archive_path, media_dir)
                    .await?
            }
        };

        Ok(ImportResult {
            session_id: session.id.clone(),
            added: stats.added,
            skipped: stats.skipped,
            images_imported: stats.images_imported,
            images_failed: stats.images_failed,
            duration_ms: start.elapsed().as_millis() as u64,
            warnings: model_warnings,
            issues: stats.issues,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backup::application::ports::{AllDuplicates, PersistResult};
    use crate::backup::domain::{ArchiveFormat, DataContainerDto, RecordCounts};
    use async_trait::async_trait;
    use parking_lot::Mutex;
    use pretty_assertions::assert_eq;

    /// Remembers how the archive was imported.
    #[derive(Default)]
    struct FakeImportRepository(Mutex<Vec<ImportMode>>);

    fn nothing() -> PersistResult {
        PersistResult {
            added: RecordCounts::default(),
            skipped: RecordCounts::default(),
            images_imported: 0,
            images_failed: vec![],
            issues: vec![],
        }
    }

    #[async_trait]
    impl ImportRepository for FakeImportRepository {
        async fn check_duplicates(
            &self,
            _data: &DataContainerDto,
        ) -> Result<AllDuplicates, BackupError> {
            Ok(AllDuplicates::default())
        }

        async fn persist(
            &self,
            _data: &DataContainerDto,
            _duplicates: &AllDuplicates,
            _archive_path: &Path,
            _media_dir: &Path,
        ) -> Result<PersistResult, BackupError> {
            self.0.lock().push(ImportMode::Merge);
            Ok(nothing())
        }

        async fn count_user_records(&self) -> Result<RecordCounts, BackupError> {
            unreachable!("the preview counts the records")
        }

        async fn replace(
            &self,
            _data: &DataContainerDto,
            _archive_path: &Path,
            _media_dir: &Path,
        ) -> Result<ImportedRecords, BackupError> {
            self.0.lock().push(ImportMode::Replace);
            Ok(ImportedRecords {
                persisted: nothing(),
                model_warnings: vec![],
            })
        }
    }

    #[tokio::test]
    async fn it_should_import_the_archive_in_the_chosen_way() {
        let repo = Arc::new(FakeImportRepository::default());
        let use_case = ExecuteImportUseCase::new(repo.clone());
        let archive = Path::new("/tmp/test.zip");
        let session = ImportSession::new(archive.to_path_buf(), ArchiveFormat::Zip);
        let manifest = ManifestDto {
            schema: None,
            version: "2.0".to_string(),
            exported_at: None,
            source: None,
            data: DataContainerDto::default(),
        };

        for mode in [ImportMode::Merge, ImportMode::Replace] {
            let result = use_case
                .execute(&session, &manifest, archive, Path::new("/tmp"), mode)
                .await
                .expect("import");
            assert_eq!(result.session_id, session.id);
            assert_eq!(result.added.total(), 0);
            assert_eq!(result.skipped.total(), 0);
        }
        assert_eq!(*repo.0.lock(), [ImportMode::Merge, ImportMode::Replace]);
    }
}
