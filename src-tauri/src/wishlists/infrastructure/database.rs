use crate::core::domain::Language;
use crate::core::domain::MonetaryAmount;
use crate::wishlists::domain::tracked_price::TrackedPrice;
use crate::wishlists::domain::tracked_price_id::TrackedPriceId;
use crate::wishlists::domain::wishlist_id::WishlistId;
use crate::wishlists::domain::wishlist_item_id::WishlistItemId;
use crate::wishlists::domain::wishlist_railway_model::WishlistRailwayModel;
use crate::wishlists::infrastructure::entities::{
    TrackedPriceRow, WishlistItemRow, WishlistPreviewAggregateRow, WishlistRow,
};

pub async fn find_wishlist_by_id(
    executor: &mut sqlx::SqliteConnection,
    id: &WishlistId,
) -> Result<Option<WishlistRow>, sqlx::Error> {
    let sql = r#"
            SELECT id, name, notes, is_default, version, created_at, updated_at
            FROM wishlists
            WHERE id = ?
        "#;

    let id_str = id.to_string();
    let res = sqlx::query_as::<_, WishlistRow>(sql)
        .bind(&id_str)
        .fetch_optional(executor)
        .await?;

    Ok(res)
}

/// The models of the items of a wishlist, each one once, described in `lang` when possible.
pub async fn find_railway_models_by_wishlist_id(
    executor: &mut sqlx::SqliteConnection,
    wishlist_id: &WishlistId,
    lang: Language,
) -> Result<Vec<WishlistRailwayModel>, sqlx::Error> {
    let sql = r#"
            SELECT
                rm.id AS railway_model_id,
                m.name AS manufacturer,
                rm.product_code,
                COALESCE(t.description, '') AS description,
                rm.scale,
                rm.epoch,
                rm.category,
                rm.power_method
            FROM railway_models AS rm
            JOIN manufacturers AS m ON m.id = rm.manufacturer_id
            LEFT JOIN railway_model_translations AS t
                ON t.railway_model_id = rm.id AND t.language_code = (
                    SELECT language_code FROM railway_model_translations
                    WHERE railway_model_id = rm.id AND TRIM(COALESCE(description, '')) <> ''
                    ORDER BY language_code <> ?2, language_code <> 'en', language_code
                    LIMIT 1
                )
            WHERE rm.id IN (SELECT railway_model_id FROM wishlist_items WHERE wishlist_id = ?1)
        "#;

    sqlx::query_as(sql)
        .bind(wishlist_id)
        .bind(lang.to_string())
        .fetch_all(executor)
        .await
}

pub async fn find_wishlist_items_by_id(
    executor: &mut sqlx::SqliteConnection,
    wishlist_id: &WishlistId,
) -> Result<Vec<WishlistItemRow>, sqlx::Error> {
    let sql = r#"
            SELECT
                id,
                wishlist_id,
                railway_model_id,
                priority,
                status,
                desired_price_amount,
                desired_price_currency,
                added_date,
                removed_date,
                notes,
                purchased_at,
                purchased_price_amount,
                purchased_price_currency
            FROM wishlist_items
            WHERE wishlist_id = ?
            ORDER BY added_date ASC
        "#;

    let id_str = wishlist_id.to_string();
    let rows = sqlx::query_as::<_, WishlistItemRow>(sql)
        .bind(&id_str)
        .fetch_all(executor)
        .await?;

    Ok(rows)
}

/// The prices tracked on every item of a wishlist, the most recent first.
pub async fn find_tracked_prices_by_wishlist_id(
    executor: &mut sqlx::SqliteConnection,
    wishlist_id: &WishlistId,
) -> Result<Vec<TrackedPriceRow>, sqlx::Error> {
    sqlx::query_as::<_, TrackedPriceRow>(
        r#"
        SELECT p.id, p.wishlist_item_id, p.seller_id, p.price_amount, p.price_currency, p.observed_on
        FROM wishlist_item_prices p
        JOIN wishlist_items i ON i.id = p.wishlist_item_id
        WHERE i.wishlist_id = ?
        ORDER BY p.observed_on DESC, p.rowid DESC
        "#,
    )
    .bind(wishlist_id.to_string())
    .fetch_all(executor)
    .await
}

