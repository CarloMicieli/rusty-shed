pub mod accessories;
pub mod app_uow;
pub mod backup;
pub mod budget;
pub mod catalog;
pub mod cloud_backup;
pub mod collecting;
pub mod core;

pub mod dcc_management;
pub mod depot;
pub mod maintenance;
pub mod media;
pub mod prototypes;
pub mod publications;
pub mod purchases;
pub mod search;
pub mod sellers;
pub mod settings;
pub mod state;
pub mod train_formations;
pub mod viewport;
pub mod wishlists;

use crate::accessories::domain::scenery_kits::SceneryCategories;
use crate::accessories::interface::railway_tracks::command_handlers as railway_tracks_command_handlers;
use crate::accessories::interface::railway_tracks::query_handlers as railway_tracks_query_handlers;
use crate::accessories::interface::scenery_kits::command_handlers as scenery_kits_command_handlers;
use crate::accessories::interface::scenery_kits::query_handlers as scenery_kits_query_handlers;
use crate::backup::application::ports::ImportRepository;
use crate::backup::infrastructure::SqliteImportRepository;
use crate::backup::interface::export_handlers as export_command_handlers;
use crate::backup::interface::import_handlers as import_command_handlers;
use crate::budget::interface::command_handlers as budget_command_handlers;
use crate::catalog::domain::catalogue::CatalogueLookupError;
use crate::catalog::interface::catalogue as catalogue_command_handlers;
use crate::catalog::interface::command_handlers as catalog_command_handlers;
use crate::catalog::interface::manufacturers as manufacturers_command_handlers;
use crate::catalog::interface::railway_companies as railway_companies_command_handlers;
use crate::cloud_backup::commands as cloud_backup_command_handlers;
use crate::cloud_backup::infrastructure::start_connectivity_monitor;
use crate::collecting::interface::command_handlers as collecting_command_handlers;
use crate::core::infrastructure::data_dir::{self, DATA_DIR_VARIABLE};
use crate::core::infrastructure::db::Database;
use crate::core::infrastructure::error::CommandError;
use crate::core::infrastructure::logging::init_tracing;
use crate::core::infrastructure::tracing::RecordTraceErrExt;
use crate::core::interface::command_handlers as core_command_handlers;
use crate::core::interface::debug_command_handlers;
use crate::dcc_management::interface::command_handlers as dcc_management_command_handlers;
use crate::depot::interface::command_handlers as depot_command_handlers;
use crate::maintenance::interface::command_handlers as maintenance_command_handlers;
use crate::maintenance::interface::spare_parts_handlers as spare_parts_command_handlers;
use crate::media::interface::command_handlers as media_command_handlers;
use crate::media::interface::railway_model_images as railway_model_images_command_handlers;
use crate::prototypes::interface::liveries as liveries_command_handlers;
use crate::prototypes::interface::prototypes as prototypes_command_handlers;
use crate::publications::interface::command_handlers as publications_command_handlers;
use crate::publications::interface::query_handlers as publications_query_handlers;
use crate::purchases::application::PurchasePricing;
use crate::purchases::infrastructure::FrankfurterRates;
use crate::purchases::interface::command_handlers as purchases_command_handlers;
use crate::search::interface::command_handlers as search_command_handlers;
use crate::sellers::interface::command_handlers as sellers_command_handlers;
use crate::settings::domain::user_settings::DEFAULT_CATALOGUE_BASE_URL;
use crate::settings::infrastructure::TauriSettingsAdapter;
use crate::settings::interface::commands::{
    get_locale, get_settings, initialize_settings, update_settings,
};
use crate::state::AppState;
use crate::train_formations::interface::command_handlers as train_formations_command_handlers;
use crate::wishlists::interface::command_handlers as wishlist_command_handlers;
use specta_typescript::Typescript;
use std::fs;
use std::sync::Arc;
use tauri::Manager;
use tauri_plugin_log::{Target, TargetKind};
use tauri_specta::{Builder, collect_commands};
use tracing::Instrument;

