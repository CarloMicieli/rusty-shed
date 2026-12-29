use crate::{
    catalog::domain::manufacturer::{ManufacturerLogo, ManufacturerUowExt},
    core::domain::domain_error::DomainError,
};

/// Query to retrieve the logos of the manufacturers.
pub struct GetManufacturerLogos;

impl GetManufacturerLogos {
    /// Returns the logos of the manufacturers that have one.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(unit_of_work: &mut U) -> Result<Vec<ManufacturerLogo>, DomainError>
    where
        U: ManufacturerUowExt + Send,
    {
        unit_of_work.manufacturers_repo().find_logos().await
    }
}
