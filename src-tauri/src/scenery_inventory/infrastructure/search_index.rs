use sqlx::SqliteConnection;

/// Rebuilds the search rows of a product within the caller's transaction.
///
/// To be called whenever its translations change (ADR 0009).
pub async fn rebuild_scenery_search_index(
    executor: &mut SqliteConnection,
    scenery_id: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM scenery_product_search_idx WHERE scenery_id = ?1")
        .bind(scenery_id)
        .execute(&mut *executor)
        .await?;
    sqlx::query(
        "INSERT INTO scenery_product_search_idx (scenery_id, language_code, description, details) \
         SELECT scenery_id, language_code, COALESCE(description, ''), COALESCE(details, '') \
         FROM scenery_product_translations \
         WHERE scenery_id = ?1",
    )
    .bind(scenery_id)
    .execute(executor)
    .await?;
    Ok(())
}
