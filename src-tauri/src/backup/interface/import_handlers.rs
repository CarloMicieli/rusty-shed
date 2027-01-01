use crate::backup::application::{
    ExecuteImportUseCase, PreviewImportUseCase, ValidatePackageUseCase, save_safety_copy,
};
use crate::backup::domain::{ArchiveFormat, ImportMode, ImportSession, ImportState, ManifestDto};
use crate::backup::infrastructure::archive_copy::{copy_archive, is_content_address};
use crate::backup::infrastructure::{
    ArchiveExtractor, InfrastructurePackageManipulation, SqliteImportRepository,
};
use crate::backup::interface::types::{
    AnalyzeImportPackageArgs, AnalyzeImportPackageResponse, CancelImportSessionArgs,
    CancelImportSessionResponse, ExecuteImportArgs, GetImportPreviewArgs, ImageFailureDto,
    ImportOutcome, ImportPreviewResponse, ImportResultResponse, ValidationStatus,
};
use crate::core::infrastructure::error::CommandError;
use crate::purchases::interface::command_handlers::sync_collection_currency;
use crate::state::AppState;
use std::path::PathBuf;
use std::sync::Arc;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_fs::{FilePath, FsExt, OpenOptions};
use tempfile::TempPath;
use tracing::{info, warn};

// ---------------------------------------------------------------------------
// Inner (testable) implementations – take &AppState directly
// ---------------------------------------------------------------------------

pub async fn analyze_import_package_inner(
    state: &AppState,
    args: AnalyzeImportPackageArgs,
) -> Result<AnalyzeImportPackageResponse, CommandError> {
    info!("analyze_import_package: {}", args.file_path);

    let path = PathBuf::from(&args.file_path);

    // Detect archive format
    let format = if args.file_path.ends_with(".zip") {
        ArchiveFormat::Zip
    } else if args.file_path.ends_with(".tar.gz") || args.file_path.ends_with(".tgz") {
        ArchiveFormat::TarGz
    } else {
        return Err(CommandError::unknown("Invalid archive format".to_string()));
    };

    // Create package manipulation port
    let pkg_port = InfrastructurePackageManipulation;

    // Validate package using application layer
    let (_detected_format, manifest, record_counts) =
        ValidatePackageUseCase::execute(&pkg_port, &path)
            .await
            .map_err(|e| match e.code.as_ref() {
                "unsupported_version" => CommandError::validation_field("version", e.message),
                _ => {
                    CommandError::unknown(format!("Validation failed [{}]: {}", e.code, e.message))
                }
            })?;

    // Create and store session — cache the parsed manifest to avoid re-extracting later
    let mut session = ImportSession::new(path, format);
    session.validated_manifest = Some(manifest);
    let session_id = session.id.clone();
    state.import_session_store.insert(session).await;

    // Extract image filenames from archive
    let images_found = vec![]; // TODO: Extract from archive

    Ok(AnalyzeImportPackageResponse {
        session_id,
        format,
        manifest_found: true,
        validation_status: ValidationStatus::Valid,
        record_counts,
        images_found,
    })
}

