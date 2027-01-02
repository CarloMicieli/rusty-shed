/// Integration tests for the backup export/import pipeline.
///
/// These tests exercise the full roundtrip:
/// 1. Seed a real SQLite in-memory database with known entities
/// 2. Run `export_to_archive` to produce a ZIP archive
/// 3. Run `ValidatePackageUseCase` + `ExecuteImportUseCase` against a fresh DB
/// 4. Assert that the imported data matches what was exported
///
/// Tests live in the infrastructure layer because they require a real `SqlitePool`
/// and real archive I/O — both infrastructure concerns.
#[cfg(test)]
mod roundtrip {
    use crate::accessories::domain::scenery_kits::SceneryCategories;
    use crate::backup::application::execute_export::export_to_archive;
    use crate::backup::application::ports::{ImportRepository, PackageManipulationPort};
    use crate::backup::application::{ExecuteImportUseCase, ValidatePackageUseCase};
    use crate::backup::domain::{
        DataContainerDto, ExportEntitySelection, ImportIssue, ImportIssueReason, ImportMode,
        ImportRecordType, ImportResult, ImportSession, RecordCounts,
    };
    use crate::backup::infrastructure::{
        ArchiveExtractor, InfrastructurePackageManipulation, SqliteImportRepository,
    };
    use crate::core::infrastructure::db::Database;
    use crate::core::infrastructure::unit_of_work::SqliteUnitOfWork;
    use crate::media::infrastructure::ImageFolder;
    use pretty_assertions::assert_eq;
    use std::path::{Path, PathBuf};
    use std::sync::Arc;

    // ── Helpers ───────────────────────────────────────────────────────────────

    /// Entity selection used by all roundtrip tests.
    fn test_selection() -> ExportEntitySelection {
        ExportEntitySelection {
            include_railway_models: true,
            include_collection_items: true,
            include_sellers: true,
            include_maintenance_logs: true,
            include_dcc_roster: false,
            include_orphaned_images: false,
            include_track_inventory: false,
            include_scenery_inventory: false,
            include_spare_parts: false,
            include_publications: false,
            include_train_formations: true,
            include_wishlists: true,
            include_budget: false,
        }
    }

    /// Insert the minimum set of entities needed for a meaningful roundtrip test.
    ///
    /// Entities:
    /// - 1 manufacturer (`trn:manufacturer:test-manufacturer`)
    /// - 1 railway company (`trn:railway-company:test-railway`)
    /// - 1 railway model (`trn:railway-model:test-manufacturer:test-001`) + translations + 1 rolling stock
    /// - 1 default collection (required FK) + 1 collection item (`trn:collection-item:...`)
    /// - 1 seller (`trn:seller:test-shop`)
    async fn seed_pool(pool: &sqlx::SqlitePool) {
        sqlx::query(
            "INSERT INTO manufacturers \
             (id, name, status, street_address, city, postal_code) \
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind("trn:manufacturer:test-manufacturer")
        .bind("Test Manufacturer")
        .bind("ACTIVE")
        .bind("Main Street 1")
        .bind("Torino")
        .bind("10121")
        .execute(pool)
        .await
        .expect("seed manufacturer");

        sqlx::query(
            "INSERT INTO railway_companies \
             (id, name, status, operating_since) VALUES (?, ?, ?, ?)",
        )
        .bind("trn:railway-company:test-railway")
        .bind("Test Railway")
        .bind("ACTIVE")
        .bind("1994-01-01")
        .execute(pool)
        .await
        .expect("seed railway company");

        sqlx::query(
            "INSERT INTO railway_models \
             (id, manufacturer_id, product_code, power_method, scale, epoch, category) \
             VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind("trn:railway-model:test-manufacturer:test-001")
        .bind("trn:manufacturer:test-manufacturer")
        .bind("TEST-001")
        .bind("DC")
        .bind("H0")
        .bind("VI")
        .bind("LOCOMOTIVES")
        .execute(pool)
        .await
        .expect("seed railway model");

        sqlx::query(
            "INSERT INTO railway_model_translations \
             (railway_model_id, language_code, description) VALUES (?, ?, ?)",
        )
        .bind("trn:railway-model:test-manufacturer:test-001")
        .bind("en")
        .bind("Test Locomotive")
        .execute(pool)
        .await
        .expect("seed translation");

        sqlx::query(
            "INSERT INTO railway_model_translations \
             (railway_model_id, language_code, description, details) VALUES (?, ?, ?, ?)",
        )
        .bind("trn:railway-model:test-manufacturer:test-001")
        .bind("it")
        .bind("Locomotiva di test")
        .bind("Dettagli in italiano")
        .execute(pool)
        .await
        .expect("seed translation it");

        sqlx::query(
            "INSERT INTO prototypes \
             (id, railway_company_id, series_code, specification_type, \
              locomotive_type, is_motorized, is_custom) \
             VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind("proto-test-001")
        .bind("trn:railway-company:test-railway")
        .bind("BR 101")
        .bind("LOCOMOTIVE")
        .bind("ELECTRIC_LOCOMOTIVE")
        .bind(1_i64)
        .bind(1_i64)
        .execute(pool)
        .await
        .expect("seed prototype");

        sqlx::raw_sql(
            "INSERT INTO prototype_translations (prototype_id, language_code, series_label, friendly_name) \
             VALUES ('proto-test-001', 'de', '1. Serie', 'Zugpferd'); \
             INSERT INTO liveries (id, railway_company_id, code, is_custom) \
             VALUES ('livery-test-001', 'trn:railway-company:test-railway', 'VERKEHRSROT', 0); \
             INSERT INTO livery_translations (livery_id, language_code, name) \
             VALUES ('livery-test-001', 'de', 'Verkehrsrot'), ('livery-test-001', 'en', 'Traffic red');",
        )
        .execute(pool)
        .await
        .expect("seed livery and texts");

        sqlx::query(
            "INSERT INTO rolling_stocks \
               (id, railway_model_id, prototype_id, livery_id, \
                service_level_override, length_inches, length_millimeters, technical_minimum_radius_mm, \
                technical_coupling_socket, control, is_dummy) \
               VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind("trn:rolling-stock:rs-test-001")
        .bind("trn:railway-model:test-manufacturer:test-001")
        .bind("proto-test-001")
        .bind("livery-test-001")
        .bind("FIRST_SECOND")
        .bind("8.39")
        .bind("213")
        .bind("358")
        .bind("NEM_362")
        .bind("DCC_READY")
        .bind(0_i64)
        .execute(pool)
        .await
        .expect("seed rolling stock");

        sqlx::query("INSERT INTO collections (id, name) VALUES (?, ?)")
            .bind("trn:collection:1")
            .bind("My Collection")
            .execute(pool)
            .await
            .expect("seed collection");

        sqlx::query(
            "INSERT INTO collection_items \
               (id, collection_id, railway_model_id, added_date, purchase_condition, model_condition, box_condition) \
               VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind("trn:collection-item:00000000-0000-0000-0000-000000000001")
        .bind("trn:collection:1")
        .bind("trn:railway-model:test-manufacturer:test-001")
        .bind("2024-01-15")
           .bind("NEW")
           .bind("MINT")
           .bind("ORIGINAL_MINT")
        .execute(pool)
        .await
        .expect("seed collection item");

        // A purchase record is required for collection-item deduplication: the
        // duplicate checker keys on `railway_model_id + purchase_date`, and only
        // considers items with a purchase as potentially duplicate.
        sqlx::query(
            "INSERT INTO purchase_infos \
             (id, collection_item_id, purchase_type, purchase_date) VALUES (?, ?, ?, ?)",
        )
        .bind("pi-test-001")
        .bind("trn:collection-item:00000000-0000-0000-0000-000000000001")
        .bind("PURCHASED")
        .bind("2024-01-15")
        .execute(pool)
        .await
        .expect("seed purchase info");

        sqlx::query("INSERT INTO sellers (id, name, type) VALUES (?, ?, ?)")
            .bind("trn:seller:test-shop")
            .bind("Test Shop")
            .bind("SHOP")
            .execute(pool)
            .await
            .expect("seed seller");

        sqlx::query("INSERT INTO owned_rolling_stocks (id, collection_item_id, rolling_stock_id) VALUES (?, ?, ?)")
            .bind("trn:owned-rolling-stock:test-001")
            .bind("trn:collection-item:00000000-0000-0000-0000-000000000001")
            .bind("trn:rolling-stock:rs-test-001")
            .execute(pool)
            .await
            .expect("seed owned rolling stock");

        sqlx::query(
            "INSERT INTO maintenance_cards (id, owned_rolling_stock_id, last_maintenance_date) VALUES (?, ?, ?)",
        )
        .bind("trn:maintenance-card:00000000-0000-0000-0000-000000000101")
        .bind("trn:owned-rolling-stock:test-001")
        .bind("2024-07-01")
        .execute(pool)
        .await
        .expect("seed maintenance card");

        sqlx::query(
            "INSERT INTO maintenance_events (id, maintenance_card_id, date_performed, maintenance_type, notes) VALUES (?, ?, ?, ?, ?)",
        )
        .bind("trn:maintenance-event:00000000-0000-0000-0000-000000000201")
        .bind("trn:maintenance-card:00000000-0000-0000-0000-000000000101")
        .bind("2024-07-01")
        .bind("GENERAL_INSPECTION")
        .bind("Inspection complete")
        .execute(pool)
        .await
        .expect("seed maintenance event");

        sqlx::query("INSERT INTO formation_categories (id, name, is_custom) VALUES (?, ?, ?)")
            .bind("fc-test-001")
            .bind("Test Category")
            .bind(1_i64)
            .execute(pool)
            .await
            .expect("seed formation category");

        sqlx::query(
            "INSERT INTO train_formations \
             (id, name, category_id, epoch, notes, origin, destination, train_number) \
             VALUES (?, ?, ?, ?, ?, 'Milano', 'Zürich', 'TEE 57')",
        )
        .bind("tf-test-001")
        .bind("Test Formation")
        .bind("fc-test-001")
        .bind("VI")
        .bind("Roundtrip test formation")
        .execute(pool)
        .await
        .expect("seed train formation");

        sqlx::query(
            "INSERT INTO formation_elements \
               (id, formation_id, prototype_id, owned_rolling_stock_id, position_order, traction_override) \
               VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind("fe-test-001")
        .bind("tf-test-001")
        .bind("proto-test-001")
           .bind("trn:owned-rolling-stock:test-001")
        .bind(0_i64)
        .bind(0_i64)
        .execute(pool)
        .await
        .expect("seed formation element");

        sqlx::query(
            "INSERT INTO wishlists (id, name, notes, is_default, version) VALUES (?, ?, ?, ?, ?)",
        )
        .bind("wl-test-001")
        .bind("Test Wishlist")
        .bind("My wishlist notes")
        .bind(0_i64)
        .bind(0_i64)
        .execute(pool)
        .await
        .expect("seed wishlist");

        sqlx::query(
            "INSERT INTO wishlist_items \
             (id, wishlist_id, railway_model_id, priority, status, added_date, desired_price_amount, desired_price_currency) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind("wi-test-001")
        .bind("wl-test-001")
        .bind("trn:railway-model:test-manufacturer:test-001")
        .bind("NORMAL")
        .bind("WANTED")
        .bind("2024-02-01")
        .bind(12000_i64)
        .bind("EUR")
        .execute(pool)
        .await
        .expect("seed wishlist item");

        for sql in [
            // Only the tracked price refers to this seller
            "INSERT INTO sellers (id, name, type) VALUES ('trn:seller:tracked', 'Tracked', 'SHOP')",
            "INSERT INTO wishlist_item_prices \
             (id, wishlist_item_id, seller_id, price_amount, price_currency, observed_on) \
             VALUES ('wp-test-001', 'wi-test-001', 'trn:seller:tracked', 11000, 'EUR', '2024-03-01')",
        ] {
            sqlx::query(sql)
                .execute(pool)
                .await
                .expect("seed tracked price");
        }
    }

    /// Where the app stores the image with this name; creates the folder.
    fn image_path(root: &Path, name: &str) -> PathBuf {
        let folder = match name.split('_').nth(1) {
            Some("track") => ImageFolder::Tracks,
            Some("scenery") => ImageFolder::Accessories,
            Some("publication") => ImageFolder::Publications,
            _ => ImageFolder::Models,
        }
        .path(root);
        std::fs::create_dir_all(&folder).expect("create image folder");
        folder.join(name)
    }

    const MODEL: &str = "trn:railway-model:test-manufacturer:test-001";

    /// Adds an image to the seeded model, after the others, and returns the name of its file.
    async fn add_model_image(
        pool: &sqlx::SqlitePool,
        root: &Path,
        content: &str,
        is_preferred: bool,
    ) -> String {
        let id = uuid::Uuid::new_v4().to_string();
        sqlx::query(
            "INSERT INTO railway_model_images (id, railway_model_id, position, is_preferred) \
             VALUES (?1, ?2, (SELECT COUNT(1) FROM railway_model_images), ?3)",
        )
        .bind(&id)
        .bind(MODEL)
        .bind(is_preferred)
        .execute(pool)
        .await
        .expect("add image");
        let name = format!("{id}.png");
        std::fs::write(image_path(root, &name), content).expect("write image");
        name
    }

    /// The images of a model in order: their content, and whether each is the chosen one.
    async fn model_images(
        pool: &sqlx::SqlitePool,
        root: &Path,
        model_id: &str,
    ) -> Vec<(String, bool)> {
        let rows: Vec<(String, bool)> = sqlx::query_as(
            "SELECT id, is_preferred FROM railway_model_images \
             WHERE railway_model_id = ? ORDER BY position",
        )
        .bind(model_id)
        .fetch_all(pool)
        .await
        .expect("query images");
        rows.into_iter()
            .map(|(id, is_preferred)| {
                let path = image_path(root, &format!("{id}.png"));
                let content = std::fs::read_to_string(path).expect("read image");
                (content, is_preferred)
            })
            .collect()
    }

    /// Export the seeded pool to a new archive and return the archive path.
    ///
    /// The archive is written to `test_exports/` (gitignored) with a UUID filename
    /// so concurrent test runs never collide.
    async fn build_archive(pool: &sqlx::SqlitePool, media_dir: &Path) -> std::path::PathBuf {
        build_archive_with(pool, media_dir, &test_selection()).await
    }

    /// Run a full export of the selected entities and return the archive path.
    async fn build_archive_with(
        pool: &sqlx::SqlitePool,
        media_dir: &Path,
        selection: &ExportEntitySelection,
    ) -> std::path::PathBuf {
        let test_exports = Path::new("test_exports");
        tokio::fs::create_dir_all(test_exports)
            .await
            .expect("create test_exports dir");

        let archive_path = test_exports.join(format!("{}.zip", uuid::Uuid::new_v4()));
        let mut unit_of_work = SqliteUnitOfWork::new(pool)
            .await
            .expect("create export unit of work");
        export_to_archive(&mut unit_of_work, &archive_path, media_dir, selection)
            .await
            .expect("export_to_archive should succeed");
        archive_path
    }

    /// Run a full import pipeline against the given pool and return the result.
    async fn run_import(
        import_pool: &sqlx::SqlitePool,
        archive_path: &Path,
        import_media_dir: &Path,
    ) -> ImportResult {
        let package_port = InfrastructurePackageManipulation;
        let (format, manifest, _counts) =
            ValidatePackageUseCase::execute(&package_port, archive_path)
                .await
                .expect("ValidatePackageUseCase should succeed");
        // The preview validates the manifest again, after it went through these types
        package_port
            .validate_manifest(&serde_json::to_value(&manifest).expect("manifest to JSON"))
            .await
            .expect("the manifest should still follow the schema");

        let repo = SqliteImportRepository::new(import_pool.clone());
        let use_case = ExecuteImportUseCase::new(Arc::new(repo));
        let session = ImportSession::new(archive_path.to_path_buf(), format);

        use_case
            .execute(
                &session,
                &manifest,
                archive_path,
                import_media_dir,
                ImportMode::Merge,
            )
            .await
            .expect("ExecuteImportUseCase should succeed")
    }

    /// Create a fresh in-memory SQLite pool with all migrations applied.
    async fn fresh_import_pool() -> sqlx::SqlitePool {
        let pool = sqlx::sqlite::SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("create in-memory import pool");
        sqlx::query("PRAGMA foreign_keys = ON")
            .execute(&pool)
            .await
            .expect("enable foreign keys");
        sqlx::migrate!("./migrations")
            .run(&pool)
            .await
            .expect("apply migrations to import pool");
        pool
    }

    // ── Tests ─────────────────────────────────────────────────────────────────

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_export_a_formation_with_an_unassigned_slot(pool: sqlx::SqlitePool) {
        seed_pool(&pool).await;
        let dir = tempfile::tempdir().unwrap();
        let before = crate::backup::infrastructure::manifest_builder::build_manifest(
            &pool,
            &test_selection(),
            dir.path(),
        )
        .await;
        assert!(before.is_ok(), "baseline {before:?}");
        sqlx::query("UPDATE formation_elements SET owned_rolling_stock_id = NULL")
            .execute(&pool)
            .await
            .unwrap();
        let after = crate::backup::infrastructure::manifest_builder::build_manifest(
            &pool,
            &test_selection(),
            dir.path(),
        )
        .await;
        assert!(after.is_ok(), "{:?}", after.err());
    }

    /// An archive from before the rule that a vehicle has one place at most in a formation.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_import_a_repeated_vehicle_once(pool: sqlx::SqlitePool) {
        seed_pool(&pool).await;
        for sql in [
            "DROP INDEX idx_formation_elements_vehicle_unique",
            "UPDATE formation_elements \
             SET snapshot_series_code = 'BR 101', snapshot_company_name = 'Test Railway'",
            "INSERT INTO formation_elements \
             (id, formation_id, prototype_id, owned_rolling_stock_id, snapshot_series_code, \
              snapshot_company_name, position_order) \
             SELECT 'fe-again', formation_id, prototype_id, owned_rolling_stock_id, \
                    snapshot_series_code, snapshot_company_name, 1 FROM formation_elements",
        ] {
            sqlx::query(sql).execute(&pool).await.expect("seed slots");
        }
        let media = tempfile::tempdir().expect("media");
        let archive = build_archive(&pool, media.path()).await;
        let import_pool = fresh_import_pool().await;

        let result = run_import(&import_pool, &archive, media.path()).await;

        assert_eq!(
            result.issues,
            [ImportIssue {
                record_type: ImportRecordType::FormationElements,
                record: "Test Formation: 2".into(),
                reason: ImportIssueReason::RepeatedVehicle,
                detail: None,
            }]
        );
        let slots: Vec<(String, Option<String>, Option<String>)> = sqlx::query_as(
            "SELECT id, owned_rolling_stock_id, snapshot_series_code \
             FROM formation_elements ORDER BY position_order",
        )
        .fetch_all(&import_pool)
        .await
        .expect("imported slots");
        assert_eq!(
            slots,
            [
                (
                    "fe-test-001".into(),
                    Some("trn:owned-rolling-stock:test-001".into()),
                    Some("BR 101".into())
                ),
                ("fe-again".into(), None, None),
            ]
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_keep_a_place_whose_livery_is_missing(pool: sqlx::SqlitePool) {
        seed_pool(&pool).await;
        sqlx::raw_sql(
            "PRAGMA foreign_keys = OFF; \
             UPDATE formation_elements SET livery_id = 'gone', road_number = '101 001'; \
             PRAGMA foreign_keys = ON;",
        )
        .execute(&pool)
        .await
        .expect("set a livery that is not there");
        let media = tempfile::tempdir().expect("media");
        let archive = build_archive(&pool, media.path()).await;
        let import_pool = fresh_import_pool().await;

        let result = run_import(&import_pool, &archive, media.path()).await;

        assert_eq!(
            result.issues,
            [ImportIssue {
                record_type: ImportRecordType::FormationElements,
                record: "Test Formation: 1".into(),
                reason: ImportIssueReason::LinkRemoved,
                detail: Some("gone".into()),
            }]
        );
        let place: (Option<String>, Option<String>) =
            sqlx::query_as("SELECT livery_id, road_number FROM formation_elements")
                .fetch_one(&import_pool)
                .await
                .expect("imported place");
        assert_eq!(place, (None, Some("101 001".into())));
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_preserve_the_loads_of_the_wagons(pool: sqlx::SqlitePool) {
        const LOADS: &str = "SELECT element_id, position, size, livery, quantity \
                             FROM formation_element_loads ORDER BY element_id, position";
        type Load = (String, i64, String, Option<String>, i64);
        seed_pool(&pool).await;
        // The locomotive can't have loads: the application would not let the user add them
        sqlx::raw_sql(
            "INSERT INTO prototypes \
             (id, railway_company_id, series_code, specification_type, is_motorized, is_custom) \
             VALUES ('wagon', 'trn:railway-company:test-railway', 'Sgns', 'FREIGHT_CAR', 0, 1); \
             INSERT INTO formation_elements (id, formation_id, prototype_id, position_order) \
             VALUES ('fe-wagon', 'tf-test-001', 'wagon', 1); \
             INSERT INTO formation_element_loads (element_id, position, size, livery, quantity) \
             VALUES ('fe-wagon', 0, 'FEET45', 'Hapag-Lloyd', 1), ('fe-wagon', 1, 'FEET20', NULL, 2); \
             INSERT INTO formation_element_loads (element_id, position, size, quantity) \
             SELECT id, 0, 'FEET20', 1 FROM formation_elements WHERE position_order = 0;",
        )
        .execute(&pool)
        .await
        .expect("seed loads");
        let media = tempfile::tempdir().expect("media");
        let archive = build_archive(&pool, media.path()).await;
        let import_pool = fresh_import_pool().await;

        let result = run_import(&import_pool, &archive, media.path()).await;

        assert_eq!(
            result.issues,
            [ImportIssue {
                record_type: ImportRecordType::FormationElements,
                record: "Test Formation: 1".into(),
                reason: ImportIssueReason::InvalidValue,
                detail: Some("loads".into()),
            }]
        );
        let imported: Vec<Load> = sqlx::query_as(LOADS)
            .fetch_all(&import_pool)
            .await
            .expect("imported loads");
        assert_eq!(
            imported,
            [
                (
                    "fe-wagon".into(),
                    0,
                    "FEET45".into(),
                    Some("Hapag-Lloyd".into()),
                    1
                ),
                ("fe-wagon".into(), 1, "FEET20".into(), None, 2),
            ]
        );
    }

    /// A slot with a model, one never assigned, and one whose model was deleted.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_preserve_the_unassigned_slots_of_a_formation(pool: sqlx::SqlitePool) {
        type Slot = (
            String,
            String,
            Option<String>,
            Option<String>,
            Option<String>,
            i64,
            i64,
            String,
            Option<String>,
        );
        const SLOTS: &str = "SELECT id, prototype_id, owned_rolling_stock_id, \
                snapshot_series_code, snapshot_company_name, position_order, traction_override, \
                match_rule, \
                service_level || livery_id || road_number || note || evidence \
             FROM formation_elements ORDER BY position_order";
        seed_pool(&pool).await;
        for sql in [
            "INSERT INTO formation_sources (id, formation_id, position, title, link, note) \
             VALUES ('source-b', 'tf-test-001', 3, 'Page', 'https://example.org/', 'Seen'), \
                    ('source-a', 'tf-test-001', 1, 'Book', NULL, NULL)",
            "UPDATE formation_elements \
             SET snapshot_series_code = 'BR 101', snapshot_company_name = 'Test Railway'",
            "INSERT INTO formation_elements \
             (id, formation_id, prototype_id, snapshot_series_code, snapshot_company_name, \
              position_order, traction_override) \
             VALUES ('fe-never-assigned', 'tf-test-001', 'proto-test-001', NULL, NULL, 1, -1), \
                    ('fe-deleted', 'tf-test-001', 'proto-test-001', 'BR 101', 'Test Railway', 2, 1)",
            "INSERT INTO liveries (id, railway_company_id, code) \
             VALUES ('livery-of-the-train', 'trn:railway-company:test-railway', 'ORIENTROT')",
            "UPDATE formation_elements \
             SET match_rule = 'FAMILY', service_level = 'SECOND', \
                 livery_id = 'livery-of-the-train', road_number = '101 001', note = 'Seen', \
                 evidence = 'ASSUMED' \
             WHERE id = 'fe-deleted'",
        ] {
            sqlx::query(sql).execute(&pool).await.expect("seed slots");
        }
        let media = tempfile::tempdir().expect("media");
        let archive = build_archive(&pool, media.path()).await;
        let import_pool = fresh_import_pool().await;

        let result = run_import(&import_pool, &archive, media.path()).await;

        assert_eq!(result.issues, []);
        let exported: Vec<Slot> = sqlx::query_as(SLOTS)
            .fetch_all(&pool)
            .await
            .expect("exported slots");
        let imported: Vec<Slot> = sqlx::query_as(SLOTS)
            .fetch_all(&import_pool)
            .await
            .expect("imported slots");
        let sources: Vec<(String, String, Option<String>, Option<String>)> =
            sqlx::query_as("SELECT id, title, link, note FROM formation_sources ORDER BY position")
                .fetch_all(&import_pool)
                .await
                .expect("imported sources");
        assert_eq!(
            sources,
            [
                ("source-a".into(), "Book".into(), None, None),
                (
                    "source-b".into(),
                    "Page".into(),
                    Some("https://example.org/".into()),
                    Some("Seen".into())
                ),
            ]
        );
        let route: (String, String, String) =
            sqlx::query_as("SELECT origin, destination, train_number FROM train_formations")
                .fetch_one(&import_pool)
                .await
                .expect("imported route");
        assert_eq!(route, ("Milano".into(), "Zürich".into(), "TEE 57".into()));
        assert_eq!(exported.len(), 3);
        assert_eq!(imported, exported);
        let rules: Vec<&str> = imported.iter().map(|slot| slot.7.as_str()).collect();
        assert_eq!(rules, ["PROTOTYPE", "PROTOTYPE", "FAMILY"]);
        assert_eq!(
            imported[2].8.as_deref(),
            Some("SECONDlivery-of-the-train101 001SeenASSUMED")
        );
        assert_eq!(imported[0].8, None);
        tokio::fs::remove_file(&archive).await.ok();
    }

    /// A link of an archive could start a program, if it were not one of the web.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_not_import_a_source_that_links_outside_the_web(pool: sqlx::SqlitePool) {
        seed_pool(&pool).await;
        let mut connection = pool.acquire().await.expect("connection");
        sqlx::raw_sql(
            "PRAGMA ignore_check_constraints = ON; \
             INSERT INTO formation_sources (id, formation_id, position, title, link) \
             VALUES ('scan', 'tf-test-001', 0, 'Scan', 'file:///home/scan.pdf'), \
                    ('page', 'tf-test-001', 1, 'Page', 'https://example.org'); \
             PRAGMA ignore_check_constraints = OFF;",
        )
        .execute(&mut *connection)
        .await
        .expect("seed sources");
        drop(connection);
        let media = tempfile::tempdir().expect("media");
        let archive = build_archive(&pool, media.path()).await;
        let import_pool = fresh_import_pool().await;

        let result = run_import(&import_pool, &archive, media.path()).await;

        let issues: Vec<_> = result
            .issues
            .iter()
            .map(|issue| (issue.record_type, issue.record.as_str()))
            .collect();
        assert_eq!(
            issues,
            [(ImportRecordType::FormationSources, "Test Formation: Scan")]
        );
        let imported: Vec<String> = sqlx::query_scalar("SELECT id FROM formation_sources")
            .fetch_all(&import_pool)
            .await
            .expect("imported sources");
        assert_eq!(imported, ["page"]);
        tokio::fs::remove_file(&archive).await.ok();
    }

    /// Full export → import roundtrip: all seeded entities must appear in the
    /// import database with the same IDs.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_preserve_all_exported_entities_on_roundtrip(pool: sqlx::SqlitePool) {
        seed_pool(&pool).await;

        // Create a fake image so the archive is non-trivial
        let media_dir = tempfile::tempdir().expect("media tempdir");
        add_model_image(&pool, media_dir.path(), "photo", false).await;

        let archive_path = build_archive(&pool, media_dir.path()).await;
        assert!(
            archive_path.exists(),
            "archive file must exist after export"
        );
        assert!(
            tokio::fs::metadata(&archive_path).await.unwrap().len() > 0,
            "archive must not be empty"
        );

        let import_pool = fresh_import_pool().await;
        let import_media_dir = tempfile::tempdir().expect("import media tempdir");

        let result = run_import(&import_pool, &archive_path, import_media_dir.path()).await;

        // --- ImportResult counters ---
        assert_eq!(result.added.manufacturers, 1, "one manufacturer added");
        assert_eq!(result.added.railway_models, 1, "one railway model added");
        assert_eq!(
            result.added.collection_items, 1,
            "one collection item added"
        );
        assert_eq!(result.added.sellers, 2, "two sellers added");
        assert_eq!(
            result.added.maintenance_cards, 1,
            "one maintenance card added"
        );
        assert_eq!(
            result.added.train_formations, 1,
            "one train formation added"
        );
        assert_eq!(result.added.wishlists, 1, "one wishlist added");
        assert_eq!(
            result.skipped.manufacturers, 0,
            "no duplicate manufacturers"
        );
        assert_eq!(
            result.skipped.railway_models, 0,
            "no duplicate railway models"
        );
        assert_eq!(
            result.skipped.collection_items, 0,
            "no duplicate collection items"
        );
        assert_eq!(result.skipped.sellers, 0, "no duplicate sellers");
        assert!(result.images_failed.is_empty(), "no image failures");

        // --- Database state ---
        let count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM manufacturers WHERE id = 'trn:manufacturer:test-manufacturer'",
        )
        .fetch_one(&import_pool)
        .await
        .unwrap();
        assert_eq!(count, 1, "manufacturer must exist in import DB");

        let count: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM railway_models WHERE id = 'trn:railway-model:test-manufacturer:test-001'")
                .fetch_one(&import_pool)
                .await
                .unwrap();
        assert_eq!(count, 1, "railway model must exist in import DB");

        let count: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM collection_items WHERE id = 'trn:collection-item:00000000-0000-0000-0000-000000000001'")
                .fetch_one(&import_pool)
                .await
                .unwrap();
        assert_eq!(count, 1, "collection item must exist in import DB");

        let count: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM sellers WHERE id = 'trn:seller:test-shop'")
                .fetch_one(&import_pool)
                .await
                .unwrap();
        assert_eq!(count, 1, "seller must exist in import DB");

        let count: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM train_formations WHERE id = 'tf-test-001'")
                .fetch_one(&import_pool)
                .await
                .unwrap();
        assert_eq!(count, 1, "train formation must exist in import DB");

        let count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM formation_elements WHERE formation_id = 'tf-test-001'",
        )
        .fetch_one(&import_pool)
        .await
        .unwrap();
        assert_eq!(count, 1, "formation element must exist in import DB");

        let it_translation_count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM railway_model_translations \
             WHERE railway_model_id = 'trn:railway-model:test-manufacturer:test-001' AND language_code = 'it' \
               AND description = 'Locomotiva di test'",
        )
        .fetch_one(&import_pool)
        .await
        .unwrap();
        assert_eq!(
            it_translation_count, 1,
            "italian translation must roundtrip"
        );

        let rs_count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM rolling_stocks \
             WHERE id = 'trn:rolling-stock:rs-test-001' AND railway_model_id = 'trn:railway-model:test-manufacturer:test-001' \
             AND service_level_override = 'FIRST_SECOND' \
             AND prototype_id = 'proto-test-001' AND livery_id = 'livery-test-001' AND CAST(length_millimeters AS REAL) = 213 \
               AND technical_coupling_socket = 'NEM_362' AND control = 'DCC_READY'",
        )
        .fetch_one(&import_pool)
        .await
        .unwrap();
        assert_eq!(rs_count, 1, "rolling stock extended fields must roundtrip");

        let texts: (String, String, String) = sqlx::query_as(
            "SELECT series_label, friendly_name, livery FROM rolling_stock_details \
             WHERE rolling_stock_id = 'trn:rolling-stock:rs-test-001' AND language_code = 'de'",
        )
        .fetch_one(&import_pool)
        .await
        .unwrap();
        assert_eq!(
            texts,
            ("1. Serie".into(), "Zugpferd".into(), "Verkehrsrot".into()),
            "prototype and livery texts must roundtrip"
        );

        let ors_count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM owned_rolling_stocks \
                         WHERE id = 'trn:owned-rolling-stock:test-001' \
               AND collection_item_id = 'trn:collection-item:00000000-0000-0000-0000-000000000001' \
               AND rolling_stock_id = 'trn:rolling-stock:rs-test-001'",
        )
        .fetch_one(&import_pool)
        .await
        .unwrap();
        assert_eq!(
            ors_count, 1,
            "owned_rolling_stock must roundtrip with rolling_stock_id"
        );

        let maintenance_event_count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM maintenance_events \
             WHERE id = 'trn:maintenance-event:00000000-0000-0000-0000-000000000201' AND maintenance_type = 'GENERAL_INSPECTION'",
        )
        .fetch_one(&import_pool)
        .await
        .unwrap();
        assert_eq!(
            maintenance_event_count, 1,
            "maintenance events must roundtrip"
        );

        let wishlist_count: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM wishlists WHERE id = 'wl-test-001'")
                .fetch_one(&import_pool)
                .await
                .unwrap();
        assert_eq!(wishlist_count, 1, "wishlist must exist in import DB");

        let wishlist_item_count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM wishlist_items WHERE id = 'wi-test-001' \
             AND wishlist_id = 'wl-test-001' AND status = 'WANTED' \
             AND desired_price_amount = 12000 AND desired_price_currency = 'EUR'",
        )
        .fetch_one(&import_pool)
        .await
        .unwrap();
        assert_eq!(wishlist_item_count, 1, "wishlist item must roundtrip");

