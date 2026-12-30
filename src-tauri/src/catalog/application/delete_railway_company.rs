use crate::catalog::domain::railway_company::{RailwayCompanyId, RailwayCompanyUowExt};
use crate::core::domain::domain_error::{DomainError, RefusalReason};

/// Deletes a railway company of the user.
pub struct DeleteRailwayCompany;

impl DeleteRailwayCompany {
    /// # Errors
    ///
    /// Returns `DomainError::BusinessRule` if the company comes with the application, or if it
    /// still has prototypes or liveries.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(unit_of_work: &mut U, id: &RailwayCompanyId) -> Result<(), DomainError>
    where
        U: RailwayCompanyUowExt + Send,
    {
        let mut repo = unit_of_work.railway_companies_repo();
        let company = repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| DomainError::not_found("Railway company", id.as_ref()))?;
        if !company.is_custom {
            return Err(DomainError::business_rule(
                RefusalReason::Protected,
                "Protected entity cannot be deleted".to_string(),
            ));
        }
        if company.usage_count > 0 {
            return Err(DomainError::business_rule(
                RefusalReason::InUse,
                format!("Entity is still in use ({})", company.usage_count),
            ));
        }
        repo.delete(id).await
    }
}
