use crate::core::domain::domain_error::DomainError;
use crate::core::domain::id_provider::IdProvider;
use crate::wishlists::application::inputs::TrackWishlistPriceInput;
use crate::wishlists::domain::repository::WishlistUowExt;
use crate::wishlists::domain::tracked_price::TrackedPrice;
use crate::wishlists::domain::tracked_price_id::TrackedPriceId;
use crate::wishlists::domain::wishlist_item::WishlistItem;

/// Use case that records the price a seller asks for the model of a wishlist item.
pub struct TrackWishlistPriceUseCase;

impl TrackWishlistPriceUseCase {
    /// Execute the track-wishlist-price use case.
    ///
    /// # Arguments
    /// - `unit_of_work`: transactional unit providing repository access.
    /// - `id_provider`: source of the identifier of the new entry.
    /// - `input`: the wishlist and item, and the seller, price and date to record.
    ///
    /// # Returns
    /// * The `WishlistItem` with the new entry on success.
    /// * `DomainError` on failure (not found, validation, etc.).
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U, P>(
        unit_of_work: &mut U,
        id_provider: P,
        input: TrackWishlistPriceInput,
    ) -> Result<WishlistItem, DomainError>
    where
        U: WishlistUowExt + Send,
        P: IdProvider<TrackedPriceId>,
    {
        let tracked_price = TrackedPrice {
            id: id_provider.next_id(),
            seller_id: input.seller_id,
            price: input.price,
            observed_on: input.observed_on,
        };

        let mut repo = unit_of_work.wishlist_repository();
        let mut wishlist =
            repo.find_by_id(&input.wishlist_id)
                .await?
                .ok_or_else(|| DomainError::NotFound {
                    id: crate::core::domain::ErrorId::generate(),
                    resource: "Wishlist".to_string(),
                    identifier: input.wishlist_id.to_string(),
                })?;

        let item = wishlist.track_price(&input.item_id, tracked_price)?;
        repo.save_wishlist(&mut wishlist).await?;
        Ok(item)
    }
}
