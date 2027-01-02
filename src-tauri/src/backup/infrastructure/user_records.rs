use crate::backup::domain::RecordCounts;
use crate::core::infrastructure::seed_files::SeedFiles;
use crate::core::infrastructure::seeder::seeded_ids;
use sqlx::SqlitePool;

/// Counts the rows of a table that the seed also fills, without the seeded ones.
macro_rules! added_by_the_user {
    ($table:literal) => {
        concat!(
            "SELECT COUNT(*) FROM ",
            $table,
            " WHERE id NOT IN (SELECT id FROM seeded_entries UNION SELECT value FROM json_each(?1))"
        )
    };
}

/// Count the records of the user, without those that come with the app.
pub(super) async fn count_user_records(pool: &SqlitePool) -> anyhow::Result<RecordCounts> {
    // `seeded_entries` also has the records of older versions, but not those of every table
    let seeded = serde_json::to_string(&seeded_ids(&SeedFiles::embedded())?)?;
    let count = |query: &'static str| sqlx::query_scalar::<_, u32>(query).fetch_one(pool);
    let count_added = |query: &'static str| {
        sqlx::query_scalar::<_, u32>(query)
            .bind(&seeded)
            .fetch_one(pool)
    };
    Ok(RecordCounts {
        manufacturers: count_added(added_by_the_user!("manufacturers")).await?,
        railway_companies: count_added(added_by_the_user!("railway_companies")).await?,
        railway_models: count("SELECT COUNT(*) FROM railway_models").await?,
        collection_items: count("SELECT COUNT(*) FROM collection_items").await?,
        owned_rolling_stocks: count("SELECT COUNT(*) FROM owned_rolling_stocks").await?,
        sellers: count_added(added_by_the_user!("sellers")).await?,
        maintenance_cards: count("SELECT COUNT(*) FROM maintenance_cards").await?,
        track_products: count_added(added_by_the_user!("track_products")).await?,
        track_inventories: count("SELECT COUNT(*) FROM track_inventories").await?,
        scenery_products: count("SELECT COUNT(*) FROM scenery_products").await?,
        scenery_inventories: count("SELECT COUNT(*) FROM scenery_inventories").await?,
        inventory_items: count(
            "SELECT (SELECT COUNT(*) FROM track_inventory_items) \
                  + (SELECT COUNT(*) FROM scenery_inventory_items)",
        )
        .await?,
        inventory_purchases: count(
            "SELECT (SELECT COUNT(*) FROM track_purchases) \
                  + (SELECT COUNT(*) FROM scenery_purchases)",
        )
        .await?,
        spare_products: count("SELECT COUNT(*) FROM spare_products").await?,
        publications: count("SELECT COUNT(*) FROM publications").await?,
        prototypes: count_added(added_by_the_user!("prototypes")).await?,
        liveries: count_added(added_by_the_user!("liveries")).await?,
        formation_categories: count_added(added_by_the_user!("formation_categories")).await?,
        train_formations: count("SELECT COUNT(*) FROM train_formations").await?,
        wishlists: count("SELECT COUNT(*) FROM wishlists").await?,
        wishlist_items: count("SELECT COUNT(*) FROM wishlist_items").await?,
        decoders: count_added(added_by_the_user!("decoders")).await?,
        decoder_purchases: count("SELECT COUNT(*) FROM decoder_purchases").await?,
        digital_rolling_stocks: count(
            "SELECT COUNT(*) FROM owned_rolling_stocks WHERE dcc_address IS NOT NULL",
        )
        .await?,
        budget: count("SELECT COUNT(*) FROM budget_config").await?,
        extra_budgets: count("SELECT COUNT(*) FROM extra_budgets").await?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::infrastructure::db::Database;
    use pretty_assertions::assert_eq;

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_not_count_the_records_that_come_with_the_app(pool: SqlitePool) {
        Database::run_initial_seed(&pool).await.expect("seed");
        assert_eq!(count_user_records(&pool).await.expect("counts").total(), 0);

        sqlx::query("INSERT INTO sellers (id, name, type) VALUES ('mine', 'My shop', 'SHOP')")
            .execute(&pool)
            .await
            .expect("seller");

        let counts = count_user_records(&pool).await.expect("counts");
        assert_eq!((counts.sellers, counts.total()), (1, 1));
    }
}
