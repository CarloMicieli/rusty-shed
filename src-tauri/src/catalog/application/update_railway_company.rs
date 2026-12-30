use crate::catalog::domain::railway_company::{
    RailwayCompany, RailwayCompanyId, RailwayCompanyUowExt,
};
use crate::core::domain::domain_error::{DomainError, RefusalReason};

/// Changes a railway company of the user.
pub struct UpdateRailwayCompany;

impl UpdateRailwayCompany {
    /// The caller has already checked and trimmed the values.
    ///
    /// # Errors
    ///
    /// Returns `DomainError::BusinessRule` if the company comes with the application: the next
    /// start would undo the change. Returns `DomainError::Conflict` if another one has this name.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        id: &RailwayCompanyId,
        name: &str,
        country_code: Option<&str>,
    ) -> Result<RailwayCompany, DomainError>
    where
        U: RailwayCompanyUowExt + Send,
    {
        let not_found = || DomainError::not_found("Railway company", id.as_ref());
        let mut repo = unit_of_work.railway_companies_repo();
        if !repo.find_by_id(id).await?.ok_or_else(not_found)?.is_custom {
            return Err(DomainError::business_rule(
                RefusalReason::Protected,
                "Protected entity cannot be edited".to_string(),
            ));
        }
        repo.update(id, name, country_code).await?;
        repo.find_by_id(id).await?.ok_or_else(not_found)
    }
}
