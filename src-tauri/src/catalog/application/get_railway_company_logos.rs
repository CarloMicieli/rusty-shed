use crate::{
    catalog::domain::railway_company::{RailwayCompanyLogo, RailwayCompanyUowExt},
    core::domain::domain_error::DomainError,
};

/// Query to retrieve the logos of the railway companies.
pub struct GetRailwayCompanyLogos;

impl GetRailwayCompanyLogos {
    /// Returns the logos of the railway companies that have one.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(unit_of_work: &mut U) -> Result<Vec<RailwayCompanyLogo>, DomainError>
    where
        U: RailwayCompanyUowExt + Send,
    {
        unit_of_work.railway_companies_repo().find_logos().await
    }
}
