use crate::catalog::domain::railway_company::{
    RailwayCompany, RailwayCompanyId, RailwayCompanyLogo, RailwayCompanyRepository,
    RailwayCompanyUowExt,
};
use crate::catalog::infrastructure::entities::RailwayCompanyRow;
use crate::core::domain::domain_error::{DomainError, RefusalReason};
use crate::core::infrastructure::unit_of_work::SqliteUnitOfWork;
use sqlx::SqliteConnection;

/// The columns of a [`RailwayCompanyRow`].
macro_rules! select_companies {
    ($rest:literal) => {
        concat!(
            "SELECT id, name, registered_company_name, country_code, status, operating_since, \
                 operating_until, created_at, updated_at, version, is_favourite, is_custom, \
                 (SELECT COUNT(*) FROM prototypes WHERE railway_company_id = railway_companies.id) \
                 + (SELECT COUNT(*) FROM liveries WHERE railway_company_id = railway_companies.id) \
                 AS usage_count \
             FROM railway_companies ",
            $rest
        )
    };
}

/// Tells that a name is taken, also when only the ids that come from the names are the same.
fn name_conflict(error: sqlx::Error) -> DomainError {
    match &error {
        sqlx::Error::Database(database) if database.is_unique_violation() => DomainError::conflict(
            RefusalReason::DuplicateName,
            "A railway company with this name already exists".to_string(),
        ),
        _ => error.into(),
    }
}

/// An SQLite-specific implementation of the `RailwayCompanyRepository`.
///
/// It holds a mutable reference to a connection, which in this architecture
/// is provided by the `SqliteUnitOfWork`'s active transaction.
pub struct SqliteRailwayCompanyRepository<'conn> {
    /// A mutable reference to the database connection/executor.
    executor: &'conn mut SqliteConnection,
}

impl<'conn> SqliteRailwayCompanyRepository<'conn> {
    /// Creates a new instance of the `SqliteRailwayCompanyRepository`.
    ///
    /// # Arguments
    /// * `executor` - A mutable reference to the database connection/executor.
    ///
    /// # Returns
    /// A new `SqliteRailwayCompanyRepository` instance.
    pub fn new(executor: &'conn mut SqliteConnection) -> Self {
        Self { executor }
    }
}

#[async_trait::async_trait]
impl<'conn> RailwayCompanyRepository for SqliteRailwayCompanyRepository<'conn> {
    /// Retrieves all Railway company from the database.
    ///
    /// # Arguments
    /// * none
    ///
    /// # Returns
    /// - Returns the list of all [`RailwayCompany`]s in the database.
    /// - Returns a [`DomainError::DatabaseError`] if the query fails.
    async fn find_all(&mut self) -> Result<Vec<RailwayCompany>, DomainError> {
        let row = sqlx::query_as::<_, RailwayCompanyRow>(select_companies!("ORDER BY name"))
            .fetch_all(&mut *self.executor)
            .await?;

        row.into_iter()
            .map(RailwayCompany::try_from)
            .collect::<Result<Vec<RailwayCompany>, DomainError>>()
    }

    async fn find_logos(&mut self) -> Result<Vec<RailwayCompanyLogo>, DomainError> {
        let logos = sqlx::query_as(
            "SELECT railway_company_id, first_epoch, last_epoch, logo_svg AS symbol \
             FROM railway_company_logos ORDER BY id",
        )
        .fetch_all(&mut *self.executor)
        .await?;
        Ok(logos)
    }

    async fn find_by_id(
        &mut self,
        id: &RailwayCompanyId,
    ) -> Result<Option<RailwayCompany>, DomainError> {
        sqlx::query_as::<_, RailwayCompanyRow>(select_companies!("WHERE id = ?1"))
            .bind(id.as_ref())
            .fetch_optional(&mut *self.executor)
            .await?
            .map(RailwayCompany::try_from)
            .transpose()
    }

