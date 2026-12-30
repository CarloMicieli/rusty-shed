use crate::catalog::domain::railway_company::{
    RailwayCompany, RailwayCompanyId, RailwayCompanyLogo,
};
use crate::core::domain::domain_error::DomainError;

/// Repository trait for managing Railway company data.
#[cfg_attr(test, mockall::automock)]
#[async_trait::async_trait]
pub trait RailwayCompanyRepository: Send + Sync {
    /// Retrieves all Railway company from the database.
    ///
    /// # Arguments
    /// none
    ///
    /// # Returns
    /// - Returns the list of all [`RailwayCompany`]s in the database.
    /// - Returns a [`DomainError::DatabaseError`] if the query fails.
    async fn find_all(&mut self) -> Result<Vec<RailwayCompany>, DomainError>;

    /// The logos of the railway companies that have one.
    async fn find_logos(&mut self) -> Result<Vec<RailwayCompanyLogo>, DomainError>;

    /// The railway company with this id, if there is one.
    async fn find_by_id(
        &mut self,
        id: &RailwayCompanyId,
    ) -> Result<Option<RailwayCompany>, DomainError>;

    /// Adds a railway company of the user.
    ///
    /// Returns a [`DomainError::Conflict`] if there is one with this id or name.
    async fn insert<'a>(
        &mut self,
        id: &RailwayCompanyId,
        name: &str,
        country_code: Option<&'a str>,
    ) -> Result<(), DomainError>;

    /// Changes the name and the country of a railway company.
    ///
    /// Returns a [`DomainError::Conflict`] if another one has this name.
    async fn update<'a>(
        &mut self,
        id: &RailwayCompanyId,
        name: &str,
        country_code: Option<&'a str>,
    ) -> Result<(), DomainError>;

    /// Deletes a railway company, which must have no prototypes and no liveries.
    async fn delete(&mut self, id: &RailwayCompanyId) -> Result<(), DomainError>;

    /// Adds a railway company to the favourites, or removes it.
    ///
    /// Returns the number of railway companies found: 0 or 1.
    async fn set_favourite(
        &mut self,
        id: &RailwayCompanyId,
        is_favourite: bool,
    ) -> Result<u64, DomainError>;
}

/// An extension trait that provides access to the `RailwayCompanyRepository`.
///
/// This follows the **Interface Segregation Principle**. By using extension traits,
/// we avoid a "God Object" where one struct knows about every repository in the
/// system. Instead, repositories are grouped by domain logic.
pub trait RailwayCompanyUowExt: Send {
    /// Returns a trait object for interacting with railway company model data.
    ///
    /// The repository is bound to the lifetime of the Unit of Work to ensure
    /// it cannot outlive the transaction it relies on.
    fn railway_companies_repo(&mut self) -> Box<dyn RailwayCompanyRepository + '_>;
}
