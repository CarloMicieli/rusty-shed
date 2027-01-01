use crate::accessories::application::InventoryChoice;
use crate::accessories::domain::railway_tracks::{
    TrackInventory, TrackInventoryId, TracksInventoryUowExt,
};
use crate::core::domain::IdProvider;
use crate::core::domain::domain_error::DomainError;

/// Use case to find the inventory that tracks go to, creating the first one when it is needed.
pub struct ChooseTrackInventoryUseCase;

impl ChooseTrackInventoryUseCase {
    /// Runs in the transaction of what is added, so that a failure leaves no empty inventory.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U, P>(
        unit_of_work: &mut U,
        id_provider: P,
        choice: InventoryChoice<TrackInventoryId>,
    ) -> Result<TrackInventoryId, DomainError>
    where
        U: TracksInventoryUowExt + Send,
        P: IdProvider<TrackInventoryId>,
    {
        let name = match choice {
            InventoryChoice::Existing(id) => return Ok(id),
            InventoryChoice::Default { name } => name,
        };
        let mut repo = unit_of_work.track_inventories_repo();
        if let Some(inventory) = repo.find_all_summaries().await?.into_iter().next() {
            return Ok(inventory.id);
        }
        let mut inventory = TrackInventory::new(id_provider.next_id(), name, None);
        repo.save(&mut inventory).await?;
        Ok(inventory.id)
    }
}
