//! Tauri command handlers for the export feature.

use crate::backup::application::execute_export;
use crate::backup::domain::{ExportEntitySelection, ExportResult};
use crate::backup::infrastructure::file_picker;
use crate::core::infrastructure::error::CommandError;
use crate::state::AppState;
use tauri::{Manager, State};
use tracing::info;

// ---------------------------------------------------------------------------
// Inner (testable) implementations – take &AppState directly
// ---------------------------------------------------------------------------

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

    execute_export::export_to_archive(
        &mut session,
        archive_path,
        media_dir,
        &ExportEntitySelection::everything(),
    )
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
    use crate::backup::domain::ImportMode;
    use crate::backup::interface::import_handlers::{
        analyze_import_package_inner, execute_import_inner, get_import_preview_inner,
    };
    use crate::backup::interface::types::{
        AnalyzeImportPackageArgs, ExecuteImportArgs, GetImportPreviewArgs, ImportResultResponse,
    };
    use crate::budget::interface::command_args::GetBudgetBootstrapArgs;
    use crate::budget::interface::command_handlers::get_budget_bootstrap_inner;
    use crate::core::domain::{Language, Year};
    use crate::core::infrastructure::db::Database;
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

    /// The app with the decoders of the fixtures, whose vehicle is changed as asked.
    async fn installation(pool: SqlitePool, vehicle: &'static str) -> AppState {
        for sql in [
            "INSERT INTO budget_config (id, mode, base_amount, currency, last_reset_year) \
             VALUES (1, 'MONTHLY', 10000, 'EUR', 2026)",
            "INSERT INTO budget_years (first_year, mode, base_amount, currency) \
             VALUES (2026, 'MONTHLY', 10000, 'EUR')",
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
        import_with(state, archive, ImportMode::Merge).await
    }

    async fn import_with(
        state: &AppState,
        archive: &str,
        mode: ImportMode,
    ) -> ImportResultResponse {
        try_import(state, archive, mode).await.expect("import")
    }

    async fn try_import(
        state: &AppState,
        archive: &str,
        mode: ImportMode,
    ) -> Result<ImportResultResponse, CommandError> {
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
        execute_import_inner(state, ExecuteImportArgs { session_id, mode }).await
    }

    /// The decoders in stock, their purchases, the digital vehicles and the monthly spending.
    async fn decoders_and_finance(state: &AppState) -> [serde_json::Value; 4] {
        let year = GetBudgetBootstrapArgs {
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
                get_budget_bootstrap_inner(state, year, "EUR")
                    .await
                    .expect("finance")
                    .monthly_records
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

    async fn names(state: &AppState, table: &'static str) -> Vec<String> {
        sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "SELECT name FROM {table} ORDER BY name"
        )))
        .fetch_all(&state.db_pool())
        .await
        .expect(table)
    }

    async fn run(state: &AppState, sql: &'static str) {
        sqlx::raw_sql(sql)
            .execute(&state.db_pool())
            .await
            .expect(sql);
    }

    /// An installation with a wishlist and an image, and the archive of another one with a
    /// wishlist, a model and its image.
    async fn installation_and_archive(dir: &Path) -> (AppState, String) {
        let other_dir = dir.join("other");
        std::fs::create_dir_all(other_dir.join("models")).expect("folder");
        let other = new_installation(&other_dir).await;
        run(
            &other,
            "INSERT INTO manufacturers (id, name) VALUES ('trn:manufacturer:mine', 'Mine');
             INSERT INTO railway_models (id, manufacturer_id, product_code, power_method, scale, epoch, category)
             VALUES ('trn:railway-model:mine:1', 'trn:manufacturer:mine', '1', 'DC', 'H0', 'IV', 'LOCOMOTIVES');
             INSERT INTO wishlists (id, name) VALUES ('archived', 'Archived');",
        )
        .await;
        std::fs::write(other_dir.join("models/new.png"), b"new").expect("image");
        run(
            &other,
            "INSERT INTO railway_model_images (id, railway_model_id, is_preferred, position)
             VALUES ('new', 'trn:railway-model:mine:1', 1, 0);",
        )
        .await;
        let archive = export(&other, &other_dir).await;

        let state_dir = dir.join("current");
        std::fs::create_dir_all(state_dir.join("tracks")).expect("folder");
        std::fs::write(state_dir.join("tracks/old.png"), b"old").expect("image");
        let state = new_installation(&state_dir).await;
        run(
            &state,
            "INSERT INTO wishlists (id, name) VALUES ('current', 'Current');",
        )
        .await;
        (state, archive)
    }

    #[tokio::test]
    async fn it_should_replace_the_data_and_keep_a_copy_that_can_be_imported() {
        let dir = tempfile::tempdir().expect("tempdir");
        let (state, archive) = installation_and_archive(dir.path()).await;

        let result = import_with(&state, &archive, ImportMode::Replace).await;

        assert_eq!(result.issues, []);
        assert_eq!(result.images_failed.len(), 0);
        assert_eq!(names(&state, "wishlists").await, ["Archived"]);
        assert!(!names(&state, "sellers").await.is_empty(), "the seed");
        let root = dir.path().join("current");
        assert!(!root.join("tracks/old.png").exists());
        let images = std::fs::read_dir(root.join("models")).expect("models");
        assert_eq!(images.count(), 1);
        assert_eq!(result.images_imported, 1);

        let copy = result.safety_copy.expect("safety copy");
        let result = import_with(&state, &copy, ImportMode::Replace).await;

        assert_eq!(result.issues, []);
        assert_eq!(names(&state, "wishlists").await, ["Current"]);
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures(
            "../../../fixtures/test_dcc_management.sql",
            "../../../fixtures/test_decoder_stock.sql"
        )
    )]
    async fn it_should_replace_the_data_with_the_same_as_in_a_new_installation(pool: SqlitePool) {
        let state = installation(
            pool,
            "UPDATE owned_rolling_stocks SET dcc_address = 42, decoder_from_stock = 1",
        )
        .await;
        let dir = tempfile::tempdir().expect("tempdir");
        let archive = export(&state, dir.path()).await;
        let new_dir = dir.path().join("new");
        std::fs::create_dir_all(&new_dir).expect("folder");
        let new = new_installation(&new_dir).await;
        Database::run_initial_seed(&new.db_pool())
            .await
            .expect("seed");
        let expected = import(&new, &archive).await;
        let (replaced, _) = installation_and_archive(dir.path()).await;

        let result = import_with(&replaced, &archive, ImportMode::Replace).await;

        assert_eq!(result.issues, []);
        assert_eq!(result.added.total(), expected.added.total());
        assert_eq!(
            decoders_and_finance(&replaced).await,
            decoders_and_finance(&new).await
        );
        for table in ["wishlists", "sellers", "manufacturers", "railway_companies"] {
            assert_eq!(names(&replaced, table).await, names(&new, table).await);
        }
    }

    #[tokio::test]
    async fn it_should_keep_the_data_when_it_cannot_be_replaced() {
        let dir = tempfile::tempdir().expect("tempdir");
        let (state, archive) = installation_and_archive(dir.path()).await;
        run(
            &state,
            "CREATE TRIGGER refuse BEFORE INSERT ON wishlists
             BEGIN SELECT RAISE(ABORT, 'refused'); END;",
        )
        .await;

        let result = try_import(&state, &archive, ImportMode::Replace).await;

        assert!(result.is_err());
        assert_eq!(names(&state, "wishlists").await, ["Current"]);
        assert_eq!(names(&state, "manufacturers").await, Vec::<String>::new());
        let root = dir.path().join("current");
        assert!(root.join("tracks/old.png").exists());
        let left_behind = std::fs::read_dir(&root)
            .expect("root")
            .filter_map(Result::ok)
            .any(|entry| entry.file_name().to_string_lossy().starts_with(".import-"));
        assert!(!left_behind);
    }

    #[tokio::test]
    async fn it_should_replace_nothing_without_a_safety_copy() {
        let dir = tempfile::tempdir().expect("tempdir");
        let (state, archive) = installation_and_archive(dir.path()).await;
        // A file where the folder of the copies should be
        std::fs::write(dir.path().join("current/backups"), b"").expect("file");

        let result = try_import(&state, &archive, ImportMode::Replace).await;

        assert!(
            matches!(result, Err(CommandError::Unknown { ref message, .. }) if message.contains("safety copy")),
            "{result:?}"
        );
        assert_eq!(names(&state, "wishlists").await, ["Current"]);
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
