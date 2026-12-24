use crate::budget::domain::Spending;
use crate::budget::infrastructure::entities::{BudgetConfigRow, ExtraBudgetRow};
use crate::core::domain::domain_error::DomainError;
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
            return Err(DomainError::conflict(format!(
                "Extra budget entry already exists: {id}"
            )));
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
/// that have at least one purchase in the given `currency`.  Months with no spending are omitted.
///
/// Accessories are the track and scenery purchases. Their price is the total paid for the
/// purchase, whatever its quantity. Decoders are bought at a price for each unit, and the price of
/// spare parts is that of one package.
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
        WITH purchases AS (
            SELECT pi.purchase_date,
                   pi.purchased_price_currency AS currency,
                   pi.purchased_price_amount AS models,
                   0 AS accessories,
                   0 AS decoders,
                   0 AS spare_parts,
                   0 AS publications
            FROM collection_items ci
            JOIN purchase_infos pi ON ci.id = pi.collection_item_id
            UNION ALL
            SELECT purchase_date, price_currency, 0, price_amount, 0, 0, 0 FROM track_purchases
            UNION ALL
            SELECT purchase_date, price_currency, 0, price_amount, 0, 0, 0 FROM scenery_purchases
            UNION ALL
            SELECT purchase_date, price_currency, 0, 0, quantity * unit_price_amount, 0, 0
            FROM decoder_purchases
            UNION ALL
            SELECT purchase_date, price_currency, 0, 0, 0, unit_price_amount * quantity, 0
            FROM spare_purchases
            UNION ALL
            SELECT purchase_date, price_currency, 0, 0, 0, 0, price_amount
            FROM publication_purchases
        )
        SELECT
            CAST(strftime('%Y', purchase_date) AS INTEGER) AS year,
            CAST(strftime('%m', purchase_date) AS INTEGER) AS month,
            COALESCE(SUM(models), 0) AS models,
            SUM(accessories) AS accessories,
            SUM(decoders) AS decoders,
            SUM(spare_parts) AS spare_parts,
            SUM(publications) AS publications
        FROM purchases
        WHERE CAST(strftime('%Y', purchase_date) AS INTEGER) BETWEEN ?1 AND ?2
            AND currency = ?3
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

