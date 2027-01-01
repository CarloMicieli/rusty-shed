use crate::accessories::application::railway_tracks::AddTrackItemInput;
use crate::accessories::domain::railway_tracks::TracksInventoryUowExt;
use crate::core::domain::domain_error::DomainError;

/// Use case to add pieces of a track to the stock, without a purchase.
pub struct AddTrackItemUseCase;

impl AddTrackItemUseCase {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        input: AddTrackItemInput,
    ) -> Result<(), DomainError>
    where
        U: TracksInventoryUowExt + Send,
    {
        let mut repo = unit_of_work.track_inventories_repo();
        let mut inventory = repo.find_by_id(&input.inventory_id).await?.ok_or_else(|| {
            DomainError::not_found("TrackInventory", input.inventory_id.to_string())
        })?;
        inventory.add_item(input.track_id, input.quantity)?;
        repo.save(&mut inventory).await
    }
}