// ---------------------------------------------------------------------------
// Inner (testable) implementations – take &AppState directly
// ---------------------------------------------------------------------------

/// Inner implementation for [`init_database`].
pub async fn init_database_inner(state: &AppState) -> Result<(), CommandError> {
    state
        .initialize_once(async {
            Database::run_migrations(&state.db_pool())
                .instrument(tracing::info_span!("migrations"))
                .await
                .map_err(|e| {
                    tracing::error!(error = %e, "database migrations failed");
                    CommandError::database(e.to_string())
                })?;

            Database::run_initial_seed(&state.db_pool())
                .instrument(tracing::info_span!("initial_seed"))
                .await
                .map_err(|e| {
                    tracing::error!(error = %e, "database seeding failed");
                    CommandError::database(e.to_string())
                })?;

            purchases_command_handlers::sync_collection_currency(state).await?;

            tracing::info!("database initialized");
            Ok(())
        })
        .await
}

#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
async fn init_database(state: tauri::State<'_, AppState>) -> Result<(), CommandError> {
    let span = tracing::info_span!("init_database_command");
    init_database_inner(&state)
        .instrument(span)
        .await
        .record_trace_err()
}

pub async fn check_database_inner(state: &AppState) -> Result<(), CommandError> {
    Database::check(&state.db_pool()).await.map_err(|e| {
        tracing::error!(error = %e, path = %state.db_path().display(), "the database can't be read");
        CommandError::database(e.to_string())
    })
}

/// Tells whether the database can be read, before anything is written to it.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
async fn check_database(state: tauri::State<'_, AppState>) -> Result<(), CommandError> {
    check_database_inner(&state).await.record_trace_err()
}

/// Whether the database has any record besides those that come with the app.
///
/// The tables of a new installation are not created: they take a while, and it has no records.
pub async fn has_user_records_inner(state: &AppState) -> Result<bool, CommandError> {
    if !Database::has_tables(&state.db_pool())
        .await
        .map_err(|e| CommandError::database(e.to_string()))?
    {
        return Ok(false);
    }
    // They may be those of an older version
    init_database_inner(state).await?;
    let records = SqliteImportRepository::new(state.db_pool())
        .count_user_records()
        .await
        .map_err(|e| CommandError::database(e.to_string()))?;
    Ok(records.total() > 0)
}

/// Tells whether the user already has data, so that the welcome is not shown over it.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
async fn has_user_records(state: tauri::State<'_, AppState>) -> Result<bool, CommandError> {
    has_user_records_inner(&state).await.record_trace_err()
}

/// Returns where the file of the database is, for a user who has to restore it.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
fn get_database_path(state: tauri::State<'_, AppState>) -> String {
    state.db_path().display().to_string()
}

#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
fn show_main_window(window: tauri::Window) -> Result<(), CommandError> {
    let span = tracing::info_span!("show_main_window");
    let _enter = span.enter();

    window
        .show()
        .map_err(|e| CommandError::unknown(e.to_string()))?;
    window
        .set_focus()
        .map_err(|e| CommandError::unknown(e.to_string()))?;
    Ok(()).record_trace_err()
}

/// How long the frontend has to call [`show_main_window`] before the window is shown anyway.
///
/// Longer than the 4 seconds the frontend may spend waiting for the Tauri bridge.
#[cfg(not(target_os = "android"))]
const SHOW_WINDOW_FALLBACK_DELAY: std::time::Duration = std::time::Duration::from_secs(6);

/// Shows the main window if the frontend has not done so in time, so that a frontend
/// failure during startup never leaves the app running without a window.
#[cfg(not(target_os = "android"))]
fn spawn_show_window_fallback(window: tauri::WebviewWindow) {
    std::thread::spawn(move || {
        std::thread::sleep(SHOW_WINDOW_FALLBACK_DELAY);

        match window.is_visible() {
            Ok(true) => {}
            Ok(false) => {
                tracing::warn!("frontend did not show the main window in time, showing it now");
                if let Err(e) = window.show() {
                    tracing::error!(error = %e, "failed to show the main window");
                }
            }
            Err(e) => tracing::warn!(error = %e, "failed to read main window visibility"),
        }
    });
}

