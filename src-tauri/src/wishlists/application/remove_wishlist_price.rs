use crate::core::domain::domain_error::DomainError;
use crate::wishlists::application::inputs::RemoveWishlistPriceInput;
use crate::wishlists::domain::repository::WishlistUowExt;
use crate::wishlists::domain::wishlist_item::WishlistItem;

/// Use case that deletes a tracked price, such as one entered by mistake.
pub struct RemoveWishlistPriceUseCase;

impl RemoveWishlistPriceUseCase {
    /// Execute the remove-wishlist-price use case.
    ///
    /// # Arguments
    /// - `unit_of_work`: transactional unit providing repository access.
    /// - `input`: the wishlist, the item and the entry to delete.
    ///
    /// # Returns
    /// * The `WishlistItem` without the entry on success.
    /// * `DomainError` on failure (not found, etc.).
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        input: RemoveWishlistPriceInput,
    ) -> Result<WishlistItem, DomainError>
    where
        U: WishlistUowExt + Send,
    {
        let mut repo = unit_of_work.wishlist_repository();
        let mut wishlist =
            repo.find_by_id(&input.wishlist_id)
                .await?
                .ok_or_else(|| DomainError::NotFound {
                    id: crate::core::domain::ErrorId::generate(),
                    resource: "Wishlist".to_string(),
                    identifier: input.wishlist_id.to_string(),
                })?;

        let item = wishlist.remove_tracked_price(&input.item_id, &input.price_id)?;
        repo.save_wishlist(&mut wishlist).await?;
        Ok(item)
    }
}
