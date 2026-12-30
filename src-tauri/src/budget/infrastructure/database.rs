use crate::budget::domain::Spending;
use crate::budget::infrastructure::entities::{BudgetConfigRow, BudgetYearRow, ExtraBudgetRow};
use crate::core::domain::domain_error::{DomainError, RefusalReason};
use sqlx::SqliteConnection;

/// Get the budget configuration (singleton).
pub async fn get_budget_config(
    executor: &mut SqliteConnection,
) -> Result<Option<BudgetConfigRow>, DomainError> {
    let sql = r#"
        SELECT id, mode, base_amount, currency, last_reset_year,
               created_at, updated_at, version
        FROM budget_config
        WHERE id = 1
    "#;

    let row = sqlx::query_as::<_, BudgetConfigRow>(sql)
        .fetch_optional(executor)
        .await?;

    Ok(row)
}

/// Insert or update the budget configuration.
#[allow(clippy::too_many_arguments)]
pub async fn save_budget_config(
    executor: &mut SqliteConnection,
    id: i32,
    mode: &str,
    base_amount: i64,
    currency: &str,
    last_reset_year: i32,
    created_at: &str,
    updated_at: &str,
    version: i32,
) -> Result<(), DomainError> {
    let sql = r#"
        INSERT INTO budget_config (id, mode, base_amount, currency, last_reset_year, 
                                   created_at, updated_at, version)
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
        ON CONFLICT(id) DO UPDATE SET
            mode = ?2,
            base_amount = ?3,
            currency = ?4,
            last_reset_year = ?5,
            updated_at = ?7,
            version = ?8
    "#;

    sqlx::query(sql)
        .bind(id)
        .bind(mode)
        .bind(base_amount)
        .bind(currency)
        .bind(last_reset_year)
        .bind(created_at)
        .bind(updated_at)
        .bind(version)
        .execute(executor)
        .await?;

    Ok(())
}

/// Get the budgets the years had.
pub async fn get_budget_years(
    executor: &mut SqliteConnection,
) -> Result<Vec<BudgetYearRow>, DomainError> {
    let rows = sqlx::query_as(
        "SELECT first_year, mode, base_amount, currency FROM budget_years ORDER BY first_year",
    )
    .fetch_all(executor)
    .await?;
    Ok(rows)
}

/// Insert or update the budget from a year on.
pub async fn save_budget_year(
    executor: &mut SqliteConnection,
    first_year: i32,
    mode: &str,
    base_amount: i64,
    currency: &str,
) -> Result<(), DomainError> {
    sqlx::query(
        "INSERT INTO budget_years (first_year, mode, base_amount, currency) \
         VALUES (?1, ?2, ?3, ?4) \
         ON CONFLICT(first_year) DO UPDATE SET mode = ?2, base_amount = ?3, currency = ?4",
    )
    .bind(first_year)
    .bind(mode)
    .bind(base_amount)
    .bind(currency)
    .execute(executor)
    .await?;
    Ok(())
}

/// Get all extra budget entries for a specific year.
pub async fn get_extra_budgets(
    executor: &mut SqliteConnection,
    year: i32,
) -> Result<Vec<ExtraBudgetRow>, DomainError> {
    let sql = r#"
        SELECT id, year, month, amount, currency, reason, created_at, version
        FROM extra_budgets
        WHERE year = ?1
        ORDER BY month ASC
    "#;

    let rows = sqlx::query_as::<_, ExtraBudgetRow>(sql)
        .bind(year)
        .fetch_all(executor)
        .await?;

    Ok(rows)
}

/// Get a specific extra budget entry by ID.
pub async fn get_extra_budget_by_id(
    executor: &mut SqliteConnection,
    id: &str,
) -> Result<Option<ExtraBudgetRow>, DomainError> {
    let sql = r#"
        SELECT id, year, month, amount, currency, reason, created_at, version
        FROM extra_budgets
        WHERE id = ?1
    "#;

    let row = sqlx::query_as::<_, ExtraBudgetRow>(sql)
        .bind(id)
        .fetch_optional(executor)
        .await?;

    Ok(row)
}

