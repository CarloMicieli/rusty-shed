use crate::catalog::domain::railway_model::coupler_repository::{CouplerRepository, CouplerUowExt};
use crate::catalog::domain::railway_model::coupler_type::CouplerType;
use crate::catalog::domain::railway_model::coupler_type_id::CouplerTypeId;
use crate::catalog::domain::railway_model::coupling_socket::CouplingSocket;
use crate::collecting::domain::OwnedRollingStockId;
use crate::core::domain::domain_error::DomainError;
use crate::core::infrastructure::unit_of_work::SqliteUnitOfWork;
use sqlx::SqliteConnection;

/// SQLite-backed implementation of `CouplerRepository`.
pub struct SqliteCouplerRepository<'conn> {
    executor: &'conn mut SqliteConnection,
}

impl<'conn> SqliteCouplerRepository<'conn> {
    pub fn new(executor: &'conn mut SqliteConnection) -> Self {
        Self { executor }
    }
}

#[async_trait::async_trait]
impl CouplerRepository for SqliteCouplerRepository<'_> {
    async fn find_all(
        &mut self,
        socket: Option<CouplingSocket>,
    ) -> Result<Vec<CouplerType>, DomainError> {
        #[derive(sqlx::FromRow)]
        struct Row {
            id: String,
            manufacturer: String,
            name: String,
            compatible_socket: CouplingSocket,
        }

        let rows = match socket {
            Some(s) => {
                let s_str = s.to_string();
                sqlx::query_as::<_, Row>(
                    "SELECT c.id, m.name AS manufacturer, c.name, c.compatible_socket \
                     FROM coupler_types c \
                     JOIN manufacturers m ON m.id = c.manufacturer_id \
                     WHERE c.compatible_socket = ? \
                     ORDER BY m.name, c.name",
                )
                .bind(s_str)
                .fetch_all(&mut *self.executor)
                .await
            }
            None => {
                sqlx::query_as::<_, Row>(
                    "SELECT c.id, m.name AS manufacturer, c.name, c.compatible_socket \
                     FROM coupler_types c \
                     JOIN manufacturers m ON m.id = c.manufacturer_id \
                     ORDER BY m.name, c.name",
                )
                .fetch_all(&mut *self.executor)
                .await
            }
        }
        .map_err(|e| DomainError::infrastructure(e.to_string()))?;

        rows.into_iter()
            .map(|r| {
                CouplerTypeId::try_from(r.id.as_str())
                    .map_err(|e| DomainError::validation(e.to_string()))
                    .map(|id| CouplerType {
                        id,
                        manufacturer: r.manufacturer,
                        name: r.name,
                        compatible_socket: r.compatible_socket,
                    })
            })
            .collect()
    }

    async fn get_current_coupler(
        &mut self,
        owned_rs_id: &OwnedRollingStockId,
    ) -> Result<Option<CouplerTypeId>, DomainError> {
        let row: Option<(Option<String>,)> =
            sqlx::query_as("SELECT current_coupler_id FROM owned_rolling_stocks WHERE id = ?")
                .bind(owned_rs_id.as_ref())
                .fetch_optional(&mut *self.executor)
                .await
                .map_err(|e| DomainError::infrastructure(e.to_string()))?;

        match row {
            None => Err(DomainError::not_found(
                "OwnedRollingStock",
                owned_rs_id.as_ref(),
            )),
            Some((None,)) => Ok(None),
            Some((Some(id),)) => CouplerTypeId::try_from(id.as_str())
                .map(Some)
                .map_err(|e| DomainError::validation(e.to_string())),
        }
    }

    async fn set_current_coupler(
        &mut self,
        owned_rs_id: &OwnedRollingStockId,
        coupler_id: Option<CouplerTypeId>,
    ) -> Result<(), DomainError> {
        let result =
            sqlx::query("UPDATE owned_rolling_stocks SET current_coupler_id = ? WHERE id = ?")
                .bind(coupler_id.as_ref().map(|c| c.as_ref().to_owned()))
                .bind(owned_rs_id.as_ref())
                .execute(&mut *self.executor)
                .await
                .map_err(|e| DomainError::infrastructure(e.to_string()))?;

        if result.rows_affected() == 0 {
            return Err(DomainError::not_found(
                "OwnedRollingStock",
                owned_rs_id.as_ref(),
            ));
        }

        Ok(())
    }
}