    async fn insert<'a>(
        &mut self,
        id: &RailwayCompanyId,
        name: &str,
        country_code: Option<&'a str>,
    ) -> Result<(), DomainError> {
        sqlx::query(
            "INSERT INTO railway_companies (id, name, country_code, is_custom) \
             VALUES (?1, ?2, ?3, 1)",
        )
        .bind(id.as_ref())
        .bind(name)
        .bind(country_code)
        .execute(&mut *self.executor)
        .await
        .map_err(name_conflict)?;
        Ok(())
    }

    async fn update<'a>(
        &mut self,
        id: &RailwayCompanyId,
        name: &str,
        country_code: Option<&'a str>,
    ) -> Result<(), DomainError> {
        sqlx::query(
            "UPDATE railway_companies \
             SET name = ?2, country_code = ?3, updated_at = CURRENT_TIMESTAMP WHERE id = ?1",
        )
        .bind(id.as_ref())
        .bind(name)
        .bind(country_code)
        .execute(&mut *self.executor)
        .await
        .map_err(name_conflict)?;
        Ok(())
    }

    async fn delete(&mut self, id: &RailwayCompanyId) -> Result<(), DomainError> {
        sqlx::query("DELETE FROM railway_companies WHERE id = ?1")
            .bind(id.as_ref())
            .execute(&mut *self.executor)
            .await?;
        Ok(())
    }

    async fn set_favourite(
        &mut self,
        id: &RailwayCompanyId,
        is_favourite: bool,
    ) -> Result<u64, DomainError> {
        let rows = sqlx::query("UPDATE railway_companies SET is_favourite = ?2 WHERE id = ?1")
            .bind(id.as_ref())
            .bind(is_favourite)
            .execute(&mut *self.executor)
            .await?
            .rows_affected();
        Ok(rows)
    }
}

impl RailwayCompanyUowExt for SqliteUnitOfWork {
    /// Links the SQLite-specific repository to the Unit of Work.
    ///
    /// It re-borrows the internal transaction (`&mut *self.tx`) to provide
    /// the repository with a mutable executor without transferring ownership.
    fn railway_companies_repo(&mut self) -> Box<dyn RailwayCompanyRepository + '_> {
        Box::new(SqliteRailwayCompanyRepository::new(&mut self.tx))
    }
}

#[cfg(test)]
mod railway_repo_tests {
    use super::*;
    use crate::catalog::domain::railway_company::{PeriodOfActivity, RailwayStatus};
    use chrono::NaiveDate;
    use pretty_assertions::assert_eq;

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_railway_company.sql")
    )]
    async fn it_should_find_all_railway_companies(pool: sqlx::SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqliteRailwayCompanyRepository::new(&mut conn);

        let result = repository
            .find_all()
            .await
            .expect("should run query without errors");

        assert_eq!(result.len(), 2);

        let railway_company_1 = result.first().expect("should find railway company");
        let id_1 = RailwayCompanyId::try_from("trn:railway-company:drg").unwrap();
        assert_eq!(railway_company_1.id, id_1);
        assert_eq!(railway_company_1.name, "DRG");
        assert_eq!(
            railway_company_1.registered_company_name,
            Some("Deutsche Reichsbahn-Gesellschaft".to_string())
        );
        assert_eq!(railway_company_1.country_code, Some("DE".to_string()));

        assert_eq!(
            railway_company_1.period_of_activity,
            Some(PeriodOfActivity {
                status: RailwayStatus::Merged,
                operating_since: Some(NaiveDate::from_ymd_opt(1920, 4, 1).unwrap()),
                operating_until: Some(NaiveDate::from_ymd_opt(1945, 5, 23).unwrap()),
            })
        );

        let railway_company_2 = result.get(1).expect("should find railway company");
        let id_2 = RailwayCompanyId::try_from("trn:railway-company:fs").unwrap();
        assert_eq!(railway_company_2.id, id_2);
        assert_eq!(railway_company_2.name, "FS");
        assert_eq!(
            railway_company_2.registered_company_name,
            Some("Ferrovie dello Stato".to_string())
        );
        assert_eq!(railway_company_2.country_code, Some("IT".to_string()));

        assert_eq!(
            railway_company_2.period_of_activity,
            Some(PeriodOfActivity {
                status: RailwayStatus::Active,
                operating_since: Some(NaiveDate::from_ymd_opt(1905, 7, 1).unwrap()),
                operating_until: None,
            })
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_find_no_railway_company_when_table_is_empty(pool: sqlx::SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqliteRailwayCompanyRepository::new(&mut conn);

        let result = repository
            .find_all()
            .await
            .expect("should run query without errors");

        assert_eq!(result.len(), 0);
    }
}
