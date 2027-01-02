use crate::accessories::application::railway_tracks::SetTrackItemQuantitiesInput;
use crate::accessories::domain::railway_tracks::TracksInventoryUowExt;
use crate::core::domain::domain_error::DomainError;

/// Use case to set how many pieces of a track an inventory has and needs.
pub struct SetTrackItemQuantitiesUseCase;

impl SetTrackItemQuantitiesUseCase {
    /// Saves the quantities that are given, or none when one is refused.
    ///
    /// # Errors
    /// - [`DomainError::NotFound`] when the inventory doesn't exist, or a need is given for a track
    ///   that it doesn't have.
    /// - [`DomainError::ValidationError`] when a quantity is out of range.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        input: SetTrackItemQuantitiesInput,
    ) -> Result<(), DomainError>
    where
        U: TracksInventoryUowExt + Send,
    {
        let mut repo = unit_of_work.track_inventories_repo();

        let maybe = repo.find_by_id(&input.inventory_id).await?;
        let mut inventory = maybe.ok_or_else(|| DomainError::NotFound {
            id: crate::core::domain::ErrorId::generate(),
            resource: "TrackInventory".to_string(),
            identifier: input.inventory_id.to_string(),
        })?;

        if let Some(quantity) = input.quantity {
            inventory.set_item_quantity(input.track_id.clone(), quantity)?;
        }
        if let Some(required) = input.required {
            inventory.set_item_required(input.track_id, required)?;
        }

        repo.save(&mut inventory).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::accessories::domain::railway_tracks::TrackInventoryId;
    use crate::accessories::domain::railway_tracks::{
        MockTrackInventoryRepository, TrackId, TrackInventory,
    };
    use crate::app_uow::testing::{MockAppUow, OneShotFactory};
    use crate::app_uow::{AppUnitOfWork, AppUowFactory};
    use crate::core::domain::domain_error::DomainError;

    fn make_inventory(id: TrackInventoryId) -> TrackInventory {
        TrackInventory::new(id, "Test Inventory".to_string(), None)
    }

    #[tokio::test]
    async fn it_should_set_the_item_quantity_of_an_existing_inventory() {
        let inventory_id = TrackInventoryId::default();
        let inventory = make_inventory(inventory_id.clone());

        let mut repo = MockTrackInventoryRepository::new();
        repo.expect_find_by_id()
            .times(1)
            .returning(move |_| Ok(Some(inventory.clone())));
        repo.expect_save().times(1).returning(|_| Ok(()));

        let uow = MockAppUow::new().with_track_inventory(repo);
        let factory = OneShotFactory::new(uow);
        let mut uow_box: Box<dyn AppUnitOfWork> = factory.create_uow().await.unwrap();

        let input = SetTrackItemQuantitiesInput {
            inventory_id,
            track_id: TrackId::try_from("trn:track:acme:60100").unwrap(),
            quantity: Some(5),
            required: Some(8),
        };

        let result = SetTrackItemQuantitiesUseCase::execute(&mut uow_box, input).await;

        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn it_should_return_not_found_when_setting_a_quantity_in_a_missing_inventory() {
        let mut repo = MockTrackInventoryRepository::new();
        repo.expect_find_by_id().times(1).returning(|_| Ok(None));

        let uow = MockAppUow::new().with_track_inventory(repo);
        let factory = OneShotFactory::new(uow);
        let mut uow_box: Box<dyn AppUnitOfWork> = factory.create_uow().await.unwrap();

        let input = SetTrackItemQuantitiesInput {
            inventory_id: TrackInventoryId::default(),
            track_id: TrackId::try_from("trn:track:acme:60100").unwrap(),
            quantity: Some(3),
            required: None,
        };

        let result = SetTrackItemQuantitiesUseCase::execute(&mut uow_box, input).await;

        assert!(matches!(result.unwrap_err(), DomainError::NotFound { .. }));
    }
}
