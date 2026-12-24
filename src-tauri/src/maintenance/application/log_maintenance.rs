use super::add_maintenance_event::{ServiceInput, record_service};
use super::spare_parts::load;
use crate::collecting::domain::OwnedRollingStockId;
use crate::core::domain::IdProvider;
use crate::core::domain::domain_error::DomainError;
use crate::maintenance::domain::{
    MaintenanceCard, MaintenanceCardId, MaintenanceEventId, MaintenanceUowExt, SparePartsUowExt,
    SpareProductId,
};

/// The spare parts used by a service.
#[derive(Debug, Clone)]
pub struct UsedSparePartInput {
    pub spare_product_id: SpareProductId,
    /// Number of pieces.
    pub quantity: u32,
}

/// Input of the [`LogMaintenance`] use case.
pub struct LogMaintenanceInput {
    pub owned_rolling_stock_id: OwnedRollingStockId,
    pub service: ServiceInput,
    pub spare_part: Option<UsedSparePartInput>,
}

/// Use case to log a service of a vehicle, taking the spare parts it used out of the stock.
pub struct LogMaintenance;

impl LogMaintenance {
    /// Records the service on the card of the vehicle, which is created when missing.
    ///
    /// Everything is stored in the same unit of work, so when the stock is not enough
    /// neither the service nor a new card is left behind.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U, C, E>(
        unit_of_work: &mut U,
        card_ids: C,
        event_ids: E,
        input: LogMaintenanceInput,
    ) -> Result<MaintenanceCardId, DomainError>
    where
        U: MaintenanceUowExt + SparePartsUowExt,
        C: IdProvider<MaintenanceCardId>,
        E: IdProvider<MaintenanceEventId>,
    {
        let accepted = input
            .service
            .maintenance_type
            .as_ref()
            .and_then(|kind| kind.accepted_spare_part());
        let date = input.service.date_performed;
        let event_id = event_ids.next_id();

        let card_id = {
            let mut repo = unit_of_work.maintenance_repository();
            let mut card = repo
                .find_by_rolling_stock_id(&input.owned_rolling_stock_id)
                .await?
                .unwrap_or_else(|| {
                    MaintenanceCard::create(card_ids.next_id(), input.owned_rolling_stock_id)
                });
            record_service(&mut card, &event_id, input.service)?;
            let card_id = card.id.clone();
            repo.save(card).await?;
            card_id
        };

        if let Some(used) = input.spare_part {
            let mut repo = unit_of_work.spare_parts_repo();
            let mut product = load(repo.as_mut(), &used.spare_product_id).await?;
            if accepted != Some(product.details.part_type) {
                return Err(DomainError::validation_general(
                    "This kind of service does not use this spare product",
                ));
            }
            product.consume(event_id, used.quantity, date)?;
            repo.save(&mut product).await?;
        }

        Ok(card_id)
    }
}
