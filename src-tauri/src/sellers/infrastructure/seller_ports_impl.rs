use crate::core::domain::domain_error::{DomainError, RefusalReason};
use crate::core::infrastructure::usage_queries::canonical_party_usage_count;
use crate::sellers::application::ports::{SellerDeletionPort, SellerMergePort};
use crate::sellers::domain::seller_id::SellerId;

/// SQLite-backed implementation of the `SellerDeletionPort`.
///
/// Validates seller deletability by checking:
/// 1. The seller exists in the database
/// 2. The seller is not system-seeded (protected)
/// 3. The seller has no active references in the system
pub struct SqliteSellerDeletionPort<'conn> {
    executor: &'conn mut sqlx::SqliteConnection,
}

impl<'conn> SqliteSellerDeletionPort<'conn> {
    /// Constructs a new instance with the given database connection.
    ///
    /// # Arguments
    ///
    /// * `executor` - A mutable reference to a SQLite connection
    pub fn new(executor: &'conn mut sqlx::SqliteConnection) -> Self {
        Self { executor }
    }
}

#[async_trait::async_trait]
impl<'conn> SellerDeletionPort for SqliteSellerDeletionPort<'conn> {
    async fn ensure_seller_deletable(&mut self, id: &SellerId) -> Result<(), DomainError> {
        let is_seeded = sqlx::query_scalar::<_, i64>(
            r#"SELECT is_system_seeded FROM sellers WHERE id = ?1 LIMIT 1"#,
        )
        .bind(id.as_ref())
        .fetch_optional(&mut *self.executor)
        .await
        .map_err(|e| DomainError::infrastructure(e.to_string()))?
        .ok_or_else(|| DomainError::NotFound {
            id: crate::core::domain::ErrorId::generate(),
            resource: "Seller".to_string(),
            identifier: id.to_string(),
        })?;

        if is_seeded != 0 {
            return Err(DomainError::business_rule(
                RefusalReason::Protected,
                "Protected entity cannot be deleted".to_string(),
            ));
        }

        let usage_count = canonical_party_usage_count(&mut *self.executor, id.as_ref())
            .await
            .map_err(|e| DomainError::infrastructure(e.to_string()))?;

        if usage_count > 0 {
            return Err(DomainError::business_rule(
                RefusalReason::InUse,
                format!("Entity is still in use ({usage_count})"),
            ));
        }

        Ok(())
    }
}

/// SQLite-backed implementation of the `SellerMergePort`.
///
/// Performs the complete merge operation:
/// 1. Validates both sellers exist and are not protected
/// 2. Relinks the seller and buyer references of every purchase and tracked price
/// 3. Deletes the source seller
pub struct SqliteSellerMergePort<'conn> {
    executor: &'conn mut sqlx::SqliteConnection,
}

impl<'conn> SqliteSellerMergePort<'conn> {
    /// Constructs a new instance with the given database connection.
    ///
    /// # Arguments
    ///
    /// * `executor` - A mutable reference to a SQLite connection
    pub fn new(executor: &'conn mut sqlx::SqliteConnection) -> Self {
        Self { executor }
    }
}