pub async fn insert_tracked_price(
    executor: &mut sqlx::SqliteConnection,
    item_id: &WishlistItemId,
    tracked_price: &TrackedPrice,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        INSERT INTO wishlist_item_prices
            (id, wishlist_item_id, seller_id, price_amount, price_currency, observed_on)
        VALUES (?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(tracked_price.id.to_string())
    .bind(item_id.to_string())
    .bind(tracked_price.seller_id.to_string())
    .bind(tracked_price.price.amount)
    .bind(tracked_price.price.currency.to_code())
    .bind(tracked_price.observed_on)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn delete_tracked_price(
    executor: &mut sqlx::SqliteConnection,
    item_id: &WishlistItemId,
    price_id: &TrackedPriceId,
) -> Result<u64, sqlx::Error> {
    let res = sqlx::query("DELETE FROM wishlist_item_prices WHERE id = ? AND wishlist_item_id = ?")
        .bind(price_id.to_string())
        .bind(item_id.to_string())
        .execute(executor)
        .await?;
    Ok(res.rows_affected())
}

pub async fn find_wishlist_previews(
    executor: &mut sqlx::SqliteConnection,
) -> Result<Vec<WishlistPreviewAggregateRow>, sqlx::Error> {
    let sql = r#"
        SELECT
            w.id as wishlist_id,
            w.name,
            w.notes,
            w.is_default,
            w.updated_at,
            COALESCE(item_counts.item_count, 0) as item_count,
            COALESCE(item_counts.open_item_count, 0) as open_item_count,
            totals.totals_by_currency
        FROM wishlists w
        LEFT JOIN (
            SELECT
                wishlist_id,
                COUNT(*) as item_count,
                COUNT(*) FILTER (WHERE status IN ('WANTED', 'ON_ORDER')) as open_item_count
            FROM wishlist_items
            GROUP BY wishlist_id
        ) item_counts ON item_counts.wishlist_id = w.id
        LEFT JOIN (
            SELECT
                aggregated.wishlist_id,
                GROUP_CONCAT(
                    aggregated.currency || ':' || aggregated.total_amount,
                    '|'
                ) as totals_by_currency
            FROM (
                SELECT
                    wishlist_id,
                    desired_price_currency as currency,
                    SUM(desired_price_amount) as total_amount
                FROM wishlist_items
                WHERE desired_price_currency IS NOT NULL
                  AND desired_price_amount IS NOT NULL
                GROUP BY wishlist_id, desired_price_currency
            ) aggregated
            GROUP BY aggregated.wishlist_id
        ) totals ON totals.wishlist_id = w.id
        ORDER BY w.updated_at DESC
    "#;

    let rows = sqlx::query_as::<_, WishlistPreviewAggregateRow>(sql)
        .fetch_all(executor)
        .await?;

    Ok(rows)
}

pub async fn wishlist_exists(
    executor: &mut sqlx::SqliteConnection,
    id: &WishlistId,
) -> Result<bool, sqlx::Error> {
    let sql = r#"
        SELECT 1
        FROM wishlists
        WHERE id = ?
        LIMIT 1
    "#;

    let exists = sqlx::query_scalar::<_, i64>(sql)
        .bind(id.to_string())
        .fetch_optional(executor)
        .await?
        .is_some();

    Ok(exists)
}

pub async fn insert_wishlist(
    executor: &mut sqlx::SqliteConnection,
    row: WishlistRow,
) -> Result<(), sqlx::Error> {
    let sql = r#"
        INSERT INTO wishlists (id, name, notes, is_default, version, created_at, updated_at)
        VALUES (?, ?, ?, ?, ?, ?, ?)
    "#;

    sqlx::query(sql)
        .bind(row.id)
        .bind(row.name)
        .bind(row.notes)
        .bind(row.is_default)
        .bind(row.version)
        .bind(row.created_at)
        .bind(row.updated_at)
        .execute(executor)
        .await?;

    Ok(())
}

pub async fn update_wishlist_name(
    executor: &mut sqlx::SqliteConnection,
    id: &WishlistId,
    name: &str,
) -> Result<u64, sqlx::Error> {
    let sql = r#"
        UPDATE wishlists
        SET name = ?, updated_at = CURRENT_TIMESTAMP
        WHERE id = ?
    "#;

    let res = sqlx::query(sql)
        .bind(name)
        .bind(id.to_string())
        .execute(executor)
        .await?;

    Ok(res.rows_affected())
}

pub async fn update_wishlist_details(
    executor: &mut sqlx::SqliteConnection,
    id: &WishlistId,
    name: &str,
    notes: Option<&str>,
) -> Result<u64, sqlx::Error> {
    let sql = r#"
        UPDATE wishlists
        SET name = ?, notes = ?, updated_at = CURRENT_TIMESTAMP
        WHERE id = ?
    "#;

    let res = sqlx::query(sql)
        .bind(name)
        .bind(notes)
        .bind(id.to_string())
        .execute(executor)
        .await?;

    Ok(res.rows_affected())
}

pub async fn delete_wishlist(
    executor: &mut sqlx::SqliteConnection,
    id: &WishlistId,
) -> Result<u64, sqlx::Error> {
    let sql = r#"
        DELETE FROM wishlists
        WHERE id = ?
    "#;

    let res = sqlx::query(sql)
        .bind(id.to_string())
        .execute(executor)
        .await?;

    Ok(res.rows_affected())
}

pub async fn set_default_wishlist(
    executor: &mut sqlx::SqliteConnection,
    id: &WishlistId,
) -> Result<u64, sqlx::Error> {
    let target_exists =
        sqlx::query_scalar::<_, i64>("SELECT EXISTS(SELECT 1 FROM wishlists WHERE id = ?)")
            .bind(id.to_string())
            .fetch_one(&mut *executor)
            .await?;

    if target_exists == 0 {
        return Ok(0);
    }

    // Clear existing defaults, then set the target as default within the same transaction.
    sqlx::query("UPDATE wishlists SET is_default = 0")
        .execute(&mut *executor)
        .await?;

    let result = sqlx::query(
        "UPDATE wishlists SET is_default = 1, updated_at = CURRENT_TIMESTAMP WHERE id = ?",
    )
    .bind(id.to_string())
    .execute(executor)
    .await?;

    Ok(result.rows_affected())
}

pub async fn unset_default_wishlist(
    executor: &mut sqlx::SqliteConnection,
    id: &WishlistId,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query(
        "UPDATE wishlists SET is_default = 0, updated_at = CURRENT_TIMESTAMP WHERE id = ?",
    )
    .bind(id.to_string())
    .execute(executor)
    .await?;
    Ok(result.rows_affected())
}

/// Touch the `updated_at` timestamp of a wishlist, recording that it was modified now.
pub async fn touch_wishlist_updated_at(
    executor: &mut sqlx::SqliteConnection,
    wishlist_id: &WishlistId,
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE wishlists SET updated_at = CURRENT_TIMESTAMP WHERE id = ?")
        .bind(wishlist_id.to_string())
        .execute(executor)
        .await?;
    Ok(())
}

/// Touch the `updated_at` timestamp of the wishlist that owns the given item.
///
/// Useful when only the item id is known (e.g. before a delete or move where
/// the parent wishlist id is not passed in).
pub async fn touch_wishlist_updated_at_for_item(
    executor: &mut sqlx::SqliteConnection,
    item_id: &WishlistItemId,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE wishlists SET updated_at = CURRENT_TIMESTAMP \
         WHERE id = (SELECT wishlist_id FROM wishlist_items WHERE id = ?)",
    )
    .bind(item_id.to_string())
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn insert_wishlist_item(
    executor: &mut sqlx::SqliteConnection,
    row: WishlistItemRow,
) -> Result<(), sqlx::Error> {
    let sql = r#"
        INSERT INTO wishlist_items (
            id,
            wishlist_id,
            railway_model_id,
            priority,
            status,
            desired_price_amount,
            desired_price_currency,
            added_date,
            removed_date,
            notes,
            purchased_at,
            purchased_price_amount,
            purchased_price_currency
        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
    "#;

    sqlx::query(sql)
        .bind(row.id)
        .bind(row.wishlist_id)
        .bind(row.railway_model_id)
        .bind(row.priority)
        .bind(row.status)
        .bind(row.desired_price_amount)
        .bind(row.desired_price_currency)
        .bind(row.added_date)
        .bind(row.removed_date)
        .bind(row.notes)
        .bind(row.purchased_at)
        .bind(row.purchased_price_amount)
        .bind(row.purchased_price_currency)
        .execute(executor)
        .await?;

    Ok(())
}

pub async fn delete_wishlist_item(
    executor: &mut sqlx::SqliteConnection,
    id: &crate::wishlists::domain::wishlist_item_id::WishlistItemId,
) -> Result<u64, sqlx::Error> {
    let sql = "DELETE FROM wishlist_items WHERE id = ?";

    let res = sqlx::query(sql)
        .bind(id.to_string())
        .execute(executor)
        .await?;

    Ok(res.rows_affected())
}

pub async fn mark_item_purchased(
    executor: &mut sqlx::SqliteConnection,
    item_id: &WishlistItemId,
    purchased_price: &MonetaryAmount,
) -> Result<u64, sqlx::Error> {
    let sql = r#"
        UPDATE wishlist_items
        SET status = 'PURCHASED',
            purchased_price_amount = ?,
            purchased_price_currency = ?
        WHERE id = ?
    "#;

    // Zero means that the price is not known
    let price = Some(purchased_price).filter(|price| price.amount != 0);
    let res = sqlx::query(sql)
        .bind(price.map(|price| price.amount))
        .bind(price.map(|price| price.currency.to_code()))
        .bind(item_id.to_string())
        .execute(executor)
        .await?;

    Ok(res.rows_affected())
}

/// Update editable fields on a wishlist item using a targeted SQL UPDATE.
///
/// Only the fields for which non-`None` values are provided will change;
/// Encodes the desired-price update intent for [`update_wishlist_item_fields`].
///
/// - `mode = 0` — leave columns unchanged
/// - `mode = 1` — clear both to `NULL`
/// - `mode = 2` — set to `amount` / `currency`
pub struct PriceUpdate {
    pub mode: i64,
    pub amount: Option<i64>,
    pub currency: Option<String>,
}

/// other columns are left intact via `CASE WHEN … ELSE col END` guards.
pub async fn update_wishlist_item_fields(
    executor: &mut sqlx::SqliteConnection,
    item_id: &WishlistItemId,
    priority: Option<String>,
    status: Option<String>,
    price: PriceUpdate,
    added_date: Option<chrono::NaiveDate>,
    notes: Option<Option<String>>,
) -> Result<u64, sqlx::Error> {
    let sql = r#"
        UPDATE wishlist_items
        SET
            priority             = CASE WHEN ? IS NOT NULL THEN ? ELSE priority END,
            status               = CASE WHEN ? IS NOT NULL THEN ? ELSE status END,
            desired_price_amount = CASE ? WHEN 0 THEN desired_price_amount WHEN 1 THEN NULL ELSE ? END,
            desired_price_currency = CASE ? WHEN 0 THEN desired_price_currency WHEN 1 THEN NULL ELSE ? END,
            added_date           = CASE WHEN ? IS NOT NULL THEN ? ELSE added_date END,
            notes                = CASE WHEN ? THEN ? ELSE notes END
        WHERE id = ?
    "#;

    let res = sqlx::query(sql)
        .bind(priority.clone())
        .bind(priority)
        .bind(status.clone())
        .bind(status)
        .bind(price.mode)
        .bind(price.amount)
        .bind(price.mode)
        .bind(price.currency)
        .bind(added_date)
        .bind(added_date)
        .bind(notes.is_some())
        .bind(notes.flatten())
        .bind(item_id.to_string())
        .execute(executor)
        .await?;

    Ok(res.rows_affected())
}

pub async fn move_wishlist_item(
    executor: &mut sqlx::SqliteConnection,
    id: &WishlistItemId,
    destination: &WishlistId,
) -> Result<u64, sqlx::Error> {
    let sql = r#"
        UPDATE wishlist_items
        SET wishlist_id = ?
        WHERE id = ?
    "#;

    let res = sqlx::query(sql)
        .bind(destination.to_string())
        .bind(id.to_string())
        .execute(executor)
        .await?;

    Ok(res.rows_affected())
}

pub async fn move_wishlist_item_with_source(
    executor: &mut sqlx::SqliteConnection,
    id: &WishlistItemId,
    destination: &WishlistId,
) -> Result<Option<String>, sqlx::Error> {
    let source_sql = "SELECT wishlist_id FROM wishlist_items WHERE id = ?";

    let source = sqlx::query_scalar::<_, String>(source_sql)
        .bind(id.to_string())
        .fetch_optional(&mut *executor)
        .await?;

    let Some(source_wishlist_id) = source else {
        return Ok(None);
    };

    let affected = move_wishlist_item(executor, id, destination).await?;
    if affected == 0 {
        return Ok(None);
    }

    Ok(Some(source_wishlist_id))
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;
    use sqlx::SqlitePool;

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_no_wishlist_previews(conn: SqlitePool) -> Result<(), sqlx::Error> {
        let mut conn = conn.acquire().await?;

        let id = WishlistId::default();
        let wishlist_row = WishlistRow {
            id: id.to_string(),
            name: "Test Wishlist".to_string(),
            notes: Some("Some notes".to_string()),
            is_default: 1,
            version: 0,
            created_at: chrono::Utc::now().naive_utc(),
            updated_at: chrono::Utc::now().naive_utc(),
        };

        let insert_res = insert_wishlist(&mut conn, wishlist_row.clone()).await;
        assert!(insert_res.is_ok());

        let query_res = find_wishlist_by_id(&mut conn, &id).await?;
        assert!(query_res.is_some());

        let fetched = query_res.unwrap();
        assert_eq!(fetched, wishlist_row);

        Ok(())
    }
}