/// Insert a new extra budget entry.
#[allow(clippy::too_many_arguments)]
pub async fn add_extra_budget(
    executor: &mut SqliteConnection,
    id: &str,
    year: i32,
    month: i32,
    amount: i64,
    currency: &str,
    reason: Option<&str>,
    created_at: &str,
    version: i32,
) -> Result<(), DomainError> {
    let sql = r#"
        INSERT INTO extra_budgets (id, year, month, amount, currency, reason, created_at, version)
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
    "#;

    if let Err(error) = sqlx::query(sql)
        .bind(id)
        .bind(year)
        .bind(month)
        .bind(amount)
        .bind(currency)
        .bind(reason)
        .bind(created_at)
        .bind(version)
        .execute(executor)
        .await
    {
        if let sqlx::Error::Database(db_error) = &error
            && db_error.is_unique_violation()
        {
            return Err(DomainError::conflict(
                RefusalReason::AlreadyExists,
                format!("Extra budget entry already exists: {id}"),
            ));
        }
        return Err(DomainError::from(error));
    }

    Ok(())
}

/// Delete an extra budget entry by ID.
pub async fn remove_extra_budget(
    executor: &mut SqliteConnection,
    id: &str,
) -> Result<(), DomainError> {
    let sql = r#"
        DELETE FROM extra_budgets
        WHERE id = ?1
    "#;

    sqlx::query(sql).bind(id).execute(executor).await?;

    Ok(())
}

/// Get monthly spending for a range of years in a single query.
///
/// Returns `(year, month, spending)` triples for all months in `[start_year, end_year]`
/// that have at least one purchase valued in the given `currency`, whatever it was paid in.
/// Months with no spending are omitted.
///
/// Accessories are the track and scenery purchases.
///
/// Prefer this over calling [`get_monthly_spending`] in a loop when multiple years of data
/// are needed at once (e.g., the 5-year heatmap in the budget dashboard).
pub async fn get_multi_year_monthly_spending(
    executor: &mut SqliteConnection,
    start_year: i32,
    end_year: i32,
    currency: &str,
) -> Result<Vec<(i32, i32, Spending)>, DomainError> {
    let sql = r#"
        SELECT
            CAST(strftime('%Y', purchase_date) AS INTEGER) AS year,
            CAST(strftime('%m', purchase_date) AS INTEGER) AS month,
            COALESCE(SUM(collection_value) FILTER (WHERE kind = 'RAILWAY_MODEL'), 0) AS models,
            COALESCE(SUM(collection_value) FILTER (WHERE kind IN ('TRACK', 'SCENERY')), 0)
                AS accessories,
            COALESCE(SUM(collection_value) FILTER (WHERE kind = 'DECODER'), 0) AS decoders,
            COALESCE(SUM(collection_value) FILTER (WHERE kind = 'SPARE_PART'), 0) AS spare_parts,
            COALESCE(SUM(collection_value) FILTER (WHERE kind = 'PUBLICATION'), 0)
                AS publications
        FROM purchase_values
        WHERE CAST(strftime('%Y', purchase_date) AS INTEGER) BETWEEN ?1 AND ?2
            AND collection_currency = ?3
        GROUP BY year, month
        ORDER BY year ASC, month ASC
    "#;

    let rows: Vec<(i32, i32, i64, i64, i64, i64, i64)> = sqlx::query_as(sql)
        .bind(start_year)
        .bind(end_year)
        .bind(currency)
        .fetch_all(executor)
        .await?;

    Ok(rows
        .into_iter()
        .map(
            |(year, month, models, accessories, decoders, spare_parts, publications)| {
                let spending = Spending::new(models, accessories, decoders)
                    .with_spare_parts(spare_parts)
                    .with_publications(publications);
                (year, month, spending)
            },
        )
        .collect())
}

/// Get the years with at least one purchase valued in the given `currency`, newest first.
pub async fn get_spending_years(
    executor: &mut SqliteConnection,
    currency: &str,
) -> Result<Vec<i32>, DomainError> {
    let sql = r#"
        SELECT DISTINCT CAST(strftime('%Y', purchase_date) AS INTEGER) AS year
        FROM purchase_values
        WHERE purchase_date IS NOT NULL AND collection_currency = ?1
        ORDER BY year DESC
    "#;

    Ok(sqlx::query_scalar(sql)
        .bind(currency)
        .fetch_all(executor)
        .await?)
}