        let tracked: Vec<(String, String, i64, String, String)> = sqlx::query_as(
            "SELECT wishlist_item_id, seller_id, price_amount, price_currency, observed_on \
             FROM wishlist_item_prices",
        )
        .fetch_all(&import_pool)
        .await
        .unwrap();
        assert_eq!(
            tracked,
            [(
                "wi-test-001".to_string(),
                "trn:seller:tracked".to_string(),
                11000,
                "EUR".to_string(),
                "2024-03-01".to_string()
            )],
            "tracked prices must roundtrip"
        );
    }

    /// Manufacturers and railway companies known here by name, under another id, are not
    /// inserted: neither the preview nor the report may count them as new.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_count_records_known_by_name_as_skipped(pool: sqlx::SqlitePool) {
        for table in ["manufacturers", "railway_companies"] {
            sqlx::query(sqlx::AssertSqlSafe(format!(
                "INSERT INTO {table} (id, name, status) VALUES ('local', 'Known Name', 'ACTIVE')"
            )))
            .execute(&pool)
            .await
            .expect("seed local record");
        }
        let data: DataContainerDto = serde_json::from_value(serde_json::json!({
            "manufacturers": [
                { "id": "other", "name": "KNOWN NAME" },
                { "id": "new", "name": "New Name" }
            ],
            "railwayCompanies": [
                { "id": "other", "name": "KNOWN NAME" },
                { "id": "new", "name": "New Name" }
            ]
        }))
        .expect("valid data");

        let repo = SqliteImportRepository::new(pool.clone());
        let duplicates = repo.check_duplicates(&data).await.expect("check");
        for dupes in [
            &duplicates.manufacturer_dupes,
            &duplicates.railway_company_dupes,
        ] {
            assert_eq!(dupes.duplicate_ids, ["other"]);
            assert_eq!(dupes.new_ids, ["new"]);
        }

        let media_dir = tempfile::tempdir().expect("media tempdir");
        let result = repo
            .persist(
                &data,
                &duplicates,
                Path::new("unused.zip"),
                media_dir.path(),
            )
            .await
            .expect("persist");
        assert_eq!(result.added.manufacturers, 1);
        assert_eq!(result.skipped.manufacturers, 1);
        assert_eq!(result.added.railway_companies, 1);
        assert_eq!(result.skipped.railway_companies, 1);
    }

    async fn count(pool: &sqlx::SqlitePool, table: &str) -> i64 {
        sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT COUNT(*) FROM {table}")))
            .fetch_one(pool)
            .await
            .expect("count rows")
    }

    /// An item whose added date was edited after the export is still the same item: its
    /// purchase must not be inserted again.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_keep_one_purchase_on_reimport_after_a_date_edit(pool: sqlx::SqlitePool) {
        seed_pool(&pool).await;
        let media_dir = tempfile::tempdir().expect("media tempdir");
        let archive_path = build_archive(&pool, media_dir.path()).await;
        assert_eq!(count(&pool, "purchase_infos").await, 1);
        sqlx::query("UPDATE collection_items SET added_date = '2024-03-03'")
            .execute(&pool)
            .await
            .expect("edit added date");

        let result = run_import(&pool, &archive_path, media_dir.path()).await;

        assert_eq!(result.added.collection_items, 0);
        assert_eq!(result.skipped.collection_items, 1);
        assert_eq!(count(&pool, "purchase_infos").await, 1);
    }

    /// A manufacturer and a railway company known here under other ids: the imported records
    /// must refer to the local ones.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_link_imported_records_to_the_local_manufacturer_and_company(
        pool: sqlx::SqlitePool,
    ) {
        seed_pool(&pool).await;
        let media_dir = tempfile::tempdir().expect("media tempdir");
        let archive_path = build_archive(&pool, media_dir.path()).await;

        let local = fresh_import_pool().await;
        seed_local_names(&local).await;
        let result = run_import(&local, &archive_path, media_dir.path()).await;

        assert_eq!(result.added.manufacturers, 0);
        assert_eq!(result.added.railway_models, 1);
        assert_eq!(result.added.owned_rolling_stocks, 1);
        assert_eq!(result.added.train_formations, 1);
        let linked: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM railway_models m \
             JOIN rolling_stocks r ON r.railway_model_id = m.id \
             JOIN prototypes p ON p.id = r.prototype_id \
             JOIN liveries l ON l.id = r.livery_id \
             WHERE m.manufacturer_id = 'local-maker' AND p.railway_company_id = 'local-company' \
               AND l.railway_company_id = 'local-company'",
        )
        .fetch_one(&local)
        .await
        .expect("query links");
        assert_eq!(linked, 1);
    }

    /// The model is known here too, under another id: it must not be duplicated, and the
    /// items, owned rolling stocks, wishlists and image must follow it.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_link_imported_items_to_the_local_model(pool: sqlx::SqlitePool) {
        seed_pool(&pool).await;
        let media_dir = tempfile::tempdir().expect("media tempdir");
        add_model_image(&pool, media_dir.path(), "photo", false).await;
        sqlx::query("UPDATE formation_elements SET livery_id = 'livery-test-001'")
            .execute(&pool)
            .await
            .expect("set the livery of the place");
        let archive_path = build_archive(&pool, media_dir.path()).await;

        let local = fresh_import_pool().await;
        seed_local_names(&local).await;
        for statement in [
            "INSERT INTO liveries (id, railway_company_id, code) \
             VALUES ('local-livery', 'local-company', 'VERKEHRSROT')",
            "INSERT INTO railway_models \
             (id, manufacturer_id, product_code, power_method, scale, epoch, category) \
             VALUES ('local:model', 'local-maker', 'TEST-001', 'DC', 'H0', 'VI', 'LOCOMOTIVES')",
            "INSERT INTO prototypes \
             (id, railway_company_id, series_code, specification_type, locomotive_type, \
              is_motorized, is_custom) \
             VALUES ('local-prototype', 'local-company', 'BR 101', 'LOCOMOTIVE', \
                     'ELECTRIC_LOCOMOTIVE', 1, 1)",
            "INSERT INTO rolling_stocks (id, railway_model_id, prototype_id) \
             VALUES ('local-stock', 'local:model', 'local-prototype')",
        ] {
            sqlx::query(statement)
                .execute(&local)
                .await
                .expect("seed local model");
        }
        let local_media = tempfile::tempdir().expect("local media tempdir");
        let result = run_import(&local, &archive_path, local_media.path()).await;

        assert_eq!(result.skipped.railway_models, 1);
        assert_eq!(result.added.collection_items, 1);
        assert_eq!(count(&local, "railway_models").await, 1);
        assert_eq!(count(&local, "rolling_stocks").await, 1);
        for (query, expected) in [
            (
                "SELECT railway_model_id FROM collection_items",
                "local:model",
            ),
            ("SELECT railway_model_id FROM wishlist_items", "local:model"),
            (
                "SELECT rolling_stock_id FROM owned_rolling_stocks",
                "local-stock",
            ),
            (
                "SELECT prototype_id FROM formation_elements",
                "local-prototype",
            ),
            ("SELECT livery_id FROM formation_elements", "local-livery"),
        ] {
            let id: String = sqlx::query_scalar(query)
                .fetch_one(&local)
                .await
                .expect("query link");
            assert_eq!(id, expected, "{query}");
        }
        assert_eq!(result.images_imported, 1);
        assert_eq!(
            model_images(&local, local_media.path(), "local:model").await,
            [("photo".to_string(), false)]
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_restore_the_images_of_a_model_in_order(pool: sqlx::SqlitePool) {
        seed_pool(&pool).await;
        let media_dir = tempfile::tempdir().expect("media tempdir");
        for (content, is_preferred) in [("front", false), ("side", true), ("rear", false)] {
            add_model_image(&pool, media_dir.path(), content, is_preferred).await;
        }
        let archive_path = build_archive(&pool, media_dir.path()).await;

        let local = fresh_import_pool().await;
        let local_media = tempfile::tempdir().expect("local media tempdir");
        let expected = [("front", false), ("side", true), ("rear", false)]
            .map(|(content, is_preferred)| (content.to_string(), is_preferred));
        // The second import finds images there, and adds none
        for imported in [3, 0] {
            let result = run_import(&local, &archive_path, local_media.path()).await;
            assert_eq!(result.images_imported, imported);
            assert!(result.images_failed.is_empty());
            let images = model_images(&local, local_media.path(), MODEL).await;
            assert_eq!(images, expected);
        }

        let _ = tokio::fs::remove_file(&archive_path).await;
    }

    /// Older archives state one image, on the collection item, named after the model.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_import_the_model_image_of_an_older_archive(pool: sqlx::SqlitePool) {
        seed_pool(&pool).await;
        let media_dir = tempfile::tempdir().expect("media tempdir");
        let archive_path = build_archive(&pool, media_dir.path()).await;
        let manifest = ArchiveExtractor::extract_file(&archive_path, "manifest.json").unwrap();
        let mut manifest: serde_json::Value = serde_json::from_slice(&manifest).unwrap();
        let name = "trn_railway-model_test-manufacturer_test-001.png";
        manifest["data"]["collectionItems"][0]["image"] = name.into();
        let older = media_dir.path().join("older.zip");
        let mut zip = zip::ZipWriter::new(std::fs::File::create(&older).unwrap());
        for (entry, content) in [
            ("manifest.json", manifest.to_string()),
            (&format!("images/{name}"), "photo".to_string()),
        ] {
            zip.start_file(entry, zip::write::SimpleFileOptions::default())
                .unwrap();
            std::io::Write::write_all(&mut zip, content.as_bytes()).unwrap();
        }
        zip.finish().unwrap();

        let local = fresh_import_pool().await;
        let local_media = tempfile::tempdir().expect("local media tempdir");
        let result = run_import(&local, &older, local_media.path()).await;

        assert_eq!(result.images_imported, 1);
        assert_eq!(
            model_images(&local, local_media.path(), MODEL).await,
            [("photo".to_string(), false)]
        );
        let _ = tokio::fs::remove_file(&archive_path).await;
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_preserve_the_family_of_a_prototype(pool: sqlx::SqlitePool) {
        seed_pool(&pool).await;
        let media_dir = tempfile::tempdir().expect("media tempdir");
        for family in [None, Some("BR 101".to_string())] {
            sqlx::query("UPDATE prototypes SET family_code = ?")
                .bind(&family)
                .execute(&pool)
                .await
                .expect("set family");
            let archive_path = build_archive(&pool, media_dir.path()).await;

            let import_pool = fresh_import_pool().await;
            run_import(&import_pool, &archive_path, media_dir.path()).await;

            let imported: Option<String> = sqlx::query_scalar("SELECT family_code FROM prototypes")
                .fetch_one(&import_pool)
                .await
                .expect("query family");
            assert_eq!(imported, family);
        }
    }

    async fn favourites(pool: &sqlx::SqlitePool) -> Vec<(String, Option<bool>)> {
        sqlx::query_as(
            "SELECT name, is_favourite FROM sellers WHERE id LIKE 'trn:seller:fav-%' ORDER BY id",
        )
        .fetch_all(pool)
        .await
        .expect("query favourites")
    }

    async fn add_favourites(pool: &sqlx::SqlitePool, sellers: [(&str, Option<bool>); 3]) {
        for (index, (name, is_favourite)) in sellers.into_iter().enumerate() {
            sqlx::query(
                "INSERT INTO sellers (id, name, type, is_favourite) VALUES (?, ?, 'SHOP', ?)",
            )
            .bind(format!("trn:seller:fav-{index}"))
            .bind(name)
            .bind(is_favourite)
            .execute(pool)
            .await
            .expect("insert seller");
        }
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_preserve_the_favourite_sellers(pool: sqlx::SqlitePool) {
        seed_pool(&pool).await;
        add_favourites(
            &pool,
            [
                ("Favourite", Some(true)),
                ("Removed", Some(false)),
                ("Undecided", None),
            ],
        )
        .await;
        let media_dir = tempfile::tempdir().expect("media tempdir");
        let archive_path = build_archive(&pool, media_dir.path()).await;

        let import_pool = fresh_import_pool().await;
        run_import(&import_pool, &archive_path, media_dir.path()).await;

        assert_eq!(favourites(&import_pool).await, favourites(&pool).await);
    }

    /// The shops that come with the application are always there before an import.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_import_favourites_only_where_nothing_was_decided(pool: sqlx::SqlitePool) {
        seed_pool(&pool).await;
        add_favourites(
            &pool,
            [("A", Some(true)), ("B", Some(true)), ("C", Some(false))],
        )
        .await;
        let media_dir = tempfile::tempdir().expect("media tempdir");
        let archive_path = build_archive(&pool, media_dir.path()).await;

        let import_pool = fresh_import_pool().await;
        add_favourites(
            &import_pool,
            [("A", None), ("B", Some(false)), ("C", Some(true))],
        )
        .await;
        run_import(&import_pool, &archive_path, media_dir.path()).await;

        assert_eq!(
            favourites(&import_pool).await,
            [
                ("A".to_string(), Some(true)),
                ("B".to_string(), Some(false)),
                ("C".to_string(), Some(true)),
            ]
        );
    }

    async fn add_makers_and_companies(pool: &sqlx::SqlitePool, prefix: &str, favourites: &str) {
        for (table, kind) in [
            ("manufacturers", "manufacturer"),
            ("railway_companies", "railway-company"),
        ] {
            for name in ["Fav-A", "Fav-B", "Fav-C"] {
                sqlx::query(sqlx::AssertSqlSafe(format!(
                    "INSERT INTO {table} (id, name, status, is_favourite) \
                     VALUES (?, ?, 'ACTIVE', ?)"
                )))
                .bind(format!("trn:{kind}:{prefix}-{}", name.to_lowercase()))
                .bind(name)
                .bind(favourites.contains(name))
                .execute(pool)
                .await
                .expect("insert entry");
            }
        }
    }

    async fn favourite_makers_and_companies(pool: &sqlx::SqlitePool) -> Vec<String> {
        sqlx::query_scalar(
            "SELECT 'maker ' || name FROM manufacturers WHERE is_favourite \
             UNION ALL SELECT 'company ' || name FROM railway_companies WHERE is_favourite \
             ORDER BY 1",
        )
        .fetch_all(pool)
        .await
        .expect("query favourites")
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_preserve_the_favourite_manufacturers_and_companies(pool: sqlx::SqlitePool) {
        seed_pool(&pool).await;
        add_makers_and_companies(&pool, "here", "Fav-A").await;
        let media_dir = tempfile::tempdir().expect("media tempdir");
        let archive_path = build_archive(&pool, media_dir.path()).await;

        let import_pool = fresh_import_pool().await;
        run_import(&import_pool, &archive_path, media_dir.path()).await;

        assert_eq!(
            favourite_makers_and_companies(&import_pool).await,
            ["company Fav-A", "maker Fav-A"]
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_preserve_the_companies_of_the_user(pool: sqlx::SqlitePool) {
        seed_pool(&pool).await;
        add_makers_and_companies(&pool, "here", "").await;
        sqlx::query("UPDATE railway_companies SET is_custom = 1 WHERE name = 'Fav-B'")
            .execute(&pool)
            .await
            .expect("custom company");
        let media_dir = tempfile::tempdir().expect("media tempdir");
        let archive_path = build_archive(&pool, media_dir.path()).await;

        let import_pool = fresh_import_pool().await;
        run_import(&import_pool, &archive_path, media_dir.path()).await;

        let custom: Vec<String> =
            sqlx::query_scalar("SELECT name FROM railway_companies WHERE is_custom")
                .fetch_all(&import_pool)
                .await
                .expect("query companies");
        assert_eq!(custom, ["Fav-B"]);
    }

    /// The seeded ones are always there before an import, maybe under another id.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_add_the_favourites_of_the_archive_to_known_entries(pool: sqlx::SqlitePool) {
        seed_pool(&pool).await;
        add_makers_and_companies(&pool, "here", "Fav-A").await;
        let media_dir = tempfile::tempdir().expect("media tempdir");
        let archive_path = build_archive(&pool, media_dir.path()).await;

        for prefix in ["here", "there"] {
            let import_pool = fresh_import_pool().await;
            add_makers_and_companies(&import_pool, prefix, "Fav-B").await;
            run_import(&import_pool, &archive_path, media_dir.path()).await;

            assert_eq!(
                favourite_makers_and_companies(&import_pool).await,
                [
                    "company Fav-A",
                    "company Fav-B",
                    "maker Fav-A",
                    "maker Fav-B"
                ]
            );
        }
    }

    /// A formation category known here under another id: the imported formation must use it.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_link_imported_formations_to_the_local_category(pool: sqlx::SqlitePool) {
        seed_pool(&pool).await;
        let media_dir = tempfile::tempdir().expect("media tempdir");
        let archive_path = build_archive(&pool, media_dir.path()).await;

        let local = fresh_import_pool().await;
        sqlx::query(
            "INSERT INTO formation_categories (id, name, is_custom) \
             VALUES ('local-category', 'Test Category', 1)",
        )
        .execute(&local)
        .await
        .expect("seed local category");
        let result = run_import(&local, &archive_path, media_dir.path()).await;

        assert_eq!(result.added.train_formations, 1);
        let category: Option<String> =
            sqlx::query_scalar("SELECT category_id FROM train_formations WHERE id = 'tf-test-001'")
                .fetch_one(&local)
                .await
                .expect("query category");
        assert_eq!(category.as_deref(), Some("local-category"));
        let same_name: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM formation_categories WHERE name = 'Test Category'",
        )
        .fetch_one(&local)
        .await
        .expect("count categories");
        assert_eq!(same_name, 1);
    }

    /// The names of the wishlists, each with how many models it has.
    async fn wishlist_names(pool: &sqlx::SqlitePool) -> Vec<(String, i64)> {
        sqlx::query_as(
            "SELECT name, (SELECT COUNT(*) FROM wishlist_items WHERE wishlist_id = wishlists.id) \
             FROM wishlists ORDER BY name",
        )
        .fetch_all(pool)
        .await
        .expect("query wishlists")
    }

    async fn add_wishlist(pool: &sqlx::SqlitePool, id: &str, name: &str) {
        sqlx::query("INSERT INTO wishlists (id, name) VALUES (?, ?)")
            .bind(id)
            .bind(name)
            .execute(pool)
            .await
            .expect("add wishlist");
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_number_an_imported_wishlist_whose_name_is_taken(pool: sqlx::SqlitePool) {
        seed_pool(&pool).await;
        let media_dir = tempfile::tempdir().expect("media tempdir");
        let archive_path = build_archive(&pool, media_dir.path()).await;
        let local = fresh_import_pool().await;
        add_wishlist(&local, "local-list", "TEST wishlist ").await;

        let first = run_import(&local, &archive_path, media_dir.path()).await;
        assert_eq!(first.added.wishlists, 1);
        let expected = vec![
            ("TEST wishlist ".to_string(), 0),
            ("Test Wishlist (2)".to_string(), 1),
        ];
        assert_eq!(wishlist_names(&local).await, expected);

        // It no longer has the name of the backup, but it is still the same list
        let second = run_import(&local, &archive_path, media_dir.path()).await;
        assert_eq!(second.added.wishlists, 0);
        assert_eq!(second.skipped.wishlists, 1);
        assert_eq!(wishlist_names(&local).await, expected);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_number_wishlists_with_the_same_name_in_a_backup(pool: sqlx::SqlitePool) {
        for id in ["list-1", "list-2", "list-3"] {
            add_wishlist(&pool, id, "Christmas").await;
        }
        let media_dir = tempfile::tempdir().expect("media tempdir");
        let archive_path = build_archive(&pool, media_dir.path()).await;
        let local = fresh_import_pool().await;

        let first = run_import(&local, &archive_path, media_dir.path()).await;
        assert_eq!(first.added.wishlists, 3);
        let expected = ["Christmas", "Christmas (2)", "Christmas (3)"]
            .map(|name| (name.to_string(), 0))
            .to_vec();
        assert_eq!(wishlist_names(&local).await, expected);

        let second = run_import(&local, &archive_path, media_dir.path()).await;
        assert_eq!(second.skipped.wishlists, 3);
        assert_eq!(wishlist_names(&local).await, expected);
    }

    fn wish(id: &str, model: &str) -> serde_json::Value {
        serde_json::json!({
            "id": format!("trn:wishlist-item:{id}"),
            "railwayModelId": format!("trn:railway-model:acme:{model}"),
            "priority": "NORMAL", "status": "WANTED", "addedDate": "2026-01-10"
        })
    }

    fn asked(id: &str, amount: i64) -> serde_json::Value {
        serde_json::json!({
            "id": format!("trn:tracked-price:{id}"), "sellerId": "trn:seller:shop",
            "price": { "amount": amount, "currency": "EUR" }, "observedOn": "2026-02-01"
        })
    }

    /// An archive with a wishlist, and a model for each code.
    fn wishlist_data(id: &str, models: &[&str], items: &[serde_json::Value]) -> DataContainerDto {
        let models: Vec<_> = models
            .iter()
            .map(|code| model(code, code, "LOCOMOTIVES", &["E 656"]))
            .collect();
        archive_data(serde_json::json!({
            "railwayModels": models,
            "sellers": [{ "id": "trn:seller:shop", "name": "Shop", "sellerType": "shop" }],
            "wishlists": [{
                "id": format!("trn:wishlist:{id}"), "name": "Lista 2027", "isDefault": false,
                "items": items
            }]
        }))
    }

    /// The items of every wishlist: their list, id, and how many prices they have.
    async fn wishes(pool: &sqlx::SqlitePool) -> Vec<(String, String, i64)> {
        sqlx::query_as(
            "SELECT REPLACE(wishlist_id, 'trn:wishlist:', ''), \
             REPLACE(id, 'trn:wishlist-item:', ''), \
             (SELECT COUNT(*) FROM wishlist_item_prices WHERE wishlist_item_id = wishlist_items.id) \
             FROM wishlist_items ORDER BY id",
        )
        .fetch_all(pool)
        .await
        .expect("query wishlist items")
    }

    fn wish_row(list: &str, id: &str, prices: i64) -> (String, String, i64) {
        (list.to_string(), id.to_string(), prices)
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_add_the_new_items_of_a_wishlist_that_is_already_here(
        pool: sqlx::SqlitePool,
    ) {
        import_data(&pool, wishlist_data("list", &["1"], &[wish("a", "1")])).await;
        let mut known = wish("a", "1");
        known["priority"] = "HIGH".into();
        known["trackedPrices"] = serde_json::json!([asked("a", 1000)]);
        let mut added = wish("b", "2");
        added["trackedPrices"] = serde_json::json!([asked("b", 2000)]);
        let data = wishlist_data("list", &["1", "2"], &[known, added]);

        let result = import_as_previewed(&pool, data.clone()).await;

        assert_eq!(result.issues, []);
        assert_eq!(result.added.railway_models, 1);
        assert_eq!((result.added.wishlists, result.skipped.wishlists), (0, 1));
        let expected = [wish_row("list", "a", 1), wish_row("list", "b", 1)];
        assert_eq!(wishes(&pool).await, expected);
        // What the item has here is kept
        let priority: String = sqlx::query_scalar(
            "SELECT priority FROM wishlist_items WHERE id = 'trn:wishlist-item:a'",
        )
        .fetch_one(&pool)
        .await
        .expect("query the priority");
        assert_eq!(priority, "NORMAL");

        let again = import_as_previewed(&pool, data).await;
        assert_eq!(again.issues, []);
        assert_eq!(wishes(&pool).await, expected);
    }

    /// The same list made on two devices: each copy of a model counts once.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_merge_a_wishlist_known_by_name(pool: sqlx::SqlitePool) {
        import_data(&pool, wishlist_data("here", &["1"], &[wish("a", "1")])).await;
        let mut known = wish("x", "1");
        known["trackedPrices"] = serde_json::json!([asked("x", 1000)]);
        let items = [known, wish("y", "1"), wish("z", "2")];
        let data = wishlist_data("there", &["1", "2"], &items);

        let expected = [
            wish_row("here", "a", 1),
            wish_row("here", "y", 0),
            wish_row("here", "z", 0),
        ];
        for _ in 0..2 {
            let result = import_as_previewed(&pool, data.clone()).await;
            assert_eq!(result.issues, []);
            assert_eq!(wishes(&pool).await, expected);
        }
        assert_eq!(wishlist_names(&pool).await, [("Lista 2027".to_string(), 3)]);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_leave_an_item_in_the_wishlist_it_was_moved_to(pool: sqlx::SqlitePool) {
        let data = wishlist_data("list", &["1"], &[wish("a", "1")]);
        import_data(&pool, data.clone()).await;
        add_wishlist(&pool, "trn:wishlist:other", "Other").await;
        sqlx::query("UPDATE wishlist_items SET wishlist_id = 'trn:wishlist:other'")
            .execute(&pool)
            .await
            .expect("move the item");

        let result = import_as_previewed(&pool, data).await;

        assert_eq!(result.issues, []);
        assert_eq!(wishes(&pool).await, [wish_row("other", "a", 0)]);
    }

    /// Track products and decoders of a manufacturer known under another id.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_link_imported_tracks_and_decoders_to_local_records(pool: sqlx::SqlitePool) {
        seed_local_names(&pool).await;
        for statement in [
            "INSERT INTO track_products (id, track_id, manufacturer_id, product_code) \
             VALUES ('t', 'local-track', 'local-maker', 'T1')",
            "INSERT INTO decoders (id, manufacturer_id, product_code, decoder_type, protocol, \
              decoder_interface) \
             VALUES ('local-decoder', 'local-maker', 'D1', 'MOBILE', 'DCC', 'NEM_652')",
        ] {
            sqlx::query(statement)
                .execute(&pool)
                .await
                .expect("seed local product");
        }
        let track = |id: &str, code: &str| {
            serde_json::json!({
                "trackId": id, "manufacturerId": "other-maker", "productCode": code,
                "description": { "en": "Track" }, "withRoadbed": false
            })
        };
        let data: DataContainerDto = serde_json::from_value(serde_json::json!({
            "manufacturers": [{ "id": "other-maker", "name": "Test Manufacturer" }],
            "trackProducts": [track("other-track", "T1"), track("new-track", "T2")],
            "trackInventories": [{
                "id": "inventory", "name": "Layout", "purchases": [],
                "items": [
                    { "trackId": "other-track", "quantity": 3, "required": 0 },
                    { "trackId": "new-track", "quantity": 2, "required": 0 }
                ]
            }],
            "decoders": [{
                "id": "other-decoder", "manufacturerId": "other-maker", "productCode": "D1",
                "decoderType": "MOBILE", "protocol": "DCC", "decoderInterface": "NEM_652"
            }]
        }))
        .expect("valid data");

        let repo = SqliteImportRepository::new(pool.clone());
        let duplicates = repo.check_duplicates(&data).await.expect("check");
        let media_dir = tempfile::tempdir().expect("media tempdir");
        let result = repo
            .persist(
                &data,
                &duplicates,
                Path::new("unused.zip"),
                media_dir.path(),
            )
            .await
            .expect("persist");

        assert_eq!(
            (result.added.track_products, result.skipped.track_products),
            (1, 1)
        );
        assert_eq!((result.added.decoders, result.skipped.decoders), (0, 1));
        let quantity: i64 = sqlx::query_scalar(
            "SELECT quantity FROM track_inventory_items WHERE track_id = 'local-track'",
        )
        .fetch_one(&pool)
        .await
        .expect("query item");
        assert_eq!(quantity, 3);
    }

    /// Older versions of the app accepted lengths that are not one.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_import_a_track_with_a_length_of_zero_without_it(pool: sqlx::SqlitePool) {
        let data: DataContainerDto = serde_json::from_value(serde_json::json!({
            "manufacturers": [{ "id": "maker", "name": "Maker" }],
            "trackProducts": [{
                "trackId": "track", "manufacturerId": "maker", "productCode": "T1",
                "description": { "en": "Track" }, "withRoadbed": false, "length": 0, "radius": 360.5
            }]
        }))
        .expect("valid data");
        let repo = SqliteImportRepository::new(pool.clone());
        let duplicates = repo.check_duplicates(&data).await.expect("check");
        let media_dir = tempfile::tempdir().expect("media tempdir");

        repo.persist(
            &data,
            &duplicates,
            Path::new("unused.zip"),
            media_dir.path(),
        )
        .await
        .expect("persist");

        let stored: (Option<f64>, Option<f64>) =
            sqlx::query_as("SELECT length_mm, radius_mm FROM track_products")
                .fetch_one(&pool)
                .await
                .expect("the track should be imported");
        assert_eq!(stored, (None, Some(360.5)));
    }

    /// A product that is already present only gets the values it doesn't have.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_complete_the_tracks_that_are_already_there(pool: sqlx::SqlitePool) {
        sqlx::raw_sql(
            "INSERT INTO manufacturers (id, name, status) VALUES ('maker', 'Maker', 'ACTIVE');
             INSERT INTO track_products (id, track_id, manufacturer_id, product_code, scale, power_method)
             VALUES ('1', 'empty', 'maker', '1', NULL, NULL),
                    ('2', 'half', 'maker', '2', 'N', NULL),
                    ('3', 'full', 'maker', '3', 'N', 'AC'),
                    ('4', 'old', 'maker', '4', 'N', 'AC');",
        )
        .execute(&pool)
        .await
        .expect("seed the tracks");
        let track = |id: &str, code: &str| {
            serde_json::json!({
                "trackId": id, "manufacturerId": "maker", "productCode": code,
                "withRoadbed": false, "scale": "TT", "powerMethod": "DC"
            })
        };
        let data: DataContainerDto = serde_json::from_value(serde_json::json!({
            "manufacturers": [{ "id": "maker", "name": "Maker" }],
            "trackProducts": [
                track("empty", "1"), track("half", "2"), track("full", "3"),
                // From an archive without the two fields
                { "trackId": "old", "manufacturerId": "maker", "productCode": "4", "withRoadbed": false }
            ]
        }))
        .expect("valid data");

        let result = import_as_previewed(&pool, data).await;

        assert_eq!(result.issues, []);
        let stored: Vec<String> = sqlx::query_scalar(
            "SELECT concat_ws('|', track_id, scale, power_method) FROM track_products ORDER BY id",
        )
        .fetch_all(&pool)
        .await
        .expect("tracks");
        assert_eq!(
            stored,
            ["empty|TT|DC", "half|N|DC", "full|N|AC", "old|N|AC"]
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_complete_the_details_of_a_seeded_track(pool: sqlx::SqlitePool) {
        Database::run_initial_seed(&pool).await.expect("seed");
        let (id, maker, code): (String, String, String) = sqlx::query_as(
            "SELECT track_id, manufacturer_id, product_code FROM track_products LIMIT 1",
        )
        .fetch_one(&pool)
        .await
        .expect("a seeded track");
        const TEXTS: &str = "SELECT concat_ws('|', language_code, details) \
             FROM track_product_translations WHERE track_id = ?1 ORDER BY language_code";
        let data = |details: serde_json::Value| -> DataContainerDto {
            serde_json::from_value(serde_json::json!({
                "manufacturers": [{ "id": maker, "name": "Maker" }],
                "trackProducts": [{
                    "trackId": id, "manufacturerId": maker, "productCode": code,
                    "withRoadbed": false, "description": { "en": "Other", "fr": "Autre" },
                    "details": details
                }]
            }))
            .expect("valid data")
        };
        let description = async || -> String {
            sqlx::query_scalar(
                "SELECT description FROM track_product_translations \
                 WHERE track_id = ?1 AND language_code = 'en'",
            )
            .bind(&id)
            .fetch_one(&pool)
            .await
            .expect("a description")
        };
        let seeded = description().await;

        import_as_previewed(
            &pool,
            data(serde_json::json!({ "en": "First", "it": "Prima" })),
        )
        .await;
        import_as_previewed(
            &pool,
            data(serde_json::json!({ "en": "Second", "de": "Zweite" })),
        )
        .await;

        let texts: Vec<String> = sqlx::query_scalar(TEXTS)
            .bind(&id)
            .fetch_all(&pool)
            .await
            .expect("texts");
        assert_eq!(texts, ["de|Zweite", "en|First", "it|Prima"]);
        assert_eq!(description().await, seeded);
    }

    /// Archives written before quantities had a maximum must still be accepted.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_import_quantities_above_the_limit(pool: sqlx::SqlitePool) {
        const STORED: i64 = 99_999_999_999;
        let price = serde_json::json!({ "amount": 100, "currency": "EUR" });
        let data: DataContainerDto = serde_json::from_value(serde_json::json!({
            "manufacturers": [{ "id": "maker", "name": "Maker" }],
            "trackProducts": [{
                "trackId": "track", "manufacturerId": "maker", "productCode": "T1",
                "description": { "en": "Track" }, "withRoadbed": false
            }],
            "trackInventories": [{
                "id": "inventory", "name": "Layout",
                "items": [{ "trackId": "track", "quantity": STORED, "required": STORED }],
                "purchases": [{
                    "id": "purchase", "trackId": "track", "quantity": STORED, "price": price,
                    "purchaseDate": "2026-01-31"
                }]
            }]
        }))
        .expect("valid data");

        let repo = SqliteImportRepository::new(pool.clone());
        let duplicates = repo.check_duplicates(&data).await.expect("check");
        let media_dir = tempfile::tempdir().expect("media tempdir");
        repo.persist(
            &data,
            &duplicates,
            Path::new("unused.zip"),
            media_dir.path(),
        )
        .await
        .expect("persist");

        let stored: (i64, i64, i64) = sqlx::query_as(
            "SELECT i.quantity, i.required, p.quantity \
             FROM track_inventory_items i JOIN track_purchases p USING (track_id)",
        )
        .fetch_one(&pool)
        .await
        .expect("query quantities");
        assert_eq!(stored, (STORED, STORED, STORED));
    }

    /// The manufacturer and railway company of `seed_pool`, under other ids.
    async fn seed_local_names(pool: &sqlx::SqlitePool) {
        for statement in [
            "INSERT INTO manufacturers (id, name, status) \
             VALUES ('local-maker', 'TEST Manufacturer', 'ACTIVE')",
            "INSERT INTO railway_companies (id, name, status) \
             VALUES ('local-company', 'TEST Railway', 'ACTIVE')",
        ] {
            sqlx::query(statement)
                .execute(pool)
                .await
                .expect("seed local name");
        }
    }

    /// Importing the same archive twice must not create duplicates.
    ///
    /// On the second import, every record
    /// must be counted as skipped, not added.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_skip_duplicates_on_a_second_import(pool: sqlx::SqlitePool) {
        seed_pool(&pool).await;

        let media_dir = tempfile::tempdir().expect("media tempdir");
        add_model_image(&pool, media_dir.path(), "photo", false).await;

        let archive_path = build_archive(&pool, media_dir.path()).await;

        let import_pool = fresh_import_pool().await;
        let import_media_dir = tempfile::tempdir().expect("import media tempdir");

        // First import — baseline
        let first = run_import(&import_pool, &archive_path, import_media_dir.path()).await;
        assert_eq!(first.added.manufacturers, 1);
        assert_eq!(first.added.railway_models, 1);
        assert_eq!(first.added.collection_items, 1);
        assert_eq!(first.added.sellers, 2);
        assert_eq!(first.added.maintenance_cards, 1);
        assert_eq!(first.added.train_formations, 1);
        assert_eq!(first.added.wishlists, 1);

        assert!(first.added.railway_companies > 0);
        assert!(first.added.owned_rolling_stocks > 0);

        // Second import of the same archive into the same pool
        let second = run_import(&import_pool, &archive_path, import_media_dir.path()).await;

        let counts =
            |counts: &RecordCounts| serde_json::to_value(counts).expect("counts serialize");
        assert_eq!(
            counts(&second.added),
            counts(&RecordCounts::default()),
            "a re-import adds nothing"
        );
        assert_eq!(
            second.skipped.railway_companies,
            first.added.railway_companies + first.skipped.railway_companies
        );
        assert_eq!(
            second.skipped.owned_rolling_stocks,
            first.added.owned_rolling_stocks + first.skipped.owned_rolling_stocks
        );

        assert_eq!(
            second.added.manufacturers, 0,
            "no new manufacturers on re-import"
        );
        assert_eq!(
            second.skipped.manufacturers, 1,
            "duplicate manufacturer must be skipped"
        );
        assert_eq!(
            second.added.railway_models, 0,
            "no new railway models on re-import"
        );
        assert_eq!(
            second.skipped.railway_models, 1,
            "duplicate railway model must be skipped"
        );
        assert_eq!(
            second.added.collection_items, 0,
            "no new collection items on re-import"
        );
        assert_eq!(
            second.skipped.collection_items, 1,
            "duplicate collection item must be skipped"
        );
        assert_eq!(second.added.sellers, 0, "no new sellers on re-import");
        assert_eq!(
            second.skipped.sellers, 2,
            "duplicate seller must be skipped"
        );
        assert_eq!(
            second.added.maintenance_cards, 0,
            "no new maintenance cards on re-import"
        );
        assert_eq!(
            second.skipped.maintenance_cards, 1,
            "duplicate maintenance card must be skipped"
        );
        assert_eq!(
            second.added.train_formations, 0,
            "no new train formations on re-import"
        );
        assert_eq!(
            second.skipped.train_formations, 1,
            "duplicate train formation must be skipped"
        );
        assert_eq!(second.added.wishlists, 0, "no new wishlists on re-import");
        assert_eq!(
            second.skipped.wishlists, 1,
            "duplicate wishlist must be skipped"
        );

        // Row counts must not grow
        let mfr_count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM manufacturers WHERE id = 'trn:manufacturer:test-manufacturer'",
        )
        .fetch_one(&import_pool)
        .await
        .unwrap();
        assert_eq!(mfr_count, 1, "manufacturer must not be duplicated");

        let model_count: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM railway_models WHERE id = 'trn:railway-model:test-manufacturer:test-001'")
                .fetch_one(&import_pool)
                .await
                .unwrap();
        assert_eq!(model_count, 1, "railway model must not be duplicated");

        let item_count: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM collection_items WHERE id = 'trn:collection-item:00000000-0000-0000-0000-000000000001'")
                .fetch_one(&import_pool)
                .await
                .unwrap();
        assert_eq!(item_count, 1, "collection item must not be duplicated");
    }

    /// DCC roster (decoders + digital_rolling_stocks) roundtrip.
    ///
    /// Seeds one decoder and one digital roster entry, exports with
    /// `include_dcc_roster: true`, imports into a fresh pool, and asserts
    /// that both records are present and correct.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_roundtrip_the_dcc_roster(pool: sqlx::SqlitePool) {
        seed_pool(&pool).await;

        // Seed a decoder
        sqlx::query(
            "INSERT INTO decoders \
             (id, manufacturer_id, product_code, decoder_type, protocol, decoder_interface) \
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind("trn:decoder:test-manufacturer:d100")
        .bind("trn:manufacturer:test-manufacturer")
        .bind("D-100")
        .bind("PLAIN")
        .bind("DCC")
        .bind("NEM651")
        .execute(&pool)
        .await
        .expect("seed decoder");

        // Seed digital setup on the owned rolling stock seeded by seed_pool
        sqlx::query(
            "UPDATE owned_rolling_stocks \
             SET dcc_address = ?, installed_decoder_id = ? \
             WHERE id = ?",
        )
        .bind(42_i64)
        .bind("trn:decoder:test-manufacturer:d100")
        .bind("trn:owned-rolling-stock:test-001")
        .execute(&pool)
        .await
        .expect("seed owned rolling stock digital setup");

        let selection = ExportEntitySelection {
            include_railway_models: false,
            include_collection_items: false,
            include_sellers: false,
            include_maintenance_logs: false,
            include_dcc_roster: true,
            include_orphaned_images: false,
            include_track_inventory: false,
            include_scenery_inventory: false,
            include_spare_parts: false,
            include_publications: false,
            include_train_formations: false,
            include_wishlists: false,
            include_budget: false,
        };

        let test_exports = Path::new("test_exports");
        tokio::fs::create_dir_all(test_exports)
            .await
            .expect("create test_exports dir");
        let archive_path = test_exports.join(format!("{}.zip", uuid::Uuid::new_v4()));
        let media_dir = tempfile::tempdir().expect("media tempdir");

        let mut unit_of_work = SqliteUnitOfWork::new(&pool)
            .await
            .expect("create export unit of work");
        export_to_archive(
            &mut unit_of_work,
            &archive_path,
            media_dir.path(),
            &selection,
        )
        .await
        .expect("export_to_archive should succeed");

        let import_pool = fresh_import_pool().await;
        let import_media_dir = tempfile::tempdir().expect("import media tempdir");
        let result = run_import(&import_pool, &archive_path, import_media_dir.path()).await;

        // Manufacturers are auto-included with DCC roster export (FK dependency), so one decoder
        // is imported successfully. The DCC-only export does not include collection items or
        // owned_rolling_stocks, so digital_rolling_stocks entries are skipped.
        assert_eq!(result.added.decoders, 1, "one decoder added");
        assert_eq!(result.skipped.decoders, 0, "no duplicate decoders");
        assert_eq!(
            result.added.digital_rolling_stocks, 0,
            "roster entry skipped: owned_rolling_stock not in import DB"
        );
        assert_eq!(
            result.skipped.digital_rolling_stocks, 0,
            "a roster entry left out is not a duplicate"
        );
        assert_eq!(
            reasons(&result),
            [(
                ImportRecordType::DigitalRollingStocks,
                ImportIssueReason::MissingReference
            )]
        );

        let decoder_count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM decoders WHERE id = 'trn:decoder:test-manufacturer:d100' \
             AND product_code = 'D-100' AND decoder_type = 'PLAIN' AND protocol = 'DCC'",
        )
        .fetch_one(&import_pool)
        .await
        .unwrap();
        assert_eq!(decoder_count, 1, "decoder must exist in import DB");

        let roster_count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM owned_rolling_stocks WHERE id = 'trn:owned-rolling-stock:test-001' AND dcc_address IS NOT NULL",
        )
        .fetch_one(&import_pool)
        .await
        .unwrap();
        assert_eq!(
            roster_count, 0,
            "digital roster entry must NOT be imported (no owned_rolling_stock in import DB)"
        );
    }

    /// What was paid, its value and its rate are the same after a round trip.
    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_purchases.sql")
    )]
    async fn it_should_roundtrip_purchases_in_another_currency(pool: sqlx::SqlitePool) {
        for sql in [
            "INSERT INTO railway_models (id, manufacturer_id, product_code, power_method, scale, epoch, category) \
             VALUES ('trn:railway-model:acme:1', 'trn:manufacturer:acme', '1', 'DC', 'H0', 'IV', 'LOCOMOTIVES')",
            "INSERT INTO railway_model_translations (railway_model_id, language_code, description) \
             VALUES ('trn:railway-model:acme:1', 'en', 'Model')",
            "INSERT INTO collections (id, name) VALUES ('trn:collection:1', 'Mine')",
            "INSERT INTO collection_items (id, collection_id, railway_model_id, added_date) \
             VALUES ('trn:collection-item:1', 'trn:collection:1', 'trn:railway-model:acme:1', '2025-06-01')",
            "INSERT INTO user_publications (publication_id, status, acquired_at) \
             VALUES ('trn:publication:freight-cars', 'OWNED', '2025-06-01')",
            "INSERT INTO purchase_infos (id, collection_item_id, purchase_type, purchase_date, \
                 purchased_price_amount, purchased_price_currency, normalized_amount, \
                 normalized_currency, exchange_rate, exchange_rate_date, exchange_rate_provider) \
             VALUES ('trn:purchase:1', 'trn:collection-item:1', 'PURCHASED', '2025-06-01', 100, 'USD', \
                 86, 'EUR', '0.8612', '2025-05-30', 'FRANKFURTER')",
            "INSERT INTO decoder_purchases (id, decoder_id, quantity, unit_price_amount, price_currency, \
                 seller_id, purchase_date, normalized_amount, normalized_currency, exchange_rate, \
                 exchange_rate_date, exchange_rate_provider) \
             VALUES ('trn:decoder-purchase:1', 'trn:decoder:acme:d-100', 2, 100, 'USD', 'trn:seller:shop', \
                 '2025-06-01', 172, 'EUR', '0.8612', '2025-05-30', 'FRANKFURTER')",
            "INSERT INTO track_purchases (id, inventory_id, track_id, quantity, price_amount, \
                 price_currency, purchase_date, normalized_amount, normalized_currency, exchange_rate, \
                 exchange_rate_date, exchange_rate_provider) \
             VALUES ('trn:track-purchase:1', 'trn:track-inventory:00000000-0000-0000-0000-000000000001', \
                 'trn:track:acme:60100', 1, 300, 'USD', '2025-06-01', 258, 'EUR', '0.8612', \
                 '2025-05-30', 'FRANKFURTER')",
            "INSERT INTO scenery_purchases (id, inventory_id, scenery_id, quantity, price_amount, \
                 price_currency, purchase_date, normalized_amount, normalized_currency, exchange_rate, \
                 exchange_rate_date, exchange_rate_provider) \
             VALUES ('trn:scenery-purchase:1', 'trn:scenery-inventory:layout', 'trn:scenery:acme:110113', \
                 1, 400, 'USD', '2025-06-01', 344, 'EUR', '0.8612', '2025-05-30', 'FRANKFURTER')",
            "INSERT INTO spare_purchases (id, spare_product_id, seller_id, quantity, package_size, \
                 unit_price_amount, price_currency, purchase_date, normalized_amount, \
                 normalized_currency, exchange_rate, exchange_rate_date, exchange_rate_provider) \
             VALUES ('trn:spare-purchase:1', 'trn:spare-product:couplers', 'trn:seller:shop', 1, 10, 500, \
                 'USD', '2025-06-01', 431, 'EUR', '0.8612', '2025-05-30', 'FRANKFURTER')",
            "INSERT INTO publication_purchases (publication_id, price_amount, price_currency, \
                 purchase_date, normalized_amount, normalized_currency, exchange_rate, \
                 exchange_rate_date, exchange_rate_provider) \
             VALUES ('trn:publication:freight-cars', 600, 'USD', '2025-06-01', 517, 'EUR', '0.8612', \
                 '2025-05-30', 'FRANKFURTER')",
        ] {
            sqlx::query(sql).execute(&pool).await.expect(sql);
        }
        let selection = ExportEntitySelection {
            include_dcc_roster: true,
            include_track_inventory: true,
            include_scenery_inventory: true,
            include_spare_parts: true,
            include_publications: true,
            ..test_selection()
        };
        type Row = (
            String,
            String,
            i64,
            String,
            i64,
            String,
            String,
            String,
            String,
        );
        async fn values(pool: &sqlx::SqlitePool) -> Vec<Row> {
            sqlx::query_as(
                "SELECT kind, COALESCE(collection_item_id, purchase_id), purchase_amount, \
                        purchase_currency, collection_value, collection_currency, exchange_rate, \
                        exchange_rate_date, exchange_rate_provider \
                 FROM purchase_values ORDER BY kind",
            )
            .fetch_all(pool)
            .await
            .expect("values")
        }
        let exported = values(&pool).await;
        assert_eq!(exported.len(), 6);

        let media = tempfile::tempdir().expect("media");
        let archive = build_archive_with(&pool, media.path(), &selection).await;
        let import_pool = fresh_import_pool().await;
        let import_media = tempfile::tempdir().expect("import media");
        run_import(&import_pool, &archive, import_media.path()).await;

        assert_eq!(values(&import_pool).await, exported);
        let total: i64 = sqlx::query_scalar("SELECT total_value_amount FROM collections")
            .fetch_one(&import_pool)
            .await
            .expect("total");
        assert_eq!(total, 86);

        // What is already here stays as it is
        sqlx::query("UPDATE track_purchases SET normalized_amount = 1")
            .execute(&import_pool)
            .await
            .expect("update");
        run_import(&import_pool, &archive, import_media.path()).await;
        let kept: i64 = sqlx::query_scalar("SELECT normalized_amount FROM track_purchases")
            .fetch_one(&import_pool)
            .await
            .expect("value");
        assert_eq!(kept, 1);
        tokio::fs::remove_file(&archive).await.ok();
    }

    /// The purchases of decoders and the vehicles that use them keep the same stock.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_roundtrip_the_decoder_stock(pool: sqlx::SqlitePool) {
        seed_pool(&pool).await;
        for sql in [
            "INSERT INTO decoders \
             (id, manufacturer_id, product_code, decoder_type, protocol, decoder_interface) \
             VALUES ('trn:decoder:test-manufacturer:d100', 'trn:manufacturer:test-manufacturer', \
                     'D-100', 'PLAIN', 'DCC', 'NEM_651')",
            "INSERT INTO sellers (id, name, type) VALUES ('trn:seller:decoders', 'Decoders', 'SHOP')",
            "INSERT INTO decoder_purchases \
             (id, decoder_id, quantity, unit_price_amount, price_currency, seller_id, purchase_date) \
             VALUES ('trn:decoder-purchase:1', 'trn:decoder:test-manufacturer:d100', 3, 2500, 'EUR', \
                     'trn:seller:decoders', '2026-03-01')",
            "UPDATE owned_rolling_stocks \
             SET dcc_address = 42, installed_decoder_id = 'trn:decoder:test-manufacturer:d100', \
                 decoder_from_stock = 1 \
             WHERE id = 'trn:owned-rolling-stock:test-001'",
        ] {
            sqlx::query(sql).execute(&pool).await.expect("seed");
        }
        let selection = ExportEntitySelection {
            include_railway_models: true,
            include_collection_items: true,
            include_sellers: false,
            include_maintenance_logs: false,
            include_dcc_roster: true,
            include_orphaned_images: false,
            include_track_inventory: false,
            include_scenery_inventory: false,
            include_publications: false,
            include_train_formations: false,
            include_wishlists: false,
            include_budget: false,
            include_spare_parts: false,
        };
        let dir = tempfile::tempdir().expect("tempdir");
        let archive_path = dir.path().join("decoders.zip");
        let media_dir = tempfile::tempdir().expect("media tempdir");
        let mut unit_of_work = SqliteUnitOfWork::new(&pool).await.expect("unit of work");
        export_to_archive(
            &mut unit_of_work,
            &archive_path,
            media_dir.path(),
            &selection,
        )
        .await
        .expect("export_to_archive should succeed");

        let import_pool = fresh_import_pool().await;
        let import_media_dir = tempfile::tempdir().expect("import media tempdir");
        let first = run_import(&import_pool, &archive_path, import_media_dir.path()).await;
        assert_eq!(first.added.decoder_purchases, 1);
        let second = run_import(&import_pool, &archive_path, import_media_dir.path()).await;
        assert_eq!(
            (
                second.added.decoder_purchases,
                second.skipped.decoder_purchases
            ),
            (0, 1)
        );

        let purchases: Vec<(i64, i64, Option<String>)> =
            sqlx::query_as("SELECT quantity, unit_price_amount, seller_id FROM decoder_purchases")
                .fetch_all(&import_pool)
                .await
                .expect("purchases");
        assert_eq!(
            purchases,
            [(3, 2_500, Some("trn:seller:decoders".to_string()))]
        );
        let from_stock: bool = sqlx::query_scalar(
            "SELECT decoder_from_stock FROM owned_rolling_stocks \
             WHERE id = 'trn:owned-rolling-stock:test-001'",
        )
        .fetch_one(&import_pool)
        .await
        .expect("vehicle");
        assert!(from_stock);
    }

    /// Archives used to leave out the decoders, which most often come with the application.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_import_archives_without_the_decoders(pool: sqlx::SqlitePool) {
        const DECODER: &str = "INSERT INTO decoders \
             (id, manufacturer_id, product_code, decoder_type, protocol, decoder_interface) \
             VALUES ('trn:decoder:test-manufacturer:d100', 'trn:manufacturer:test-manufacturer', \
                     'D-100', 'PLAIN', 'DCC', 'NEM_651')";
        seed_pool(&pool).await;
        for sql in [
            DECODER,
            "UPDATE owned_rolling_stocks \
             SET dcc_address = 42, installed_decoder_id = 'trn:decoder:test-manufacturer:d100', \
                 decoder_from_stock = 1",
        ] {
            sqlx::query(sql).execute(&pool).await.expect("seed");
        }
        let media = tempfile::tempdir().expect("media");
        let archive = build_archive(&pool, media.path()).await;
        let import_pool = fresh_import_pool().await;
        for sql in [
            "INSERT INTO manufacturers (id, name) \
             VALUES ('trn:manufacturer:test-manufacturer', 'Test Manufacturer')",
            DECODER,
        ] {
            sqlx::query(sql).execute(&import_pool).await.expect("seed");
        }

        let result = run_import(&import_pool, &archive, media.path()).await;

        assert_eq!(result.issues, []);
        assert_eq!(result.added.decoder_purchases, 0);
        let vehicle: (Option<i64>, Option<String>, bool) = sqlx::query_as(
            "SELECT dcc_address, installed_decoder_id, decoder_from_stock FROM owned_rolling_stocks",
        )
        .fetch_one(&import_pool)
        .await
        .expect("vehicle");
        assert_eq!(
            vehicle,
            (
                Some(42),
                Some("trn:decoder:test-manufacturer:d100".to_string()),
                true
            )
        );
        tokio::fs::remove_file(&archive).await.ok();
    }

    /// Re-importing the same DCC roster must skip duplicates.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_skip_dcc_roster_duplicates_on_a_second_import(pool: sqlx::SqlitePool) {
        seed_pool(&pool).await;

        sqlx::query(
            "INSERT INTO decoders \
             (id, manufacturer_id, product_code, decoder_type, protocol, decoder_interface) \
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind("trn:decoder:test-manufacturer:d100")
        .bind("trn:manufacturer:test-manufacturer")
        .bind("D-100")
        .bind("PLAIN")
        .bind("DCC")
        .bind("NEM651")
        .execute(&pool)
        .await
        .expect("seed decoder");

        sqlx::query(
            "UPDATE owned_rolling_stocks \
               SET dcc_address = ?, installed_decoder_id = ? \
               WHERE id = ?",
        )
        .bind(42_i64)
        .bind("trn:decoder:test-manufacturer:d100")
        .bind("trn:owned-rolling-stock:test-001")
        .execute(&pool)
        .await
        .expect("seed owned rolling stock digital setup");

        let selection = ExportEntitySelection {
            include_railway_models: false,
            include_collection_items: false,
            include_sellers: false,
            include_maintenance_logs: false,
            include_dcc_roster: true,
            include_orphaned_images: false,
            include_track_inventory: false,
            include_scenery_inventory: false,
            include_spare_parts: false,
            include_publications: false,
            include_train_formations: false,
            include_wishlists: false,
            include_budget: false,
        };

        let test_exports = Path::new("test_exports");
        tokio::fs::create_dir_all(test_exports)
            .await
            .expect("create test_exports dir");
        let archive_path = test_exports.join(format!("{}.zip", uuid::Uuid::new_v4()));
        let media_dir = tempfile::tempdir().expect("media tempdir");

        let mut unit_of_work = SqliteUnitOfWork::new(&pool)
            .await
            .expect("create export unit of work");
        export_to_archive(
            &mut unit_of_work,
            &archive_path,
            media_dir.path(),
            &selection,
        )
        .await
        .expect("export_to_archive should succeed");

        let import_pool = fresh_import_pool().await;
        let import_media_dir = tempfile::tempdir().expect("import media tempdir");

        // First import: decoder succeeds (manufacturer auto-included), roster entry skipped
        // (DCC-only export omits collection items and owned_rolling_stocks).
        let first = run_import(&import_pool, &archive_path, import_media_dir.path()).await;
        assert_eq!(first.added.decoders, 1);
        assert_eq!(first.skipped.decoders, 0);
        assert_eq!(first.added.digital_rolling_stocks, 0);
        assert_eq!(first.skipped.digital_rolling_stocks, 0);
        assert_eq!(first.issues.len(), 1);

        // Second import: decoder is now a duplicate (same URN already exists)
        let second = run_import(&import_pool, &archive_path, import_media_dir.path()).await;
        assert_eq!(second.added.decoders, 0, "no new decoders on re-import");
        assert_eq!(
            second.skipped.decoders, 1,
            "decoder must be skipped as duplicate"
        );
        assert_eq!(
            second.added.digital_rolling_stocks, 0,
            "still skipped: owned_rolling_stock absent"
        );
        assert_eq!(
            second.skipped.digital_rolling_stocks, 0,
            "still reported, not a duplicate"
        );
        assert_eq!(second.issues.len(), 1);

        let decoder_count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM decoders WHERE id = 'trn:decoder:test-manufacturer:d100'",
        )
        .fetch_one(&import_pool)
        .await
        .unwrap();
        assert_eq!(decoder_count, 1, "decoder must not be duplicated");

        let roster_count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM owned_rolling_stocks WHERE id = 'trn:owned-rolling-stock:test-001' AND dcc_address IS NOT NULL",
        )
        .fetch_one(&import_pool)
        .await
        .unwrap();
        assert_eq!(
            roster_count, 0,
            "roster entry must not exist (never inserted)"
        );
    }

    /// Tracks with texts in every language survive an export and import.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_preserve_the_track_inventory_on_roundtrip(pool: sqlx::SqlitePool) {
        seed_pool(&pool).await;
        for sql in [
            "INSERT INTO track_products \
             (id, track_id, manufacturer_id, product_code, track_type, track_code, with_roadbed, length_mm, radius_mm, scale, power_method) \
             VALUES ('tp-1', 'trn:track:test-manufacturer:24172', 'trn:manufacturer:test-manufacturer', \
                     '24172', 'STRAIGHT', 'CODE_83', 1, 171.7, 437, '1', 'TRIX_EXPRESS')",
            "INSERT INTO track_product_translations (track_id, language_code, description, details) VALUES \
             ('trn:track:test-manufacturer:24172', 'en', 'Straight', 'With roadbed'), \
             ('trn:track:test-manufacturer:24172', 'it', 'Binario', NULL), \
             ('trn:track:test-manufacturer:24172', 'de', 'Gerade', NULL), \
             ('trn:track:test-manufacturer:24172', 'fr', 'Droit', 'Avec ballast')",
            // Only in German, so there is neither an English nor an Italian text
            "INSERT INTO track_products \
             (id, track_id, manufacturer_id, product_code, track_type, track_code) \
             VALUES ('tp-2', 'trn:track:test-manufacturer:24224', 'trn:manufacturer:test-manufacturer', \
                     '24224', 'CROSSING', 'CODE_83')",
            "INSERT INTO track_product_translations (track_id, language_code, description) VALUES \
             ('trn:track:test-manufacturer:24224', 'de', 'Kreuzung')",
            "INSERT INTO railway_model_translations (railway_model_id, language_code, description) VALUES \
             ('trn:railway-model:test-manufacturer:test-001', 'de', 'Testlokomotive')",
            "INSERT INTO track_inventories (id, name) VALUES ('trn:track-inventory:main', 'Main')",
            "INSERT INTO track_inventory_items (inventory_id, track_id, quantity, required) VALUES \
             ('trn:track-inventory:main', 'trn:track:test-manufacturer:24172', 1, 10)",
            "INSERT INTO track_purchases \
             (id, inventory_id, track_id, quantity, price_amount, price_currency, seller_id, purchase_date) \
             VALUES ('trn:track-purchase:1', 'trn:track-inventory:main', \
                     'trn:track:test-manufacturer:24172', 1, 599, 'EUR', 'trn:seller:test-shop', '2025-01-10')",
        ] {
            sqlx::query(sql).execute(&pool).await.expect("seed tracks");
        }
        let media_dir = tempfile::tempdir().expect("media tempdir");
        let selection = ExportEntitySelection {
            include_track_inventory: true,
            include_scenery_inventory: true,
            include_spare_parts: true,
            include_publications: true,
            ..test_selection()
        };
        let archive_path = build_archive_with(&pool, media_dir.path(), &selection).await;

        let import_pool = fresh_import_pool().await;
        let result = run_import(&import_pool, &archive_path, media_dir.path()).await;

        assert_eq!(result.added.track_products, 2);
        assert_eq!(result.added.track_inventories, 1);
        for sql in [
            "SELECT track_id || language_code || COALESCE(description, '-') || COALESCE(details, '-') \
             FROM track_product_translations ORDER BY 1",
            "SELECT track_id || track_type || COALESCE(length_mm, '-') || '/' || COALESCE(radius_mm, '-') \
                    || COALESCE(scale, '-') || COALESCE(power_method, '-') \
             FROM track_products ORDER BY 1",
            "SELECT railway_model_id || language_code || COALESCE(description, '-') \
             FROM railway_model_translations ORDER BY 1",
            "SELECT track_id || quantity || '/' || required FROM track_inventory_items ORDER BY 1",
            "SELECT id || quantity || price_amount || price_currency || seller_id || purchase_date \
             FROM track_purchases ORDER BY 1",
        ] {
            let before: Vec<String> = sqlx::query_scalar(sql).fetch_all(&pool).await.unwrap();
            let after: Vec<String> = sqlx::query_scalar(sql)
                .fetch_all(&import_pool)
                .await
                .unwrap();
            assert!(!before.is_empty());
            assert_eq!(after, before, "{sql}");
        }

        let _ = tokio::fs::remove_file(&archive_path).await;
    }

    async fn seed_scenery(pool: &sqlx::SqlitePool) {
        for sql in [
            "INSERT INTO scenery_products \
             (id, manufacturer_id, product_code, category, scale, length_mm, width_mm, height_mm, delivery_date) VALUES \
             ('trn:scenery:test-manufacturer:110100', 'trn:manufacturer:test-manufacturer', \
              '110100', 'STATIONS', 'H0', 200, 120, 95, '2024/Q2'), \
             ('trn:scenery:test-manufacturer:paint', 'trn:manufacturer:test-manufacturer', \
              'PAINT', 'PAINTS', 'NEUTRAL', NULL, NULL, NULL, NULL), \
             ('trn:scenery:test-manufacturer:glue', 'trn:manufacturer:test-manufacturer', \
              'GLUE', 'GLUES', 'NEUTRAL', NULL, NULL, NULL, NULL), \
             ('trn:scenery:test-manufacturer:other', 'trn:manufacturer:test-manufacturer', \
              'OTHER', NULL, 'NEUTRAL', NULL, NULL, NULL, NULL)",
            "INSERT INTO scenery_product_translations (scenery_id, language_code, description, details) VALUES \
             ('trn:scenery:test-manufacturer:110100', 'en', 'Station', 'With lights'), \
             ('trn:scenery:test-manufacturer:110100', 'it', 'Stazione', NULL), \
             ('trn:scenery:test-manufacturer:110100', 'de', 'Bahnhof', NULL), \
             ('trn:scenery:test-manufacturer:110100', 'fr', 'Gare', NULL), \
             ('trn:scenery:test-manufacturer:paint', 'de', 'Farbe', NULL)",
            "INSERT INTO scenery_inventories (id, name, description) \
             VALUES ('trn:scenery-inventory:main', 'Village', 'Attic')",
            "INSERT INTO scenery_inventory_items (inventory_id, scenery_id, quantity) \
             VALUES ('trn:scenery-inventory:main', 'trn:scenery:test-manufacturer:110100', 3)",
            "INSERT INTO scenery_purchases \
             (id, inventory_id, scenery_id, quantity, price_amount, price_currency, seller_id, purchase_date) VALUES \
             ('trn:scenery-purchase:1', 'trn:scenery-inventory:main', \
              'trn:scenery:test-manufacturer:110100', 1, 5999, 'EUR', 'trn:seller:test-shop', '2025-01-10'), \
             ('trn:scenery-purchase:2', 'trn:scenery-inventory:main', \
              'trn:scenery:test-manufacturer:110100', 2, 9900, 'USD', NULL, '2025-02-10')",
        ] {
            sqlx::query(sql).execute(pool).await.expect("seed scenery");
        }
    }

    /// Only scenery, so everything it refers to has to come along.
    fn scenery_selection() -> ExportEntitySelection {
        ExportEntitySelection {
            include_railway_models: false,
            include_collection_items: false,
            include_sellers: false,
            include_maintenance_logs: false,
            include_dcc_roster: false,
            include_orphaned_images: false,
            include_track_inventory: false,
            include_scenery_inventory: true,
            include_spare_parts: true,
            include_publications: true,
            include_train_formations: false,
            include_wishlists: false,
            include_budget: false,
        }
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_preserve_scenery_on_roundtrip(pool: sqlx::SqlitePool) {
        seed_pool(&pool).await;
        seed_scenery(&pool).await;
        let media_dir = tempfile::tempdir().expect("media tempdir");
        let archive_path = build_archive_with(&pool, media_dir.path(), &scenery_selection()).await;

        let import_pool = fresh_import_pool().await;
        let result = run_import(&import_pool, &archive_path, media_dir.path()).await;

        assert_eq!(result.added.scenery_products, 4);
        assert_eq!(result.added.scenery_inventories, 1);
        for sql in [
            "SELECT id || manufacturer_id || product_code || COALESCE(category, '-') || scale \
             || COALESCE(length_mm, '-') || COALESCE(width_mm, '-') || COALESCE(height_mm, '-') \
             || COALESCE(delivery_date, '-') FROM scenery_products ORDER BY 1",
            "SELECT scenery_id || language_code || COALESCE(description, '-') || COALESCE(details, '-') \
             FROM scenery_product_translations ORDER BY 1",
            "SELECT id || name || description FROM scenery_inventories ORDER BY 1",
            "SELECT inventory_id || scenery_id || quantity FROM scenery_inventory_items ORDER BY 1",
            "SELECT id || inventory_id || scenery_id || quantity || price_amount || price_currency \
             || COALESCE(seller_id, '-') || purchase_date FROM scenery_purchases ORDER BY 1",
        ] {
            let before: Vec<String> = sqlx::query_scalar(sql).fetch_all(&pool).await.unwrap();
            let after: Vec<String> = sqlx::query_scalar(sql)
                .fetch_all(&import_pool)
                .await
                .unwrap();
            assert!(!before.is_empty());
            assert_eq!(after, before, "{sql}");
        }
        let found: Vec<String> = sqlx::query_scalar(
            "SELECT scenery_id FROM scenery_product_search_idx \
             WHERE scenery_product_search_idx MATCH 'bahnhof'",
        )
        .fetch_all(&import_pool)
        .await
        .unwrap();
        assert_eq!(found, ["trn:scenery:test-manufacturer:110100"]);

        // A second import finds everything in place
        let result = run_import(&import_pool, &archive_path, media_dir.path()).await;
        assert_eq!(result.added.scenery_products, 0);
        assert_eq!(result.skipped.scenery_products, 4);
        assert_eq!(result.skipped.scenery_inventories, 1);

        let _ = tokio::fs::remove_file(&archive_path).await;
    }

    #[test]
    fn it_should_accept_the_scenery_categories_of_the_application_in_an_archive() {
        let schema: serde_json::Value =
            serde_json::from_str(include_str!("../../../schemas/manifest_schema.json"))
                .expect("valid schema");
        let accepted = &schema["$defs"]["SceneryProduct"]["properties"]["category"]["enum"];

        let categories: Vec<_> = SceneryCategories::all()
            .into_iter()
            .flat_map(|group| group.categories)
            .collect();
        assert_eq!(*accepted, serde_json::json!(categories));
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_link_imported_scenery_known_under_another_id(pool: sqlx::SqlitePool) {
        seed_pool(&pool).await;
        seed_scenery(&pool).await;
        let media_dir = tempfile::tempdir().expect("media tempdir");
        let archive_path = build_archive_with(&pool, media_dir.path(), &scenery_selection()).await;

        let import_pool = fresh_import_pool().await;
        for sql in [
            "INSERT INTO manufacturers (id, name, status) \
             VALUES ('trn:manufacturer:test-manufacturer', 'Test Manufacturer', 'ACTIVE')",
            "INSERT INTO scenery_products (id, manufacturer_id, product_code, scale) \
             VALUES ('trn:scenery:local', 'trn:manufacturer:test-manufacturer', '110100', 'H0')",
        ] {
            sqlx::query(sql).execute(&import_pool).await.expect("seed");
        }
        let result = run_import(&import_pool, &archive_path, media_dir.path()).await;

        assert_eq!(result.added.scenery_products, 3);
        assert_eq!(result.skipped.scenery_products, 1);
        for sql in [
            "SELECT DISTINCT scenery_id FROM scenery_inventory_items",
            "SELECT DISTINCT scenery_id FROM scenery_purchases",
        ] {
            let ids: Vec<String> = sqlx::query_scalar(sql)
                .fetch_all(&import_pool)
                .await
                .unwrap();
            assert_eq!(ids, ["trn:scenery:local"]);
        }

        let _ = tokio::fs::remove_file(&archive_path).await;
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_keep_the_scenery_of_both_devices_with_inventories_of_the_same_name(
        pool: sqlx::SqlitePool,
    ) {
        seed_pool(&pool).await;
        seed_scenery(&pool).await;
        let media_dir = tempfile::tempdir().expect("media tempdir");
        let archive_path = build_archive_with(&pool, media_dir.path(), &scenery_selection()).await;

        let import_pool = fresh_import_pool().await;
        for sql in [
            "INSERT INTO manufacturers (id, name, status) \
             VALUES ('trn:manufacturer:test-manufacturer', 'Test Manufacturer', 'ACTIVE')",
            "INSERT INTO scenery_products (id, manufacturer_id, product_code, scale) \
             VALUES ('trn:scenery:test-manufacturer:110100', 'trn:manufacturer:test-manufacturer', '110100', 'H0')",
            "INSERT INTO scenery_inventories (id, name) \
             VALUES ('trn:scenery-inventory:local', 'Village')",
            "INSERT INTO scenery_inventory_items (inventory_id, scenery_id, quantity) \
             VALUES ('trn:scenery-inventory:local', 'trn:scenery:test-manufacturer:110100', 7)",
            "INSERT INTO scenery_purchases \
             (id, inventory_id, scenery_id, quantity, price_amount, price_currency, purchase_date) \
             VALUES ('trn:scenery-purchase:local', 'trn:scenery-inventory:local', \
              'trn:scenery:test-manufacturer:110100', 7, 100, 'EUR', '2025-01-10')",
        ] {
            sqlx::query(sql).execute(&import_pool).await.expect("seed");
        }
        run_import(&import_pool, &archive_path, media_dir.path()).await;

        let inventories: Vec<(String, String, i64, i64)> = sqlx::query_as(
            "SELECT i.id, i.name, \
             (SELECT SUM(quantity) FROM scenery_inventory_items WHERE inventory_id = i.id), \
             (SELECT COUNT(*) FROM scenery_purchases WHERE inventory_id = i.id) \
             FROM scenery_inventories i ORDER BY i.id",
        )
        .fetch_all(&import_pool)
        .await
        .unwrap();
        let village = |id: &str, stock, purchases| {
            let id = format!("trn:scenery-inventory:{id}");
            (id, "Village".to_string(), stock, purchases)
        };
        assert_eq!(inventories, [village("local", 7, 1), village("main", 3, 2)]);

        let _ = tokio::fs::remove_file(&archive_path).await;
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_keep_the_track_of_both_devices_with_inventories_of_the_same_name(
        pool: sqlx::SqlitePool,
    ) {
        seed_pool(&pool).await;
        let import_pool = fresh_import_pool().await;
        sqlx::query(
            "INSERT INTO manufacturers (id, name, status) \
             VALUES ('trn:manufacturer:test-manufacturer', 'Test Manufacturer', 'ACTIVE')",
        )
        .execute(&import_pool)
        .await
        .expect("seed the manufacturer");
        for (device, id, quantity) in [(&pool, "remote", 3), (&import_pool, "local", 7)] {
            sqlx::query(
                "INSERT INTO track_products \
                 (id, track_id, manufacturer_id, product_code, track_type, track_code) \
                 VALUES (?1, 'trn:track:test-manufacturer:24172', \
                 'trn:manufacturer:test-manufacturer', '24172', 'STRAIGHT', 'CODE_83')",
            )
            .bind(id)
            .execute(device)
            .await
            .expect("seed the product");
            let inventory = format!("trn:track-inventory:{id}");
            sqlx::query("INSERT INTO track_inventories (id, name) VALUES (?1, 'My track')")
                .bind(&inventory)
                .execute(device)
                .await
                .expect("seed the inventory");
            sqlx::query(
                "INSERT INTO track_inventory_items (inventory_id, track_id, quantity) \
                 VALUES (?1, 'trn:track:test-manufacturer:24172', ?2)",
            )
            .bind(&inventory)
            .bind(quantity)
            .execute(device)
            .await
            .expect("seed the stock");
            sqlx::query(
                "INSERT INTO track_purchases \
                 (id, inventory_id, track_id, quantity, price_amount, price_currency, purchase_date) \
                 VALUES (?1, ?2, 'trn:track:test-manufacturer:24172', ?3, 599, 'EUR', '2025-01-10')",
            )
            .bind(format!("trn:track-purchase:{id}"))
            .bind(&inventory)
            .bind(quantity)
            .execute(device)
            .await
            .expect("seed the purchase");
        }
        let media_dir = tempfile::tempdir().expect("media tempdir");
        let selection = ExportEntitySelection {
            include_track_inventory: true,
            ..test_selection()
        };
        let archive_path = build_archive_with(&pool, media_dir.path(), &selection).await;
        run_import(&import_pool, &archive_path, media_dir.path()).await;

        let inventories: Vec<(String, i64, i64)> = sqlx::query_as(
            "SELECT i.id, \
             (SELECT SUM(quantity) FROM track_inventory_items WHERE inventory_id = i.id), \
             (SELECT SUM(quantity) FROM track_purchases WHERE inventory_id = i.id) \
             FROM track_inventories i ORDER BY i.id",
        )
        .fetch_all(&import_pool)
        .await
        .unwrap();
        assert_eq!(
            inventories,
            [
                ("trn:track-inventory:local".to_string(), 7, 7),
                ("trn:track-inventory:remote".to_string(), 3, 3)
            ]
        );

        let _ = tokio::fs::remove_file(&archive_path).await;
    }

    /// An archive with the same inventory of tracks and of scenery: the stock and the purchases
    /// of products `A`, `B` and `C`.
    fn inventory_data(stock: &[(&str, i64)], purchases: &[(&str, &str, i64)]) -> DataContainerDto {
        let bought = |kind: &str, product: &str| -> Vec<_> {
            purchases
                .iter()
                .map(|(id, code, quantity)| {
                    serde_json::json!({
                        "id": format!("trn:{kind}-purchase:{id}"), product: format!("{kind}-{code}"),
                        "quantity": quantity, "price": { "amount": 500, "currency": "EUR" },
                        "purchaseDate": "2026-01-10"
                    })
                })
                .collect()
        };
        let codes = ["A", "B", "C"];
        archive_data(serde_json::json!({
            "trackProducts": codes.map(|code| serde_json::json!({
                "trackId": format!("track-{code}"), "manufacturerId": "trn:manufacturer:acme",
                "productCode": code, "description": { "en": "Track" }, "withRoadbed": false
            })),
            "sceneryProducts": codes.map(|code| serde_json::json!({
                "id": format!("scenery-{code}"), "manufacturerId": "trn:manufacturer:acme",
                "productCode": code, "scale": "H0"
            })),
            "trackInventories": [{
                "id": "trn:track-inventory:main", "name": "Layout",
                "items": stock.iter().map(|(code, quantity)| serde_json::json!({
                    "trackId": format!("track-{code}"), "quantity": quantity, "required": 9
                })).collect::<Vec<_>>(),
                "purchases": bought("track", "trackId")
            }],
            "sceneryInventories": [{
                "id": "trn:scenery-inventory:main", "name": "Layout",
                "items": stock.iter().map(|(code, quantity)| serde_json::json!({
                    "sceneryId": format!("scenery-{code}"), "quantity": quantity
                })).collect::<Vec<_>>(),
                "purchases": bought("scenery", "sceneryId")
            }]
        }))
    }

    /// The stock of each product and the number of purchases, which both inventories must have.
    async fn inventory_contents(pool: &sqlx::SqlitePool) -> (String, i64) {
        let track: (String, i64) = sqlx::query_as(
            "SELECT COALESCE(GROUP_CONCAT(SUBSTR(track_id, 7) || quantity, ' ' ORDER BY track_id), ''), \
             (SELECT COUNT(*) FROM track_purchases) FROM track_inventory_items",
        )
        .fetch_one(pool)
        .await
        .expect("query the tracks");
        let scenery: (String, i64) = sqlx::query_as(
            "SELECT COALESCE(GROUP_CONCAT(SUBSTR(scenery_id, 9) || quantity, ' ' ORDER BY scenery_id), ''), \
             (SELECT COUNT(*) FROM scenery_purchases) FROM scenery_inventory_items",
        )
        .fetch_one(pool)
        .await
        .expect("query the scenery");
        assert_eq!(track, scenery);
        track
    }

    async fn run_sql(pool: &sqlx::SqlitePool, statements: &[&'static str]) {
        for statement in statements {
            sqlx::query(*statement)
                .execute(pool)
                .await
                .expect("change the inventory");
        }
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_add_what_an_inventory_that_is_already_here_lacks(pool: sqlx::SqlitePool) {
        import_data(&pool, inventory_data(&[("A", 3)], &[("1", "A", 3)])).await;
        // Changed by hand since: the quantity here stays
        run_sql(
            &pool,
            &[
                "UPDATE track_inventory_items SET quantity = 5, required = 1",
                "UPDATE scenery_inventory_items SET quantity = 5",
            ],
        )
        .await;
        let data = inventory_data(
            &[("A", 7), ("B", 2)],
            &[("1", "A", 3), ("2", "A", 4), ("3", "B", 2), ("4", "C", 6)],
        );

        let result = import_as_previewed(&pool, data.clone()).await;

        assert_eq!(result.issues, []);
        assert_eq!(result.added.track_inventories, 0);
        assert_eq!(result.added.scenery_inventories, 0);
        assert_eq!(result.added.inventory_items, 2);
        assert_eq!(result.added.inventory_purchases, 6);
        // B takes the stock of the backup, where C was used up
        let expected = ("A9 B2".to_string(), 4);
        assert_eq!(inventory_contents(&pool).await, expected);
        let required: Vec<i64> =
            sqlx::query_scalar("SELECT required FROM track_inventory_items ORDER BY track_id")
                .fetch_all(&pool)
                .await
                .expect("query the required quantities");
        assert_eq!(required, [1, 9]);

        let again = import_as_previewed(&pool, data).await;
        assert_eq!(again.issues, []);
        assert_eq!(again.added.total(), 0);
        assert_eq!(inventory_contents(&pool).await, expected);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_not_bring_back_the_pieces_used_since_the_backup(pool: sqlx::SqlitePool) {
        let data = inventory_data(&[("A", 3)], &[("1", "A", 3)]);
        import_data(&pool, data.clone()).await;
        run_sql(
            &pool,
            &[
                "DELETE FROM track_inventory_items",
                "DELETE FROM scenery_inventory_items",
            ],
        )
        .await;

        import_as_previewed(&pool, data).await;
        assert_eq!(inventory_contents(&pool).await, (String::new(), 1));

        // A purchase made later still counts
        let data = inventory_data(&[("A", 7)], &[("1", "A", 3), ("2", "A", 4)]);
        import_as_previewed(&pool, data).await;
        assert_eq!(inventory_contents(&pool).await, ("A4".to_string(), 2));
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_not_count_twice_a_purchase_whose_product_was_corrected(
        pool: sqlx::SqlitePool,
    ) {
        let data = inventory_data(&[("A", 3)], &[("1", "A", 3)]);
        import_data(&pool, data.clone()).await;
        run_sql(
            &pool,
            &[
                "UPDATE track_inventory_items SET track_id = 'track-B'",
                "UPDATE track_purchases SET track_id = 'track-B'",
                "UPDATE scenery_inventory_items SET scenery_id = 'scenery-B'",
                "UPDATE scenery_purchases SET scenery_id = 'scenery-B'",
            ],
        )
        .await;

        import_as_previewed(&pool, data).await;
        assert_eq!(inventory_contents(&pool).await, ("B3".to_string(), 1));
    }

    /// 100 couplers bought, 4 of them used by a service and 6 by a vehicle no longer here.
    async fn seed_spare_parts(pool: &sqlx::SqlitePool) {
        for sql in [
            "INSERT INTO maintenance_events (id, maintenance_card_id, date_performed, maintenance_type) \
             SELECT 'trn:maintenance-event:couplers', id, '2025-03-01', 'COUPLER_CHANGE' \
             FROM maintenance_cards",
            "INSERT INTO spare_products \
             (id, name, manufacturer_id, product_code, description, part_type, package_size) \
             VALUES ('trn:spare-product:1', 'Close couplers', 'trn:manufacturer:test-manufacturer', \
                     '40270', 'NEM 362', 'COUPLERS', 10)",
            "INSERT INTO spare_purchases \
             (id, spare_product_id, seller_id, quantity, package_size, unit_price_amount, \
              price_currency, purchase_date) \
             VALUES ('trn:spare-purchase:1', 'trn:spare-product:1', 'trn:seller:test-shop', 2, 50, \
                     800, 'EUR', '2025-01-10')",
            "INSERT INTO spare_stock_movements \
             (id, spare_product_id, kind, quantity, movement_date, purchase_id, maintenance_event_id) \
             VALUES \
             ('trn:spare-movement:1', 'trn:spare-product:1', 'PURCHASE', 100, '2025-01-10', \
              'trn:spare-purchase:1', NULL), \
             ('trn:spare-movement:2', 'trn:spare-product:1', 'MAINTENANCE', -4, '2025-03-01', \
              NULL, 'trn:maintenance-event:couplers'), \
             ('trn:spare-movement:3', 'trn:spare-product:1', 'MAINTENANCE', -6, '2025-02-01', \
              NULL, NULL)",
        ] {
            sqlx::query(sql)
                .execute(pool)
                .await
                .expect("seed spare parts");
        }
    }

    async fn spare_stock(pool: &sqlx::SqlitePool) -> i64 {
        sqlx::query_scalar("SELECT SUM(quantity) FROM spare_stock_movements")
            .fetch_one(pool)
            .await
            .expect("stock")
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_preserve_spare_parts_on_roundtrip(pool: sqlx::SqlitePool) {
        seed_pool(&pool).await;
        seed_spare_parts(&pool).await;
        let media_dir = tempfile::tempdir().expect("media tempdir");
        let selection = ExportEntitySelection {
            include_spare_parts: true,
            ..test_selection()
        };
        let archive_path = build_archive_with(&pool, media_dir.path(), &selection).await;

        let import_pool = fresh_import_pool().await;
        let result = run_import(&import_pool, &archive_path, media_dir.path()).await;

        assert_eq!(result.added.spare_products, 1);
        assert!(result.issues.is_empty(), "{:?}", result.issues);
        for sql in [
            "SELECT id || name || manufacturer_id || product_code || description || part_type || package_size \
             FROM spare_products",
            "SELECT id || spare_product_id || seller_id || quantity || '/' || package_size || '/' \
             || unit_price_amount || price_currency || purchase_date FROM spare_purchases",
            // The movement of a purchase gets another id
            "SELECT COALESCE(purchase_id, id) || spare_product_id || kind || quantity || movement_date \
             || COALESCE(maintenance_event_id, '-') FROM spare_stock_movements ORDER BY 1",
            "SELECT maintenance_type FROM maintenance_events WHERE id LIKE '%couplers'",
        ] {
            let before: Vec<String> = sqlx::query_scalar(sql).fetch_all(&pool).await.unwrap();
            let after: Vec<String> = sqlx::query_scalar(sql)
                .fetch_all(&import_pool)
                .await
                .unwrap();
            assert!(!before.is_empty());
            assert_eq!(after, before, "{sql}");
        }

        // A second import finds everything in place, except what was deleted here
        for sql in [
            "DELETE FROM spare_stock_movements WHERE maintenance_event_id IS NOT NULL",
            "DELETE FROM maintenance_events WHERE id LIKE '%couplers'",
        ] {
            sqlx::query(sql).execute(&import_pool).await.unwrap();
        }
        let result = run_import(&import_pool, &archive_path, media_dir.path()).await;
        assert_eq!(result.added.spare_products, 0);
        assert_eq!(result.skipped.spare_products, 1);
        assert_eq!(spare_stock(&import_pool).await, 94);
        assert_eq!(
            reasons(&result),
            [(
                ImportRecordType::UsedSpareParts,
                ImportIssueReason::MissingReference
            )]
        );

        let _ = tokio::fs::remove_file(&archive_path).await;
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_add_imports_to_spare_products_known_by_name(pool: sqlx::SqlitePool) {
        seed_pool(&pool).await;
        seed_spare_parts(&pool).await;
        let media_dir = tempfile::tempdir().expect("media tempdir");
        // Without the services, whose pieces stay used
        let selection = ExportEntitySelection {
            include_spare_parts: true,
            include_scenery_inventory: false,
            include_publications: false,
            ..scenery_selection()
        };
        let archive_path = build_archive_with(&pool, media_dir.path(), &selection).await;

        let import_pool = fresh_import_pool().await;
        for sql in [
            "INSERT INTO manufacturers (id, name, status) \
             VALUES ('trn:manufacturer:test-manufacturer', 'Test Manufacturer', 'ACTIVE')",
            "INSERT INTO spare_products (id, name, manufacturer_id, part_type, package_size) \
             VALUES ('trn:spare-product:local', 'CLOSE COUPLERS', \
                     'trn:manufacturer:test-manufacturer', 'COUPLERS', 50)",
        ] {
            sqlx::query(sql).execute(&import_pool).await.expect("seed");
        }
        let result = run_import(&import_pool, &archive_path, media_dir.path()).await;

        assert_eq!(result.added.spare_products, 0);
        assert_eq!(result.skipped.spare_products, 1);
        assert_eq!(count(&import_pool, "spare_products").await, 1);
        assert_eq!(count(&import_pool, "spare_purchases").await, 1);
        assert_eq!(spare_stock(&import_pool).await, 90);

        let _ = tokio::fs::remove_file(&archive_path).await;
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_never_use_more_spare_parts_than_bought(pool: sqlx::SqlitePool) {
        let used = |id: &str, quantity: i64, event: Option<&str>| {
            serde_json::json!({
                "id": id, "quantity": quantity, "date": "2025-02-01", "maintenanceEventId": event
            })
        };
        let data = archive_data(serde_json::json!({
            "manufacturers": [{ "id": "trn:manufacturer:spares", "name": "Spares", "status": "ACTIVE" }],
            "spareProducts": [{
                "id": "trn:spare-product:1", "name": "Couplers",
                "manufacturerId": "trn:manufacturer:spares",
                "partType": "COUPLERS", "packageSize": 10,
                "purchases": [{
                    "id": "trn:spare-purchase:1", "quantity": 1, "packageSize": 10,
                    "unitPrice": { "amount": 800, "currency": "EUR" }, "purchaseDate": "2025-01-10"
                }],
                "consumptions": [
                    used("trn:spare-movement:1", 8, Some("trn:maintenance-event:unknown")),
                    used("trn:spare-movement:2", 3, None),
                ],
            }],
        }));

        let result = import_data(&pool, data).await;

        assert_eq!(spare_stock(&pool).await, 2);
        assert_eq!(
            reasons(&result),
            [
                (
                    ImportRecordType::UsedSpareParts,
                    ImportIssueReason::LinkRemoved
                ),
                (
                    ImportRecordType::UsedSpareParts,
                    ImportIssueReason::Rejected
                ),
            ]
        );
    }

    fn publications_selection() -> ExportEntitySelection {
        ExportEntitySelection {
            include_scenery_inventory: false,
            include_spare_parts: false,
            include_publications: true,
            ..scenery_selection()
        }
    }

    async fn seed_publications(pool: &sqlx::SqlitePool) {
        sqlx::raw_sql(
            "INSERT INTO publications (id, type, language, pages) VALUES
                ('trn:publication:steam', 'BOOK', 'en', 192),
                ('trn:publication:bare', 'BOOK', 'es', NULL),
                ('trn:publication:bahn-issue-1', 'MAGAZINE', 'de', 84),
                ('trn:publication:bahn-issue-2', 'MAGAZINE', 'de', NULL),
                ('trn:publication:bahn-issue-3', 'MAGAZINE', 'de', NULL),
                ('trn:publication:bahn-issue-4', 'MAGAZINE', 'de', NULL);
             UPDATE publications SET cover_price_amount = 2500, cover_price_currency = 'GBP'
                WHERE id = 'trn:publication:steam';
             INSERT INTO publication_translations (publication_id, language_code, description) VALUES
                ('trn:publication:steam', 'en', 'Engines' || char(10) || 'and sheds'),
                ('trn:publication:steam', 'it', 'Vaporiere'),
                ('trn:publication:bahn-issue-1', 'de', 'Dampfloks');
             INSERT INTO books (publication_id, title, publisher, isbn, edition,
                                publication_year) VALUES
                ('trn:publication:steam', 'Steam', 'Ian Allan', '9780306406157', '2nd', 1998),
                ('trn:publication:bare', 'Bare', 'P', NULL, NULL, NULL);
             INSERT INTO book_authors (publication_id, position, name) VALUES
                ('trn:publication:steam', 0, 'Zoe'), ('trn:publication:steam', 1, 'Adam'),
                ('trn:publication:bare', 0, 'A');
             INSERT INTO magazine_series (id, name, publisher) VALUES
                ('trn:magazine-series:bahn', 'Bahn', 'Bahn Verlag'),
                ('trn:magazine-series:loki', 'Loki', NULL);
             INSERT INTO magazine_issues (publication_id, series_id, number, period_kind,
                                          period_year, start_month, end_month) VALUES
                ('trn:publication:bahn-issue-1', 'trn:magazine-series:bahn', '1', 'MONTH', 2025, 1, 1),
                ('trn:publication:bahn-issue-2', 'trn:magazine-series:bahn', '2', 'MONTH_RANGE', 2025, 2, 3),
                ('trn:publication:bahn-issue-3', 'trn:magazine-series:bahn', '3', 'QUARTER', 2025, 4, 6),
                ('trn:publication:bahn-issue-4', 'trn:magazine-series:loki', '4', 'YEAR', 2025, 1, 12);
             INSERT INTO user_publications (publication_id, status, acquired_at, notes) VALUES
                ('trn:publication:steam', 'OWNED', '2025-01-10', 'Signed'),
                ('trn:publication:bahn-issue-1', 'WANTED', NULL, NULL);
             INSERT INTO sellers (id, name, type) VALUES ('trn:seller:book-shop', 'Book shop', 'SHOP');
             INSERT INTO publication_purchases (publication_id, price_amount, price_currency,
                                                seller_id, purchase_date) VALUES
                ('trn:publication:steam', 1500, 'EUR', 'trn:seller:book-shop', '2025-01-10');",
        )
        .execute(pool)
        .await
        .expect("seed publications");
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_preserve_publications_on_roundtrip(pool: sqlx::SqlitePool) {
        seed_publications(&pool).await;
        let media_dir = tempfile::tempdir().expect("media tempdir");
        let cover = "trn_publication_steam.jpg";
        std::fs::write(image_path(media_dir.path(), cover), b"cover").unwrap();
        let archive_path =
            build_archive_with(&pool, media_dir.path(), &publications_selection()).await;

        let import_pool = fresh_import_pool().await;
        let target = tempfile::tempdir().expect("target tempdir");
        let result = run_import(&import_pool, &archive_path, target.path()).await;

        assert_eq!(result.added.publications, 6);
        assert_eq!(result.images_imported, 1);
        assert_eq!(read(target.path(), cover).as_deref(), Some("cover"));
        for sql in [
            "SELECT id || type || language || COALESCE(pages, '-') \
             || COALESCE(cover_price_amount || cover_price_currency, '-') \
             FROM publications ORDER BY 1",
            "SELECT publication_id || language_code || description \
             FROM publication_translations ORDER BY 1",
            "SELECT publication_id || title || publisher || COALESCE(isbn, '-') \
             || COALESCE(edition, '-') || COALESCE(publication_year, '-') FROM books ORDER BY 1",
            "SELECT publication_id || position || name FROM book_authors ORDER BY 1",
            "SELECT id || name || COALESCE(publisher, '-') FROM magazine_series ORDER BY 1",
            "SELECT publication_id || series_id || number || period_kind || period_year \
             || start_month || '/' || end_month FROM magazine_issues ORDER BY 1",
            "SELECT publication_id || status || COALESCE(acquired_at, '-') || COALESCE(notes, '-') \
             FROM user_publications ORDER BY 1",
            "SELECT publication_id || price_amount || price_currency || seller_id || purchase_date \
             FROM publication_purchases ORDER BY 1",
        ] {
            let before: Vec<String> = sqlx::query_scalar(sql).fetch_all(&pool).await.unwrap();
            let after: Vec<String> = sqlx::query_scalar(sql)
                .fetch_all(&import_pool)
                .await
                .unwrap();
            assert!(!before.is_empty());
            assert_eq!(after, before, "{sql}");
        }

        // A second import changes nothing, not even what was edited in the meantime
        sqlx::query("UPDATE user_publications SET status = 'OWNED'")
            .execute(&import_pool)
            .await
            .unwrap();
        let result = run_import(&import_pool, &archive_path, target.path()).await;
        assert_eq!(result.added.publications, 0);
        assert_eq!(result.skipped.publications, 6);
        assert_eq!(result.images_imported, 0);
        let wanted: i64 =
            sqlx::query_scalar("SELECT COUNT(1) FROM user_publications WHERE status = 'WANTED'")
                .fetch_one(&import_pool)
                .await
                .unwrap();
        assert_eq!(wanted, 0);

        let _ = tokio::fs::remove_file(&archive_path).await;
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_recognise_imported_publications_known_under_another_id(
        pool: sqlx::SqlitePool,
    ) {
        seed_publications(&pool).await;
        let media_dir = tempfile::tempdir().expect("media tempdir");
        std::fs::write(
            image_path(media_dir.path(), "trn_publication_steam.png"),
            b"cover",
        )
        .unwrap();
        let archive_path =
            build_archive_with(&pool, media_dir.path(), &publications_selection()).await;

        let import_pool = fresh_import_pool().await;
        sqlx::raw_sql(
            "INSERT INTO publications (id, type, language) VALUES
                ('trn:publication:my-book', 'BOOK', 'en'),
                ('trn:publication:my-issue', 'MAGAZINE', 'de');
             INSERT INTO books (publication_id, title, publisher, isbn)
                VALUES ('trn:publication:my-book', 'Steam!', 'P', '9780306406157');
             INSERT INTO book_authors (publication_id, position, name)
                VALUES ('trn:publication:my-book', 0, 'A');
             INSERT INTO magazine_series (id, name) VALUES ('trn:magazine-series:mine', 'BAHN');
             INSERT INTO magazine_issues (publication_id, series_id, number, period_kind,
                                          period_year, start_month, end_month)
                VALUES ('trn:publication:my-issue', 'trn:magazine-series:mine', '1', 'YEAR', 2025, 1, 12);",
        )
        .execute(&import_pool)
        .await
        .expect("seed");
        let target = tempfile::tempdir().expect("target tempdir");
        let result = run_import(&import_pool, &archive_path, target.path()).await;

        assert_eq!(result.skipped.publications, 2);
        assert_eq!(result.added.publications, 4);
        let series: Vec<String> =
            sqlx::query_scalar("SELECT DISTINCT series_id FROM magazine_issues ORDER BY 1")
                .fetch_all(&import_pool)
                .await
                .unwrap();
        assert_eq!(
            series,
            ["trn:magazine-series:loki", "trn:magazine-series:mine"]
        );
        // The magazine that was here keeps its data
        let publisher: Option<String> = sqlx::query_scalar(
            "SELECT publisher FROM magazine_series WHERE id = 'trn:magazine-series:mine'",
        )
        .fetch_one(&import_pool)
        .await
        .unwrap();
        assert_eq!(publisher, None);
        assert_eq!(
            read(target.path(), "trn_publication_my-book.png").as_deref(),
            Some("cover")
        );

        let _ = tokio::fs::remove_file(&archive_path).await;
    }

    const TRACK_IMAGE: &str = "trn_track_test-manufacturer_24172";
    const STATION_IMAGE: &str = "trn_scenery_test-manufacturer_110100";

    /// Exports a track and a scenery product along with their images.
    async fn archive_with_product_images(pool: &sqlx::SqlitePool, media_dir: &Path) -> PathBuf {
        seed_pool(pool).await;
        seed_scenery(pool).await;
        sqlx::query(
            "INSERT OR IGNORE INTO track_products \
             (id, track_id, manufacturer_id, product_code, track_type, track_code) \
             VALUES ('tp-1', 'trn:track:test-manufacturer:24172', \
                     'trn:manufacturer:test-manufacturer', '24172', 'STRAIGHT', 'CODE_83')",
        )
        .execute(pool)
        .await
        .expect("seed track");
        std::fs::write(
            image_path(media_dir, &format!("{TRACK_IMAGE}.jpg")),
            b"track",
        )
        .unwrap();
        std::fs::write(
            image_path(media_dir, &format!("{STATION_IMAGE}.avif")),
            b"station",
        )
        .unwrap();
        let selection = ExportEntitySelection {
            include_track_inventory: true,
            ..scenery_selection()
        };
        build_archive_with(pool, media_dir, &selection).await
    }

    fn read(dir: &Path, name: &str) -> Option<String> {
        std::fs::read_to_string(image_path(dir, name)).ok()
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_restore_product_images_on_roundtrip(pool: sqlx::SqlitePool) {
        let media_dir = tempfile::tempdir().expect("media tempdir");
        let archive_path = archive_with_product_images(&pool, media_dir.path()).await;

        let import_pool = fresh_import_pool().await;
        let target = tempfile::tempdir().expect("target tempdir");
        // Left behind by a product that is no longer there
        std::fs::write(
            image_path(target.path(), &format!("{TRACK_IMAGE}.png")),
            b"stale",
        )
        .unwrap();
        let result = run_import(&import_pool, &archive_path, target.path()).await;

        assert_eq!(result.images_imported, 2);
        assert!(result.images_failed.is_empty());
        let track = format!("{TRACK_IMAGE}.jpg");
        let station = format!("{STATION_IMAGE}.avif");
        assert_eq!(read(target.path(), &track).as_deref(), Some("track"));
        assert_eq!(read(target.path(), &format!("{TRACK_IMAGE}.png")), None);
        assert_eq!(read(target.path(), &station).as_deref(), Some("station"));

        // Later imports fill in what is missing and replace nothing
        std::fs::remove_file(image_path(target.path(), &track)).unwrap();
        std::fs::remove_file(image_path(target.path(), &station)).unwrap();
        let own = format!("{STATION_IMAGE}.jpg");
        std::fs::write(image_path(target.path(), &own), b"own").unwrap();
        let result = run_import(&import_pool, &archive_path, target.path()).await;

        assert_eq!(result.images_imported, 1);
        assert_eq!(read(target.path(), &track).as_deref(), Some("track"));
        assert_eq!(read(target.path(), &own).as_deref(), Some("own"));
        assert_eq!(read(target.path(), &station), None);

        let _ = tokio::fs::remove_file(&archive_path).await;
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_name_imported_images_after_the_local_product(pool: sqlx::SqlitePool) {
        let media_dir = tempfile::tempdir().expect("media tempdir");
        let archive_path = archive_with_product_images(&pool, media_dir.path()).await;

        let import_pool = fresh_import_pool().await;
        for sql in [
            "INSERT INTO manufacturers (id, name, status) \
             VALUES ('trn:manufacturer:test-manufacturer', 'Test Manufacturer', 'ACTIVE')",
            "INSERT INTO scenery_products (id, manufacturer_id, product_code, scale) \
             VALUES ('trn:scenery:local', 'trn:manufacturer:test-manufacturer', '110100', 'H0')",
        ] {
            sqlx::query(sql).execute(&import_pool).await.expect("seed");
        }
        let target = tempfile::tempdir().expect("target tempdir");
        run_import(&import_pool, &archive_path, target.path()).await;

        assert_eq!(
            read(target.path(), "trn_scenery_local.avif").as_deref(),
            Some("station")
        );
        assert_eq!(read(target.path(), &format!("{STATION_IMAGE}.avif")), None);

        let _ = tokio::fs::remove_file(&archive_path).await;
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_report_product_images_missing_from_the_archive(pool: sqlx::SqlitePool) {
        let media_dir = tempfile::tempdir().expect("media tempdir");
        let archive_path = archive_with_product_images(&pool, media_dir.path()).await;
        let bytes = ArchiveExtractor::extract_file(&archive_path, "manifest.json").unwrap();
        let broken = media_dir.path().join("broken.zip");
        let mut zip = zip::ZipWriter::new(std::fs::File::create(&broken).unwrap());
        zip.start_file("manifest.json", zip::write::SimpleFileOptions::default())
            .unwrap();
        std::io::Write::write_all(&mut zip, &bytes).unwrap();
        zip.finish().unwrap();

        let import_pool = fresh_import_pool().await;
        let target = tempfile::tempdir().expect("target tempdir");
        let result = run_import(&import_pool, &broken, target.path()).await;

        assert_eq!(result.added.scenery_products, 4);
        assert_eq!(result.images_imported, 0);
        assert_eq!(result.images_failed.len(), 2);

        let _ = tokio::fs::remove_file(&archive_path).await;
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_preserve_the_total_length_on_roundtrip_when_present(pool: sqlx::SqlitePool) {
        seed_pool(&pool).await;
        let media_dir = tempfile::tempdir().expect("media tempdir");
        for total_length in [Some(919.5), None] {
            sqlx::query("UPDATE railway_models SET total_length_mm = ?")
                .bind(total_length)
                .execute(&pool)
                .await
                .expect("set total length");
            let archive_path = build_archive(&pool, media_dir.path()).await;
            let import_pool = fresh_import_pool().await;
            run_import(&import_pool, &archive_path, media_dir.path()).await;
            let imported: Option<f64> =
                sqlx::query_scalar("SELECT total_length_mm FROM railway_models")
                    .fetch_one(&import_pool)
                    .await
                    .unwrap();
            assert_eq!(imported, total_length);
            let _ = tokio::fs::remove_file(&archive_path).await;
        }
    }

    /// The country of a seller used to be stored and exported by its name.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_import_an_archive_with_the_name_of_a_seller_country(pool: sqlx::SqlitePool) {
        sqlx::query(
            "INSERT INTO sellers (id, name, type, street_address, city, postal_code, country_code) \
             VALUES ('trn:seller:old', 'Old', 'SHOP', 'Via Roma 1', 'Milano', '20100', 'Italy')",
        )
        .execute(&pool)
        .await
        .expect("seed seller");
        let media_dir = tempfile::tempdir().expect("media tempdir");
        let archive_path = build_archive(&pool, media_dir.path()).await;
        let import_pool = fresh_import_pool().await;
        run_import(&import_pool, &archive_path, media_dir.path()).await;
        let imported: (Option<String>, Option<String>) =
            sqlx::query_as("SELECT city, country_code FROM sellers WHERE id = 'trn:seller:old'")
                .fetch_one(&import_pool)
                .await
                .expect("seller should be imported");
        assert_eq!(
            imported,
            (Some("Milano".to_string()), Some("IT".to_string()))
        );
        let _ = tokio::fs::remove_file(&archive_path).await;
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_preserve_a_seller_country_without_an_address(pool: sqlx::SqlitePool) {
        sqlx::query(
            "INSERT INTO sellers (id, name, type, country_code) \
             VALUES ('trn:seller:country-only', 'Country Only', 'SHOP', 'IT')",
        )
        .execute(&pool)
        .await
        .expect("seed seller");
        let media_dir = tempfile::tempdir().expect("media tempdir");
        let archive_path = build_archive(&pool, media_dir.path()).await;
        let import_pool = fresh_import_pool().await;
        run_import(&import_pool, &archive_path, media_dir.path()).await;
        let imported: (Option<String>, Option<String>) = sqlx::query_as(
            "SELECT street_address, country_code FROM sellers WHERE id = 'trn:seller:country-only'",
        )
        .fetch_one(&import_pool)
        .await
        .expect("seller should be imported");
        assert_eq!(imported, (None, Some("IT".to_string())));
        let _ = tokio::fs::remove_file(&archive_path).await;
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_accept_every_delivery_date_on_roundtrip(pool: sqlx::SqlitePool) {
        seed_pool(&pool).await;
        let media_dir = tempfile::tempdir().expect("media tempdir");
        for date in ["2024", "2024/05", "2024/Q2"] {
            sqlx::query("UPDATE railway_models SET delivery_date = ?")
                .bind(date)
                .execute(&pool)
                .await
                .expect("set delivery date");
            let archive_path = build_archive(&pool, media_dir.path()).await;
            let import_pool = fresh_import_pool().await;
            run_import(&import_pool, &archive_path, media_dir.path()).await;
            let imported: String = sqlx::query_scalar("SELECT delivery_date FROM railway_models")
                .fetch_one(&import_pool)
                .await
                .unwrap();
            assert_eq!(imported, date);
            let _ = tokio::fs::remove_file(&archive_path).await;
        }
    }

    /// Most details are optional: records without them are exported, pass the validation of the
    /// archive, and are imported without made-up values.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_roundtrip_records_without_their_optional_details(pool: sqlx::SqlitePool) {
        let optional = [
            ("manufacturers", "street_address, city, postal_code"),
            ("railway_companies", "operating_since"),
            (
                "rolling_stocks",
                "livery_id, service_level_override, length_inches, length_millimeters, \
                 technical_minimum_radius_mm, technical_coupling_socket, control",
            ),
            (
                "collection_items",
                "purchase_condition, model_condition, box_condition",
            ),
            ("maintenance_cards", "last_maintenance_date"),
            ("maintenance_events", "notes"),
            (
                "train_formations",
                "epoch, notes, origin, destination, train_number",
            ),
            ("wishlists", "notes"),
            (
                "wishlist_items",
                "desired_price_amount, desired_price_currency",
            ),
        ];
        seed_pool(&pool).await;
        for (table, columns) in optional {
            let cleared = columns
                .split(',')
                .map(|column| format!("{} = NULL", column.trim()))
                .collect::<Vec<_>>()
                .join(", ");
            sqlx::query(sqlx::AssertSqlSafe(format!("UPDATE {table} SET {cleared}")))
                .execute(&pool)
                .await
                .expect("clear the optional details");
        }
        let media_dir = tempfile::tempdir().expect("media tempdir");

        let archive_path = build_archive(&pool, media_dir.path()).await;
        let import_pool = fresh_import_pool().await;
        let result = run_import(&import_pool, &archive_path, media_dir.path()).await;

        assert!(result.issues.is_empty(), "{:?}", result.issues);
        for (table, columns) in optional {
            assert_eq!(
                count(&import_pool, table).await,
                count(&pool, table).await,
                "{table} should all be imported"
            );
            for column in columns.split(',').map(str::trim) {
                let filled =
                    count(&import_pool, &format!("{table} WHERE {column} IS NOT NULL")).await;
                assert_eq!(filled, 0, "{table}.{column} should stay empty");
            }
        }
        let _ = tokio::fs::remove_file(&archive_path).await;
    }

    /// Decoders are often bought at fairs, where nobody writes down the seller.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_roundtrip_a_decoder_purchase_without_a_seller(pool: sqlx::SqlitePool) {
        seed_pool(&pool).await;
        for sql in [
            "INSERT INTO decoders \
             (id, manufacturer_id, product_code, decoder_type, protocol, decoder_interface) \
             VALUES ('trn:decoder:test-manufacturer:d100', 'trn:manufacturer:test-manufacturer', \
                     'D-100', 'PLAIN', 'DCC', 'NEM_651')",
            "INSERT INTO decoder_purchases \
             (id, decoder_id, quantity, unit_price_amount, price_currency, purchase_date) \
             VALUES ('trn:decoder-purchase:1', 'trn:decoder:test-manufacturer:d100', 2, 1990, \
                     'EUR', '2026-03-01')",
        ] {
            sqlx::query(sql).execute(&pool).await.expect("seed");
        }
        let selection = ExportEntitySelection {
            include_dcc_roster: true,
            ..test_selection()
        };
        let media_dir = tempfile::tempdir().expect("media tempdir");

        let archive_path = build_archive_with(&pool, media_dir.path(), &selection).await;
        let import_pool = fresh_import_pool().await;
        let result = run_import(&import_pool, &archive_path, media_dir.path()).await;

        assert_eq!(result.added.decoder_purchases, 1);
        let imported: (i64, i64, Option<String>) =
            sqlx::query_as("SELECT quantity, unit_price_amount, seller_id FROM decoder_purchases")
                .fetch_one(&import_pool)
                .await
                .expect("purchase");
        assert_eq!(imported, (2, 1990, None));
        let _ = tokio::fs::remove_file(&archive_path).await;
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_preserve_a_renamed_seller_on_roundtrip(pool: sqlx::SqlitePool) {
        // A renamed seller keeps its id, so the id of a new one can have a number
        sqlx::query(
            "INSERT INTO sellers (id, name, type) \
             VALUES ('trn:seller:old-shop', 'New Shop', 'SHOP'), \
                    ('trn:seller:old-shop-2', 'Old Shop', 'SHOP')",
        )
        .execute(&pool)
        .await
        .expect("seed sellers");
        let media_dir = tempfile::tempdir().expect("media tempdir");
        let archive_path = build_archive(&pool, media_dir.path()).await;
        let import_pool = fresh_import_pool().await;

        run_import(&import_pool, &archive_path, media_dir.path()).await;

        let sellers = |pool: sqlx::SqlitePool| async move {
            sqlx::query_as::<_, (String, String)>("SELECT id, name FROM sellers ORDER BY id")
                .fetch_all(&pool)
                .await
                .expect("query sellers")
        };
        assert_eq!(sellers(import_pool).await, sellers(pool).await);

        let _ = tokio::fs::remove_file(&archive_path).await;
    }

    /// Records that come from the seed can be exported and imported, also a track without a type.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_accept_seeded_records_on_roundtrip(pool: sqlx::SqlitePool) {
        let seed = crate::core::infrastructure::seed_files::SeedFiles::made_up();
        crate::core::infrastructure::seeder::seed(&pool, &seed)
            .await
            .expect("seed the database");
        let media_dir = tempfile::tempdir().expect("media tempdir");
        let selection = ExportEntitySelection {
            include_track_inventory: true,
            include_scenery_inventory: true,
            include_spare_parts: true,
            include_publications: true,
            include_dcc_roster: true,
            ..test_selection()
        };
        let archive_path = build_archive_with(&pool, media_dir.path(), &selection).await;

        let import_pool = fresh_import_pool().await;
        let result = run_import(&import_pool, &archive_path, media_dir.path()).await;

        let products: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM track_products")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(products, 3);
        assert_eq!(i64::from(result.added.track_products), products);
        assert_eq!(
            count(&import_pool, "decoders").await,
            count(&pool, "decoders").await
        );

        let _ = tokio::fs::remove_file(&archive_path).await;
    }

    // ── What the import tells the user ────────────────────────────────────────

    fn reasons(result: &ImportResult) -> Vec<(ImportRecordType, ImportIssueReason)> {
        result
            .issues
            .iter()
            .map(|issue| (issue.record_type, issue.reason))
            .collect()
    }

    fn model(id: &str, code: &str, category: &str, series: &[&str]) -> serde_json::Value {
        let stocks: Vec<_> = series
            .iter()
            .enumerate()
            .map(|(index, series)| {
                serde_json::json!({
                    "id": format!("trn:rolling-stock:{id}-{index}"),
                    "prototypeId": format!("trn:prototype:{series}")
                })
            })
            .collect();
        serde_json::json!({
            "id": format!("trn:railway-model:acme:{id}"), "manufacturerId": "trn:manufacturer:acme",
            "productCode": code, "description": { "it": format!("Modello {id}") },
            "scale": "H0", "epoch": "IV", "category": category, "powerMethod": "DC",
            "rollingStocks": stocks
        })
    }

    fn item(id: &str, model: &str) -> serde_json::Value {
        serde_json::json!({
            "id": format!("trn:collection-item:{id}"),
            "railwayModelId": format!("trn:railway-model:acme:{model}"),
            "addedDate": "2026-01-10",
            "purchase": {
                "type": "purchased", "purchaseDate": "2026-01-10",
                "price": { "amount": 1000, "currency": "EUR" }
            }
        })
    }

    fn archive_data(content: serde_json::Value) -> DataContainerDto {
        let prototypes = [
            ("E 656", "LOCOMOTIVE"),
            ("UIC-Y", "PASSENGER_CAR"),
            ("DUI 1909", "FREIGHT_CAR"),
        ]
        .map(|(series, category)| {
            serde_json::json!({
                "id": format!("trn:prototype:{series}"),
                "railwayCompanyId": "trn:railway-company:fs", "seriesCode": series,
                "specificationType": category, "isMotorized": false, "isCustom": true
            })
        });
        let mut data = serde_json::json!({
            "manufacturers": [{ "id": "trn:manufacturer:acme", "name": "ACME" }],
            "railwayCompanies": [{ "id": "trn:railway-company:fs", "name": "FS" }],
            "prototypes": prototypes
        });
        for (key, value) in content.as_object().expect("an object") {
            data[key] = value.clone();
        }
        serde_json::from_value(data).expect("valid data")
    }

    async fn import_data(pool: &sqlx::SqlitePool, data: DataContainerDto) -> ImportResult {
        let media_dir = tempfile::tempdir().expect("media tempdir");
        let repo = SqliteImportRepository::new(pool.clone());
        let manifest = crate::backup::domain::ManifestDto {
            schema: None,
            version: "2.0".to_string(),
            exported_at: None,
            source: None,
            data,
        };
        let session = ImportSession::new(
            PathBuf::from("unused.zip"),
            crate::backup::domain::ArchiveFormat::Zip,
        );
        ExecuteImportUseCase::new(Arc::new(repo))
            .execute(
                &session,
                &manifest,
                Path::new("unused.zip"),
                media_dir.path(),
                ImportMode::Merge,
            )
            .await
            .expect("the import should not stop")
    }

    /// A row the database refuses is reported, and everything else is still imported.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_report_the_records_left_out_of_an_import(pool: sqlx::SqlitePool) {
        let mut bad_scale = model("bad", "2", "LOCOMOTIVES", &[]);
        bad_scale["scale"] = "H1".into();
        let mut free = item("free", "good");
        free["purchase"]["price"]["amount"] = 0.into();
        let data = archive_data(serde_json::json!({
            "railwayModels": [model("good", "1", "LOCOMOTIVES", &["E 656"]), bad_scale],
            "collectionItems": [item("good", "good"), item("bad", "bad"), free],
            "ownedRollingStocks": [{
                "id": "trn:owned-rolling-stock:1",
                "collectionItemId": "trn:collection-item:good",
                "rollingStockId": "trn:rolling-stock:good-0",
                "installedDecoderId": "trn:decoder:unknown"
            }]
        }));

        let result = import_data(&pool, data).await;

        assert_eq!(
            reasons(&result),
            [
                (
                    ImportRecordType::RailwayModels,
                    ImportIssueReason::InvalidValue
                ),
                (
                    ImportRecordType::CollectionItems,
                    ImportIssueReason::MissingReference
                ),
                (ImportRecordType::Purchases, ImportIssueReason::InvalidValue),
                (
                    ImportRecordType::OwnedRollingStocks,
                    ImportIssueReason::LinkRemoved
                ),
            ]
        );
        assert_eq!(result.issues[0].record, "ACME 2");
        assert_eq!(
            (result.added.railway_models, result.skipped.railway_models),
            (1, 0)
        );
        assert_eq!(
            (
                result.added.collection_items,
                result.skipped.collection_items
            ),
            (2, 0)
        );
        assert_eq!(result.added.owned_rolling_stocks, 1);
        assert_eq!(count(&pool, "purchase_infos").await, 1);
    }

    /// Sales recorded before the order of the dates was checked are still restored.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_import_a_sale_dated_before_the_purchase(pool: sqlx::SqlitePool) {
        let mut sold = item("sold", "a");
        sold["removedDate"] = "2025-11-10".into();
        sold["purchase"]["type"] = "sold".into();
        sold["purchase"]["saleDate"] = "2025-11-10".into();
        sold["purchase"]["salePrice"] = serde_json::json!({ "amount": 5500, "currency": "EUR" });

        let result = import_data(
            &pool,
            archive_data(serde_json::json!({
                "railwayModels": [model("a", "1", "LOCOMOTIVES", &[])],
                "collectionItems": [sold]
            })),
        )
        .await;

        assert_eq!(reasons(&result), []);
        let dates: (String, String) =
            sqlx::query_as("SELECT purchase_date, sale_date FROM purchase_infos")
                .fetch_one(&pool)
                .await
                .expect("the sale should be restored");
        assert_eq!(dates, ("2026-01-10".to_string(), "2025-11-10".to_string()));
    }

    /// A model repeated in the archive is imported once, with every copy of it.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_merge_repeated_models_and_keep_every_copy(pool: sqlx::SqlitePool) {
        let data = archive_data(serde_json::json!({
            "railwayModels": [
                model("a", "50049", "PASSENGER_CARS", &["UIC-Y"]),
                model("b", "50049", "PASSENGER_CARS", &["UIC-Y"])
            ],
            "collectionItems": [item("1", "a"), item("2", "a"), item("3", "b")],
            "ownedRollingStocks": [{
                "id": "trn:owned-rolling-stock:3",
                "collectionItemId": "trn:collection-item:3",
                "rollingStockId": "trn:rolling-stock:b-0"
            }]
        }));

        let result = import_data(&pool, data.clone()).await;

        assert_eq!(reasons(&result), []);
        assert_eq!(result.warnings.len(), 1);
        assert_eq!(result.warnings[0].code, "repeated_model");
        assert_eq!(
            result.warnings[0].context.as_deref(),
            Some("ACME 50049: Modello a")
        );
        assert_eq!(
            (result.added.railway_models, result.skipped.railway_models),
            (1, 1)
        );
        assert_eq!(result.added.collection_items, 3);
        assert_eq!(count(&pool, "purchase_infos").await, 3);
        let stock: String = sqlx::query_scalar("SELECT rolling_stock_id FROM owned_rolling_stocks")
            .fetch_one(&pool)
            .await
            .expect("query link");
        assert_eq!(stock, "trn:rolling-stock:a-0");

        let again = import_data(&pool, data).await;
        assert_eq!(again.added.total(), 0);
        assert_eq!(reasons(&again), []);
        assert_eq!(count(&pool, "collection_items").await, 3);
    }

    /// Two products given the same code by mistake are both imported, and reported.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_keep_different_models_with_the_same_code(pool: sqlx::SqlitePool) {
        let coach = model("50049", "50049", "PASSENGER_CARS", &["UIC-Y"]);
        let van = model("50049-2", "50049", "FREIGHT_CARS", &["DUI 1909"]);
        let first = archive_data(serde_json::json!({ "railwayModels": [coach] }));
        let both = archive_data(serde_json::json!({
            "railwayModels": [coach, van],
            "collectionItems": [item("1", "50049"), item("2", "50049-2")]
        }));
        assert_eq!(import_data(&pool, first).await.warnings.len(), 0);

        let result = import_data(&pool, both).await;

        assert_eq!(result.warnings.len(), 1);
        assert_eq!(result.warnings[0].code, "shared_product_code");
        assert_eq!(
            result.warnings[0].context.as_deref(),
            Some("ACME 50049: Modello 50049 / Modello 50049-2")
        );
        assert_eq!(result.added.railway_models, 1);
        assert_eq!(count(&pool, "railway_models").await, 2);
        let models: i64 =
            sqlx::query_scalar("SELECT COUNT(DISTINCT railway_model_id) FROM collection_items")
                .fetch_one(&pool)
                .await
                .expect("query models");
        assert_eq!(models, 2);
    }

    /// Two copies added on the same day, one of which is here under another id.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_add_a_second_copy_bought_the_same_day(pool: sqlx::SqlitePool) {
        let models = || serde_json::json!([model("a", "1", "LOCOMOTIVES", &["E 656"])]);
        let owned = |id: &str| {
            serde_json::json!({
                "id": format!("trn:owned-rolling-stock:{id}"),
                "collectionItemId": format!("trn:collection-item:{id}"),
                "rollingStockId": "trn:rolling-stock:a-0"
            })
        };
        import_data(
            &pool,
            archive_data(serde_json::json!({
                "railwayModels": models(),
                "collectionItems": [item("local", "a")],
                "ownedRollingStocks": [owned("local")]
            })),
        )
        .await;

        let result = import_data(
            &pool,
            archive_data(serde_json::json!({
                "railwayModels": models(),
                "collectionItems": [item("x", "a"), item("y", "a")],
                "ownedRollingStocks": [owned("x"), owned("y")]
            })),
        )
        .await;

        assert_eq!(reasons(&result), []);
        assert_eq!(result.added.collection_items, 1);
        assert_eq!(result.skipped.collection_items, 1);
        assert_eq!(result.added.owned_rolling_stocks, 1);
        assert_eq!(count(&pool, "owned_rolling_stocks").await, 2);
    }

    /// They could be saved before the deposit was limited to the total.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_import_a_preorder_with_a_deposit_higher_than_the_total(
        pool: sqlx::SqlitePool,
    ) {
        let mut preorder = item("1", "a");
        preorder["purchase"] = serde_json::json!({
            "type": "preOrdered", "purchaseDate": "2026-01-10",
            "depositAmount": { "amount": 40000, "currency": "EUR" },
            "preorderTotal": { "amount": 15000, "currency": "EUR" }
        });

        let result = import_data(
            &pool,
            archive_data(serde_json::json!({
                "railwayModels": [model("a", "1", "LOCOMOTIVES", &["E 656"])],
                "collectionItems": [preorder]
            })),
        )
        .await;

        assert_eq!(reasons(&result), []);
        let amounts: (i64, i64) =
            sqlx::query_as("SELECT deposit_amount, preorder_total_amount FROM purchase_infos")
                .fetch_one(&pool)
                .await
                .expect("the pre-order should be imported");
        assert_eq!(amounts, (40000, 15000));
    }

    /// Texts, pre-orders and the budget come back as they were, and no language is made up.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_preserve_languages_preorders_and_budget_on_roundtrip(
        pool: sqlx::SqlitePool,
    ) {
        import_data(
            &pool,
            archive_data(serde_json::json!({
                "railwayModels": [model("a", "1", "LOCOMOTIVES", &["E 656"])],
                "collectionItems": [item("1", "a")]
            })),
        )
        .await;
        for statement in [
            "UPDATE railway_models SET scale = 'H0m'",
            "INSERT INTO sellers (id, name, type) VALUES ('trn:seller:s', 'S', 'SHOP')",
            "UPDATE purchase_infos SET purchase_type = 'PREORDER', buyer_id = 'trn:seller:s', \
             preorder_total_amount = 9000, preorder_total_currency = 'EUR', \
             purchased_price_amount = NULL, purchased_price_currency = NULL",
            "INSERT INTO budget_config (id, mode, base_amount, currency, last_reset_year) \
             VALUES (1, 'YEARLY', 600000, 'EUR', 2025)",
            "INSERT INTO budget_years (first_year, mode, base_amount, currency) \
             VALUES (2024, 'MONTHLY', 40000, 'EUR'), (2025, 'YEARLY', 600000, 'EUR')",
            "INSERT INTO extra_budgets (id, year, month, amount, currency, reason) \
             VALUES ('trn:extra-budget:1', 2026, 12, 5000, 'EUR', 'Christmas')",
        ] {
            sqlx::query(statement).execute(&pool).await.expect("seed");
        }
        let mut selection = test_selection();
        selection.include_budget = true;
        let media_dir = tempfile::tempdir().expect("media tempdir");
        let archive_path = build_archive_with(&pool, media_dir.path(), &selection).await;

        let local = fresh_import_pool().await;
        let result = run_import(&local, &archive_path, media_dir.path()).await;

        assert_eq!(reasons(&result), []);
        assert_eq!((result.added.budget, result.added.extra_budgets), (1, 1));
        for table_columns in [
            "language_code || '|' || description FROM railway_model_translations",
            "scale FROM railway_models",
            "purchase_type || '|' || buyer_id || '|' || preorder_total_amount FROM purchase_infos",
            "mode || '|' || base_amount || '|' || currency || '|' || last_reset_year \
             FROM budget_config",
            "group_concat(first_year || mode || base_amount || currency) FROM budget_years",
            "id || year || month || amount || currency || reason FROM extra_budgets",
        ] {
            let rows = |pool: sqlx::SqlitePool| async move {
                sqlx::query_scalar::<_, String>(sqlx::AssertSqlSafe(format!(
                    "SELECT {table_columns}"
                )))
                .fetch_all(&pool)
                .await
                .expect("query rows")
            };
            let imported = rows(local.clone()).await;
            assert_eq!(imported.len(), 1, "{table_columns}");
            assert_eq!(imported, rows(pool.clone()).await);
        }

        sqlx::query("UPDATE budget_config SET base_amount = 1")
            .execute(&local)
            .await
            .expect("edit the budget");
        let again = run_import(&local, &archive_path, media_dir.path()).await;
        assert_eq!((again.added.budget, again.skipped.budget), (0, 1));
        let amount: i64 = sqlx::query_scalar("SELECT base_amount FROM budget_config")
            .fetch_one(&local)
            .await
            .expect("query budget");
        assert_eq!(amount, 1, "the local budget stays");
    }

    /// The archives of older versions don't have the budgets of the years.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_start_the_budget_of_an_old_archive_from_its_first_year(
        pool: sqlx::SqlitePool,
    ) {
        let result = import_data(
            &pool,
            archive_data(serde_json::json!({
                "budget": {
                    "mode": "MONTHLY",
                    "baseAmount": { "amount": 40000, "currency": "EUR" },
                    "lastResetYear": 2026
                },
                "extraBudgets": [{
                    "id": "trn:extra-budget:1",
                    "year": 2024,
                    "month": 12,
                    "amount": { "amount": 5000, "currency": "EUR" }
                }]
            })),
        )
        .await;

        assert_eq!(reasons(&result), []);
        let years: Vec<(i32, String, i64)> =
            sqlx::query_as("SELECT first_year, mode, base_amount FROM budget_years")
                .fetch_all(&pool)
                .await
                .expect("query the years");
        assert_eq!(years, [(2024, "MONTHLY".to_string(), 40_000)]);
    }

    // ── Items that are here under another id ──────────────────────────────────

    const PLACE: &str = "SELECT position_order, owned_rolling_stock_id FROM formation_elements \
         WHERE formation_id = ? ORDER BY position_order";

    fn vehicle(id: &str, item: &str, stock: &str) -> serde_json::Value {
        serde_json::json!({
            "id": format!("trn:owned-rolling-stock:{id}"),
            "collectionItemId": format!("trn:collection-item:{item}"),
            "rollingStockId": format!("trn:rolling-stock:{stock}")
        })
    }

    /// A train with one place for each vehicle.
    fn train(id: &str, vehicles: &[&str]) -> serde_json::Value {
        let elements: Vec<_> = vehicles
            .iter()
            .enumerate()
            .map(|(position, vehicle)| {
                serde_json::json!({
                    "id": format!("{id}-{position}"), "prototypeId": "trn:prototype:E 656",
                    "positionOrder": position, "tractionOverride": 0,
                    "ownedRollingStockId": format!("trn:owned-rolling-stock:{vehicle}"),
                    "snapshotSeriesCode": "E 656", "snapshotCompanyName": "FS"
                })
            })
            .collect();
        serde_json::json!({ "id": id, "name": id, "elements": elements })
    }

    fn roster(vehicle: &str, address: i64) -> serde_json::Value {
        serde_json::json!({
            "id": format!("trn:owned-rolling-stock:{vehicle}"),
            "ownedRollingStockId": format!("trn:owned-rolling-stock:{vehicle}"),
            "dccAddress": address
        })
    }

    fn card(id: &str, item: &str, vehicle: Option<&str>) -> serde_json::Value {
        let mut card = serde_json::json!({
            "id": id, "collectionItemId": format!("trn:collection-item:{item}"),
            "lastMaintenanceDate": "2026-02-01",
            "events": [{ "id": format!("{id}-event"), "date": "2026-02-01", "type": "CLEANING" }]
        });
        if let Some(vehicle) = vehicle {
            card["ownedRollingStockId"] = format!("trn:owned-rolling-stock:{vehicle}").into();
        }
        card
    }

    /// Imports the data, and checks that the preview had promised the same numbers.
    async fn import_as_previewed(pool: &sqlx::SqlitePool, data: DataContainerDto) -> ImportResult {
        let preview = SqliteImportRepository::new(pool.clone())
            .check_duplicates(&data)
            .await
            .expect("preview");
        let result = import_data(pool, data).await;
        let numbers = |counts: &RecordCounts| {
            [
                counts.collection_items,
                counts.owned_rolling_stocks,
                counts.digital_rolling_stocks,
                counts.maintenance_cards,
                counts.train_formations,
                counts.wishlists,
                counts.wishlist_items,
                counts.track_inventories,
                counts.scenery_inventories,
                counts.inventory_items,
                counts.inventory_purchases,
            ]
        };
        let promised = [
            &preview.collection_item_dupes,
            &preview.owned_rolling_stock_dupes,
            &preview.digital_roster_dupes,
            &preview.maintenance_card_dupes,
            &preview.train_formation_dupes,
            &preview.wishlist_dupes,
            &preview.wishlist_item_dupes,
            &preview.track_inventory_dupes,
            &preview.scenery_inventory_dupes,
            &preview.inventory_item_dupes,
            &preview.inventory_purchase_dupes,
        ];
        assert_eq!(
            promised.map(|dupes| dupes.new_count() as u32),
            numbers(&result.added)
        );
        assert_eq!(
            promised.map(|dupes| dupes.duplicate_count() as u32),
            numbers(&result.skipped)
        );
        result
    }

    async fn places(pool: &sqlx::SqlitePool, train: &str) -> Vec<(i64, Option<String>)> {
        sqlx::query_as(PLACE)
            .bind(train)
            .fetch_all(pool)
            .await
            .expect("query places")
    }

    fn owned_id(id: &str) -> Option<String> {
        Some(format!("trn:owned-rolling-stock:{id}"))
    }

    /// The same locomotive in the collection and in the backup, under other ids. The model has
    /// its id from the product code, so only those of its rolling stock differ.
    fn one_locomotive(id: &str) -> serde_json::Value {
        let mut locomotive = model("a", "1", "LOCOMOTIVES", &["E 656"]);
        locomotive["rollingStocks"][0]["id"] = format!("trn:rolling-stock:{id}").into();
        serde_json::json!({
            "railwayModels": [locomotive],
            "collectionItems": [item(id, "a")],
            "ownedRollingStocks": [vehicle(id, id, id)]
        })
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_link_imported_records_to_the_local_vehicle(pool: sqlx::SqlitePool) {
        import_data(&pool, archive_data(one_locomotive("local"))).await;
        let mut backup = one_locomotive("x");
        backup["trainFormations"] = serde_json::json!([train("train", &["x"])]);
        backup["maintenanceCards"] = serde_json::json!([card("card", "x", Some("x"))]);

        for (added, skipped) in [(1, 0), (0, 1)] {
            let result = import_as_previewed(&pool, archive_data(backup.clone())).await;
            assert_eq!(reasons(&result), []);
            assert_eq!(result.added.train_formations, added);
            assert_eq!(result.added.maintenance_cards, added);
            assert_eq!(result.skipped.maintenance_cards, skipped);
            assert_eq!(result.skipped.owned_rolling_stocks, 1);
        }

        assert_eq!(places(&pool, "train").await, [(0, owned_id("local"))]);
        let card: String = sqlx::query_scalar(
            "SELECT owned_rolling_stock_id FROM maintenance_cards WHERE id = 'card'",
        )
        .fetch_one(&pool)
        .await
        .expect("query card");
        assert_eq!(Some(card), owned_id("local"));
        for table in [
            "rolling_stocks",
            "owned_rolling_stocks",
            "maintenance_events",
        ] {
            assert_eq!(count(&pool, table).await, 1, "{table}");
        }
    }

    /// A purchase without a price here must not get the converted value of the one in the backup.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_not_convert_the_purchase_of_a_local_item(pool: sqlx::SqlitePool) {
        let mut local = one_locomotive("local");
        let purchase = &mut local["collectionItems"][0]["purchase"];
        purchase.as_object_mut().expect("purchase").remove("price");
        import_data(&pool, archive_data(local)).await;
        let mut backup = one_locomotive("x");
        backup["collectionItems"][0]["purchase"]["conversion"] = serde_json::json!({
            "value": { "amount": 900, "currency": "CHF" },
            "rate": "0.9", "rateDate": "2026-01-10", "provider": "ECB"
        });

        import_as_previewed(&pool, archive_data(backup)).await;

        let converted: Option<i64> =
            sqlx::query_scalar("SELECT normalized_amount FROM purchase_infos")
                .fetch_one(&pool)
                .await
                .expect("query purchase");
        assert_eq!(converted, None);
    }

    /// Archives from before cards had a vehicle state only the item.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_find_the_vehicle_of_an_old_maintenance_card(pool: sqlx::SqlitePool) {
        import_data(&pool, archive_data(one_locomotive("local"))).await;
        let mut backup = one_locomotive("x");
        backup["maintenanceCards"] = serde_json::json!([card("card", "x", None)]);

        let result = import_as_previewed(&pool, archive_data(backup)).await;

        assert_eq!(reasons(&result), []);
        assert_eq!(result.added.maintenance_cards, 1);
        assert_eq!(count(&pool, "owned_rolling_stocks").await, 1);
    }

    /// The vehicle here keeps its address and its card, and the report names those left out.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_never_overwrite_the_data_of_the_local_vehicle(pool: sqlx::SqlitePool) {
        let mut local = one_locomotive("local");
        local["ownedRollingStocks"][0]["dccAddress"] = 3.into();
        local["maintenanceCards"] = serde_json::json!([card("mine", "local", Some("local"))]);
        import_data(&pool, archive_data(local)).await;

        let import = |address: i64| {
            let mut backup = one_locomotive("x");
            backup["digitalRollingStocks"] = serde_json::json!([roster("x", address)]);
            backup["maintenanceCards"] = serde_json::json!([card("card", "x", Some("x"))]);
            import_as_previewed(&pool, archive_data(backup))
        };
        let card_kept = (
            ImportRecordType::MaintenanceCards,
            ImportIssueReason::VehicleKept,
        );
        let address_kept = (
            ImportRecordType::DigitalRollingStocks,
            ImportIssueReason::VehicleKept,
        );

        // The same address says nothing new
        assert_eq!(reasons(&import(3).await), [card_kept]);
        let result = import(7).await;
        assert_eq!(reasons(&result), [address_kept, card_kept]);
        assert_eq!(result.issues[0].record, "ACME 1 (2026-01-10)");
        assert_eq!(result.issues[0].detail.as_deref(), Some("DCC 7"));

        let address: i64 = sqlx::query_scalar("SELECT dcc_address FROM owned_rolling_stocks")
            .fetch_one(&pool)
            .await
            .expect("query address");
        assert_eq!(address, 3);
        assert_eq!(count(&pool, "maintenance_cards").await, 1);
    }

    /// The set here has two equal wagons, and the one in the backup has three.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_keep_the_place_of_a_vehicle_that_is_not_here(pool: sqlx::SqlitePool) {
        let set = || model("set", "5", "TRAIN_SETS", &["UIC-Y", "UIC-Y", "UIC-Y"]);
        import_data(
            &pool,
            archive_data(serde_json::json!({
                "railwayModels": [set()],
                "collectionItems": [item("local", "set")],
                "ownedRollingStocks": [
                    vehicle("l0", "local", "set-0"),
                    vehicle("l1", "local", "set-1")
                ]
            })),
        )
        .await;

        let result = import_as_previewed(
            &pool,
            archive_data(serde_json::json!({
                "railwayModels": [set()],
                "collectionItems": [item("x", "set")],
                "ownedRollingStocks": [
                    vehicle("x2", "x", "set-2"),
                    vehicle("x1", "x", "set-1"),
                    vehicle("x0", "x", "set-0")
                ],
                "digitalRollingStocks": [roster("x2", 5)],
                "maintenanceCards": [card("card", "x", Some("x2")), card("old", "x", None)],
                "trainFormations": [train("train", &["x0", "x1", "x2", "x1"])]
            })),
        )
        .await;

        assert_eq!(
            places(&pool, "train").await,
            [
                (0, owned_id("l0")),
                (1, owned_id("l1")),
                (2, None),
                (3, None)
            ]
        );
        let unmatched = ImportIssueReason::UnmatchedVehicle;
        assert_eq!(
            reasons(&result),
            [
                (ImportRecordType::OwnedRollingStocks, unmatched),
                (ImportRecordType::DigitalRollingStocks, unmatched),
                (ImportRecordType::MaintenanceCards, unmatched),
                (ImportRecordType::MaintenanceCards, unmatched),
                (
                    ImportRecordType::FormationElements,
                    ImportIssueReason::PlaceWithoutVehicle
                ),
                (
                    ImportRecordType::FormationElements,
                    ImportIssueReason::RepeatedVehicle
                ),
            ]
        );
        // The third place, as the page of the train counts them
        assert_eq!(result.issues[4].record, "train: 3");
        assert_eq!(count(&pool, "owned_rolling_stocks").await, 2);
        let snapshots: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM formation_elements WHERE snapshot_series_code IS NOT NULL",
        )
        .fetch_one(&pool)
        .await
        .expect("count snapshots");
        assert_eq!(snapshots, 2, "an empty place never had a model");
    }

    /// Equal wagons, whose rolling stocks have other ids too.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_match_each_equal_vehicle_once(pool: sqlx::SqlitePool) {
        let set = |id: &str| {
            let mut set = model("set", "5", "TRAIN_SETS", &["UIC-Y", "UIC-Y"]);
            for index in 0..2 {
                set["rollingStocks"][index]["id"] = format!("trn:rolling-stock:{id}{index}").into();
            }
            serde_json::json!({
                "railwayModels": [set],
                "collectionItems": [item(id, "set")],
                "ownedRollingStocks": [
                    vehicle(&format!("{id}0"), id, &format!("{id}0")),
                    vehicle(&format!("{id}1"), id, &format!("{id}1"))
                ]
            })
        };
        import_data(&pool, archive_data(set("local"))).await;
        let mut backup = set("x");
        backup["trainFormations"] = serde_json::json!([train("train", &["x0", "x1"])]);

        let result = import_as_previewed(&pool, archive_data(backup)).await;

        assert_eq!(reasons(&result), []);
        assert_eq!(
            places(&pool, "train").await,
            [(0, owned_id("local0")), (1, owned_id("local1"))]
        );
        assert_eq!(count(&pool, "rolling_stocks").await, 2);
    }

    /// Of two copies added on the same day, the sold one stands for the sold one.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_match_a_sold_copy_with_the_sold_one(pool: sqlx::SqlitePool) {
        let copies = |sold: &str, kept: &str| {
            let mut content = one_locomotive("stock");
            let mut sold_item = item(sold, "a");
            sold_item["purchase"]["type"] = "sold".into();
            sold_item["purchase"]["saleDate"] = "2026-03-01".into();
            content["collectionItems"] = serde_json::json!([sold_item, item(kept, "a")]);
            content["ownedRollingStocks"] =
                serde_json::json!([vehicle(sold, sold, "stock"), vehicle(kept, kept, "stock")]);
            content
        };
        let mut local = copies("local-sold", "local-kept");
        let items = local["collectionItems"].as_array_mut().expect("items");
        items.reverse();
        import_data(&pool, archive_data(local)).await;
        let mut backup = copies("x-sold", "x-kept");
        backup["trainFormations"] = serde_json::json!([train("train", &["x-sold", "x-kept"])]);

        let result = import_as_previewed(&pool, archive_data(backup)).await;

        assert_eq!(reasons(&result), []);
        assert_eq!(result.skipped.collection_items, 2);
        assert_eq!(
            places(&pool, "train").await,
            [(0, owned_id("local-sold")), (1, owned_id("local-kept"))]
        );
    }

    /// Sold here after the backup: it is still the same item, not a new one.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_match_an_item_removed_since_the_backup(pool: sqlx::SqlitePool) {
        let mut local = one_locomotive("local");
        local["collectionItems"][0]["removedDate"] = "2026-03-01".into();
        import_data(&pool, archive_data(local)).await;
        let mut backup = one_locomotive("x");
        backup["trainFormations"] = serde_json::json!([train("train", &["x"])]);

        let result = import_as_previewed(&pool, archive_data(backup)).await;

        assert_eq!(reasons(&result), []);
        assert_eq!(result.skipped.collection_items, 1);
        assert_eq!(places(&pool, "train").await, [(0, owned_id("local"))]);
        let removed: Option<String> =
            sqlx::query_scalar("SELECT removed_date FROM collection_items")
                .fetch_one(&pool)
                .await
                .expect("query item");
        assert_eq!(removed.as_deref(), Some("2026-03-01"));
    }
}
