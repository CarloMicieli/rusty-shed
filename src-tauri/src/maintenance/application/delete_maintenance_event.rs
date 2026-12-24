use crate::core::domain::domain_error::DomainError;
use crate::maintenance::domain::MaintenanceEventId;
use crate::maintenance::domain::MaintenanceUowExt;
use crate::maintenance::domain::SparePartsUowExt;

/// Use-case responsible for deleting a single maintenance event.
pub struct DeleteMaintenanceEvent;

impl DeleteMaintenanceEvent {
    /// Remove the maintenance event identified by `event_id` and keep the
    /// owning card's projection consistent. The spare parts it used go back to the stock.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        event_id: MaintenanceEventId,
    ) -> Result<(), DomainError>
    where
        U: MaintenanceUowExt + SparePartsUowExt,
    {
        // First, as deleting the event would only unlink the pieces it used
        unit_of_work
            .spare_parts_repo()
            .return_pieces(&event_id)
            .await?;

        let mut repo = unit_of_work.maintenance_repository();
        repo.delete_event(&event_id).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maintenance::application::testing::FakeUow;
    use crate::maintenance::domain::{
        MaintenanceEventId, MockMaintenanceRepository, MockSparePartsRepository,
    };
    use uuid::Uuid;

    #[tokio::test]
    async fn it_should_delete_the_event_with_the_correct_id() {
        let mut mock = MockMaintenanceRepository::new();
        let event_uuid = Uuid::parse_str("aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa").unwrap();
        let event_id = MaintenanceEventId::from_uuid(&event_uuid);
        let expected_id = event_id.clone();

        mock.expect_delete_event()
            .times(1)
            .withf(move |id| id == &expected_id)
            .returning(|_| Ok(()));

        let returned_for = event_id.clone();
        let mut spare_parts = MockSparePartsRepository::new();
        spare_parts
            .expect_return_pieces()
            .times(1)
            .withf(move |id| id == &returned_for)
            .returning(|_| Ok(()));

        let mut uow = FakeUow::new(mock).with_spare_parts(spare_parts);
        DeleteMaintenanceEvent::execute(&mut uow, event_id)
            .await
            .expect("execute should succeed");
    }
}
