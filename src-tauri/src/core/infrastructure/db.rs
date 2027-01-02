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

    /// Whether the tables were ever created, by this version or an older one.
    pub async fn has_tables(pool: &SqlitePool) -> Result<bool, SqliteDbError> {
        let has_tables = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM sqlite_master WHERE name = '_sqlx_migrations')",
        )
        .fetch_one(pool)
        .await?;
        Ok(has_tables)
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
mod tests {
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

    /// The seed leaves alone the tracks that are already there.
    #[sqlx::test(migrations = false)]
    async fn it_should_complete_only_the_tracks_that_came_with_the_application(pool: SqlitePool) {
        super::MIGRATOR.run_to(28, &pool).await.expect("migrations");
        sqlx::raw_sql(
            "INSERT INTO manufacturers (id, name) VALUES ('maker', 'Maker');
             INSERT INTO track_products (id, track_id, manufacturer_id, product_code)
             VALUES ('trn:track:tillig:1', 'trn:track:tillig:1', 'maker', '1'),
                    ('trn:track:marklin:2', 'trn:track:marklin:2', 'maker', '2'),
                    ('trn:track:roco:3', 'trn:track:roco:3', 'maker', '3'),
                    ('trn:track:roco:mine', 'trn:track:roco:mine', 'maker', '4');
             INSERT INTO seeded_entries (id)
             VALUES ('trn:track:tillig:1'), ('trn:track:marklin:2'), ('trn:track:roco:3');",
        )
        .execute(&pool)
        .await
        .expect("tracks");

        super::Database::run_migrations(&pool)
            .await
            .expect("migrations");

        let tracks: Vec<String> = sqlx::query_scalar(
            "SELECT concat_ws('|', product_code, scale, power_method) FROM track_products ORDER BY 1",
        )
        .fetch_all(&pool)
        .await
        .expect("tracks");
        assert_eq!(tracks, ["1|TT|DC", "2|H0|AC", "3|H0|DC", "4"]);
    }

    /// SQLite does not index foreign keys by itself.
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

    /// A model, a formation and purchases of every kind.
    async fn insert_records(pool: &SqlitePool) {
        sqlx::raw_sql(include_str!("../../../fixtures/test_purchases.sql"))
            .execute(pool)
            .await
            .expect("products");
        sqlx::raw_sql(
            "INSERT INTO railway_models (id, manufacturer_id, product_code, power_method, scale, epoch, category)
             VALUES ('m', 'trn:manufacturer:acme', '1', 'DC', 'H0', 'IV', 'LOCOMOTIVES');
             INSERT INTO collections (id, name, total_value_amount) VALUES ('c', 'C', 100);
             INSERT INTO collection_items (id, collection_id, railway_model_id, added_date) VALUES ('i', 'c', 'm', '2026-01-01');
             INSERT INTO purchase_infos (id, collection_item_id, purchase_type, purchase_date, seller_id, purchased_price_amount, purchased_price_currency)
             VALUES ('p', 'i', 'PURCHASED', '2026-01-01', 'trn:seller:shop', 100, 'USD');
             INSERT INTO track_purchases (id, inventory_id, track_id, quantity, price_amount, price_currency, purchase_date)
             VALUES ('t', 'trn:track-inventory:00000000-0000-0000-0000-000000000001', 'trn:track:acme:60100', 1, 10, 'EUR', '2026-01-01');
             INSERT INTO scenery_purchases (id, inventory_id, scenery_id, quantity, price_amount, price_currency, purchase_date)
             VALUES ('s', 'trn:scenery-inventory:layout', 'trn:scenery:acme:110113', 1, 20, 'EUR', '2026-01-01');
             INSERT INTO decoder_purchases (id, decoder_id, quantity, unit_price_amount, price_currency, purchase_date)
             VALUES ('d', 'trn:decoder:acme:d-100', 2, 30, 'EUR', '2026-01-01');
             INSERT INTO spare_purchases (id, spare_product_id, quantity, package_size, unit_price_amount, price_currency, purchase_date)
             VALUES ('sp', 'trn:spare-product:couplers', 3, 10, 40, 'EUR', '2026-01-01');
             INSERT INTO publication_purchases (publication_id, price_amount, price_currency, purchase_date)
             VALUES ('trn:publication:freight-cars', 50, 'EUR', '2026-01-01');
             INSERT INTO owned_rolling_stocks (id, collection_item_id) VALUES ('v', 'i');
             INSERT INTO maintenance_cards (id, owned_rolling_stock_id) VALUES ('mc', 'v');
             INSERT INTO railway_companies (id, name) VALUES ('company', 'Company');
             INSERT INTO prototypes (id, railway_company_id, series_code, specification_type)
             VALUES ('prototype', 'company', 'E.626', 'LOCOMOTIVE');
             INSERT INTO train_formations (id, name) VALUES ('a', 'A'), ('b', 'B');
             INSERT INTO formation_elements (id, formation_id, prototype_id, owned_rolling_stock_id, position_order)
             VALUES ('a0', 'a', 'prototype', 'v', 0);",
        )
        .execute(pool)
        .await
        .expect("records");
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_refuse_values_that_the_application_does_not_know(pool: SqlitePool) {
        insert_records(&pool).await;

        for refused in [
            "UPDATE railway_models SET scale = 'H1'",
            "UPDATE railway_models SET category = 'BUS'",
            "UPDATE manufacturers SET status = 'GONE'",
            "UPDATE purchase_infos SET purchased_price_currency = 'XYZ'",
            "UPDATE purchase_infos SET buyer_id = 'nobody'",
            "UPDATE maintenance_cards SET next_maintenance_date = 'soon'",
            "UPDATE track_products SET length_mm = -0.5",
            "UPDATE track_products SET radius_mm = 0",
            // An exchange rate without the rest of the conversion
            "UPDATE track_purchases SET exchange_rate = '0.5'",
            // One purchase for each item
            "INSERT INTO purchase_infos (id, collection_item_id, purchase_date) VALUES ('x', 'i', '2026-01-01')",
        ] {
            assert!(
                sqlx::query(refused).execute(&pool).await.is_err(),
                "{refused}"
            );
        }
        sqlx::query("UPDATE track_purchases SET price_currency = 'CHF'")
            .execute(&pool)
            .await
            .expect("francs are allowed");
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_give_a_vehicle_one_place_in_each_formation(pool: SqlitePool) {
        const PLACE: &str = "INSERT INTO formation_elements (id, formation_id, prototype_id, owned_rolling_stock_id, position_order)
             VALUES (?1 || ?2, ?1, 'prototype', 'v', ?2)";
        insert_records(&pool).await;

        let again = sqlx::query(PLACE).bind("a").bind(1).execute(&pool).await;
        assert!(again.is_err());
        sqlx::query(PLACE)
            .bind("b")
            .bind(1)
            .execute(&pool)
            .await
            .expect("a vehicle can be in several formations");
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_give_the_value_of_every_purchase(pool: SqlitePool) {
        insert_records(&pool).await;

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
    }
}