fn create_specta_builder() -> Builder<tauri::Wry> {
    Builder::<tauri::Wry>::new()
        .dangerously_cast_bigints_to_number()
        .typ::<CatalogueLookupError>()
        .typ::<SceneryCategories>()
        .constant("DEFAULT_CATALOGUE_BASE_URL", DEFAULT_CATALOGUE_BASE_URL)
        .constant("SCENERY_CATEGORIES", SceneryCategories::all())
        .commands(collect_commands![
            core_command_handlers::get_app_version,
            core_command_handlers::get_app_info,
            core_command_handlers::has_network_access,
            core_command_handlers::open_network_settings,
            debug_command_handlers::get_db_stats,
            debug_command_handlers::get_recent_logs,
            init_database,
            check_database,
            has_user_records,
            get_database_path,
            show_main_window,
            manufacturers_command_handlers::get_manufacturers,
            manufacturers_command_handlers::get_manufacturer_logos,
            manufacturers_command_handlers::set_manufacturer_favourite,
            manufacturers_command_handlers::create_manufacturer,
            manufacturers_command_handlers::update_manufacturer,
            manufacturers_command_handlers::delete_manufacturer,
            manufacturers_command_handlers::merge_manufacturers,
            catalog_command_handlers::get_railway_model_by_id,
            prototypes_command_handlers::get_prototypes,
            prototypes_command_handlers::create_prototype,
            prototypes_command_handlers::update_prototype,
            prototypes_command_handlers::delete_prototype,
            liveries_command_handlers::get_liveries,
            liveries_command_handlers::create_livery,
            liveries_command_handlers::update_livery,
            liveries_command_handlers::delete_livery,
            railway_companies_command_handlers::get_railway_companies,
            railway_companies_command_handlers::get_railway_company_logos,
            railway_companies_command_handlers::set_railway_company_favourite,
            railway_companies_command_handlers::create_railway_company,
            railway_companies_command_handlers::update_railway_company,
            railway_companies_command_handlers::delete_railway_company,
            catalogue_command_handlers::lookup_catalogue_model,
            catalog_command_handlers::update_railway_model_text,
            catalog_command_handlers::update_rolling_stock_identification,
            catalog_command_handlers::update_railway_model_classification,
            catalog_command_handlers::update_railway_model_delivery_date,
            catalog_command_handlers::update_railway_model_total_length,
            catalog_command_handlers::update_rolling_stock,
            catalog_command_handlers::update_rolling_stock_prototype,
            catalog_command_handlers::update_rolling_stock_dcc,
            catalog_command_handlers::update_rolling_stock_specifications,
            catalog_command_handlers::get_railway_model_translations,
            catalog_command_handlers::update_railway_model_texts,
            catalog_command_handlers::add_rolling_stock_to_model,
            catalog_command_handlers::delete_rolling_stock,
            catalog_command_handlers::get_coupler_types,
            catalog_command_handlers::set_rolling_stock_coupler,
            collecting_command_handlers::add_railway_model_to_collection,
            collecting_command_handlers::update_collection_item,
            collecting_command_handlers::remove_collection_item,
            collecting_command_handlers::sell_collection_item,
            collecting_command_handlers::get_collection_item_details,
            collecting_command_handlers::receive_preorder,
            wishlist_command_handlers::add_railway_model_to_wish_list,
            collecting_command_handlers::get_collection,
            collecting_command_handlers::get_other_item_counts,
            collecting_command_handlers::find_stored_model,
            depot_command_handlers::get_depot,
            wishlist_command_handlers::get_wishlists,
            wishlist_command_handlers::get_wishlist_by_id,
            wishlist_command_handlers::create_wishlist,
            wishlist_command_handlers::rename_wishlist,
            wishlist_command_handlers::delete_wishlist,
            wishlist_command_handlers::set_default_wishlist,
            wishlist_command_handlers::remove_from_wishlist,
            wishlist_command_handlers::move_item_to_list,
            wishlist_command_handlers::purchase_wishlist_item,
            wishlist_command_handlers::update_wishlist_item,
            wishlist_command_handlers::track_wishlist_price,
            wishlist_command_handlers::remove_wishlist_price,
            maintenance_command_handlers::get_maintenance_dashboard,
            maintenance_command_handlers::get_maintenance_card,
            maintenance_command_handlers::get_maintenance_cards,
            maintenance_command_handlers::get_collection_item_maintenance,
            maintenance_command_handlers::add_maintenance_card,
            maintenance_command_handlers::delete_maintenance_event,
            maintenance_command_handlers::log_maintenance,
            spare_parts_command_handlers::create_spare_product,
            spare_parts_command_handlers::update_spare_product,
            spare_parts_command_handlers::delete_spare_product,
            spare_parts_command_handlers::add_spare_purchase,
            spare_parts_command_handlers::update_spare_purchase,
            spare_parts_command_handlers::delete_spare_purchase,
            spare_parts_command_handlers::get_spare_products,
            spare_parts_command_handlers::get_spare_product_history,
            sellers_command_handlers::get_sellers,
            sellers_command_handlers::create_seller,
            sellers_command_handlers::update_seller,
            sellers_command_handlers::delete_seller,
            sellers_command_handlers::merge_sellers,
            sellers_command_handlers::set_seller_favourite,
            railway_tracks_command_handlers::create_railway_track_inventory,
            railway_tracks_command_handlers::rename_railway_track_inventory,
            railway_tracks_command_handlers::add_railway_track_item,
            railway_tracks_command_handlers::add_railway_track_purchase,
            railway_tracks_command_handlers::update_railway_track_purchase,
            railway_tracks_command_handlers::delete_railway_track_purchase,
            railway_tracks_command_handlers::set_railway_track_item_quantities,
            railway_tracks_command_handlers::delete_railway_track_inventory,
            railway_tracks_command_handlers::create_railway_track_product,
            railway_tracks_command_handlers::update_railway_track_product,
            railway_tracks_query_handlers::get_railway_track_inventories,
            railway_tracks_query_handlers::get_railway_track_inventory,
            railway_tracks_query_handlers::get_railway_track_products,
            scenery_kits_command_handlers::create_scenery_kit_inventory,
            scenery_kits_command_handlers::rename_scenery_kit_inventory,
            scenery_kits_command_handlers::delete_scenery_kit_inventory,
            scenery_kits_command_handlers::set_scenery_kit_item_quantity,
            scenery_kits_command_handlers::add_scenery_kit_item,
            scenery_kits_command_handlers::add_scenery_kit_purchase,
            scenery_kits_command_handlers::update_scenery_kit_purchase,
            scenery_kits_command_handlers::delete_scenery_kit_purchase,
            scenery_kits_command_handlers::create_scenery_kit_product,
            scenery_kits_command_handlers::update_scenery_kit_product,
            scenery_kits_query_handlers::get_scenery_kit_inventories,
            scenery_kits_query_handlers::get_scenery_kit_inventory,
            scenery_kits_query_handlers::get_scenery_kit_products,
            scenery_kits_query_handlers::get_scenery_kit_product,
            scenery_kits_query_handlers::search_scenery_kit_products,
            purchases_command_handlers::convert_purchases,
            purchases_command_handlers::get_purchase_currency_status,
            purchases_command_handlers::record_purchase,
            publications_command_handlers::create_publication,
            publications_command_handlers::update_publication,
            publications_command_handlers::delete_publication,
            publications_command_handlers::set_publication_ownership,
            publications_command_handlers::set_publication_purchase,
            publications_command_handlers::rename_magazine_series,
            publications_query_handlers::get_publications,
            publications_query_handlers::get_magazine_series,
            dcc_management_command_handlers::new_digital_rolling_stock,
            dcc_management_command_handlers::update_digital_rolling_stock,
            dcc_management_command_handlers::remove_decoder,
            dcc_management_command_handlers::get_digital_rolling_stocks,
            dcc_management_command_handlers::get_digital_summary,
            dcc_management_command_handlers::get_decoders,
            dcc_management_command_handlers::create_decoder,
            dcc_management_command_handlers::get_installable_rolling_stocks,
            dcc_management_command_handlers::add_decoder_purchase,
            dcc_management_command_handlers::update_decoder_purchase,
            dcc_management_command_handlers::delete_decoder_purchase,
            dcc_management_command_handlers::get_decoder_inventory,
            dcc_management_command_handlers::get_decoder_purchases,
            export_command_handlers::open_export_file_dialog,
            export_command_handlers::execute_export,
            import_command_handlers::analyze_import_package,
            import_command_handlers::get_import_preview,
            import_command_handlers::execute_import,
            import_command_handlers::cancel_import_session,
            budget_command_handlers::set_budget_config,
            budget_command_handlers::get_budget_dashboard,
            budget_command_handlers::get_budget_bootstrap,
            budget_command_handlers::add_extra_budget,
            budget_command_handlers::remove_extra_budget,
            budget_command_handlers::get_extra_budgets,
            cloud_backup_command_handlers::cloud_backup_get_connection_status,
            cloud_backup_command_handlers::cloud_backup_connect_google,
            cloud_backup_command_handlers::cloud_backup_disconnect_google,
            cloud_backup_command_handlers::cloud_backup_check_connectivity,
            cloud_backup_command_handlers::cloud_backup_sync_now,
            cloud_backup_command_handlers::cloud_backup_list_backups,
            cloud_backup_command_handlers::cloud_backup_restore,
            railway_model_images_command_handlers::get_railway_model_images,
            railway_model_images_command_handlers::get_railway_model_image,
            railway_model_images_command_handlers::add_railway_model_image,
            railway_model_images_command_handlers::set_preferred_railway_model_image,
            railway_model_images_command_handlers::delete_railway_model_image,
            media_command_handlers::get_image,
            media_command_handlers::upload_image_bytes,
            media_command_handlers::delete_image,
            media_command_handlers::preview_image,
            media_command_handlers::encode_avif,
            initialize_settings,
            get_settings,
            update_settings,
            get_locale,
            search_command_handlers::global_search,
            train_formations_command_handlers::create_train_formation,
            train_formations_command_handlers::update_train_formation,
            train_formations_command_handlers::duplicate_train_formation,
            train_formations_command_handlers::delete_train_formation,
            train_formations_command_handlers::get_train_formation,
            train_formations_command_handlers::get_train_formations,
            train_formations_command_handlers::add_formation_element,
            train_formations_command_handlers::remove_formation_element,
            train_formations_command_handlers::restore_formation_element,
            train_formations_command_handlers::reorder_formation_elements,
            train_formations_command_handlers::assign_rolling_stock_to_element,
            train_formations_command_handlers::move_rolling_stock_to_element,
            train_formations_command_handlers::get_formation_usages,
            train_formations_command_handlers::get_formation_candidates,
            train_formations_command_handlers::set_match_rule,
            train_formations_command_handlers::set_place_details,
            train_formations_command_handlers::set_wagon_loads,
            train_formations_command_handlers::set_traction_override,
            train_formations_command_handlers::get_formation_categories,
            train_formations_command_handlers::create_formation_category,
            train_formations_command_handlers::rename_formation_category,
            train_formations_command_handlers::delete_formation_category,
            train_formations_command_handlers::get_missing_models,
            train_formations_command_handlers::add_formation_source,
            train_formations_command_handlers::update_formation_source,
            train_formations_command_handlers::delete_formation_source,
            train_formations_command_handlers::open_formation_source
        ])
}

