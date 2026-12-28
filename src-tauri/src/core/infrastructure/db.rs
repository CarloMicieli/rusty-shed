use crate::core::infrastructure::seed_files::SeedFiles;
use crate::core::infrastructure::seeder;
use sqlx::SqlitePool;
use sqlx::migrate::Migrator;
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions, SqliteSynchronous};
use std::path::Path;
use std::str::FromStr;
use std::time::Duration;
use thiserror::Error;
use tracing::debug;

/// Embedded SQL migrations for the application.
///
/// These migrations are compiled into the binary using `sqlx::migrate!`.
/// The path is relative to the crate root (the `Cargo.toml` of this crate).
static MIGRATOR: Migrator = sqlx::migrate!("./migrations");

/// Application-level helper for managing the SQLite database lifecycle.
///
/// `Database` provides convenience functions to create a connection pool,
/// run the embedded migrations, and perform initial seeding. It centralizes
/// the common DB setup tasks used by the Tauri backend.
pub struct Database;

impl Database {
    /// Initialize and return a SQLite connection pool for the application.
    ///
    /// This function performs the following steps:
    ///
    /// - Use the provided `db_path` (file) where the SQLite DB should live.
    /// - Ensure the parent directory of the chosen path exists so SQLite can
    ///   create the file.
    /// - Build a `sqlite:` database URL and create the database file if it
    ///   does not already exist.
    /// - Connect a `SqlitePool` (max 5 connections) to the database, run the
    ///   embedded migrations, and return the pool.
    ///
    /// Returns `Ok(SqlitePool)` on success or a `SqliteDbError` on failure.
    pub async fn new_sqlite_pool(db_path: &Path) -> Result<SqlitePool, SqliteDbError> {
        Ok(SqlitePool::connect_with(Self::connect_options(db_path)?).await?)
    }

    /// Return the same pool as [`new_sqlite_pool`](Self::new_sqlite_pool), without opening the
    /// file: a file that can't be read is an error of the first query.
    ///
    /// Must be called inside of an async runtime.
    pub fn lazy_sqlite_pool(db_path: &Path) -> Result<SqlitePool, SqliteDbError> {
        Ok(SqlitePool::connect_lazy_with(Self::connect_options(
            db_path,
        )?))
    }

    /// Open the file and read its schema, which is enough to tell a database from anything else.
    ///
    /// SQLite does not write to a file that it can't read.
    pub async fn check(pool: &SqlitePool) -> Result<(), SqliteDbError> {
        sqlx::query("SELECT COUNT(*) FROM sqlite_master")
            .execute(pool)
            .await?;
        Ok(())
    }

    fn connect_options(db_path: &Path) -> Result<SqliteConnectOptions, SqliteDbError> {
        let db_url = format!("sqlite:{}", db_path.display());
        debug!("Opening SQLite DB at {}", db_url);

        // 1. Create the connection options
        let options = SqliteConnectOptions::from_str(&db_url)?
            .create_if_missing(true)
            // --- PERFORMANCE & CONCURRENCY ---
            // Sets WAL mode so reads don't block writes
            .journal_mode(SqliteJournalMode::Wal)
            // Optimization: In WAL mode, 'Normal' is safe and much faster than 'Full'
            .synchronous(SqliteSynchronous::Normal)
            // --- RELIABILITY ---
            // If the DB is locked, wait 5 seconds before giving up (prevents crashes)
            .busy_timeout(Duration::from_secs(5))
            // Ensures database-level data integrity
            .foreign_keys(true);

        Ok(options)
    }

    /// Return a second pool on the database of `pool`, for queries only.
    ///
    /// SQLite refuses every write on its connections. They are opened when they are needed, and
    /// kept open: without timeouts the pool starts no background task, so it can be created
    /// outside of an async runtime.
    pub fn read_only_pool(pool: &SqlitePool) -> SqlitePool {
        let options = pool
            .connect_options()
            .as_ref()
            .clone()
            .pragma("query_only", "ON");
        SqlitePoolOptions::new()
            .idle_timeout(None)
            .max_lifetime(None)
            .connect_lazy_with(options)
    }

    /// Run the embedded SQL migrations that are compiled into the binary.
    ///
    /// This applies any pending migrations (as provided by `MIGRATOR`) to the
    /// database referenced by `pool`. Use this during startup after opening
    /// the connection pool to ensure schema is up-to-date.
    pub async fn run_migrations(pool: &SqlitePool) -> Result<(), SqliteDbError> {
        debug!("Running migrations...");
        MIGRATOR.run(pool).await?;
        Ok(())
    }

    /// Import the records that come with the application.
    ///
    /// Runs at every start: the entries that are new are added, and the changes made by the user
    /// are kept.
    pub async fn run_initial_seed(pool: &SqlitePool) -> Result<(), anyhow::Error> {
        seeder::seed(pool, &SeedFiles::embedded()).await
    }
}