/// Analyze an import package archive.
///
/// This command:
/// 1. Copies the archive first, when it has an address instead of a path
/// 2. Validates the archive format
/// 3. Extracts and validates the manifest
/// 4. Creates an import session
/// 5. Returns validation results and record counts
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn analyze_import_package(
    args: AnalyzeImportPackageArgs,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<AnalyzeImportPackageResponse, CommandError> {
    if is_content_address(&args.file_path) {
        let copy = copy_chosen_archive(app, args.file_path).await?;
        return analyze_archive_copy(&state, copy).await;
    }
    analyze_import_package_inner(&state, args).await
}

/// Copies to the cache of the app an archive that only the system can open, such as the one chosen
/// on a phone.
async fn copy_chosen_archive(app: AppHandle, address: String) -> Result<TempPath, CommandError> {
    let copied = tokio::task::spawn_blocking(move || {
        let address = url::Url::parse(&address)
            .map_err(|e| CommandError::unknown(format!("Invalid address of the archive: {e}")))?;
        let folder = app
            .path()
            .app_cache_dir()
            .map_err(|e| CommandError::unknown(format!("No cache folder: {e}")))?
            .join("import");
        let mut options = OpenOptions::new();
        options.read(true);
        let archive = app
            .fs()
            .open(FilePath::Url(address), options)
            .map_err(|e| CommandError::unknown(format!("Failed to open the archive: {e}")))?;
        copy_archive(archive, &folder).map_err(CommandError::from)
    });
    copied
        .await
        .map_err(|e| CommandError::unknown(format!("Failed to copy the archive: {e}")))?
}

/// Analyzes the copy of an archive, which is deleted together with its session.
async fn analyze_archive_copy(
    state: &AppState,
    copy: TempPath,
) -> Result<AnalyzeImportPackageResponse, CommandError> {
    let file_path = copy.to_string_lossy().into_owned();
    let response =
        analyze_import_package_inner(state, AnalyzeImportPackageArgs { file_path }).await?;
    state
        .import_session_store
        .update(&response.session_id, |session| session.keep_copy(copy))
        .await;
    Ok(response)
}

pub async fn get_import_preview_inner(
    state: &AppState,
    args: GetImportPreviewArgs,
) -> Result<ImportPreviewResponse, CommandError> {
    info!("get_import_preview: session_id={}", args.session_id);

    // Get session
    let session = state
        .import_session_store
        .get(&args.session_id)
        .await
        .ok_or_else(|| CommandError::unknown("Session not found".to_string()))?;

    // Use cached manifest if available, otherwise fall back to archive extraction.
    // When the manifest is already cached, preview does not need archive I/O.
    let (manifest_json, source_path) = if let Some(ref manifest) = session.validated_manifest {
        let value = serde_json::to_value(manifest).map_err(|e| {
            CommandError::unknown(format!("Failed to serialize cached manifest: {}", e))
        })?;
        (value, None)
    } else {
        let manifest_bytes = ArchiveExtractor::extract_manifest_async(session.source_path.clone())
            .await
            .map_err(|e| CommandError::unknown(format!("Failed to extract manifest: {}", e)))?;
        let value = serde_json::from_slice(&manifest_bytes)
            .map_err(|e| CommandError::unknown(format!("Failed to parse manifest: {}", e)))?;
        (value, Some(&session.source_path))
    };

    // Generate preview using application layer
    let repo = Arc::new(SqliteImportRepository::new(state.db_pool()));
    let pkg_port = Arc::new(InfrastructurePackageManipulation);
    let preview_use_case = PreviewImportUseCase::new(repo, pkg_port)
        .map_err(|e| CommandError::unknown(format!("Failed to initialize preview: {}", e)))?;
    let preview = preview_use_case
        .execute(manifest_json, source_path.map(|p| p.as_path()))
        .await
        .map_err(|e| CommandError::unknown(format!("Preview generation failed: {}", e)))?;

    // Update session state, unless its import started in the meantime
    state
        .import_session_store
        .update(&args.session_id, |s| {
            if s.state != ImportState::Importing {
                s.transition(ImportState::Previewed);
            }
        })
        .await;

    let can_import = preview.can_import();

    Ok(ImportPreviewResponse {
        session_id: args.session_id,
        total_records: preview.total_records,
        current_records: preview.current_records,
        new_records: preview.new_records,
        duplicate_records: preview.duplicate_records,
        duplicate_details: preview.duplicate_details,
        errors: preview.errors,
        warnings: preview.warnings,
        can_import,
    })
}

/// Get a preview of the import before execution.
///
/// This command:
/// 1. Loads the existing session
/// 2. Checks for duplicate records
/// 3. Returns record counts and any validation errors
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_import_preview(
    args: GetImportPreviewArgs,
    state: State<'_, AppState>,
) -> Result<ImportPreviewResponse, CommandError> {
    get_import_preview_inner(&state, args).await
}

async fn resolve_manifest_for_session(
    session: &ImportSession,
) -> Result<ManifestDto, CommandError> {
    if let Some(manifest) = session.validated_manifest.clone() {
        return Ok(manifest);
    }

    let manifest_bytes = ArchiveExtractor::extract_manifest_async(session.source_path.clone())
        .await
        .map_err(|e| CommandError::unknown(format!("Failed to extract manifest: {}", e)))?;
    let manifest_content = String::from_utf8(manifest_bytes)
        .map_err(|e| CommandError::unknown(format!("Invalid UTF-8 in manifest: {}", e)))?;
    serde_json::from_str(&manifest_content)
        .map_err(|e| CommandError::unknown(format!("Failed to parse manifest: {}", e)))
}

async fn run_execute_import_use_case(
    state: &AppState,
    session: &ImportSession,
    manifest: &ManifestDto,
    mode: ImportMode,
) -> Result<crate::backup::domain::ImportResult, CommandError> {
    let repo = Arc::new(SqliteImportRepository::new(state.db_pool()));
    let use_case = ExecuteImportUseCase::new(repo);
    let media_dir = state.media_root();

    use_case
        .execute(session, manifest, &session.source_path, media_dir, mode)
        .await
        .map_err(CommandError::from)
}

fn map_import_result_response(
    result: crate::backup::domain::ImportResult,
    safety_copy: Option<PathBuf>,
) -> ImportResultResponse {
    let clean =
        result.issues.is_empty() && result.warnings.is_empty() && result.images_failed.is_empty();
    ImportResultResponse {
        session_id: result.session_id,
        status: match clean {
            true => ImportOutcome::Success,
            false => ImportOutcome::SuccessWithWarnings,
        },
        added: result.added,
        skipped: result.skipped,
        images_imported: result.images_imported,
        images_failed: result
            .images_failed
            .into_iter()
            .map(|f| ImageFailureDto {
                filename: f.filename,
                reason: f.reason,
            })
            .collect(),
        duration_ms: result.duration_ms,
        warnings: result.warnings,
        issues: result.issues,
        safety_copy: safety_copy.map(|path| path.display().to_string()),
    }
}

pub async fn execute_import_inner(
    state: &AppState,
    args: ExecuteImportArgs,
) -> Result<ImportResultResponse, CommandError> {
    info!("execute_import: session_id={}", args.session_id);

    // Guard against concurrent imports. The session is importing until this is dropped.
    let running = state
        .import_session_store
        .begin_import(&args.session_id)
        .map_err(|e| CommandError::unknown(e.to_string()))?;

    match import_session(state, running.session(), args.mode).await {
        Ok((result, safety_copy)) => {
            running.complete();
            Ok(map_import_result_response(result, safety_copy))
        }
        Err(error) => {
            running.fail(error.to_string());
            Err(error)
        }
    }
}

async fn import_session(
    state: &AppState,
    session: &ImportSession,
    mode: ImportMode,
) -> Result<(crate::backup::domain::ImportResult, Option<PathBuf>), CommandError> {
    let manifest = resolve_manifest_for_session(session).await?;
    let safety_copy = match mode {
        ImportMode::Merge => None,
        // Without a copy nothing is replaced
        ImportMode::Replace => Some(copy_current_data(state).await?),
    };
    let result = run_execute_import_use_case(state, session, &manifest, mode).await?;
    // The archive may come from somebody with another currency
    match (sync_collection_currency(state).await, mode) {
        // The data is already replaced, and the next start computes the total again
        (Err(error), ImportMode::Replace) => {
            warn!("Failed to update the total of the collection: {error}");
        }
        (outcome, _) => outcome?,
    }
    Ok((result, safety_copy))
}

async fn copy_current_data(state: &AppState) -> Result<PathBuf, CommandError> {
    let mut session = state.read_session().await?;
    let copy = save_safety_copy(&mut session, state.media_root(), chrono::Local::now())
        .await
        .map_err(|e| CommandError::unknown(format!("Failed to save a safety copy: {e}")))?;
    info!("The current data was saved to {}", copy.display());
    Ok(copy)
}

/// Execute the import operation.
///
/// This command:
/// 1. Loads the validated session and manifest
/// 2. When replacing, saves a copy of the current data and deletes it
/// 3. Checks for duplicates and skips them
/// 4. Writes new records to the database
/// 5. Returns import results with added/skipped counts
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn execute_import(
    args: ExecuteImportArgs,
    state: State<'_, AppState>,
) -> Result<ImportResultResponse, CommandError> {
    execute_import_inner(&state, args).await
}

pub async fn cancel_import_session_inner(
    state: &AppState,
    args: CancelImportSessionArgs,
) -> Result<CancelImportSessionResponse, CommandError> {
    info!("cancel_import_session: session_id={}", args.session_id);

    state
        .import_session_store
        .remove(&args.session_id)
        .await
        .map_err(|e| CommandError::unknown(e.to_string()))?;

    Ok(CancelImportSessionResponse {
        session_id: args.session_id,
        cancelled: true,
    })
}

/// Cancel an import session.
///
/// This command:
/// 1. Finds the session
/// 2. Transitions it to failed state
/// 3. Cleans up temporary files
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn cancel_import_session(
    args: CancelImportSessionArgs,
    state: State<'_, AppState>,
) -> Result<CancelImportSessionResponse, CommandError> {
    cancel_import_session_inner(&state, args).await
}

/// Check if an import session is currently in progress.
///
/// Returns `true` if any session is in the `Importing` state,
/// `false` otherwise.
pub async fn is_import_in_progress(store: &crate::backup::application::ImportSessionStore) -> bool {
    store
        .any(|session| session.state == ImportState::Importing)
        .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backup::domain::{
        ArchiveFormat, DataContainerDto, ImportSession, ImportState, ManifestDto,
    };
    use pretty_assertions::assert_eq;
    use sqlx::SqlitePool;
    use std::io::Write;
    use std::path::PathBuf;
    use std::task::Poll;
    use tempfile::NamedTempFile;
    use zip::write::SimpleFileOptions;

    fn app_state(pool: SqlitePool) -> AppState {
        AppState::for_test(pool)
    }

    /// Store a session that is ready to import an empty archive.
    async fn insert_empty_import(state: &AppState) -> String {
        let mut session = ImportSession::new(PathBuf::from("/tmp/unused.zip"), ArchiveFormat::Zip);
        session.validated_manifest = Some(ManifestDto {
            schema: None,
            version: "2.0".to_string(),
            exported_at: None,
            source: None,
            data: DataContainerDto::default(),
        });
        let session_id = session.id.clone();
        state.import_session_store.insert(session).await;
        session_id
    }

    async fn session_state(state: &AppState, session_id: &str) -> ImportState {
        state
            .import_session_store
            .get(session_id)
            .await
            .expect("session should exist")
            .state
    }

    fn execute_args(session_id: &str) -> ExecuteImportArgs {
        ExecuteImportArgs {
            session_id: session_id.to_string(),
            mode: ImportMode::Merge,
        }
    }

    fn create_zip_archive(files: &[(&str, &[u8])]) -> NamedTempFile {
        let mut file = tempfile::Builder::new()
            .suffix(".zip")
            .tempfile()
            .expect("create temp archive");
        {
            let mut zip = zip::ZipWriter::new(&mut file);
            let options = SimpleFileOptions::default();

            for (path, contents) in files {
                zip.start_file(path, options).expect("start zip entry");
                zip.write_all(contents).expect("write zip entry");
            }

            zip.finish().expect("finish zip archive");
        }

        file
    }

    #[sqlx::test]
    async fn it_should_return_unknown_when_previewing_a_missing_session(pool: SqlitePool) {
        let state = app_state(pool);
        let args = GetImportPreviewArgs {
            session_id: "missing-session".to_string(),
        };

        let result = get_import_preview_inner(&state, args).await;
        assert!(matches!(result, Err(CommandError::Unknown { .. })));
    }

    #[sqlx::test]
    async fn it_should_return_unknown_when_importing_a_missing_session(pool: SqlitePool) {
        let state = app_state(pool);
        let args = execute_args("missing-session");

        let result = execute_import_inner(&state, args).await;
        assert!(matches!(result, Err(CommandError::Unknown { .. })));
    }

    #[sqlx::test]
    async fn it_should_return_unknown_for_a_session_with_a_missing_archive(pool: SqlitePool) {
        let state = app_state(pool);
        let session = ImportSession::new(
            PathBuf::from("/tmp/non-existent-import-archive.zip"),
            ArchiveFormat::Zip,
        );
        let session_id = session.id.clone();
        state.import_session_store.insert(session).await;

        let args = GetImportPreviewArgs { session_id };
        let result = get_import_preview_inner(&state, args).await;

        assert!(matches!(result, Err(CommandError::Unknown { .. })));
    }

    #[sqlx::test]
    async fn it_should_reject_an_invalid_archive_format(pool: SqlitePool) {
        let state = app_state(pool);
        let args = AnalyzeImportPackageArgs {
            file_path: "/tmp/import.txt".to_string(),
        };

        let result = analyze_import_package_inner(&state, args).await;

        assert!(matches!(result, Err(CommandError::Unknown { .. })));
        assert!(!state.import_session_store.any(|_| true).await);
    }

    #[sqlx::test]
    async fn it_should_store_a_session_for_a_valid_archive(pool: SqlitePool) {
        let state = app_state(pool);
        let manifest = ManifestDto {
            schema: None,
            version: "2.0".to_string(),
            exported_at: None,
            source: None,
            data: DataContainerDto::default(),
        };
        let manifest_json = serde_json::to_string(&manifest).expect("serialize manifest");
        let archive = create_zip_archive(&[("manifest.json", manifest_json.as_bytes())]);

        let args = AnalyzeImportPackageArgs {
            file_path: archive.path().to_string_lossy().to_string(),
        };

        let response = analyze_import_package_inner(&state, args)
            .await
            .expect("analysis should succeed");

        assert_eq!(response.format, ArchiveFormat::Zip);
        assert!(response.manifest_found);
        assert!(matches!(
            response.validation_status,
            ValidationStatus::Valid
        ));
        assert_eq!(response.record_counts.manufacturers, 0);

        let stored = state
            .import_session_store
            .get(&response.session_id)
            .await
            .expect("session should be stored");
        assert!(matches!(stored.format, ArchiveFormat::Zip));
        assert!(stored.validated_manifest.is_some());
    }

    /// Import an empty archive that Android knows by an address, and return the path of its copy.
    async fn analyze_empty_copy(state: &AppState, folder: &std::path::Path) -> (String, PathBuf) {
        let archive = create_zip_archive(&[(
            "manifest.json",
            br#"{"version": "2.0", "data": {}}"#.as_slice(),
        )]);
        let copy = copy_archive(archive.reopen().expect("open the archive"), folder).expect("copy");
        let path = copy.to_path_buf();

        let response = analyze_archive_copy(state, copy)
            .await
            .expect("analysis should succeed");

        assert!(path.exists());
        (response.session_id, path)
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_keep_the_copy_of_an_archive_until_it_is_imported(pool: SqlitePool) {
        let state = app_state(pool);
        let folder = tempfile::tempdir().expect("folder");
        let (session_id, copy) = analyze_empty_copy(&state, folder.path()).await;

        execute_import_inner(&state, execute_args(&session_id))
            .await
            .expect("import should succeed");

        assert!(!copy.exists());
    }

    #[sqlx::test]
    async fn it_should_delete_the_copy_of_an_archive_when_the_import_is_cancelled(
        pool: SqlitePool,
    ) {
        let state = app_state(pool);
        let folder = tempfile::tempdir().expect("folder");
        let (session_id, copy) = analyze_empty_copy(&state, folder.path()).await;

        cancel_import_session_inner(&state, CancelImportSessionArgs { session_id })
            .await
            .expect("cancel should succeed");

        assert!(!copy.exists());
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_preview_a_cached_manifest_and_update_the_state(pool: SqlitePool) {
        let state = app_state(pool);

        let mut session = ImportSession::new(
            PathBuf::from("/tmp/unused-cached-manifest.zip"),
            ArchiveFormat::Zip,
        );
        let session_id = session.id.clone();
        session.validated_manifest = Some(ManifestDto {
            schema: None,
            version: "2.0".to_string(),
            exported_at: None,
            source: None,
            data: DataContainerDto::default(),
        });
        state.import_session_store.insert(session).await;

        let args = GetImportPreviewArgs {
            session_id: session_id.clone(),
        };
        let preview = get_import_preview_inner(&state, args)
            .await
            .expect("preview should succeed for cached empty manifest");

        assert_eq!(preview.session_id, session_id);
        assert!(preview.can_import);
        assert_eq!(preview.total_records.manufacturers, 0);
        assert_eq!(preview.new_records.manufacturers, 0);
        assert_eq!(preview.duplicate_records.manufacturers, 0);

        let stored = state
            .import_session_store
            .get(&preview.session_id)
            .await
            .expect("session should remain in store");
        assert_eq!(stored.state, ImportState::Previewed);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_refuse_a_second_import_while_one_is_running(pool: SqlitePool) {
        let state = app_state(pool);
        let mut ids = Vec::new();
        for _ in 0..2 {
            let mut session =
                ImportSession::new(PathBuf::from("/tmp/unused.zip"), ArchiveFormat::Zip);
            session.validated_manifest = Some(ManifestDto {
                schema: None,
                version: "2.0".into(),
                exported_at: None,
                source: None,
                data: DataContainerDto::default(),
            });
            ids.push(session.id.clone());
            state.import_session_store.insert(session).await;
        }
        let watch = async {
            for _ in 0..100_000 {
                if is_import_in_progress(&state.import_session_store).await {
                    return true;
                }
                tokio::task::yield_now().await;
                if !state
                    .import_session_store
                    .any(|s| s.state != ImportState::Completed)
                    .await
                {
                    return false;
                }
            }
            false
        };
        let (a, b, seen) = tokio::join!(
            execute_import_inner(
                &state,
                ExecuteImportArgs {
                    session_id: ids[0].clone(),
                    mode: ImportMode::Merge,
                }
            ),
            execute_import_inner(
                &state,
                ExecuteImportArgs {
                    session_id: ids[1].clone(),
                    mode: ImportMode::Merge,
                }
            ),
            watch
        );
        assert!(
            seen && (a.is_err() || b.is_err()),
            "seen={seen} a_ok={} b_ok={}",
            a.is_ok(),
            b.is_ok()
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_stay_importing_when_previewed_or_cancelled(pool: SqlitePool) {
        let state = app_state(pool);
        let id = insert_empty_import(&state).await;
        let mut import = Box::pin(execute_import_inner(&state, execute_args(&id)));
        // Start the import, then leave it waiting for the database
        let started = std::future::poll_fn(|cx| Poll::Ready(import.as_mut().poll(cx))).await;
        assert!(started.is_pending());

        let cancelled = cancel_import_session_inner(
            &state,
            CancelImportSessionArgs {
                session_id: id.clone(),
            },
        )
        .await;
        assert!(cancelled.is_err());
        get_import_preview_inner(
            &state,
            GetImportPreviewArgs {
                session_id: id.clone(),
            },
        )
        .await
        .expect("preview should succeed");
        assert_eq!(session_state(&state, &id).await, ImportState::Importing);

        import.await.expect("import should succeed");
        assert_eq!(session_state(&state, &id).await, ImportState::Completed);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_allow_another_import_after_one_is_dropped(pool: SqlitePool) {
        let state = app_state(pool);
        let id = insert_empty_import(&state).await;
        let mut import = Box::pin(execute_import_inner(&state, execute_args(&id)));
        let started = std::future::poll_fn(|cx| Poll::Ready(import.as_mut().poll(cx))).await;
        assert!(started.is_pending());
        assert!(is_import_in_progress(&state.import_session_store).await);

        drop(import);

        assert!(matches!(
            session_state(&state, &id).await,
            ImportState::Failed { .. }
        ));
        execute_import_inner(&state, execute_args(&id))
            .await
            .expect("retry should succeed");
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_fail_the_session_and_allow_another_import(pool: SqlitePool) {
        let state = app_state(pool);
        let broken = ImportSession::new(
            PathBuf::from("/tmp/non-existent-import-archive.zip"),
            ArchiveFormat::Zip,
        );
        let broken_id = broken.id.clone();
        state.import_session_store.insert(broken).await;

        let result = execute_import_inner(&state, execute_args(&broken_id)).await;

        assert!(result.is_err());
        assert!(matches!(
            session_state(&state, &broken_id).await,
            ImportState::Failed { .. }
        ));
        // The app starts again from the choice of the archive, with a new session
        let id = insert_empty_import(&state).await;
        execute_import_inner(&state, execute_args(&id))
            .await
            .expect("next import should succeed");
        assert_eq!(session_state(&state, &id).await, ImportState::Completed);
    }
}