/// Get monthly spending for a given year, with the rules of [`get_multi_year_monthly_spending`].
/// Returns list of (month, spending) pairs.
pub async fn get_monthly_spending(
    executor: &mut SqliteConnection,
    year: i32,
    currency: &str,
) -> Result<Vec<(i32, Spending)>, DomainError> {
    let rows = get_multi_year_monthly_spending(executor, year, year, currency).await?;

    Ok(rows
        .into_iter()
        .map(|(_, month, spending)| (month, spending))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_no_budget_config_when_not_configured(pool: sqlx::SqlitePool) {
        let mut conn = pool.acquire().await.expect("acquire connection");

        let config = get_budget_config(&mut conn)
            .await
            .expect("query should succeed");

        assert!(config.is_none());
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_update_the_existing_row_when_saving_the_budget_config(
        pool: sqlx::SqlitePool,
    ) {
        let mut conn = pool.acquire().await.expect("acquire connection");

        save_budget_config(
            &mut conn,
            1,
            "MONTHLY",
            100_000,
            "EUR",
            2026,
            "2026-01-01T00:00:00Z",
            "2026-01-01T00:00:00Z",
            0,
        )
        .await
        .expect("initial save should succeed");

        save_budget_config(
            &mut conn,
            1,
            "YEARLY",
            1_200_000,
            "USD",
            2027,
            "2026-01-01T00:00:00Z",
            "2027-01-01T00:00:00Z",
            1,
        )
        .await
        .expect("upsert should succeed");

        let row = get_budget_config(&mut conn)
            .await
            .expect("query should succeed")
            .expect("config row should exist");

        assert_eq!(row.mode, "YEARLY");
        assert_eq!(row.base_amount, 1_200_000);
        assert_eq!(row.currency, "USD");
        assert_eq!(row.last_reset_year, 2027);
        assert_eq!(row.version, 1);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_filter_extra_budgets_by_year_and_order_by_month(pool: sqlx::SqlitePool) {
        let mut conn = pool.acquire().await.expect("acquire connection");

        add_extra_budget(
            &mut conn,
            "trn:extra-budget:11111111-1111-1111-1111-111111111111",
            2026,
            11,
            1000,
            "EUR",
            Some("November"),
            "2026-11-01T00:00:00Z",
            0,
        )
        .await
        .expect("insert november extra budget");

        add_extra_budget(
            &mut conn,
            "trn:extra-budget:22222222-2222-2222-2222-222222222222",
            2026,
            2,
            2000,
            "EUR",
            Some("February"),
            "2026-02-01T00:00:00Z",
            0,
        )
        .await
        .expect("insert february extra budget");

        add_extra_budget(
            &mut conn,
            "trn:extra-budget:33333333-3333-3333-3333-333333333333",
            2025,
            12,
            3000,
            "EUR",
            Some("Previous year"),
            "2025-12-01T00:00:00Z",
            0,
        )
        .await
        .expect("insert previous year extra budget");

        let rows = get_extra_budgets(&mut conn, 2026)
            .await
            .expect("query should succeed");

        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].month, 2);
        assert_eq!(rows[1].month, 11);
    }

    /// What was spent on models in the year of the purchase of the fixture
    async fn spent_on_models(conn: &mut SqliteConnection) -> i64 {
        get_monthly_spending(conn, 2025, "EUR")
            .await
            .expect("the spending should load")
            .iter()
            .map(|(_, spending)| spending.models)
            .sum()
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_collection.sql")
    )]
    async fn it_should_not_count_a_model_that_was_deleted(pool: sqlx::SqlitePool) {
        let mut conn = pool.acquire().await.expect("acquire connection");
        let item = "trn:collection-item:d20a1a95-1ae4-4970-9e87-b4c84676e730";
        add_purchase(&mut conn, item, "other", 5_000).await;
        assert_eq!(spent_on_models(&mut conn).await, 22_500);

        sqlx::query("UPDATE collection_items SET removed_date = '2025-12-30' WHERE id = ?1")
            .bind(item)
            .execute(&mut *conn)
            .await
            .expect("delete the model");

        assert_eq!(spent_on_models(&mut conn).await, 5_000);
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_collection.sql")
    )]
    async fn it_should_still_count_a_model_that_was_sold(pool: sqlx::SqlitePool) {
        let mut conn = pool.acquire().await.expect("acquire connection");
        for sql in [
            "UPDATE collection_items SET removed_date = '2025-12-30'",
            "UPDATE purchase_infos SET purchase_type = 'SOLD', sale_date = '2025-12-30', \
             sale_price_amount = 100, sale_price_currency = 'EUR'",
        ] {
            sqlx::query(sql)
                .execute(&mut *conn)
                .await
                .expect("sell the model");
        }

        assert_eq!(spent_on_models(&mut conn).await, 17_500);
    }

    /// Adds another copy of the model of the fixture, bought in 2025.
    async fn add_purchase(conn: &mut SqliteConnection, source_item: &str, id: &str, amount: i64) {
        let copy = add_copy(conn, source_item, id).await;
        sqlx::query(
            "INSERT INTO purchase_infos (
                id, collection_item_id, purchase_type, purchase_date, purchased_price_amount, purchased_price_currency
             ) VALUES (?1, ?2, 'PURCHASED', '2025-11-01', ?3, 'EUR')",
        )
        .bind(id)
        .bind(copy)
        .bind(amount)
        .execute(&mut *conn)
        .await
        .expect("insert another purchase");
    }

    /// Adds another copy of the model of the fixture: an item has a single purchase.
    async fn add_copy(conn: &mut SqliteConnection, source_item: &str, id: &str) -> String {
        let copy = format!("{source_item}-{id}");
        sqlx::query(
            "INSERT INTO collection_items (id, collection_id, railway_model_id, added_date) \
             SELECT ?1, collection_id, railway_model_id, added_date \
             FROM collection_items WHERE id = ?2",
        )
        .bind(&copy)
        .bind(source_item)
        .execute(&mut *conn)
        .await
        .expect("insert another copy");
        copy
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_collection.sql")
    )]
    async fn it_should_respect_range_and_currency_in_multi_year_spending(pool: sqlx::SqlitePool) {
        let mut conn = pool.acquire().await.expect("acquire connection");

        sqlx::query(
            "INSERT INTO purchase_infos (
                id, collection_item_id, purchase_type, purchase_date, purchased_price_amount, purchased_price_currency
             ) VALUES (?1, ?2, 'PURCHASED', ?3, ?4, ?5)",
        )
        .bind("trn:purchase:aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa")
        .bind(add_copy(&mut conn, "trn:collection-item:d20a1a95-1ae4-4970-9e87-b4c84676e730", "aa").await)
        .bind("2024-01-15")
        .bind(5000_i64)
        .bind("EUR")
        .execute(&mut *conn)
        .await
        .expect("insert 2024 EUR purchase info");

        sqlx::query(
            "INSERT INTO purchase_infos (
                id, collection_item_id, purchase_type, purchase_date, purchased_price_amount, purchased_price_currency
             ) VALUES (?1, ?2, 'PURCHASED', ?3, ?4, ?5)",
        )
        .bind("trn:purchase:bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb")
        .bind(add_copy(&mut conn, "trn:collection-item:d20a1a95-1ae4-4970-9e87-b4c84676e730", "bb").await)
        .bind("2023-01-15")
        .bind(7000_i64)
        .bind("USD")
        .execute(&mut *conn)
        .await
        .expect("insert out-of-range USD purchase info");

        let eur_rows = get_multi_year_monthly_spending(&mut conn, 2024, 2025, "EUR")
            .await
            .expect("multi year query should succeed");

        assert_eq!(
            eur_rows,
            vec![
                (2024, 1, Spending::new(5000, 0, 0)),
                (2025, 12, Spending::new(17_500, 0, 0))
            ]
        );

        let usd_rows = get_multi_year_monthly_spending(&mut conn, 2024, 2025, "USD")
            .await
            .expect("currency-filtered query should succeed");

        assert!(usd_rows.is_empty());
    }

    /// Adds a purchase of three pieces for each `(table, date, total price, currency)`.
    async fn seed_accessories(conn: &mut SqliteConnection, purchases: &[(&str, &str, i64, &str)]) {
        for sql in [
            "INSERT OR IGNORE INTO manufacturers (id, name, status) \
             VALUES ('trn:manufacturer:accessories', 'Accessories Inc', 'ACTIVE')",
            "INSERT INTO track_products (id, track_id, manufacturer_id, product_code) \
             VALUES ('t1', 'trn:track:accessories:1', 'trn:manufacturer:accessories', '1')",
            "INSERT INTO track_inventories (id, name) VALUES ('trn:track-inventory:1', 'Main')",
            "INSERT INTO scenery_products (id, manufacturer_id, product_code, scale) \
             VALUES ('trn:scenery:accessories:1', 'trn:manufacturer:accessories', '1', 'NEUTRAL')",
            "INSERT INTO scenery_inventories (id, name) VALUES ('trn:scenery-inventory:1', 'Main')",
        ] {
            sqlx::query(sql)
                .execute(&mut *conn)
                .await
                .expect("seed products");
        }

        for (index, (table, date, amount, currency)) in purchases.iter().enumerate() {
            let sql = match *table {
                "track" => {
                    "INSERT INTO track_purchases \
                     (id, inventory_id, track_id, quantity, price_amount, price_currency, purchase_date) \
                     VALUES (?1, 'trn:track-inventory:1', 'trn:track:accessories:1', 3, ?2, ?3, ?4)"
                }
                _ => {
                    "INSERT INTO scenery_purchases \
                     (id, inventory_id, scenery_id, quantity, price_amount, price_currency, purchase_date) \
                     VALUES (?1, 'trn:scenery-inventory:1', 'trn:scenery:accessories:1', 3, ?2, ?3, ?4)"
                }
            };
            sqlx::query(sql)
                .bind(format!("purchase-{index}"))
                .bind(amount)
                .bind(currency)
                .bind(date)
                .execute(&mut *conn)
                .await
                .expect("seed purchase");
        }
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_collection.sql")
    )]
    async fn it_should_add_tracks_and_scenery_to_model_spending(pool: sqlx::SqlitePool) {
        let mut conn = pool.acquire().await.expect("acquire connection");
        // The fixture has a model bought for 17_500 EUR in December 2025
        seed_accessories(
            &mut conn,
            &[
                ("track", "2025-12-05", 900, "EUR"),
                ("scenery", "2025-12-20", 450, "EUR"),
                ("track", "2025-12-06", 7_000, "USD"),
                ("scenery", "2025-12-06", 8_000, "USD"),
            ],
        )
        .await;

        // The prices are totals: the three pieces of each purchase don't multiply them
        assert_eq!(
            get_monthly_spending(&mut conn, 2025, "EUR")
                .await
                .expect("query should succeed"),
            vec![(12, Spending::new(17_500, 1_350, 0))]
        );
        assert_eq!(
            get_monthly_spending(&mut conn, 2025, "USD")
                .await
                .expect("query should succeed"),
            vec![(12, Spending::new(0, 15_000, 0))]
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_list_the_years_with_purchases_newest_first(pool: sqlx::SqlitePool) {
        let mut conn = pool.acquire().await.expect("acquire connection");
        seed_accessories(
            &mut conn,
            &[
                ("track", "2005-03-01", 1_000, "EUR"),
                ("scenery", "2021-05-01", 1_000, "EUR"),
                ("track", "2021-11-01", 1_000, "EUR"),
                ("track", "2010-01-01", 1_000, "USD"),
            ],
        )
        .await;

        let years = get_spending_years(&mut conn, "EUR").await.expect("years");

        assert_eq!(years, [2021, 2005]);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_count_accessories_in_the_month_they_were_bought(pool: sqlx::SqlitePool) {
        let mut conn = pool.acquire().await.expect("acquire connection");
        seed_accessories(
            &mut conn,
            &[
                ("track", "2024-12-31", 1, "EUR"),
                ("scenery", "2025-01-01", 10, "EUR"),
                ("track", "2025-01-31", 20, "EUR"),
                ("scenery", "2025-02-01", 100, "EUR"),
                ("track", "2025-02-28", 200, "EUR"),
                ("scenery", "2025-12-31", 1_000, "EUR"),
                ("track", "2026-01-01", 5_000, "EUR"),
            ],
        )
        .await;

        assert_eq!(
            get_monthly_spending(&mut conn, 2025, "EUR")
                .await
                .expect("query should succeed"),
            vec![
                (1, Spending::new(0, 30, 0)),
                (2, Spending::new(0, 300, 0)),
                (12, Spending::new(0, 1_000, 0)),
            ]
        );
        assert_eq!(
            get_multi_year_monthly_spending(&mut conn, 2024, 2025, "EUR")
                .await
                .expect("query should succeed"),
            vec![
                (2024, 12, Spending::new(0, 1, 0)),
                (2025, 1, Spending::new(0, 30, 0)),
                (2025, 2, Spending::new(0, 300, 0)),
                (2025, 12, Spending::new(0, 1_000, 0)),
            ]
        );
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_dcc_management.sql")
    )]
    async fn it_should_cost_decoders_their_unit_price_per_unit(pool: sqlx::SqlitePool) {
        let mut conn = pool.acquire().await.expect("acquire connection");
        sqlx::query(
            "INSERT INTO decoder_purchases \
             (id, decoder_id, quantity, unit_price_amount, price_currency, purchase_date) \
             VALUES ('1', 'trn:decoder:acme:d-100', 3, 2500, 'EUR', '2025-02-28'), \
                    ('2', 'trn:decoder:acme:d-100', 1, 3000, 'EUR', '2025-05-01'), \
                    ('3', 'trn:decoder:acme:d-100', 2, 9000, 'USD', '2025-05-01')",
        )
        .execute(&mut *conn)
        .await
        .expect("seed purchases");
        let expected = vec![
            (2, Spending::new(0, 0, 7_500)),
            (5, Spending::new(0, 0, 3_000)),
        ];

        // Installing decoders, or taking them out, costs nothing
        for installed in ["1", "0"] {
            sqlx::query("UPDATE owned_rolling_stocks SET decoder_from_stock = ?1")
                .bind(installed)
                .execute(&mut *conn)
                .await
                .expect("install or remove");
            assert_eq!(
                get_monthly_spending(&mut conn, 2025, "EUR")
                    .await
                    .expect("query should succeed"),
                expected
            );
        }
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_collection.sql")
    )]
    async fn it_should_keep_spare_parts_and_publications_apart(pool: sqlx::SqlitePool) {
        let mut conn = pool.acquire().await.expect("acquire connection");
        seed_accessories(&mut conn, &[("track", "2025-12-05", 900, "EUR")]).await;
        for sql in [
            "INSERT INTO spare_products (id, name, manufacturer_id, part_type, package_size) \
             SELECT 'trn:spare-product:1', 'Couplers', MIN(id), 'COUPLERS', 50 FROM manufacturers",
            "INSERT INTO spare_purchases \
             (id, spare_product_id, quantity, package_size, unit_price_amount, price_currency, purchase_date) \
             VALUES ('p1', 'trn:spare-product:1', 2, 50, 800, 'EUR', '2025-12-10'), \
                    ('p2', 'trn:spare-product:1', 3, 50, 100, 'USD', '2025-12-10')",
            "INSERT INTO publications (id, type, language) \
             VALUES ('trn:publication:1', 'BOOK', 'en'), ('trn:publication:2', 'BOOK', 'en')",
            "INSERT INTO publication_purchases \
             (publication_id, price_amount, price_currency, purchase_date) \
             VALUES ('trn:publication:1', 700, 'EUR', '2025-12-11'), \
                    ('trn:publication:2', 50, 'USD', '2025-12-11')",
        ] {
            sqlx::query(sql).execute(&mut *conn).await.expect("seed");
        }

        assert_eq!(
            get_monthly_spending(&mut conn, 2025, "EUR")
                .await
                .expect("query should succeed"),
            vec![(
                12,
                Spending::new(17_500, 900, 0)
                    .with_spare_parts(1_600)
                    .with_publications(700)
            )]
        );
    }
}