/// Errors that can occur while preparing or working with the SQLite DB.
#[derive(Error, Debug)]
pub enum SqliteDbError {
    /// A generic database error returned by `sqlx`.
    #[error("database error: {0}")]
    SqlxError(#[from] sqlx::Error),

    /// Errors related to running embedded migrations.
    #[error("migration error: {0}")]
    MigrationError(#[from] sqlx::migrate::MigrateError),
}

#[cfg(test)]
pub async fn fk_violations(pool: &SqlitePool) -> Result<Vec<String>, anyhow::Error> {
    let sql = r#"PRAGMA foreign_key_check;"#;
    let violations = sqlx::query(sql).fetch_all(pool).await?;

    let mut results = Vec::new();
    use sqlx::Row;
    for row in violations {
        let table: String = row.get(0);
        let row_id: i64 = row.get(1);
        let target_table: String = row.get(2);
        let fk_id: i32 = row.get(3);

        results.push(format!(
            "FK(id={}) violation in table '{}' at rowid {}. Points to '{}'",
            fk_id, table, row_id, target_table
        ));
    }

    Ok(results)
}

#[cfg(test)]
mod tests {
    use super::{Database, MIGRATOR};
    use crate::search::infrastructure::rebuild_search_index;
    use isocountry::CountryCode;
    use pretty_assertions::assert_eq;
    use sqlx::SqlitePool;

    #[sqlx::test]
    async fn it_should_enable_foreign_keys(pool: sqlx::SqlitePool) {
        let is_enabled: i32 = sqlx::query_scalar("PRAGMA foreign_keys")
            .fetch_one(&pool)
            .await
            .expect("Failed to query PRAGMA");

        assert_eq!(
            is_enabled, 1,
            "Foreign keys are DISABLED. Check your connection string or options."
        );
    }

    #[sqlx::test]
    async fn it_should_enforce_foreign_key_constraints(pool: sqlx::SqlitePool) {
        let insert_cmd = r#"
        INSERT INTO rolling_stocks (id, railway_model_id, prototype_id)
        VALUES ('id1', 'non_existent_model_id', 'non_existent_prototype_id');"#;

        let result = sqlx::query(insert_cmd).execute(&pool).await;

        // The test passes if the insertion fails with a Database error
        assert!(
            result.is_err(),
            "The database should have blocked the orphaned record"
        );

        // Optional: Check if the error is specifically an FK violation
        let err = result.unwrap_err();
        if let Some(sqlite_err) = err.as_database_error() {
            assert_eq!(sqlite_err.message(), "FOREIGN KEY constraint failed");
        }
    }

    /// SQLite does not index foreign keys by itself, and rebuilding a table in a
    /// migration drops its indexes without any error.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_have_an_index_for_every_foreign_key(pool: SqlitePool) {
        let missing: Vec<String> = sqlx::query_scalar(
            "SELECT t.name || '.' || fk.\"from\"
             FROM sqlite_master t
             JOIN pragma_foreign_key_list(t.name) fk
             WHERE t.type = 'table'
               AND NOT EXISTS (
                   SELECT 1
                   FROM pragma_index_list(t.name) il
                   JOIN pragma_index_info(il.name) ii
                   WHERE ii.seqno = 0 AND il.partial = 0 AND ii.name = fk.\"from\"
               )
             ORDER BY 1",
        )
        .fetch_all(&pool)
        .await
        .expect("the schema should be readable");

        assert_eq!(missing, Vec::<String>::new());
    }

    /// Every value of the track tables, as text and in a fixed order
    async fn track_rows(pool: &SqlitePool) -> Vec<String> {
        sqlx::query_scalar(
            "SELECT 'product|' || track_id || '|' || manufacturer_id || '|' || product_code || '|' || created_at || '|' || version FROM track_products
             UNION ALL SELECT 'text|' || track_id || '|' || language_code || '|' || description FROM track_product_translations
             UNION ALL SELECT 'inventory|' || id || '|' || name || '|' || version FROM track_inventories
             UNION ALL SELECT 'item|' || inventory_id || '|' || track_id || '|' || quantity || '|' || required FROM track_inventory_items
             UNION ALL SELECT 'purchase|' || id || '|' || quantity || '|' || price_amount || '|' || price_currency || '|' || seller_id || '|' || purchase_date || '|' || created_at FROM track_purchases
             ORDER BY 1",
        )
        .fetch_all(pool)
        .await
        .expect("track tables should be readable")
    }

    #[sqlx::test(migrations = false)]
    async fn it_should_leave_tracks_unchanged_in_the_scenery_migration(pool: SqlitePool) {
        MIGRATOR
            .run_to(11, &pool)
            .await
            .expect("earlier migrations should apply");
        sqlx::raw_sql(
            "INSERT INTO manufacturers (id, name) VALUES ('roco', 'Roco');
             INSERT INTO sellers (id, name, type) VALUES ('shop', 'Shop', 'SHOP');
             INSERT INTO track_products (id, track_id, manufacturer_id, product_code) VALUES ('1', 'straight', 'roco', '42410');
             INSERT INTO track_product_translations (track_id, language_code, description) VALUES ('straight', 'en', 'Straight'), ('straight', 'it', 'Binario');
             INSERT INTO track_inventories (id, name) VALUES ('main', 'Main');
             INSERT INTO track_inventory_items (inventory_id, track_id, quantity, required) VALUES ('main', 'straight', 1, 10);
             INSERT INTO track_purchases (id, inventory_id, track_id, quantity, price_amount, price_currency, seller_id, purchase_date) VALUES ('p', 'main', 'straight', 1, 500, 'EUR', 'shop', '2026-01-31');",
        )
        .execute(&pool)
        .await
        .expect("track data should be inserted");
        let before = track_rows(&pool).await;
        assert_eq!(before.len(), 6);

        Database::run_migrations(&pool)
            .await
            .expect("the scenery migration should apply");

        assert_eq!(track_rows(&pool).await, before);
        let products: i64 = sqlx::query_scalar("SELECT COUNT(1) FROM scenery_products")
            .fetch_one(&pool)
            .await
            .expect("scenery products should be queryable");
        assert_eq!(products, 0);
    }

    #[sqlx::test(migrations = false)]
    async fn it_should_leave_wishlists_unchanged_in_the_publications_migration(pool: SqlitePool) {
        async fn wishlist_rows(pool: &SqlitePool) -> Vec<String> {
            sqlx::query_scalar(
                "SELECT id || '|' || name || '|' || is_default || '|' || version FROM wishlists \
                 UNION ALL \
                 SELECT id || '|' || wishlist_id || '|' || railway_model_id || '|' || priority \
                        || '|' || status || '|' || desired_price_amount || '|' || notes \
                 FROM wishlist_items ORDER BY 1",
            )
            .fetch_all(pool)
            .await
            .expect("wishlist tables should be readable")
        }

        MIGRATOR
            .run_to(12, &pool)
            .await
            .expect("earlier migrations should apply");
        sqlx::raw_sql(include_str!("../../../fixtures/test_wishlists.sql"))
            .execute(&pool)
            .await
            .expect("wishlists should be inserted");
        let before = wishlist_rows(&pool).await;
        assert!(!before.is_empty());

        Database::run_migrations(&pool)
            .await
            .expect("the publications migration should apply");

        assert_eq!(wishlist_rows(&pool).await, before);
    }

    /// The stricter constraints must accept every database there is: known values keep their
    /// meaning, and what does not fit is set aside rather than lost.
    #[sqlx::test(migrations = false)]
    async fn it_should_keep_the_data_in_the_constraints_migration(pool: SqlitePool) {
        MIGRATOR
            .run_to(14, &pool)
            .await
            .expect("earlier migrations should apply");
        sqlx::raw_sql(
            "INSERT INTO manufacturers (id, name) VALUES ('roco', 'Roco');
             INSERT INTO sellers (id, name, type) VALUES ('shop', 'Shop', 'SHOP');
             INSERT INTO railway_companies (id, name) VALUES ('fs', 'FS');
             INSERT INTO railway_models (id, manufacturer_id, product_code, power_method, scale, epoch, category, availability_status)
             VALUES ('m1', 'roco', '1', 'DC', 'H0M', 'IV', 'LOCOMOTIVE', NULL), ('m2', 'roco', '2', 'dc', 'SCALE1', 'IV', 'TRAIN_SETS', 'SOON');
             INSERT INTO prototypes (id, railway_company_id, series_code, specification_type) VALUES ('e656', 'fs', 'E.656', 'LOCOMOTIVE');
             INSERT INTO rolling_stocks (id, railway_model_id, prototype_id) VALUES ('r1', 'm1', 'e656');
             INSERT INTO collections (id, name, total_value_amount) VALUES ('c', 'C', 999);
             INSERT INTO collection_items (id, collection_id, railway_model_id, added_date, notes) VALUES ('i1', 'c', 'm1', '2026-01-01', 'Nice'), ('i2', 'c', 'm2', '2026-01-01', NULL), ('i3', 'c', 'm2', '2026-01-01', NULL);
             INSERT INTO purchase_infos (id, collection_item_id, purchase_type, purchase_date, buyer_id, purchased_price_amount, purchased_price_currency)
             VALUES ('p1', 'i1', 'PURCHASED', '2026-01-01', 'Mario', 100, 'EUR'), ('p1b', 'i1', 'PURCHASED', '2025-01-01', NULL, 50, 'EUR'),
                    ('p2', 'i2', 'PRE_ORDERED', '2026-01-01', 'SHOP', NULL, NULL), ('p3', 'i3', 'PURCHASED', '2026-01-01', NULL, 7, 'CHF');
             INSERT INTO owned_rolling_stocks (id, collection_item_id, rolling_stock_id) VALUES ('o1', 'i1', 'r1'), ('o2', 'i2', NULL);
             INSERT INTO coupler_types (id, manufacturer, name, compatible_socket) VALUES ('k1', 'Roco', 'A', 'NEM_362'), ('k2', 'Hornby', 'B', 'NEM_362');
             UPDATE owned_rolling_stocks SET current_coupler_id = 'k2' WHERE id = 'o1';
             INSERT INTO maintenance_cards (id, owned_rolling_stock_id, last_maintenance_date, next_maintenance_date) VALUES ('mc1', 'o1', '2026-01-02T10:00:00Z', 'soon');",
        )
        .execute(&pool)
        .await
        .expect("data should be inserted");

        Database::run_migrations(&pool)
            .await
            .expect("the constraints migration should apply");

        for (query, expected) in [
            (
                "SELECT id || scale || category || COALESCE(availability_status, '-') || power_method FROM railway_models",
                vec!["m1H0mLOCOMOTIVES-DC", "m21TRAIN_SETS-DC"],
            ),
            (
                "SELECT id || prototype_id FROM rolling_stocks",
                vec!["r1e656"],
            ),
            (
                "SELECT id || purchase_type || COALESCE(buyer_id, '-') FROM purchase_infos",
                vec!["p1PURCHASED-", "p2PREORDERshop", "p3PURCHASED-"],
            ),
            (
                "SELECT COALESCE(notes, '-') FROM collection_items ORDER BY id",
                vec!["Nice\nBuyer: Mario", "-", "-"],
            ),
            (
                "SELECT id || COALESCE(rolling_stock_id, '-') || COALESCE(current_coupler_id, '-') FROM owned_rolling_stocks",
                vec!["o1r1k2", "o2--"],
            ),
            (
                "SELECT c.id || m.name FROM coupler_types c JOIN manufacturers m ON m.id = c.manufacturer_id",
                vec!["k1Roco", "k2Hornby Railways"],
            ),
            (
                "SELECT last_maintenance_date || COALESCE(next_maintenance_date, '-') FROM maintenance_cards",
                vec!["2026-01-02-"],
            ),
            (
                "SELECT row_id || '|' || column_name FROM replaced_values ORDER BY 1",
                vec![
                    "m2|availability_status",
                    "mc1|next_maintenance_date",
                    "p1b|collection_item_id",
                    "p3|purchased_price_currency",
                ],
            ),
            (
                "SELECT CAST(total_value_amount AS TEXT) FROM collections",
                vec!["107"],
            ),
        ] {
            let rows: Vec<String> = sqlx::query_scalar(query)
                .fetch_all(&pool)
                .await
                .expect("query should run");
            assert_eq!(rows, expected, "{query}");
        }
        assert!(
            super::fk_violations(&pool)
                .await
                .expect("fk check")
                .is_empty()
        );

        let foreign_keys: i64 = sqlx::query_scalar("PRAGMA foreign_keys")
            .fetch_one(&pool)
            .await
            .expect("query pragma");
        assert_eq!(foreign_keys, 1);
        for refused in [
            "UPDATE railway_models SET scale = 'H1'",
            "UPDATE railway_models SET category = 'BUS'",
            "UPDATE manufacturers SET status = 'GONE'",
            "UPDATE purchase_infos SET purchased_price_currency = 'XYZ'",
            "UPDATE purchase_infos SET buyer_id = 'nobody'",
            "UPDATE maintenance_cards SET next_maintenance_date = 'soon'",
            "INSERT INTO purchase_infos (id, collection_item_id, purchase_date) VALUES ('x', 'i1', '2026-01-01')",
        ] {
            assert!(
                sqlx::query(refused).execute(&pool).await.is_err(),
                "{refused}"
            );
        }
    }

    /// Ten tables are built again: their rows, and those that refer to them, must all stay.
    #[sqlx::test(migrations = false)]
    async fn it_should_keep_the_data_in_the_conversions_migration(pool: SqlitePool) {
        const TABLES: [&str; 12] = [
            "collections",
            "collection_items",
            "purchase_infos",
            "wishlist_items",
            "budget_config",
            "extra_budgets",
            "track_purchases",
            "scenery_purchases",
            "decoder_purchases",
            "spare_purchases",
            "spare_stock_movements",
            "publication_purchases",
        ];
        async fn rows(pool: &SqlitePool, columns: &[String]) -> Vec<String> {
            let mut rows = Vec::new();
            for (table, columns) in TABLES.iter().zip(columns) {
                let sql = format!("SELECT json_array({columns}) FROM {table} ORDER BY rowid");
                let found: Vec<String> = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
                    .fetch_all(pool)
                    .await
                    .expect("rows");
                assert!(!found.is_empty(), "{table}");
                rows.extend(found.into_iter().map(|row| format!("{table}{row}")));
            }
            rows
        }

        MIGRATOR
            .run_to(24, &pool)
            .await
            .expect("earlier migrations should apply");
        sqlx::raw_sql(include_str!("../../../fixtures/test_purchases.sql"))
            .execute(&pool)
            .await
            .expect("products");
        sqlx::raw_sql(
            "INSERT INTO railway_models (id, manufacturer_id, product_code, power_method, scale, epoch, category)
             VALUES ('m', 'trn:manufacturer:acme', '1', 'DC', 'H0', 'IV', 'LOCOMOTIVES');
             INSERT INTO collections (id, name, total_value_amount) VALUES ('c', 'C', 100);
             INSERT INTO collection_items (id, collection_id, railway_model_id, added_date) VALUES ('i', 'c', 'm', '2026-01-01');
             INSERT INTO purchase_infos (id, collection_item_id, purchase_type, purchase_date, seller_id, purchased_price_amount, purchased_price_currency)
             VALUES ('p', 'i', 'PURCHASED', '2026-01-01', 'trn:seller:shop', 100, 'USD');
             INSERT INTO wishlists (id, name) VALUES ('w', 'W');
             INSERT INTO wishlist_items (id, wishlist_id, railway_model_id, added_date, desired_price_amount, desired_price_currency)
             VALUES ('wi', 'w', 'm', '2026-01-01', 5, 'EUR');
             INSERT INTO budget_config (id, mode, base_amount, currency, last_reset_year) VALUES (1, 'MONTHLY', 100, 'EUR', 2026);
             INSERT INTO extra_budgets (id, year, month, amount, currency, reason) VALUES ('e', 2026, 1, 50, 'EUR', 'Gift');
             INSERT INTO track_purchases (id, inventory_id, track_id, quantity, price_amount, price_currency, purchase_date)
             VALUES ('t', 'trn:track-inventory:00000000-0000-0000-0000-000000000001', 'trn:track:acme:60100', 1, 10, 'EUR', '2026-01-01');
             INSERT INTO scenery_purchases (id, inventory_id, scenery_id, quantity, price_amount, price_currency, purchase_date)
             VALUES ('s', 'trn:scenery-inventory:layout', 'trn:scenery:acme:110113', 1, 20, 'EUR', '2026-01-01');
             INSERT INTO decoder_purchases (id, decoder_id, quantity, unit_price_amount, price_currency, purchase_date)
             VALUES ('d', 'trn:decoder:acme:d-100', 2, 30, 'EUR', '2026-01-01');
             INSERT INTO spare_purchases (id, spare_product_id, quantity, package_size, unit_price_amount, price_currency, purchase_date)
             VALUES ('sp', 'trn:spare-product:couplers', 3, 10, 40, 'EUR', '2026-01-01');
             INSERT INTO spare_stock_movements (id, spare_product_id, kind, quantity, movement_date, purchase_id)
             VALUES ('sm', 'trn:spare-product:couplers', 'PURCHASE', 30, '2026-01-01', 'sp');
             INSERT INTO publication_purchases (publication_id, price_amount, price_currency, purchase_date)
             VALUES ('trn:publication:freight-cars', 50, 'EUR', '2026-01-01');",
        )
        .execute(&pool)
        .await
        .expect("data should be inserted");
        let mut columns = Vec::new();
        for table in TABLES {
            let names: String =
                sqlx::query_scalar("SELECT group_concat(name, ', ') FROM pragma_table_info(?1)")
                    .bind(table)
                    .fetch_one(&pool)
                    .await
                    .expect("columns");
            columns.push(names);
        }
        let before = rows(&pool, &columns).await;

        Database::run_migrations(&pool)
            .await
            .expect("the conversions migration should apply");

        assert_eq!(rows(&pool, &columns).await, before);
        assert!(
            super::fk_violations(&pool)
                .await
                .expect("fk check")
                .is_empty()
        );
        let foreign_keys: i64 = sqlx::query_scalar("PRAGMA foreign_keys")
            .fetch_one(&pool)
            .await
            .expect("query pragma");
        assert_eq!(foreign_keys, 1);
        let values: Vec<String> = sqlx::query_scalar(
            "SELECT kind || collection_value || collection_currency FROM purchase_values ORDER BY 1",
        )
        .fetch_all(&pool)
        .await
        .expect("values");
        assert_eq!(
            values,
            [
                "DECODER60EUR",
                "PUBLICATION50EUR",
                "RAILWAY_MODEL100USD",
                "SCENERY20EUR",
                "SPARE_PART120EUR",
                "TRACK10EUR",
            ]
        );
        sqlx::query("UPDATE track_purchases SET price_currency = 'CHF'")
            .execute(&pool)
            .await
            .expect("francs are allowed");
        let partial = "UPDATE track_purchases SET exchange_rate = '0.5'";
        assert!(sqlx::query(partial).execute(&pool).await.is_err());
    }

    /// The migration leaves the rows already there alone.
    #[sqlx::test(migrations = false)]
    async fn it_should_add_missing_models_to_the_search_index(pool: SqlitePool) {
        const INDEX_ROWS: &str = "SELECT railway_model_id || '|' || language_code || '|' || description \
             || '|' || details || '|' || manufacturer_name || '|' || rolling_stocks_text \
             FROM railway_model_search_idx ORDER BY 1";

        MIGRATOR
            .run_to(18, &pool)
            .await
            .expect("earlier migrations should apply");
        sqlx::raw_sql(
            "INSERT INTO manufacturers (id, name) VALUES ('roco', 'Roco');
             INSERT INTO railway_companies (id, name) VALUES ('fs', 'FS');
             INSERT INTO railway_models (id, manufacturer_id, product_code, power_method, scale, epoch, category)
             VALUES ('indexed', 'roco', '1', 'DC', 'H0', 'IV', 'LOCOMOTIVES'), ('missing', 'roco', '2', 'DC', 'H0', 'IV', 'LOCOMOTIVES');
             INSERT INTO railway_model_translations (railway_model_id, language_code, description, details)
             VALUES ('indexed', 'en', 'Tartaruga', NULL), ('missing', 'en', 'Crocodile', 'Heavy'), ('missing', 'it', 'Coccodrillo', NULL);
             INSERT INTO prototypes (id, railway_company_id, series_code, specification_type) VALUES ('e656', 'fs', 'E.656', 'LOCOMOTIVE');
             INSERT INTO rolling_stocks (id, railway_model_id, prototype_id, road_number, depot)
             VALUES ('r1', 'missing', 'e656', 'E.656.001', 'Milano'), ('r2', 'missing', 'e656', 'E.656.002', NULL);",
        )
        .execute(&pool)
        .await
        .expect("models should be inserted");
        sqlx::raw_sql(
            "INSERT INTO railway_model_search_idx (railway_model_id, language_code, description, details, manufacturer_name, rolling_stocks_text)
             VALUES ('indexed', 'en', 'Already there', '', 'Roco', '');",
        )
        .execute(&pool)
        .await
        .expect("the model should be indexed");

        MIGRATOR
            .run_to(19, &pool)
            .await
            .expect("the migration should apply");

        let migrated: Vec<String> = sqlx::query_scalar(INDEX_ROWS)
            .fetch_all(&pool)
            .await
            .expect("the index should be readable");
        let stocks = "E.656.001 E.656 Milano E.656.002 E.656";
        assert_eq!(
            migrated,
            [
                "indexed|en|Already there||Roco|".to_string(),
                format!("missing|de|Crocodile|Heavy|Roco|{stocks}"),
                format!("missing|en|Crocodile|Heavy|Roco|{stocks}"),
                format!("missing|fr|Crocodile|Heavy|Roco|{stocks}"),
                format!("missing|it|Coccodrillo|Heavy|Roco|{stocks}"),
            ]
        );
    }

    /// The migration writes the same rows as the application, in place of the outdated ones.
    #[sqlx::test(migrations = false)]
    async fn it_should_index_outdated_models_again(pool: SqlitePool) {
        const INDEX_ROWS: &str = "SELECT railway_model_id || '|' || language_code || '|' || description \
             || '|' || details || '|' || manufacturer_name || '|' || product_code || '|' || rolling_stocks_text \
             FROM railway_model_search_idx ORDER BY 1";

        MIGRATOR
            .run_to(19, &pool)
            .await
            .expect("earlier migrations should apply");
        sqlx::raw_sql(
            "INSERT INTO manufacturers (id, name) VALUES ('roco', 'Roco');
             INSERT INTO railway_companies (id, name) VALUES ('fs', 'FS');
             INSERT INTO railway_models (id, manufacturer_id, product_code, power_method, scale, epoch, category)
             VALUES ('m1', 'roco', '1', 'DC', 'H0', 'IV', 'LOCOMOTIVES');
             INSERT INTO railway_model_translations (railway_model_id, language_code, description, details)
             VALUES ('m1', 'en', 'Crocodile', 'Heavy'), ('m1', 'it', 'Coccodrillo', NULL);
             INSERT INTO prototypes (id, railway_company_id, series_code, specification_type) VALUES ('e656', 'fs', 'E.656', 'LOCOMOTIVE');
             INSERT INTO rolling_stocks (id, railway_model_id, prototype_id, road_number, depot)
             VALUES ('r1', 'm1', 'e656', 'E.656.001', 'Milano');",
        )
        .execute(&pool)
        .await
        .expect("the model should be inserted");
        sqlx::raw_sql(
            "INSERT INTO railway_model_search_idx (railway_model_id, language_code, description, details, manufacturer_name, rolling_stocks_text)
             VALUES ('m1', 'en', 'Crocodile', 'Heavy', 'Roco', 'E.656.001 E.656 Milano');
             INSERT INTO rolling_stocks (id, railway_model_id, prototype_id, road_number)
             VALUES ('r2', 'm1', 'e656', 'E.656.002');",
        )
        .execute(&pool)
        .await
        .expect("the rolling stock should be inserted");

        Database::run_migrations(&pool)
            .await
            .expect("the migration should apply");

        let migrated: Vec<String> = sqlx::query_scalar(INDEX_ROWS)
            .fetch_all(&pool)
            .await
            .expect("the index should be readable");
        assert_eq!(migrated.len(), 4);
        assert!(
            migrated
                .iter()
                .all(|row| row.contains("|1|") && row.contains("E.656.002"))
        );

        let mut conn = pool.acquire().await.expect("connection");
        rebuild_search_index("m1", &mut conn)
            .await
            .expect("the model should be indexed");
        drop(conn);
        let rebuilt: Vec<String> = sqlx::query_scalar(INDEX_ROWS)
            .fetch_all(&pool)
            .await
            .expect("the index should be readable");
        assert_eq!(migrated, rebuilt);
    }

    /// A vehicle repeated in a formation keeps its first place; no place is removed.
    #[sqlx::test(migrations = false)]
    async fn it_should_free_the_repeated_places_of_a_vehicle(pool: SqlitePool) {
        MIGRATOR
            .run_to(28, &pool)
            .await
            .expect("earlier migrations should apply");
        sqlx::raw_sql(
            "INSERT INTO manufacturers (id, name) VALUES ('acme', 'ACME');
             INSERT INTO railway_companies (id, name) VALUES ('fs', 'FS');
             INSERT INTO prototypes (id, railway_company_id, series_code, specification_type)
             VALUES ('p', 'fs', 'E.626', 'LOCOMOTIVE');
             INSERT INTO railway_models (id, manufacturer_id, product_code, power_method, scale, epoch, category)
             VALUES ('m', 'acme', '1', 'DC', 'H0', 'IV', 'LOCOMOTIVES');
             INSERT INTO collections (id, name) VALUES ('c', 'C');
             INSERT INTO collection_items (id, collection_id, railway_model_id, added_date)
             VALUES ('i', 'c', 'm', '2026-01-01');
             INSERT INTO owned_rolling_stocks (id, collection_item_id) VALUES ('v1', 'i'), ('v2', 'i');
             INSERT INTO train_formations (id, name) VALUES ('a', 'A'), ('b', 'B');
             INSERT INTO formation_elements
               (id, formation_id, prototype_id, owned_rolling_stock_id, snapshot_series_code, snapshot_company_name, position_order)
             VALUES ('a3', 'a', 'p', 'v1', 'E.626', 'FS', 3),
                    ('a2', 'a', 'p', 'v2', 'E.626', 'FS', 2),
                    ('a1', 'a', 'p', 'v1', 'E.626', 'FS', 1),
                    ('a0', 'a', 'p', 'v1', 'E.626', 'FS', 0),
                    ('a4', 'a', 'p', NULL, 'E.626', 'FS', 4),
                    ('a5', 'a', 'p', NULL, NULL, NULL, 5),
                    ('b0', 'b', 'p', 'v1', 'E.626', 'FS', 0);",
        )
        .execute(&pool)
        .await
        .expect("data should be inserted");

        Database::run_migrations(&pool)
            .await
            .expect("the migration should apply");

        let slots: Vec<(String, Option<String>, bool)> = sqlx::query_as(
            "SELECT id, owned_rolling_stock_id, snapshot_series_code IS NOT NULL
             FROM formation_elements ORDER BY id",
        )
        .fetch_all(&pool)
        .await
        .expect("slots");
        let slots: Vec<_> = slots
            .iter()
            .map(|(id, vehicle, noted)| (id.as_str(), vehicle.as_deref(), *noted))
            .collect();
        assert_eq!(
            slots,
            [
                ("a0", Some("v1"), true),
                ("a1", None, false),
                ("a2", Some("v2"), true),
                ("a3", None, false),
                ("a4", None, true),
                ("a5", None, false),
                ("b0", Some("v1"), true),
            ]
        );
    }

    #[sqlx::test(migrations = false)]
    async fn it_should_keep_the_track_measures_that_are_greater_than_zero(pool: SqlitePool) {
        MIGRATOR
            .run_to(29, &pool)
            .await
            .expect("earlier migrations should apply");
        sqlx::raw_sql(
            "INSERT INTO manufacturers (id, name) VALUES ('roco', 'Roco');
             INSERT INTO track_products (id, track_id, manufacturer_id, product_code, length_mm, radius_mm)
             VALUES ('1', '1', 'roco', '1', 231, NULL), ('2', '2', 'roco', '2', 0, 360), ('3', '3', 'roco', '3', 12, -5);
             INSERT INTO track_product_translations (track_id, language_code, description) VALUES ('1', 'en', 'Straight');",
        )
        .execute(&pool)
        .await
        .expect("tracks should be inserted");

        MIGRATOR
            .run_to(30, &pool)
            .await
            .expect("the migration should apply");

        let measures: Vec<(Option<f64>, Option<f64>)> =
            sqlx::query_as("SELECT length_mm, radius_mm FROM track_products ORDER BY id")
                .fetch_all(&pool)
                .await
                .expect("the measures should be decimals");
        assert_eq!(
            measures,
            [(Some(231.0), None), (None, Some(360.0)), (Some(12.0), None)]
        );
        let texts: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM track_product_translations")
            .fetch_one(&pool)
            .await
            .expect("the texts should be readable");
        assert_eq!(texts, 1);
        let negative = "UPDATE track_products SET length_mm = -0.5";
        assert!(sqlx::query(negative).execute(&pool).await.is_err());
    }

    /// Migrations 36 and 37 correct products that come with the application, but only the values
    /// that the user has not changed.
    #[sqlx::test(migrations = false)]
    async fn it_should_keep_the_changes_of_the_user_when_correcting_built_in_tracks(
        pool: SqlitePool,
    ) {
        const TRACKS: &str = "SELECT p.track_id || '|' || COALESCE(p.length_mm, '-') || '|' \
                    || COALESCE(p.radius_mm, '-') || '|' || t.language_code || '|' || t.description
             FROM track_products p JOIN track_product_translations t USING (track_id) ORDER BY 1";
        MIGRATOR.run_to(35, &pool).await.expect("migrations");
        sqlx::raw_sql(
            "INSERT INTO manufacturers (id, name) VALUES ('m', 'M');
             INSERT INTO track_products (id, track_id, manufacturer_id, product_code, length_mm, radius_mm)
             VALUES ('1', 'trn:track:roco:42413', 'm', '1', 1.5, NULL),
                    ('2', 'trn:track:trix:62172', 'm', '2', NULL, NULL),
                    ('3', 'trn:track:tillig:83321', 'm', '3', 1.5, 2.5),
                    ('4', 'trn:track:tillig:83106', 'm', '4', NULL, NULL);
             INSERT INTO track_product_translations (track_id, language_code, description)
             SELECT track_id, 'en', 'Mine' FROM track_products;
             INSERT INTO track_product_translations (track_id, language_code, description)
             VALUES ('trn:track:roco:42413', 'it', 'Roco Line DG1 Diagonal Straight 107.5mm'),
                    ('trn:track:tillig:83106', 'it', 'Tillig HO Elite Curved R11 30°');",
        )
        .execute(&pool)
        .await
        .expect("the tracks should be inserted");
        let tracks = || async {
            sqlx::query_scalar::<_, String>(TRACKS)
                .fetch_all(&pool)
                .await
                .expect("the tracks should be readable")
        };
        let before = tracks().await;

        Database::run_migrations(&pool).await.expect("migrations");

        assert_eq!(tracks().await, before);
        assert_eq!(before.len(), 6);
    }

    #[sqlx::test(migrations = false)]
    async fn it_should_repair_empty_track_ids(pool: SqlitePool) {
        // (product code, codes of the products already there, repaired id)
        let cases: [(&str, &[&str], &str); 5] = [
            ("R 200/A", &[], "trn:track:roco:r-200-a"),
            (" (4.2) ", &[], "trn:track:roco:42"),
            ("***", &[], "trn:track:roco:product"),
            ("1", &["1"], "trn:track:roco:1-2"),
            ("1", &["1", "1-2"], "trn:track:roco:1-3"),
        ];

        MIGRATOR
            .run_to(22, &pool)
            .await
            .expect("earlier migrations should apply");
        sqlx::raw_sql(
            "INSERT INTO manufacturers (id, name) VALUES ('trn:manufacturer:roco', 'Roco');
             INSERT INTO track_inventories (id, name) VALUES ('main', 'Main');",
        )
        .execute(&pool)
        .await
        .expect("reference data should be inserted");

        for (code, others, expected) in cases {
            sqlx::raw_sql("DELETE FROM track_purchases; DELETE FROM track_products;")
                .execute(&pool)
                .await
                .expect("the previous case should be removed");
            for other in others {
                sqlx::query("INSERT INTO track_products (id, track_id, manufacturer_id, product_code) VALUES (?1, ?1, 'trn:manufacturer:roco', ?2)")
                    .bind(format!("trn:track:roco:{other}"))
                    .bind(other)
                    .execute(&pool)
                    .await
                    .expect("the other product should be inserted");
            }
            sqlx::query("INSERT INTO track_products (id, track_id, manufacturer_id, product_code) VALUES ('', '', 'trn:manufacturer:roco', ?1)")
                .bind(code)
                .execute(&pool)
                .await
                .expect("the broken product should be inserted");
            sqlx::raw_sql(
                "INSERT INTO track_product_translations (track_id, language_code, description) VALUES ('', 'en', 'Straight');
                 INSERT INTO track_inventory_items (inventory_id, track_id, quantity) VALUES ('main', '', 3);
                 INSERT INTO track_purchases (id, inventory_id, track_id, quantity, price_amount, price_currency, purchase_date) VALUES ('p', 'main', '', 3, 500, 'EUR', '2026-01-31');",
            )
            .execute(&pool)
            .await
            .expect("the references should be inserted");

            sqlx::query("DELETE FROM _sqlx_migrations WHERE version = 23")
                .execute(&pool)
                .await
                .expect("the migration should be pending");
            MIGRATOR
                .run_to(23, &pool)
                .await
                .expect("the repair should apply");

            let ids: Vec<String> = sqlx::query_scalar(
                "SELECT id FROM track_products WHERE product_code = ?1 AND length(id) = length(?2) AND id = track_id
                 UNION ALL SELECT track_id FROM track_product_translations
                 UNION ALL SELECT track_id FROM track_inventory_items
                 UNION ALL SELECT track_id FROM track_purchases",
            )
            .bind(code)
            .bind(expected)
            .fetch_all(&pool)
            .await
            .expect("the ids should be readable");
            assert_eq!(ids, vec![expected; 4], "{code}");
            assert!(
                super::fk_violations(&pool)
                    .await
                    .expect("fk check")
                    .is_empty()
            );
        }
    }

    #[sqlx::test(migrations = false)]
    async fn it_should_convert_the_country_names_of_the_sellers(pool: SqlitePool) {
        MIGRATOR
            .run_to(25, &pool)
            .await
            .expect("earlier migrations should apply");
        // What the old code wrote, then what must stay as it is
        let mut countries: Vec<(Option<String>, Option<String>)> = CountryCode::iter()
            .map(|c| (Some(c.to_string()), Some(c.alpha2().to_string())))
            .collect();
        countries.extend(CountryCode::iter().map(|c| {
            let code = Some(c.alpha2().to_string());
            (code.clone(), code)
        }));
        for kept in [None, Some(""), Some("ZZ"), Some("it"), Some("Atlantis")] {
            let kept = kept.map(str::to_string);
            countries.push((kept.clone(), kept));
        }
        for (id, (stored, _)) in countries.iter().enumerate() {
            sqlx::query(
                "INSERT INTO sellers (id, name, type, city, country_code, updated_at, version)
                 VALUES (?1, 'Shop', 'SHOP', 'Milano', ?2, '2026-01-31', 3)",
            )
            .bind(id.to_string())
            .bind(stored)
            .execute(&pool)
            .await
            .expect("the seller should be inserted");
        }
        Database::run_migrations(&pool)
            .await
            .expect("the migration should apply");

        let converted: Vec<Option<String>> = sqlx::query_scalar(
            "SELECT country_code FROM sellers
             WHERE city = 'Milano' AND updated_at = '2026-01-31' AND version = 3
             ORDER BY CAST(id AS INTEGER)",
        )
        .fetch_all(&pool)
        .await
        .expect("the sellers should be readable");
        let expected: Vec<Option<String>> = countries.into_iter().map(|(_, code)| code).collect();
        assert_eq!(converted, expected);
    }
}
