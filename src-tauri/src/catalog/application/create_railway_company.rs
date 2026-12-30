use crate::catalog::domain::railway_company::{
    RailwayCompany, RailwayCompanyId, RailwayCompanyUowExt,
};
use crate::core::domain::domain_error::DomainError;
use crate::core::domain::identifiers::Identifier;

/// Adds a railway company of the user, next to those that come with the application.
pub struct CreateRailwayCompany;

impl CreateRailwayCompany {
    /// The id comes from the name. The caller has already checked and trimmed the values.
    ///
    /// # Errors
    ///
    /// Returns `DomainError::Conflict` if there is a railway company with this name.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        name: &str,
        country_code: Option<&str>,
    ) -> Result<RailwayCompany, DomainError>
    where
        U: RailwayCompanyUowExt + Send,
    {
        let id = RailwayCompanyId::new_from_parts(&[name]);
        let mut repo = unit_of_work.railway_companies_repo();
        repo.insert(&id, name, country_code).await?;
        repo.find_by_id(&id)
            .await?
            .ok_or_else(|| DomainError::not_found("Railway company", id.as_ref()))
    }
}