impl CouplerUowExt for SqliteUnitOfWork {
    fn coupler_repository(&mut self) -> Box<dyn CouplerRepository + '_> {
        Box::new(SqliteCouplerRepository::new(&mut self.tx))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    const ORS_WITH_COUPLER_ID: &str = "trn:owned-rolling-stock:coupler-test-1";
    const ORS_WITHOUT_COUPLER_ID: &str = "trn:owned-rolling-stock:coupler-test-2";
    const COUPLER_ACME_CLOSE_ID: &str = "trn:coupler:acme:close";
    const COUPLER_ACME_UNIVERSAL_ID: &str = "trn:coupler:acme:universal";
    const COUPLER_ROCO_STANDARD_ID: &str = "trn:coupler:roco:standard";
    const COUPLER_ZETA_HOOK_ID: &str = "trn:coupler:zeta:hook";

    fn owned_rs_id(value: &str) -> OwnedRollingStockId {
        OwnedRollingStockId::try_from(value).expect("owned rolling stock id should be valid")
    }

    fn coupler_type_id(value: &str) -> CouplerTypeId {
        CouplerTypeId::try_from(value).expect("coupler type id should be valid")
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_coupler_repository.sql")
    )]
    async fn it_should_return_all_couplers_sorted(pool: sqlx::SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqliteCouplerRepository::new(&mut conn);

        let result = repository
            .find_all(None)
            .await
            .expect("find_all should succeed");

        let ids = result
            .into_iter()
            .map(|coupler| coupler.id.to_string())
            .collect::<Vec<_>>();
        assert_eq!(
            ids,
            vec![
                COUPLER_ACME_CLOSE_ID.to_string(),
                COUPLER_ACME_UNIVERSAL_ID.to_string(),
                COUPLER_ROCO_STANDARD_ID.to_string(),
                COUPLER_ZETA_HOOK_ID.to_string(),
            ]
        );
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_coupler_repository.sql")
    )]
    async fn it_should_filter_couplers_by_socket(pool: sqlx::SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqliteCouplerRepository::new(&mut conn);

        let result = repository
            .find_all(Some(CouplingSocket::Nem362))
            .await
            .expect("find_all should succeed");

        let ids = result
            .into_iter()
            .map(|coupler| coupler.id.to_string())
            .collect::<Vec<_>>();
        assert_eq!(
            ids,
            vec![
                COUPLER_ACME_CLOSE_ID.to_string(),
                COUPLER_ACME_UNIVERSAL_ID.to_string(),
                COUPLER_ROCO_STANDARD_ID.to_string(),
            ]
        );
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_coupler_repository.sql")
    )]
    async fn it_should_return_a_validation_error_for_an_invalid_coupler_id(pool: sqlx::SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");

        sqlx::query(
            "INSERT INTO coupler_types (id, manufacturer_id, name, compatible_socket) VALUES (?1, ?2, ?3, ?4)",
        )
        .bind("invalid-coupler-id")
        .bind("trn:manufacturer:coupler-test")
        .bind("Broken")
        .bind("NEM_362")
        .execute(&mut *conn)
        .await
        .expect("invalid coupler row should be inserted");

        let mut repository = SqliteCouplerRepository::new(&mut conn);
        let result = repository.find_all(None).await;

        assert!(matches!(result, Err(DomainError::Validation { .. })));
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_coupler_repository.sql")
    )]
    async fn it_should_return_the_assigned_coupler(pool: sqlx::SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqliteCouplerRepository::new(&mut conn);
        let owned_id = owned_rs_id(ORS_WITH_COUPLER_ID);

        let result = repository
            .get_current_coupler(&owned_id)
            .await
            .expect("query should succeed");

        assert_eq!(result, Some(coupler_type_id(COUPLER_ACME_CLOSE_ID)));
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_coupler_repository.sql")
    )]
    async fn it_should_return_no_coupler_when_the_assignment_is_null(pool: sqlx::SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqliteCouplerRepository::new(&mut conn);
        let owned_id = owned_rs_id(ORS_WITHOUT_COUPLER_ID);

        let result = repository
            .get_current_coupler(&owned_id)
            .await
            .expect("query should succeed");

        assert_eq!(result, None);
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_coupler_repository.sql")
    )]
    async fn it_should_return_not_found_when_getting_the_coupler_of_missing_stock(
        pool: sqlx::SqlitePool,
    ) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqliteCouplerRepository::new(&mut conn);
        let owned_id = owned_rs_id("trn:owned-rolling-stock:missing");

        let result = repository.get_current_coupler(&owned_id).await;

        assert!(matches!(result, Err(DomainError::NotFound { .. })));
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_coupler_repository.sql")
    )]
    async fn it_should_return_a_validation_error_for_an_invalid_persisted_id(
        pool: sqlx::SqlitePool,
    ) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let owned_id = owned_rs_id(ORS_WITHOUT_COUPLER_ID);

        sqlx::query("PRAGMA foreign_keys = OFF")
            .execute(&mut *conn)
            .await
            .expect("foreign key checks should be disabled");
        sqlx::query("UPDATE owned_rolling_stocks SET current_coupler_id = ?1 WHERE id = ?2")
            .bind("")
            .bind(owned_id.as_ref())
            .execute(&mut *conn)
            .await
            .expect("invalid coupler id should be persisted for test");
        sqlx::query("PRAGMA foreign_keys = ON")
            .execute(&mut *conn)
            .await
            .expect("foreign key checks should be re-enabled");

        let mut repository = SqliteCouplerRepository::new(&mut conn);
        let result = repository.get_current_coupler(&owned_id).await;

        assert!(matches!(result, Err(DomainError::Validation { .. })));
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_coupler_repository.sql")
    )]
    async fn it_should_assign_a_coupler(pool: sqlx::SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqliteCouplerRepository::new(&mut conn);
        let owned_id = owned_rs_id(ORS_WITHOUT_COUPLER_ID);
        let coupler_id = coupler_type_id(COUPLER_ROCO_STANDARD_ID);

        repository
            .set_current_coupler(&owned_id, Some(coupler_id))
            .await
            .expect("set_current_coupler should succeed");

        let persisted: Option<String> =
            sqlx::query_scalar("SELECT current_coupler_id FROM owned_rolling_stocks WHERE id = ?1")
                .bind(owned_id.as_ref())
                .fetch_one(&mut *conn)
                .await
                .expect("assigned coupler should be queryable");

        assert_eq!(persisted.as_deref(), Some(COUPLER_ROCO_STANDARD_ID));
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_coupler_repository.sql")
    )]
    async fn it_should_clear_the_coupler_assignment(pool: sqlx::SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqliteCouplerRepository::new(&mut conn);
        let owned_id = owned_rs_id(ORS_WITH_COUPLER_ID);

        repository
            .set_current_coupler(&owned_id, None)
            .await
            .expect("set_current_coupler should succeed");

        let persisted: Option<String> =
            sqlx::query_scalar("SELECT current_coupler_id FROM owned_rolling_stocks WHERE id = ?1")
                .bind(owned_id.as_ref())
                .fetch_one(&mut *conn)
                .await
                .expect("assigned coupler should be queryable");

        assert_eq!(persisted, None);
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_coupler_repository.sql")
    )]
    async fn it_should_return_not_found_when_setting_the_coupler_of_missing_stock(
        pool: sqlx::SqlitePool,
    ) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqliteCouplerRepository::new(&mut conn);
        let owned_id = owned_rs_id("trn:owned-rolling-stock:missing");
        let coupler_id = coupler_type_id(COUPLER_ROCO_STANDARD_ID);

        let result = repository
            .set_current_coupler(&owned_id, Some(coupler_id))
            .await;

        assert!(matches!(result, Err(DomainError::NotFound { .. })));
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_coupler_repository.sql")
    )]
    async fn it_should_reject_a_nonexistent_coupler_type(pool: sqlx::SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqliteCouplerRepository::new(&mut conn);
        let owned_id = owned_rs_id(ORS_WITHOUT_COUPLER_ID);
        let missing_coupler_id = coupler_type_id("trn:coupler:ghost:not-found");

        let result = repository
            .set_current_coupler(&owned_id, Some(missing_coupler_id))
            .await;

        assert!(matches!(result, Err(DomainError::Infrastructure { .. })));
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_coupler_repository.sql")
    )]
    async fn it_should_roundtrip_the_current_coupler(pool: sqlx::SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqliteCouplerRepository::new(&mut conn);
        let owned_id = owned_rs_id(ORS_WITHOUT_COUPLER_ID);
        let expected = coupler_type_id(COUPLER_ACME_UNIVERSAL_ID);

        repository
            .set_current_coupler(&owned_id, Some(expected.clone()))
            .await
            .expect("set_current_coupler should succeed");

        let result = repository
            .get_current_coupler(&owned_id)
            .await
            .expect("get_current_coupler should succeed");

        assert_eq!(result, Some(expected));
    }
}