/// The entry point on mobile, which has no caller to hand an error to.
#[cfg(mobile)]
#[tauri::mobile_entry_point]
fn run_mobile() {
    if let Err(error) = run() {
        tracing::error!(%error, "Rusty Shed failed to run");
    }
}

/// Builds the application and runs it until it is closed.
pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    let builder = create_specta_builder();

    #[allow(unused_variables)]
    let ts_config = Typescript::default();

    // 2. Export the bindings (This creates the TS file)
    // Android cannot write to the workspace path during startup, so keep this
    // desktop-dev only and avoid aborting mobile launches.
    #[cfg(all(debug_assertions, not(target_os = "android")))]
    {
        const BINDINGS_PATH: &str = "../src/lib/bindings.ts";
        builder.export(ts_config, BINDINGS_PATH).map_err(|error| {
            std::io::Error::other(format!("failed to export TypeScript bindings: {error}"))
        })?;
        // Keep the output identical to `pnpm specta:generate`.
        normalize_generated_bindings(BINDINGS_PATH).map_err(std::io::Error::other)?;
    }

    let mut builder = tauri::Builder::default()
        .plugin(
            tauri_plugin_log::Builder::new()
                .targets([
                    Target::new(TargetKind::Stdout),
                    Target::new(TargetKind::LogDir { file_name: None }),
                    Target::new(TargetKind::Webview), // Required for attachConsole() to work
                ])
                .build(),
        )
        .plugin(tauri_plugin_store::Builder::default().build())
        .plugin(tauri_plugin_os::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_http::init())
        .plugin(tauri_plugin_oauth::init())
        .invoke_handler(builder.invoke_handler())
        .setup(|app| {
            init_tracing().map_err(|e| anyhow::anyhow!("failed to initialize tracing: {e}"))?;
            let setup_span = tracing::info_span!("app_setup");
            let _setup_guard = setup_span.enter();

            let version = env!("CARGO_PKG_VERSION");

            tracing::info!("{}", LOGO);
            println!("  Crate v{}", version);

            let data_dir = app.path().app_data_dir()?;
            tracing::info!(
                data_dir = %data_dir.display(),
                overridden = app.config().app.app_directories_override.is_some(),
                variable = DATA_DIR_VARIABLE,
                "application data folder resolved"
            );

            let db_path = data_dir::database_path(app)
                .map_err(|e| anyhow::anyhow!("Failed to resolve db path: {e}"))?;
            // Not opened yet: an error here would end the application before it has a window, while
            // the frontend can tell the user about the one of `check_database`
            let pool =
                tauri::async_runtime::block_on(async { Database::lazy_sqlite_pool(&db_path) })
                    .map_err(|e| anyhow::anyhow!(e))?;

            // The folders of the images are created below
            let media_root = app.path().app_local_data_dir()?;
            tracing::info!(media_root = %media_root.display(), "media folder resolved");

            let log_dir = app
                .path()
                .app_log_dir()
                .map_err(|e| anyhow::anyhow!("Failed to resolve log dir: {e}"))?;

            // Initial management of state
            let pricing = PurchasePricing::new(
                Arc::new(TauriSettingsAdapter::create_port(app.handle())),
                Arc::new(
                    FrankfurterRates::new()
                        .map_err(|e| anyhow::anyhow!("Failed to prepare exchange rates: {e}"))?,
                ),
            );
            let state = AppState::new(pool.clone(), media_root, db_path, log_dir, pricing);
            tauri::async_runtime::block_on(state.prepare_image_storage())?;
            app.manage(state);

            // Without this the bridge cannot send results back from the page. Granted at
            // runtime because files in `capabilities/` also apply to release builds.
            #[cfg(debug_assertions)]
            app.add_capability(
                tauri::ipc::CapabilityBuilder::new("mcp-bridge-debug")
                    .window("main")
                    .permission("mcp-bridge:default"),
            )?;

            // Only the cloud backup needs it, which release builds don't offer yet
            if cfg!(debug_assertions) {
                start_connectivity_monitor(app.handle().clone());
            }

            // Setup viewport and icon for main window
            if let Some(window) = app.get_webview_window("main") {
                #[cfg(not(target_os = "android"))]
                {
                    // Set window icon explicitly so GNOME shows it during `tauri dev`
                    // (no .desktop file exists in dev mode, so we push the pixel buffer directly)
                    // The icon is embedded at compile time, so no resource file is needed at runtime.
                    let icon = tauri::include_image!("icons/128x128.png");
                    if let Err(e) = window.set_icon(icon) {
                        tracing::warn!(error = %e, "failed to set window icon");
                    }
                }

                if let Err(e) = crate::viewport::setup_viewport(&window) {
                    tracing::warn!(error = %e, "failed to setup viewport");
                }

                #[cfg(not(target_os = "android"))]
                spawn_show_window_fallback(window);
            }

            Ok(())
        });

    #[cfg(target_os = "android")]
    {
        builder = builder.plugin(crate::core::infrastructure::network::init());
    }

    // Desktop-only plugins
    #[cfg(not(target_os = "android"))]
    {
        builder = builder.plugin(
            // The window starts hidden and is shown by `show_main_window`; restoring
            // visibility here would show it before the frontend has painted.
            tauri_plugin_window_state::Builder::default()
                .with_state_flags(
                    tauri_plugin_window_state::StateFlags::all()
                        - tauri_plugin_window_state::StateFlags::VISIBLE,
                )
                .build(),
        );
    }

    // Only enable the bridge in debug mode for safety
    #[cfg(debug_assertions)]
    {
        // The bridge has no authentication, so it must not listen beyond this machine.
        builder = builder.plugin(
            tauri_plugin_mcp_bridge::Builder::new()
                .bind_address("127.0.0.1")
                .build(),
        );
    }

    let mut context = tauri::generate_context!();
    data_dir::apply_data_dir_override(context.config_mut());

    builder.run(context).map_err(|error| {
        std::io::Error::other(format!("error while running Tauri application: {error}"))
    })?;

    Ok(())
}

