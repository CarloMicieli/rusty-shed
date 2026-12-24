//! Tauri command handlers for the export feature.

use crate::backup::application::execute_export;
use crate::backup::application::preview_export;
use crate::backup::domain::ExportPreview;
use crate::backup::domain::{ExportEntitySelection, ExportResult};
use crate::backup::infrastructure::{SqliteDatabaseExportAccess, file_picker};
use crate::core::infrastructure::error::CommandError;
use crate::state::AppState;
use tauri::{Manager, State};
use tracing::info;

// ---------------------------------------------------------------------------
// Inner (testable) implementations – take &AppState directly
// ---------------------------------------------------------------------------

/// Everything the user has: what the preview counts, and what the export saves.
const fn whole_collection() -> ExportEntitySelection {
    ExportEntitySelection {
        include_railway_models: true,
        include_collection_items: true,
        include_sellers: true,
        include_maintenance_logs: true,
        include_dcc_roster: true,
        include_orphaned_images: false,
        include_track_inventory: true,
        include_scenery_inventory: true,
        include_spare_parts: true,
        include_publications: true,
        include_train_formations: true,
        include_wishlists: true,
        include_budget: true,
    }
}

/// Inner implementation for [`get_export_preview`].
pub async fn get_export_preview_inner(state: &AppState) -> Result<ExportPreview, CommandError> {
    info!("get_export_preview");

    let access_port = SqliteDatabaseExportAccess::new(state.db_pool().clone());
    preview_export::get_export_preview(&access_port, &whole_collection())
        .await
        .map_err(|e| CommandError::unknown(e.to_string()))
}

/// Get a preview of what will be included in the export.
///
/// Returns counts for each entity type and estimated archive size.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_export_preview(state: State<'_, AppState>) -> Result<ExportPreview, CommandError> {
    get_export_preview_inner(&state).await
}

/// Inner implementation for [`open_export_file_dialog`].
///
/// `dialog_runner` is a closure that opens the OS dialog and returns the selected path.
/// This makes the function testable without a live Tauri context.
pub fn open_export_file_dialog_inner<F, E>(
    default_filename: String,
    default_dir: Option<std::path::PathBuf>,
    dialog_runner: F,
) -> Result<Option<String>, CommandError>
where
    F: FnOnce(String, Option<std::path::PathBuf>) -> Result<Option<std::path::PathBuf>, E>,
    E: std::fmt::Display,
{
    info!("open_export_file_dialog");
    let path = dialog_runner(default_filename, default_dir)
        .map_err(|e| CommandError::unknown(e.to_string()))?;
    Ok(path.map(|p| p.display().to_string()))
}

/// Open the native file save dialog to select where to save the export.
///
/// Returns the selected path as a string, or null if the user cancelled.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn open_export_file_dialog(
    app: tauri::AppHandle,
) -> Result<Option<String>, CommandError> {
    let default_filename = format!(
        "rusty-shed-export-{}.zip",
        chrono::Local::now().format("%Y-%m-%d")
    );
    let default_dir = app.path().home_dir().ok();
    open_export_file_dialog_inner(default_filename, default_dir, |filename, dir| {
        file_picker::open_save_dialog(&app, &filename, dir)
    })
}

/// Inner implementation for [`execute_export`].
pub async fn execute_export_inner(
    state: &AppState,
    destination_path: String,
) -> Result<ExportResult, CommandError> {
    info!("execute_export: destination={}", destination_path);

    let archive_path = std::path::Path::new(&destination_path);
    let media_dir = state.media_root();

    let mut session = state.read_session().await?;

    execute_export::export_to_archive(&mut session, archive_path, media_dir, &whole_collection())
        .await
        .map_err(|e| CommandError::unknown(e.to_string()))
}

