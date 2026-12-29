use crate::catalog::domain::manufacturer::{ManufacturerId, ManufacturerUowExt};
use crate::core::domain::domain_error::DomainError;

/// Adds a manufacturer to the favourites, or removes it, as the user asked.
///
/// The manufacturers that come with the application can be favourites too.
pub struct SetManufacturerFavourite;

impl SetManufacturerFavourite {
    /// # Errors
    ///
    /// Returns `DomainError::NotFound` if there is no such manufacturer.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        id: &ManufacturerId,
        is_favourite: bool,
    ) -> Result<(), DomainError>
    where
        U: ManufacturerUowExt + Send,
    {
        let found = unit_of_work
            .manufacturers_repo()
            .set_favourite(id, is_favourite)
            .await?;
        if found == 0 {
            return Err(DomainError::not_found("Manufacturer", id.as_ref()));
        }
        Ok(())
    }
}