pub fn generate_types() -> Result<(), String> {
    // Not relative to the current folder: CI runs this in `src-tauri`, `pnpm` in the root
    const BINDINGS_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../src/lib/bindings.ts");

    let builder = create_specta_builder();
    builder
        .export(Typescript::default(), BINDINGS_PATH)
        .map_err(|error| format!("failed to export TypeScript bindings: {error}"))?;
    normalize_generated_bindings(BINDINGS_PATH)
}

fn normalize_generated_bindings(path: &str) -> Result<(), String> {
    let contents =
        fs::read_to_string(path).map_err(|error| format!("failed to read bindings: {error}"))?;
    let normalized = contents
        .lines()
        .map(str::trim_end)
        .collect::<Vec<_>>()
        .join("\n");
    fs::write(path, format!("{normalized}\n"))
        .map_err(|error| format!("failed to write bindings: {error}"))
}

const LOGO: &str = r#"
      _____             _              _____ _             _ 
     |  __ \           | |            / ____| |           | |
     | |__) |   _  ___ | |_ _   _    | (___ | |__   ___ __| |
     |  _  / | | |/ __|| __| | | |    \___ \| '_ \ / _ \ _` |
     | | \ \ |_| |\__ \| |_| |_| |    ____) | | | |  __/(_| |
     |_|  \_\__,_||___/ \__|\__, |   |_____/|_| |_|\___|__,_|
      ____  ____  ____  ____ __/ |_____________________________
     \____\\____\\____\\____\___/ \____\\____\\____\\____\\___/
"#;