/// Execute the export operation.
///
/// Exports all collection data to a ZIP archive at the specified path.
///
/// # Arguments
/// * `destination_path` - Full path for the output archive (e.g. `/home/user/backup.zip`)
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn execute_export(
    destination_path: String,
    state: State<'_, AppState>,
) -> Result<ExportResult, CommandError> {
    execute_export_inner(&state, destination_path).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backup::interface::import_handlers::{
        analyze_import_package_inner, execute_import_inner, get_import_preview_inner,
    };
    use crate::backup::interface::types::{
        AnalyzeImportPackageArgs, ExecuteImportArgs, GetImportPreviewArgs, ImportResultResponse,
    };
    use crate::budget::interface::command_args::GetMonthlyBudgetRecordsArgs;
    use crate::budget::interface::command_handlers::get_monthly_budget_records_inner;
    use crate::core::domain::{Language, Year};
    use crate::dcc_management::interface::command_handlers::{
        get_decoder_inventory_inner, get_decoder_purchases_inner, get_digital_rolling_stocks_inner,
    };
    use pretty_assertions::assert_eq;
    use serde_json::json;
    use sqlx::SqlitePool;
    use sqlx::sqlite::SqliteConnectOptions;
    use std::path::Path;

    fn app_state(pool: SqlitePool) -> AppState {
        AppState::for_test(pool)
    }

    #[tokio::test]
    async fn it_should_map_sql_errors_to_unknown() {
        let pool = SqlitePool::connect("sqlite::memory:")
            .await
            .expect("in-memory sqlite should connect");
        let state = app_state(pool);

        let result = get_export_preview_inner(&state).await;

        assert!(
            matches!(result, Err(CommandError::Unknown { .. })),
            "{result:?}"
        );
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_tracks_inventory.sql")
    )]
    async fn it_should_return_counts_for_the_default_selection(pool: SqlitePool) {
        let state = app_state(pool);

        let preview = get_export_preview_inner(&state)
            .await
            .expect("preview should succeed");

        assert_eq!(preview.seller_count, 1);
        assert_eq!(preview.train_formation_count, 0);
        assert_eq!(preview.collection_item_count, 0);
    }

    /// The app with the decoders of the fixtures, whose vehicle is changed as asked.
    async fn installation(pool: SqlitePool, vehicle: &'static str) -> AppState {
        for sql in [
            "INSERT INTO budget_config (id, mode, base_amount, currency, last_reset_year) \
             VALUES (1, 'MONTHLY', 10000, 'EUR', 2026)",
            vehicle,
        ] {
            sqlx::query(sql).execute(&pool).await.expect(sql);
        }
        app_state(pool)
    }

    /// The app with an empty database, as on another computer.
    async fn new_installation(dir: &Path) -> AppState {
        let options = SqliteConnectOptions::new()
            .filename(dir.join("rusty-shed.db"))
            .create_if_missing(true)
            .foreign_keys(true);
        let pool = SqlitePool::connect_with(options).await.expect("connect");
        sqlx::migrate!("./migrations")
            .run(&pool)
            .await
            .expect("migrate");
        AppState::for_test_with(pool, dir.to_path_buf())
    }

    async fn export(state: &AppState, dir: &Path) -> String {
        let archive = dir.join("export.zip").to_string_lossy().to_string();
        execute_export_inner(state, archive.clone())
            .await
            .expect("export");
        archive
    }

    /// Goes through the same steps as the import screen.
    async fn import(state: &AppState, archive: &str) -> ImportResultResponse {
        let args = AnalyzeImportPackageArgs {
            file_path: archive.to_string(),
        };
        let session_id = analyze_import_package_inner(state, args)
            .await
            .expect("analyze")
            .session_id;
        let args = GetImportPreviewArgs {
            session_id: session_id.clone(),
        };
        let preview = get_import_preview_inner(state, args)
            .await
            .expect("preview");
        assert!(preview.can_import, "{:?}", preview.errors);
        execute_import_inner(state, ExecuteImportArgs { session_id })
            .await
            .expect("import")
    }

    /// The decoders in stock, their purchases, the digital vehicles and the monthly spending.
    async fn decoders_and_finance(state: &AppState) -> [serde_json::Value; 4] {
        let year = GetMonthlyBudgetRecordsArgs {
            year: Some(Year::try_from(2026).expect("year")),
        };
        [
            json!(get_decoder_inventory_inner(state).await.expect("stock")),
            json!(get_decoder_purchases_inner(state).await.expect("purchases")),
            json!(
                get_digital_rolling_stocks_inner(state, Language::English)
                    .await
                    .expect("vehicles")
            ),
            json!(
                get_monthly_budget_records_inner(state, year)
                    .await
                    .expect("finance")
            ),
        ]
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures(
            "../../../fixtures/test_dcc_management.sql",
            "../../../fixtures/test_decoder_stock.sql"
        )
    )]
    async fn it_should_keep_the_decoders_and_finance_in_a_new_installation(pool: SqlitePool) {
        let state = installation(
            pool,
            "UPDATE owned_rolling_stocks SET dcc_address = 42, decoder_from_stock = 1",
        )
        .await;
        let before = decoders_and_finance(&state).await;
        let [stock, purchases, vehicles, finance] = &before;
        assert_eq!(stock[0]["available"], 4);
        assert_eq!(stock[0]["installed"], 1);
        assert_eq!(purchases.as_array().map(Vec::len), Some(3));
        assert_eq!(vehicles[0]["dcc_address"], 42);
        assert_eq!(finance[0]["decodersSpend"], 7_500);
        let dir = tempfile::tempdir().expect("tempdir");
        let archive = export(&state, dir.path()).await;

        let other = new_installation(dir.path()).await;
        let result = import(&other, &archive).await;

        assert_eq!(result.issues, []);
        assert_eq!(result.added.decoder_purchases, 3);
        assert_eq!(decoders_and_finance(&other).await, before);
    }

    /// Such a vehicle has to be left out of the DCC roster, whose entries need an address.
    #[sqlx::test(
        migrations = "./migrations",
        fixtures(
            "../../../fixtures/test_dcc_management.sql",
            "../../../fixtures/test_decoder_stock.sql"
        )
    )]
    async fn it_should_export_an_installed_decoder_without_an_address(pool: SqlitePool) {
        let state = installation(
            pool,
            "UPDATE owned_rolling_stocks SET dcc_address = NULL, decoder_from_stock = 1",
        )
        .await;
        let dir = tempfile::tempdir().expect("tempdir");
        let archive = export(&state, dir.path()).await;

        let other = new_installation(dir.path()).await;
        let result = import(&other, &archive).await;

        assert_eq!(result.issues, []);
        assert_eq!(result.added.digital_rolling_stocks, 0);
        let vehicle: (Option<i64>, Option<String>, bool) = sqlx::query_as(
            "SELECT dcc_address, installed_decoder_id, decoder_from_stock FROM owned_rolling_stocks",
        )
        .fetch_one(&other.db_pool())
        .await
        .expect("vehicle");
        assert_eq!(
            vehicle,
            (None, Some("trn:decoder:acme:d-100".to_string()), true)
        );
    }

    /// The decoder may have been sold, or be in another vehicle.
    #[sqlx::test(
        migrations = "./migrations",
        fixtures(
            "../../../fixtures/test_dcc_management.sql",
            "../../../fixtures/test_decoder_stock.sql"
        )
    )]
    async fn it_should_not_put_a_removed_decoder_back_on_import(pool: SqlitePool) {
        let state = installation(
            pool,
            "UPDATE owned_rolling_stocks SET decoder_from_stock = 1",
        )
        .await;
        let dir = tempfile::tempdir().expect("tempdir");
        let archive = export(&state, dir.path()).await;
        sqlx::query(
            "UPDATE owned_rolling_stocks \
             SET dcc_address = NULL, installed_decoder_id = NULL, decoder_from_stock = 0",
        )
        .execute(&state.db_pool())
        .await
        .expect("remove the decoder");
        let before = decoders_and_finance(&state).await;

        let result = import(&state, &archive).await;

        assert_eq!(result.issues, []);
        assert_eq!(result.skipped.digital_rolling_stocks, 1);
        assert_eq!(decoders_and_finance(&state).await, before);
    }

    #[test]
    fn it_should_return_the_selected_path() {
        let result = open_export_file_dialog_inner("backup.zip".to_string(), None, |_, _| {
            Ok::<Option<std::path::PathBuf>, std::io::Error>(Some(std::path::PathBuf::from(
                "/tmp/backup.zip",
            )))
        })
        .expect("dialog result should succeed");

        assert_eq!(result.as_deref(), Some("/tmp/backup.zip"));
    }

    #[test]
    fn it_should_map_a_dialog_error_to_unknown() {
        let result = open_export_file_dialog_inner("backup.zip".to_string(), None, |_, _| {
            Err::<Option<std::path::PathBuf>, std::io::Error>(std::io::Error::other(
                "dialog backend failed",
            ))
        });

        assert!(
            matches!(result, Err(CommandError::Unknown { ref message, .. }) if message.contains("dialog backend failed")),
            "{result:?}"
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_map_an_invalid_destination_to_unknown(pool: SqlitePool) {
        let state = app_state(pool);
        let invalid_destination =
            "/definitely-not-existing-rusty-shed/export/backup.zip".to_string();

        let result = execute_export_inner(&state, invalid_destination).await;

        assert!(
            matches!(result, Err(CommandError::Unknown { .. })),
            "{result:?}"
        );
    }
}
