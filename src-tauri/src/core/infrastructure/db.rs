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

    /// Perform initial seeding of application data.
    ///
    /// This function is a placeholder for any one-time insertions or default
    /// data the application requires after a fresh database is created or
    /// after migrations. Implement seeding logic here as needed.
    pub async fn run_initial_seed(pool: &SqlitePool) -> Result<(), anyhow::Error> {
        seeder::seed_railway_companies(pool).await?;
        seeder::seed_manufacturers(pool).await?;
        seeder::seed_decoders(pool).await?;
        seeder::seed_track_products(pool).await?;
        seeder::seed_sellers(pool).await?;
        seeder::seed_train_categories(pool).await?;
        seeder::seed_prototypes(pool).await?;
        seeder::seed_liveries(pool).await?;
        seeder::seed_coupler_types(pool).await?;
        Ok(())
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

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_populate_reference_tables_on_initial_seed(pool: sqlx::SqlitePool) {
        Database::run_initial_seed(&pool)
            .await
            .expect("initial seed should succeed");

        let manufacturers: i64 = sqlx::query_scalar("SELECT COUNT(1) FROM manufacturers")
            .fetch_one(&pool)
            .await
            .expect("manufacturers count should be queryable");
        let railway_companies: i64 = sqlx::query_scalar("SELECT COUNT(1) FROM railway_companies")
            .fetch_one(&pool)
            .await
            .expect("railway_companies count should be queryable");
        let sellers: i64 = sqlx::query_scalar("SELECT COUNT(1) FROM sellers")
            .fetch_one(&pool)
            .await
            .expect("sellers count should be queryable");

        assert!(manufacturers > 0, "manufacturers should be seeded");
        assert!(railway_companies > 0, "railway companies should be seeded");
        assert!(sellers > 0, "sellers should be seeded");

        let couplers: i64 = sqlx::query_scalar("SELECT COUNT(1) FROM coupler_types")
            .fetch_one(&pool)
            .await
            .expect("coupler_types count should be queryable");
        assert!(couplers > 0, "coupler types should be seeded");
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

    /// Every track product with its measures and its description in English.
    async fn track_products(
        pool: &SqlitePool,
    ) -> Vec<(String, Option<f64>, Option<f64>, Option<String>)> {
        sqlx::query_as(
            "SELECT p.track_id, p.length_mm, p.radius_mm, t.description
             FROM track_products p
             LEFT JOIN track_product_translations t
                 ON t.track_id = p.track_id AND t.language_code = 'en'
             ORDER BY 1",
        )
        .fetch_all(pool)
        .await
        .expect("the tracks should be readable")
    }

    /// Puts back what the older seed had, before migration 36 corrected it.
    async fn restore_the_older_tracks(pool: &SqlitePool) {
        for (product, length, description) in [
            ("trix:62172", 171, None),
            ("trix:62188", 188, None),
            ("trix:62611", 188, None),
            ("marklin:24172", 171, None),
            ("marklin:24188", 188, None),
            ("marklin:24611", 188, None),
            ("peco:sl-108f", 168, None),
            (
                "roco:42411",
                115,
                Some("Roco Line G1/2 Straight Track 115mm"),
            ),
            (
                "roco:42412",
                57,
                Some("Roco Line G1/4 Straight Track 57.5mm"),
            ),
            (
                "roco:42413",
                107,
                Some("Roco Line DG1 Diagonal Straight 107.5mm"),
            ),
            ("roco:42511", 115, Some("Roco Line w/Bedding G1/2 Straight")),
            ("roco:42512", 58, Some("Roco Line w/Bedding G1/4 Straight")),
            ("roco:42513", 107, Some("Roco Line w/Bedding G1/2 Diagonal")),
        ] {
            let track_id = format!("trn:track:{product}");
            sqlx::query("UPDATE track_products SET length_mm = ?2 WHERE track_id = ?1")
                .bind(&track_id)
                .bind(length)
                .execute(pool)
                .await
                .expect("the older length should be stored");
            sqlx::query(
                "UPDATE track_product_translations SET description = COALESCE(?2, description)
                 WHERE track_id = ?1",
            )
            .bind(&track_id)
            .bind(description)
            .execute(pool)
            .await
            .expect("the older description should be stored");
        }
    }

    /// The seed runs after the migrations, and leaves the products that it finds as they are.
    #[sqlx::test(migrations = false)]
    async fn it_should_correct_the_built_in_tracks_like_in_a_new_installation(pool: SqlitePool) {
        Database::run_migrations(&pool).await.expect("migrations");
        Database::run_initial_seed(&pool).await.expect("seed");
        let new_installation = track_products(&pool).await;

        restore_the_older_tracks(&pool).await;
        // An import gives a product an id of its own, but not another track_id
        sqlx::raw_sql(
            "DELETE FROM _sqlx_migrations WHERE version = 36;
             UPDATE track_products SET id = 'imported' WHERE product_code = '42412';",
        )
        .execute(&pool)
        .await
        .expect("the migration should be forgotten");
        let changed = track_products(&pool)
            .await
            .iter()
            .zip(&new_installation)
            .filter(|(old, new)| old != new)
            .count();
        assert_eq!(changed, 13);

        Database::run_migrations(&pool).await.expect("migrations");
        Database::run_initial_seed(&pool).await.expect("seed");
        assert_eq!(track_products(&pool).await, new_installation);
    }

    /// The length and the description are corrected apart from each other.
    #[sqlx::test(migrations = false)]
    async fn it_should_keep_the_track_products_that_the_user_changed(pool: SqlitePool) {
        MIGRATOR.run_to(35, &pool).await.expect("migrations");
        Database::run_initial_seed(&pool).await.expect("seed");
        restore_the_older_tracks(&pool).await;
        sqlx::raw_sql(
            "UPDATE track_products SET length_mm = 171.6 WHERE product_code = '24172';
             UPDATE track_products SET length_mm = NULL WHERE product_code = '24188';
             UPDATE track_products SET length_mm = 57.5 WHERE product_code = '42412';
             UPDATE track_product_translations SET description = 'My diagonal' WHERE track_id = 'trn:track:roco:42413';
             INSERT INTO track_product_translations (track_id, language_code, description)
             VALUES ('trn:track:roco:42411', 'it', 'Roco Line G1/2 Straight Track 115mm');
             DELETE FROM track_product_translations WHERE track_id = 'trn:track:trix:62188';
             DELETE FROM track_products WHERE track_id = 'trn:track:trix:62188';
             INSERT INTO track_products (id, track_id, manufacturer_id, product_code, length_mm)
             VALUES ('mine', 'trn:track:trix:mine', 'trn:manufacturer:trix', 'mine', 171);",
        )
        .execute(&pool)
        .await
        .expect("the tracks should be edited");

        Database::run_migrations(&pool).await.expect("migrations");
        Database::run_initial_seed(&pool).await.expect("seed");

        let products = track_products(&pool).await;
        let found = |track_id: &str| {
            products
                .iter()
                .find(|(id, ..)| id == track_id)
                .map(|(_, length, _, description)| (*length, description.as_deref()))
        };
        for (product, length, description) in [
            (
                "trix:62172",
                Some(171.7),
                Some("Trix C Track Straight 171.7mm"),
            ),
            (
                "marklin:24172",
                Some(171.6),
                Some("Marklin C Track Straight 171.7mm"),
            ),
            (
                "marklin:24188",
                None,
                Some("Marklin C Track Straight 188.3mm"),
            ),
            (
                "roco:42412",
                Some(57.5),
                Some("Roco Line G1/2 Straight Track 115mm"),
            ),
            ("roco:42413", Some(57.5), Some("My diagonal")),
            ("trix:mine", Some(171.0), None),
        ] {
            assert_eq!(
                found(&format!("trn:track:{product}")),
                Some((length, description)),
                "{product}"
            );
        }
        // Nor does the deleted one come back
        assert_eq!(found("trn:track:trix:62188"), None);
        let italian: String = sqlx::query_scalar(
            "SELECT description FROM track_product_translations WHERE language_code = 'it'",
        )
        .fetch_one(&pool)
        .await
        .expect("the text in Italian should still be there");
        assert_eq!(italian, "Roco Line G1/2 Straight Track 115mm");
    }

    /// The products of Tillig that the older seed had, and the present one has not.
    const NO_LONGER_BUILT_IN: [(&str, Option<f64>, Option<f64>, &str); 3] = [
        ("83108", None, Some(484.0), "Tillig HO Elite Curved R31 30°"),
        (
            "83126",
            Some(890.0),
            None,
            "Tillig HO Elite Flex Track Concrete Sleeper",
        ),
        (
            "83301",
            None,
            Some(366.0),
            "Tillig HO Elite Curved Turnout Right R11/R21",
        ),
    ];

    /// Puts back what the older seed had, before migration 37 corrected it.
    async fn restore_the_older_tillig_tracks(pool: &SqlitePool) {
        for (code, length, radius, description) in NO_LONGER_BUILT_IN {
            let track_id = format!("trn:track:tillig:{code}");
            sqlx::query(
                "INSERT INTO track_products (id, track_id, manufacturer_id, product_code, length_mm, radius_mm)
                 VALUES (?1, ?1, 'trn:manufacturer:tillig', ?2, ?3, ?4)",
            )
            .bind(&track_id)
            .bind(code)
            .bind(length)
            .bind(radius)
            .execute(pool)
            .await
            .expect("the older product should be stored");
            sqlx::query(
                "INSERT INTO track_product_translations (track_id, language_code, description)
                 VALUES (?1, 'en', ?2)",
            )
            .bind(&track_id)
            .bind(description)
            .execute(pool)
            .await
            .expect("the description of the older product should be stored");
        }
        let older: [(&str, Option<f64>, Option<f64>, &str); 21] = [
            (
                "83100",
                Some(475.0),
                None,
                "Tillig HO Elite Straight G6 475mm",
            ),
            (
                "83101",
                Some(166.0),
                None,
                "Tillig HO Elite Straight G1 166mm",
            ),
            (
                "83102",
                Some(129.0),
                None,
                "Tillig HO Elite Straight G2 129mm",
            ),
            (
                "83103",
                Some(114.0),
                None,
                "Tillig HO Elite Straight G3 114mm",
            ),
            (
                "83104",
                Some(106.0),
                None,
                "Tillig HO Elite Straight G4 106.5mm",
            ),
            (
                "83105",
                Some(57.0),
                None,
                "Tillig HO Elite Straight G5 57mm",
            ),
            (
                "83125",
                Some(890.0),
                None,
                "Tillig HO Elite Flex Track Wood Sleeper",
            ),
            ("83106", None, Some(366.0), "Tillig HO Elite Curved R11 30°"),
            ("83107", None, Some(425.0), "Tillig HO Elite Curved R21 30°"),
            ("83109", None, Some(543.0), "Tillig HO Elite Curved R41 30°"),
            ("83110", None, Some(59.0), "Tillig HO Elite Curved R12 7.5°"),
            (
                "83113",
                None,
                Some(1350.0),
                "Tillig HO Elite Curved R51 15°",
            ),
            (
                "83321",
                Some(228.0),
                Some(866.0),
                "Tillig HO Elite Left Turnout EW1 15°",
            ),
            (
                "83322",
                Some(228.0),
                Some(866.0),
                "Tillig HO Elite Right Turnout EW1 15°",
            ),
            (
                "83331",
                Some(284.0),
                Some(1350.0),
                "Tillig HO Elite Left Turnout EW2 11°",
            ),
            (
                "83332",
                Some(284.0),
                Some(1350.0),
                "Tillig HO Elite Right Turnout EW2 11°",
            ),
            (
                "83341",
                Some(389.0),
                Some(2180.0),
                "Tillig HO Elite Left Turnout EW3 9°",
            ),
            (
                "83342",
                Some(389.0),
                Some(2180.0),
                "Tillig HO Elite Right Turnout EW3 9°",
            ),
            (
                "83380",
                Some(228.0),
                None,
                "Tillig HO Elite Double Slip DKW1 15°",
            ),
            (
                "83300",
                None,
                Some(366.0),
                "Tillig HO Elite Curved Turnout Left R11/R21",
            ),
            (
                "83361",
                Some(284.0),
                None,
                "Tillig HO Elite Three Way Turnout DWW",
            ),
        ];
        for (code, length, radius, description) in older {
            let track_id = format!("trn:track:tillig:{code}");
            sqlx::query(
                "UPDATE track_products SET length_mm = ?2, radius_mm = ?3 WHERE track_id = ?1",
            )
            .bind(&track_id)
            .bind(length)
            .bind(radius)
            .execute(pool)
            .await
            .expect("the older measures should be stored");
            sqlx::query(
                "UPDATE track_product_translations SET description = ?2 WHERE track_id = ?1",
            )
            .bind(&track_id)
            .bind(description)
            .execute(pool)
            .await
            .expect("the older description should be stored");
        }
    }

    #[sqlx::test(migrations = false)]
    async fn it_should_correct_the_built_in_tillig_tracks_like_in_a_new_installation(
        pool: SqlitePool,
    ) {
        Database::run_migrations(&pool).await.expect("migrations");
        Database::run_initial_seed(&pool).await.expect("seed");
        let new_installation = track_products(&pool).await;

        restore_the_older_tillig_tracks(&pool).await;
        sqlx::raw_sql(
            "DELETE FROM _sqlx_migrations WHERE version = 37;
             INSERT INTO track_inventories (id, name) VALUES ('inventory', 'Layout');
             INSERT INTO track_inventory_items (inventory_id, track_id, quantity)
             VALUES ('inventory', 'trn:track:tillig:83102', 4);
             INSERT INTO track_purchases
                 (id, inventory_id, track_id, quantity, price_amount, price_currency, purchase_date)
             VALUES ('purchase', 'inventory', 'trn:track:tillig:83102', 4, 1200, 'EUR', '2026-01-02'),
                    ('other', 'inventory', 'trn:track:tillig:83108', 2, 600, 'EUR', '2026-01-02');",
        )
        .execute(&pool)
        .await
        .expect("the older installation should be stored");
        let changed = track_products(&pool)
            .await
            .iter()
            .filter(|old| !new_installation.contains(old))
            .count();
        assert_eq!(changed, 21 + NO_LONGER_BUILT_IN.len());

        Database::run_migrations(&pool).await.expect("migrations");
        Database::run_initial_seed(&pool).await.expect("seed");
        // Only the products that are no longer built in are left over, as they were
        let (left_over, built_in): (Vec<_>, Vec<_>) = track_products(&pool)
            .await
            .into_iter()
            .partition(|(id, ..)| {
                NO_LONGER_BUILT_IN
                    .iter()
                    .any(|(code, ..)| *id == format!("trn:track:tillig:{code}"))
            });
        assert_eq!(built_in, new_installation);
        assert_eq!(
            left_over,
            NO_LONGER_BUILT_IN.map(|(code, length, radius, description)| (
                format!("trn:track:tillig:{code}"),
                length,
                radius,
                Some(description.to_string())
            ))
        );
        let kept: i64 = sqlx::query_scalar(
            "SELECT quantity FROM track_purchases WHERE track_id = 'trn:track:tillig:83108'",
        )
        .fetch_one(&pool)
        .await
        .expect("the purchase of the older product should still be there");
        assert_eq!(kept, 2);

        // The purchase is still the one of the same product, with its new length
        let owned: (i64, i64, f64) = sqlx::query_as(
            "SELECT u.quantity, i.quantity, p.length_mm
             FROM track_purchases u
             JOIN track_inventory_items i USING (inventory_id, track_id)
             JOIN track_products p USING (track_id)
             WHERE u.id = 'purchase'",
        )
        .fetch_one(&pool)
        .await
        .expect("the purchase should still be there");
        assert_eq!(owned, (4, 4, 83.0));
    }

    /// The length, the radius and the description are corrected apart from each other.
    #[sqlx::test(migrations = false)]
    async fn it_should_keep_the_tillig_tracks_that_the_user_changed(pool: SqlitePool) {
        MIGRATOR.run_to(36, &pool).await.expect("migrations");
        Database::run_initial_seed(&pool).await.expect("seed");
        restore_the_older_tillig_tracks(&pool).await;
        sqlx::raw_sql(
            "UPDATE track_products SET length_mm = 130 WHERE product_code = '83321';
             UPDATE track_products SET radius_mm = 600 WHERE product_code = '83331';
             UPDATE track_products SET radius_mm = 1200 WHERE product_code = '83380';
             UPDATE track_products SET length_mm = NULL WHERE product_code = '83102';
             UPDATE track_product_translations SET description = 'My curve' WHERE track_id = 'trn:track:tillig:83106';
             INSERT INTO track_product_translations (track_id, language_code, description)
             VALUES ('trn:track:tillig:83101', 'it', 'Tillig HO Elite Straight G1 166mm');
             DELETE FROM track_product_translations WHERE track_id = 'trn:track:tillig:83103';
             DELETE FROM track_products WHERE track_id = 'trn:track:tillig:83103';",
        )
        .execute(&pool)
        .await
        .expect("the tracks should be edited");

        Database::run_migrations(&pool).await.expect("migrations");
        Database::run_initial_seed(&pool).await.expect("seed");

        let products = track_products(&pool).await;
        let found = |code: &str| {
            products
                .iter()
                .find(|(id, ..)| *id == format!("trn:track:tillig:{code}"))
                .map(|(_, length, radius, text)| (*length, *radius, text.as_deref()))
        };
        for (code, length, radius, description) in [
            (
                "83321",
                Some(130.0),
                Some(353.0),
                "Tillig TT Right Turnout EW1 15°",
            ),
            (
                "83331",
                Some(166.0),
                Some(600.0),
                "Tillig TT Right Turnout EW2 15°",
            ),
            (
                "83380",
                Some(167.0),
                Some(1200.0),
                "Tillig TT Outer Curved Turnout ABW 15°",
            ),
            ("83102", None, None, "Tillig TT Straight 83mm"),
            ("83106", None, Some(353.0), "My curve"),
            // No longer built in
            (
                "83126",
                Some(890.0),
                None,
                "Tillig HO Elite Flex Track Concrete Sleeper",
            ),
        ] {
            assert_eq!(
                found(code),
                Some((length, radius, Some(description))),
                "{code}"
            );
        }
        // Nor does the deleted one come back
        assert_eq!(found("83103"), None);
        let italian: String = sqlx::query_scalar(
            "SELECT description FROM track_product_translations WHERE language_code = 'it'",
        )
        .fetch_one(&pool)
        .await
        .expect("the text in Italian should still be there");
        assert_eq!(italian, "Tillig HO Elite Straight G1 166mm");
    }

    /// A product saved with an empty id gets a valid one, and what refers to it follows.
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
