use crate::core::domain::domain_error::DomainError;
use crate::sellers::domain::SellersUowExt;
use crate::sellers::domain::seller_id::SellerId;

/// Adds a seller to the favourites, or removes it, as the user asked.
///
/// The sellers that come with the application can be favourites too.
pub struct SetSellerFavourite;

impl SetSellerFavourite {
    /// # Errors
    ///
    /// Returns `DomainError::NotFound` if there is no such seller.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        id: &SellerId,
        is_favourite: bool,
    ) -> Result<(), DomainError>
    where
        U: SellersUowExt + Send,
    {
        let mut repo = unit_of_work.sellers_repository();
        let mut seller = repo
            .get(id)
            .await?
            .ok_or_else(|| DomainError::not_found("Seller", id.as_ref()))?;
        seller.set_favourite(is_favourite);
        repo.save(&mut seller).await
    }
}
