use crate::accessories::railway_tracks::domain::{
    TrackInventoryId, TrackPurchaseId, TracksInventoryUowExt,
};
use crate::core::domain::domain_error::DomainError;

/// Use case to delete a purchase record of an inventory.
pub struct DeleteTrackPurchaseUseCase;

impl DeleteTrackPurchaseUseCase {
    /// Removes the purchase and takes its pieces out of the stock.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        inventory_id: &TrackInventoryId,
        purchase_id: &TrackPurchaseId,
    ) -> Result<(), DomainError>
    where
        U: TracksInventoryUowExt + Send,
    {
        let mut repo = unit_of_work.track_inventories_repo();

        let mut inventory = repo
            .find_by_id(inventory_id)
            .await?
            .ok_or_else(|| DomainError::not_found("TrackInventory", inventory_id.to_string()))?;

        inventory.remove_purchase(purchase_id)?;

        repo.save(&mut inventory).await
    }
}
