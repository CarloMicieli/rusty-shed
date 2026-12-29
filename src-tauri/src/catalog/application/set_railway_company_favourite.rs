use crate::catalog::domain::railway_company::{RailwayCompanyId, RailwayCompanyUowExt};
use crate::core::domain::domain_error::DomainError;

/// Adds a railway company to the favourites, or removes it, as the user asked.
///
/// The railway companies that come with the application can be favourites too.
pub struct SetRailwayCompanyFavourite;

impl SetRailwayCompanyFavourite {
    /// # Errors
    ///
    /// Returns `DomainError::NotFound` if there is no such railway company.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        id: &RailwayCompanyId,
        is_favourite: bool,
    ) -> Result<(), DomainError>
    where
        U: RailwayCompanyUowExt + Send,
    {
        let found = unit_of_work
            .railway_companies_repo()
            .set_favourite(id, is_favourite)
            .await?;
        if found == 0 {
            return Err(DomainError::not_found("Railway company", id.as_ref()));
        }
        Ok(())
    }
}