#[async_trait::async_trait]
impl<'conn> SellerMergePort for SqliteSellerMergePort<'conn> {
    async fn merge_sellers(
        &mut self,
        source_id: &SellerId,
        target_id: &SellerId,
    ) -> Result<i64, DomainError> {
        if source_id == target_id {
            return Err(DomainError::business_rule(
                RefusalReason::Other,
                "Source and target must be different".to_string(),
            ));
        }

        let source_seeded = sqlx::query_scalar::<_, i64>(
            r#"SELECT is_system_seeded FROM sellers WHERE id = ?1 LIMIT 1"#,
        )
        .bind(source_id.as_ref())
        .fetch_optional(&mut *self.executor)
        .await
        .map_err(|e| DomainError::infrastructure(e.to_string()))?
        .ok_or_else(|| DomainError::NotFound {
            id: crate::core::domain::ErrorId::generate(),
            resource: "Seller".to_string(),
            identifier: source_id.to_string(),
        })?;

        let target_seeded = sqlx::query_scalar::<_, i64>(
            r#"SELECT is_system_seeded FROM sellers WHERE id = ?1 LIMIT 1"#,
        )
        .bind(target_id.as_ref())
        .fetch_optional(&mut *self.executor)
        .await
        .map_err(|e| DomainError::infrastructure(e.to_string()))?
        .ok_or_else(|| DomainError::NotFound {
            id: crate::core::domain::ErrorId::generate(),
            resource: "Seller".to_string(),
            identifier: target_id.to_string(),
        })?;

        if source_seeded != 0 || target_seeded != 0 {
            return Err(DomainError::business_rule(
                RefusalReason::Protected,
                "Protected entities cannot be merged".to_string(),
            ));
        }

        let seller_relinked = sqlx::query(
            r#"
            UPDATE purchase_infos
            SET seller_id = ?2
            WHERE seller_id = ?1
            "#,
        )
        .bind(source_id.as_ref())
        .bind(target_id.as_ref())
        .execute(&mut *self.executor)
        .await
        .map_err(|e| DomainError::infrastructure(e.to_string()))?
        .rows_affected() as i64;

        let buyer_relinked = sqlx::query(
            r#"
            UPDATE purchase_infos
            SET buyer_id = ?2
            WHERE buyer_id = ?1
            "#,
        )
        .bind(source_id.as_ref())
        .bind(target_id.as_ref())
        .execute(&mut *self.executor)
        .await
        .map_err(|e| DomainError::infrastructure(e.to_string()))?
        .rows_affected() as i64;

        let track_purchases_relinked =
            sqlx::query("UPDATE track_purchases SET seller_id = ?2 WHERE seller_id = ?1")
                .bind(source_id.as_ref())
                .bind(target_id.as_ref())
                .execute(&mut *self.executor)
                .await
                .map_err(|e| DomainError::infrastructure(e.to_string()))?
                .rows_affected() as i64;

        let scenery_purchases_relinked =
            sqlx::query("UPDATE scenery_purchases SET seller_id = ?2 WHERE seller_id = ?1")
                .bind(source_id.as_ref())
                .bind(target_id.as_ref())
                .execute(&mut *self.executor)
                .await
                .map_err(|e| DomainError::infrastructure(e.to_string()))?
                .rows_affected() as i64;

        let tracked_prices_relinked =
            sqlx::query("UPDATE wishlist_item_prices SET seller_id = ?2 WHERE seller_id = ?1")
                .bind(source_id.as_ref())
                .bind(target_id.as_ref())
                .execute(&mut *self.executor)
                .await
                .map_err(|e| DomainError::infrastructure(e.to_string()))?
                .rows_affected() as i64;

        let decoder_purchases_relinked =
            sqlx::query("UPDATE decoder_purchases SET seller_id = ?2 WHERE seller_id = ?1")
                .bind(source_id.as_ref())
                .bind(target_id.as_ref())
                .execute(&mut *self.executor)
                .await
                .map_err(|e| DomainError::infrastructure(e.to_string()))?
                .rows_affected() as i64;

        let spare_purchases_relinked =
            sqlx::query("UPDATE spare_purchases SET seller_id = ?2 WHERE seller_id = ?1")
                .bind(source_id.as_ref())
                .bind(target_id.as_ref())
                .execute(&mut *self.executor)
                .await
                .map_err(|e| DomainError::infrastructure(e.to_string()))?
                .rows_affected() as i64;

        let publication_purchases_relinked =
            sqlx::query("UPDATE publication_purchases SET seller_id = ?2 WHERE seller_id = ?1")
                .bind(source_id.as_ref())
                .bind(target_id.as_ref())
                .execute(&mut *self.executor)
                .await
                .map_err(|e| DomainError::infrastructure(e.to_string()))?
                .rows_affected() as i64;

        // What was decided for the target stays, and otherwise that of the source goes on
        sqlx::query(
            "UPDATE sellers \
             SET is_favourite = (SELECT is_favourite FROM sellers WHERE id = ?1) \
             WHERE id = ?2 AND is_favourite IS NULL",
        )
        .bind(source_id.as_ref())
        .bind(target_id.as_ref())
        .execute(&mut *self.executor)
        .await
        .map_err(|e| DomainError::infrastructure(e.to_string()))?;

        let deleted = sqlx::query(
            r#"
            DELETE FROM sellers
            WHERE id = ?1
            "#,
        )
        .bind(source_id.as_ref())
        .execute(&mut *self.executor)
        .await
        .map_err(|e| DomainError::infrastructure(e.to_string()))?
        .rows_affected();

        if deleted == 0 {
            return Err(DomainError::NotFound {
                id: crate::core::domain::ErrorId::generate(),
                resource: "Seller".to_string(),
                identifier: source_id.to_string(),
            });
        }

        Ok(seller_relinked
            + buyer_relinked
            + track_purchases_relinked
            + scenery_purchases_relinked
            + tracked_prices_relinked
            + decoder_purchases_relinked
            + spare_purchases_relinked
            + publication_purchases_relinked)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;
    use sqlx::SqlitePool;

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_seller.sql")
    )]
    async fn it_should_reject_deleting_a_seeded_seller(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("Failed to acquire connection");
        let mut port = SqliteSellerDeletionPort::new(&mut conn);

        // The test_seller.sql fixture includes a system-seeded seller
        let seeded_id = SellerId::try_from("trn:seller:model-train-shop").unwrap();
        let result = port.ensure_seller_deletable(&seeded_id).await;

        assert!(result.is_err());
        assert!(
            result
                .unwrap_err()
                .to_string()
                .contains("Protected entity cannot be deleted")
        );
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_seller.sql")
    )]
    async fn it_should_reject_deleting_a_nonexistent_seller(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("Failed to acquire connection");
        let mut port = SqliteSellerDeletionPort::new(&mut conn);

        let nonexistent_id = SellerId::try_from("trn:seller:nonexistent").unwrap();
        let result = port.ensure_seller_deletable(&nonexistent_id).await;

        assert!(result.is_err());
        assert!(
            result
                .unwrap_err()
                .to_string()
                .contains("Resource not found")
        );
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_seller.sql")
    )]
    async fn it_should_reject_merging_the_same_id(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("Failed to acquire connection");
        let mut port = SqliteSellerMergePort::new(&mut conn);

        let seller_id = SellerId::try_from("trn:seller:model-train-shop").unwrap();
        let result = port.merge_sellers(&seller_id, &seller_id).await;

        assert!(result.is_err());
        assert!(
            result
                .unwrap_err()
                .to_string()
                .contains("Source and target must be different")
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_relink_every_kind_of_purchase_on_merge(pool: SqlitePool) {
        for sql in [
            "INSERT INTO sellers (id, name, type) VALUES \
             ('trn:seller:source', 'Source', 'SHOP'), ('trn:seller:target', 'Target', 'SHOP')",
            "INSERT INTO manufacturers (id, name, status) \
             VALUES ('trn:manufacturer:acme', 'ACME', 'ACTIVE')",
            "INSERT INTO track_products (id, track_id, manufacturer_id, product_code) \
             VALUES ('t1', 'trn:track:acme:1', 'trn:manufacturer:acme', '1')",
            "INSERT INTO track_inventories (id, name) VALUES ('trn:track-inventory:1', 'Main')",
            "INSERT INTO track_purchases \
             (id, inventory_id, track_id, quantity, price_amount, price_currency, seller_id, purchase_date) \
             VALUES ('trn:track-purchase:1', 'trn:track-inventory:1', 'trn:track:acme:1', 1, 100, 'EUR', \
                     'trn:seller:source', '2025-01-01')",
            "INSERT INTO scenery_products (id, manufacturer_id, product_code, scale) \
             VALUES ('trn:scenery:acme:1', 'trn:manufacturer:acme', '1', 'NEUTRAL')",
            "INSERT INTO scenery_inventories (id, name) VALUES ('trn:scenery-inventory:1', 'Main')",
            "INSERT INTO scenery_purchases \
             (id, inventory_id, scenery_id, quantity, price_amount, price_currency, seller_id, purchase_date) \
             VALUES ('trn:scenery-purchase:1', 'trn:scenery-inventory:1', 'trn:scenery:acme:1', 1, 100, \
                     'EUR', 'trn:seller:source', '2025-01-01')",
            "INSERT INTO decoders (id, manufacturer_id, product_code, decoder_type, protocol, decoder_interface) \
             VALUES ('trn:decoder:acme:1', 'trn:manufacturer:acme', '1', 'PLAIN', 'DCC', 'PLUX_22')",
            "INSERT INTO decoder_purchases \
             (id, decoder_id, quantity, unit_price_amount, price_currency, seller_id, purchase_date) \
             VALUES ('trn:decoder-purchase:1', 'trn:decoder:acme:1', 1, 100, 'EUR', 'trn:seller:source', \
                     '2025-01-01')",
            "INSERT INTO spare_products (id, name, manufacturer_id, part_type, package_size) \
             VALUES ('trn:spare-product:1', 'Couplers', 'trn:manufacturer:acme', 'COUPLERS', 50)",
            "INSERT INTO spare_purchases \
             (id, spare_product_id, seller_id, quantity, package_size, unit_price_amount, \
              price_currency, purchase_date) \
             VALUES ('trn:spare-purchase:1', 'trn:spare-product:1', 'trn:seller:source', 1, 50, 800, \
                     'EUR', '2025-01-01')",
            "INSERT INTO publications (id, type, language) VALUES ('trn:publication:1', 'BOOK', 'en')",
            "INSERT INTO publication_purchases \
             (publication_id, price_amount, price_currency, seller_id, purchase_date) \
             VALUES ('trn:publication:1', 100, 'EUR', 'trn:seller:source', '2025-01-01')",
        ] {
            sqlx::query(sql).execute(&pool).await.expect("seed");
        }
        let source = SellerId::try_from("trn:seller:source").unwrap();
        let target = SellerId::try_from("trn:seller:target").unwrap();

        let mut conn = pool.acquire().await.unwrap();
        let in_use = SqliteSellerDeletionPort::new(&mut conn)
            .ensure_seller_deletable(&source)
            .await;
        assert!(matches!(
            in_use,
            Err(DomainError::BusinessRule {
                reason: RefusalReason::InUse,
                ..
            })
        ));

        let relinked = SqliteSellerMergePort::new(&mut conn)
            .merge_sellers(&source, &target)
            .await
            .expect("merge should succeed");
        assert_eq!(relinked, 5);

        for sql in [
            "SELECT seller_id FROM track_purchases",
            "SELECT seller_id FROM scenery_purchases",
            "SELECT seller_id FROM decoder_purchases",
            "SELECT seller_id FROM spare_purchases",
            "SELECT seller_id FROM publication_purchases",
        ] {
            let seller: Option<String> =
                sqlx::query_scalar(sql).fetch_one(&mut *conn).await.unwrap();
            assert_eq!(seller.as_deref(), Some("trn:seller:target"));
        }
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_wishlist.sql")
    )]
    async fn it_should_keep_a_seller_on_tracked_prices_and_follow_a_merge(pool: SqlitePool) {
        for sql in [
            "INSERT INTO sellers (id, name, type) VALUES \
             ('trn:seller:source', 'Source', 'SHOP'), ('trn:seller:target', 'Target', 'SHOP')",
            "INSERT INTO wishlist_item_prices \
             (id, wishlist_item_id, seller_id, price_amount, price_currency, observed_on) \
             SELECT 'p1', id, 'trn:seller:source', 100, 'EUR', '2025-01-01' \
             FROM wishlist_items LIMIT 1",
        ] {
            sqlx::query(sql).execute(&pool).await.expect("seed");
        }
        let source = SellerId::try_from("trn:seller:source").unwrap();
        let target = SellerId::try_from("trn:seller:target").unwrap();

        let mut conn = pool.acquire().await.unwrap();
        let in_use = SqliteSellerDeletionPort::new(&mut conn)
            .ensure_seller_deletable(&source)
            .await;
        assert!(matches!(
            in_use,
            Err(DomainError::BusinessRule {
                reason: RefusalReason::InUse,
                ..
            })
        ));

        let relinked = SqliteSellerMergePort::new(&mut conn)
            .merge_sellers(&source, &target)
            .await
            .expect("merge should succeed");
        assert_eq!(relinked, 1);
        let seller: String = sqlx::query_scalar("SELECT seller_id FROM wishlist_item_prices")
            .fetch_one(&mut *conn)
            .await
            .unwrap();
        assert_eq!(seller, "trn:seller:target");
    }
}
