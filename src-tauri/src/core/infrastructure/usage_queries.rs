/// Shared usage-count helpers for entity-management flows.
/// Counts how many products currently reference a given manufacturer.
pub async fn manufacturer_usage_count(
    executor: &mut sqlx::SqliteConnection,
    manufacturer_id: &str,
) -> sqlx::Result<i64> {
    sqlx::query_scalar::<_, i64>(
        r#"
        SELECT
            (
                SELECT COUNT(*) FROM railway_models WHERE manufacturer_id = ?1
            ) + (
                SELECT COUNT(*) FROM track_products WHERE manufacturer_id = ?1
            ) + (
                SELECT COUNT(*) FROM scenery_products WHERE manufacturer_id = ?1
            ) + (
                SELECT COUNT(*) FROM spare_products WHERE manufacturer_id = ?1
            ) + (
                SELECT COUNT(*) FROM decoders WHERE manufacturer_id = ?1
            ) + (
                SELECT COUNT(*) FROM coupler_types WHERE manufacturer_id = ?1
            )
        "#,
    )
    .bind(manufacturer_id)
    .fetch_one(executor)
    .await
}

/// Counts total canonical party references as seller and buyer in purchase records,
/// and as seller of the prices tracked on wishlist items.
pub async fn canonical_party_usage_count(
    executor: &mut sqlx::SqliteConnection,
    party_id: &str,
) -> sqlx::Result<i64> {
    sqlx::query_scalar::<_, i64>(
        r#"
        SELECT
            (
                SELECT COUNT(*) FROM purchase_infos WHERE seller_id = ?1
            ) + (
                SELECT COUNT(*) FROM purchase_infos WHERE buyer_id = ?1
            ) + (
                SELECT COUNT(*) FROM track_purchases WHERE seller_id = ?1
            ) + (
                SELECT COUNT(*) FROM scenery_purchases WHERE seller_id = ?1
            ) + (
                SELECT COUNT(*) FROM wishlist_item_prices WHERE seller_id = ?1
            ) + (
                SELECT COUNT(*) FROM decoder_purchases WHERE seller_id = ?1
            ) + (
                SELECT COUNT(*) FROM spare_purchases WHERE seller_id = ?1
            ) + (
                SELECT COUNT(*) FROM publication_purchases WHERE seller_id = ?1
            )
        "#,
    )
    .bind(party_id)
    .fetch_one(executor)
    .await
}
