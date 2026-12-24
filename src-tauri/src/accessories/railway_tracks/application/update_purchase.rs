use crate::accessories::railway_tracks::application::UpdateTrackPurchaseInput;
use crate::accessories::railway_tracks::domain::{TrackPurchase, TracksInventoryUowExt};
use crate::core::domain::domain_error::DomainError;

/// Use case to change a purchase record of an inventory.
pub struct UpdateTrackPurchaseUseCase;

impl UpdateTrackPurchaseUseCase {
    /// Replaces the purchase and corrects the stock accordingly.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        input: UpdateTrackPurchaseInput,
    ) -> Result<(), DomainError>
    where
        U: TracksInventoryUowExt + Send,
    {
        let mut repo = unit_of_work.track_inventories_repo();

        let mut inventory = repo.find_by_id(&input.inventory_id).await?.ok_or_else(|| {
            DomainError::not_found("TrackInventory", input.inventory_id.to_string())
        })?;

        inventory.update_purchase(TrackPurchase {
            track_purchase_id: input.purchase_id,
            track_id: input.track_id,
            quantity: input.quantity,
            price: input.price,
            seller_id: input.seller_id,
            purchase_date: input.purchase_date,
        })?;

        repo.save(&mut inventory).await
    }
}