/// Get quarterly spending broken down by category.
/// Returns list of (quarter, category, total_amount) tuples for a given year.
///
/// Track and scenery purchases are reported under the `ACCESSORIES` category, decoder purchases
/// under `DECODERS`, spare parts under `SPARE_PARTS` and publications under `PUBLICATIONS`.
pub async fn get_quarterly_spending_by_category(
    executor: &mut SqliteConnection,
    year: i32,
    currency: &str,
) -> Result<Vec<(i32, String, i64)>, DomainError> {
    let sql = r#"
        WITH purchases AS (
            SELECT pi.purchase_date,
                   pi.purchased_price_currency AS currency,
                   pi.purchased_price_amount AS amount,
                   rm.category
            FROM collection_items ci
            JOIN purchase_infos pi ON ci.id = pi.collection_item_id
            JOIN railway_models rm ON ci.railway_model_id = rm.id
            UNION ALL
            SELECT purchase_date, price_currency, price_amount, 'ACCESSORIES' FROM track_purchases
            UNION ALL
            SELECT purchase_date, price_currency, price_amount, 'ACCESSORIES' FROM scenery_purchases
            UNION ALL
            SELECT purchase_date, price_currency, quantity * unit_price_amount, 'DECODERS'
            FROM decoder_purchases
            UNION ALL
            SELECT purchase_date, price_currency, unit_price_amount * quantity, 'SPARE_PARTS'
            FROM spare_purchases
            UNION ALL
            SELECT purchase_date, price_currency, price_amount, 'PUBLICATIONS'
            FROM publication_purchases
        )
        SELECT
            (CAST(strftime('%m', purchase_date) AS INTEGER) + 2) / 3 AS quarter,
            category,
            SUM(amount) AS total_amount
        FROM purchases
        WHERE strftime('%Y', purchase_date) = ?1
            AND currency = ?2
        GROUP BY quarter, category
        ORDER BY quarter ASC, category ASC
    "#;

    let rows: Vec<(i32, String, i64)> = sqlx::query_as(sql)
        .bind(year.to_string())
        .bind(currency)
        .fetch_all(executor)
        .await?;

    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[sqlx::test(migrations = "./migrations")]
    async fn get_budget_config_returns_none_when_not_configured(pool: sqlx::SqlitePool) {
        let mut conn = pool.acquire().await.expect("acquire connection");

        let config = get_budget_config(&mut conn)
            .await
            .expect("query should succeed");

        assert!(config.is_none());
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn save_budget_config_upserts_existing_row(pool: sqlx::SqlitePool) {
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
    async fn get_extra_budgets_filters_by_year_and_orders_by_month(pool: sqlx::SqlitePool) {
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
    async fn get_multi_year_spending_respects_range_and_currency(pool: sqlx::SqlitePool) {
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

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_collection.sql")
    )]
    async fn get_quarterly_spending_handles_boundaries_and_category_aggregation(
        pool: sqlx::SqlitePool,
    ) {
        let mut conn = pool.acquire().await.expect("acquire connection");

        sqlx::query(
            "INSERT INTO collection_items (id, collection_id, railway_model_id, added_date)
             VALUES (?1, ?2, ?3, ?4)",
        )
        .bind("trn:collection-item:aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa")
        .bind("trn:collection:1")
        .bind("trn:railway-model:rivarossi:hr4315")
        .bind("2025-01-01")
        .execute(&mut *conn)
        .await
        .expect("insert passenger collection item");

        let rows_to_insert = vec![
            // Q1 boundary (March) for locomotives
            (
                "trn:purchase:11111111-1111-1111-1111-111111111111",
                "trn:collection-item:d20a1a95-1ae4-4970-9e87-b4c84676e730",
                "2025-03-10",
                100_i64,
                "EUR",
            ),
            // Q2 boundaries (April + June) for locomotives
            (
                "trn:purchase:22222222-2222-2222-2222-222222222222",
                "trn:collection-item:d20a1a95-1ae4-4970-9e87-b4c84676e730",
                "2025-04-10",
                200_i64,
                "EUR",
            ),
            (
                "trn:purchase:33333333-3333-3333-3333-333333333333",
                "trn:collection-item:d20a1a95-1ae4-4970-9e87-b4c84676e730",
                "2025-06-10",
                300_i64,
                "EUR",
            ),
            // Q3 boundary (July) for locomotives
            (
                "trn:purchase:44444444-4444-4444-4444-444444444444",
                "trn:collection-item:d20a1a95-1ae4-4970-9e87-b4c84676e730",
                "2025-07-10",
                400_i64,
                "EUR",
            ),
            // Q4 boundary (October) for locomotives
            (
                "trn:purchase:55555555-5555-5555-5555-555555555555",
                "trn:collection-item:d20a1a95-1ae4-4970-9e87-b4c84676e730",
                "2025-10-10",
                500_i64,
                "EUR",
            ),
            // Q2 passenger car category (same quarter different category)
            (
                "trn:purchase:66666666-6666-6666-6666-666666666666",
                "trn:collection-item:aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa",
                "2025-06-11",
                600_i64,
                "EUR",
            ),
            // Different year should be excluded
            (
                "trn:purchase:77777777-7777-7777-7777-777777777777",
                "trn:collection-item:d20a1a95-1ae4-4970-9e87-b4c84676e730",
                "2024-06-11",
                900_i64,
                "EUR",
            ),
            // Different currency should be excluded
            (
                "trn:purchase:88888888-8888-8888-8888-888888888888",
                "trn:collection-item:d20a1a95-1ae4-4970-9e87-b4c84676e730",
                "2025-06-12",
                999_i64,
                "USD",
            ),
        ];

        for (id, item_id, date, amount, currency) in rows_to_insert {
            sqlx::query(
                "INSERT INTO purchase_infos (
                    id, collection_item_id, purchase_type, purchase_date, purchased_price_amount, purchased_price_currency
                 ) VALUES (?1, ?2, 'PURCHASED', ?3, ?4, ?5)",
            )
            .bind(id)
            .bind(add_copy(&mut conn, item_id, id).await)
            .bind(date)
            .bind(amount)
            .bind(currency)
            .execute(&mut *conn)
            .await
            .expect("insert quarterly purchase info");
        }

        let quarterly = get_quarterly_spending_by_category(&mut conn, 2025, "EUR")
            .await
            .expect("quarterly query should succeed");

        // Fixture contributes 17_500 EUR in December for LOCOMOTIVES (Q4).
        // Added rows contribute:
        // Q1 LOCOMOTIVES = 100
        // Q2 LOCOMOTIVES = 200 + 300 = 500
        // Q2 PASSENGER_CARS = 600
        // Q3 LOCOMOTIVES = 400
        // Q4 LOCOMOTIVES = 500 + 17_500(fixture) = 18_000
        assert!(quarterly.contains(&(1, "LOCOMOTIVES".to_string(), 100_i64)));
        assert!(quarterly.contains(&(2, "LOCOMOTIVES".to_string(), 500_i64)));
        assert!(quarterly.contains(&(2, "PASSENGER_CARS".to_string(), 600_i64)));
        assert!(quarterly.contains(&(3, "LOCOMOTIVES".to_string(), 400_i64)));
        assert!(quarterly.contains(&(4, "LOCOMOTIVES".to_string(), 18_000_i64)));
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_collection.sql")
    )]
    async fn get_quarterly_spending_keeps_unexpected_legacy_category_values(
        pool: sqlx::SqlitePool,
    ) {
        let mut conn = pool.acquire().await.expect("acquire connection");

        // Written before the database limited the categories
        sqlx::query("PRAGMA ignore_check_constraints = ON")
            .execute(&mut *conn)
            .await
            .expect("allow unknown values");

        // Insert two legacy-category railway models that may exist in old persisted datasets.
        sqlx::query(
            "INSERT INTO railway_models (
                id, manufacturer_id, product_code, power_method, scale, epoch, category, availability_status
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        )
        .bind("trn:railway-model:acme:legacy-1")
        .bind("trn:manufacturer:acme")
        .bind("LEG-1")
        .bind("DC")
        .bind("H0")
        .bind("IV")
        .bind("LEGACY_LOCO")
        .bind("AVAILABLE")
        .execute(&mut *conn)
        .await
        .expect("insert legacy model 1");

        sqlx::query(
            "INSERT INTO railway_models (
                id, manufacturer_id, product_code, power_method, scale, epoch, category, availability_status
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        )
        .bind("trn:railway-model:acme:legacy-2")
        .bind("trn:manufacturer:acme")
        .bind("LEG-2")
        .bind("DC")
        .bind("H0")
        .bind("IV")
        .bind("legacy_loco")
        .bind("AVAILABLE")
        .execute(&mut *conn)
        .await
        .expect("insert legacy model 2");

        sqlx::query(
            "INSERT INTO collection_items (id, collection_id, railway_model_id, added_date)
             VALUES (?1, ?2, ?3, ?4)",
        )
        .bind("trn:collection-item:legacy-11111111-1111-1111-1111-111111111111")
        .bind("trn:collection:1")
        .bind("trn:railway-model:acme:legacy-1")
        .bind("2025-04-01")
        .execute(&mut *conn)
        .await
        .expect("insert collection item for legacy model 1");

        sqlx::query(
            "INSERT INTO collection_items (id, collection_id, railway_model_id, added_date)
             VALUES (?1, ?2, ?3, ?4)",
        )
        .bind("trn:collection-item:legacy-22222222-2222-2222-2222-222222222222")
        .bind("trn:collection:1")
        .bind("trn:railway-model:acme:legacy-2")
        .bind("2025-04-01")
        .execute(&mut *conn)
        .await
        .expect("insert collection item for legacy model 2");

        // Both purchases in Q2/2025, same currency, distinct legacy category strings.
        sqlx::query(
            "INSERT INTO purchase_infos (
                id, collection_item_id, purchase_type, purchase_date, purchased_price_amount, purchased_price_currency
             ) VALUES (?1, ?2, 'PURCHASED', ?3, ?4, ?5)",
        )
        .bind("trn:purchase:legacy-11111111-1111-1111-1111-111111111111")
        .bind("trn:collection-item:legacy-11111111-1111-1111-1111-111111111111")
        .bind("2025-04-12")
        .bind(321_i64)
        .bind("EUR")
        .execute(&mut *conn)
        .await
        .expect("insert purchase for legacy category LEGACY_LOCO");

        sqlx::query(
            "INSERT INTO purchase_infos (
                id, collection_item_id, purchase_type, purchase_date, purchased_price_amount, purchased_price_currency
             ) VALUES (?1, ?2, 'PURCHASED', ?3, ?4, ?5)",
        )
        .bind("trn:purchase:legacy-22222222-2222-2222-2222-222222222222")
        .bind("trn:collection-item:legacy-22222222-2222-2222-2222-222222222222")
        .bind("2025-05-12")
        .bind(654_i64)
        .bind("EUR")
        .execute(&mut *conn)
        .await
        .expect("insert purchase for legacy category legacy_loco");

        let quarterly = get_quarterly_spending_by_category(&mut conn, 2025, "EUR")
            .await
            .expect("quarterly query should succeed");

        // Query should preserve unexpected categories as-is and aggregate per distinct value.
        assert!(quarterly.contains(&(2, "LEGACY_LOCO".to_string(), 321_i64)));
        assert!(quarterly.contains(&(2, "legacy_loco".to_string(), 654_i64)));
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_collection.sql")
    )]
    async fn get_quarterly_spending_orders_legacy_and_normal_categories_in_same_quarter(
        pool: sqlx::SqlitePool,
    ) {
        let mut conn = pool.acquire().await.expect("acquire connection");

        // Written before the database limited the categories
        sqlx::query("PRAGMA ignore_check_constraints = ON")
            .execute(&mut *conn)
            .await
            .expect("allow unknown values");

        // Legacy category model.
        sqlx::query(
            "INSERT INTO railway_models (
                id, manufacturer_id, product_code, power_method, scale, epoch, category, availability_status
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        )
        .bind("trn:railway-model:acme:legacy-mixed")
        .bind("trn:manufacturer:acme")
        .bind("LEG-MIX")
        .bind("DC")
        .bind("H0")
        .bind("IV")
        .bind("LEGACY_MIXED")
        .bind("AVAILABLE")
        .execute(&mut *conn)
        .await
        .expect("insert legacy mixed model");

        // Three items in the same quarter/currency across legacy + normal categories.
        sqlx::query(
            "INSERT INTO collection_items (id, collection_id, railway_model_id, added_date)
             VALUES (?1, ?2, ?3, ?4)",
        )
        .bind("trn:collection-item:mix-11111111-1111-1111-1111-111111111111")
        .bind("trn:collection:1")
        .bind("trn:railway-model:acme:legacy-mixed")
        .bind("2025-04-01")
        .execute(&mut *conn)
        .await
        .expect("insert legacy collection item");

        sqlx::query(
            "INSERT INTO collection_items (id, collection_id, railway_model_id, added_date)
             VALUES (?1, ?2, ?3, ?4)",
        )
        .bind("trn:collection-item:mix-22222222-2222-2222-2222-222222222222")
        .bind("trn:collection:1")
        .bind("trn:railway-model:acme:60100") // LOCOMOTIVES
        .bind("2025-04-01")
        .execute(&mut *conn)
        .await
        .expect("insert locomotives collection item");

        sqlx::query(
            "INSERT INTO collection_items (id, collection_id, railway_model_id, added_date)
             VALUES (?1, ?2, ?3, ?4)",
        )
        .bind("trn:collection-item:mix-33333333-3333-3333-3333-333333333333")
        .bind("trn:collection:1")
        .bind("trn:railway-model:rivarossi:hr4315") // PASSENGER_CARS
        .bind("2025-04-01")
        .execute(&mut *conn)
        .await
        .expect("insert passenger cars collection item");

        // All in Q2/2025 and EUR.
        sqlx::query(
            "INSERT INTO purchase_infos (
                id, collection_item_id, purchase_type, purchase_date, purchased_price_amount, purchased_price_currency
             ) VALUES (?1, ?2, 'PURCHASED', ?3, ?4, ?5)",
        )
        .bind("trn:purchase:mix-11111111-1111-1111-1111-111111111111")
        .bind("trn:collection-item:mix-11111111-1111-1111-1111-111111111111")
        .bind("2025-04-10")
        .bind(111_i64)
        .bind("EUR")
        .execute(&mut *conn)
        .await
        .expect("insert legacy purchase");

        sqlx::query(
            "INSERT INTO purchase_infos (
                id, collection_item_id, purchase_type, purchase_date, purchased_price_amount, purchased_price_currency
             ) VALUES (?1, ?2, 'PURCHASED', ?3, ?4, ?5)",
        )
        .bind("trn:purchase:mix-22222222-2222-2222-2222-222222222222")
        .bind("trn:collection-item:mix-22222222-2222-2222-2222-222222222222")
        .bind("2025-05-10")
        .bind(222_i64)
        .bind("EUR")
        .execute(&mut *conn)
        .await
        .expect("insert locomotives purchase");

        sqlx::query(
            "INSERT INTO purchase_infos (
                id, collection_item_id, purchase_type, purchase_date, purchased_price_amount, purchased_price_currency
             ) VALUES (?1, ?2, 'PURCHASED', ?3, ?4, ?5)",
        )
        .bind("trn:purchase:mix-33333333-3333-3333-3333-333333333333")
        .bind("trn:collection-item:mix-33333333-3333-3333-3333-333333333333")
        .bind("2025-06-10")
        .bind(333_i64)
        .bind("EUR")
        .execute(&mut *conn)
        .await
        .expect("insert passenger cars purchase");

        let quarterly = get_quarterly_spending_by_category(&mut conn, 2025, "EUR")
            .await
            .expect("quarterly query should succeed");

        let quarter_two_rows: Vec<(i32, String, i64)> = quarterly
            .into_iter()
            .filter(|(quarter, _, _)| *quarter == 2)
            .collect();

        // ORDER BY clause is quarter ASC, category ASC.
        assert_eq!(
            quarter_two_rows,
            vec![
                (2, "LEGACY_MIXED".to_string(), 111_i64),
                (2, "LOCOMOTIVES".to_string(), 222_i64),
                (2, "PASSENGER_CARS".to_string(), 333_i64),
            ]
        );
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
    async fn spending_adds_tracks_and_scenery_to_the_models(pool: sqlx::SqlitePool) {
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
        assert_eq!(
            get_quarterly_spending_by_category(&mut conn, 2025, "EUR")
                .await
                .expect("query should succeed"),
            vec![
                (4, "ACCESSORIES".to_string(), 1_350),
                (4, "LOCOMOTIVES".to_string(), 17_500),
            ]
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn accessories_count_in_the_month_they_were_bought(pool: sqlx::SqlitePool) {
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
    async fn decoders_cost_their_unit_price_for_each_unit(pool: sqlx::SqlitePool) {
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
        assert_eq!(
            get_quarterly_spending_by_category(&mut conn, 2025, "EUR")
                .await
                .expect("query should succeed"),
            vec![
                (1, "DECODERS".to_string(), 7_500),
                (2, "DECODERS".to_string(), 3_000),
            ]
        );
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_collection.sql")
    )]
    async fn spare_parts_and_publications_stay_apart(pool: sqlx::SqlitePool) {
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
        assert_eq!(
            get_quarterly_spending_by_category(&mut conn, 2025, "EUR")
                .await
                .expect("query should succeed"),
            vec![
                (4, "ACCESSORIES".to_string(), 900),
                (4, "LOCOMOTIVES".to_string(), 17_500),
                (4, "PUBLICATIONS".to_string(), 700),
                (4, "SPARE_PARTS".to_string(), 1_600),
            ]
        );
    }
}
