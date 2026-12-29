use super::decoder_purchases::load_stock;
use crate::collecting::domain::OwnedRollingStockId;
use crate::core::domain::domain_error::DomainError;
use crate::dcc_management::domain::{DccManagementUowExt, DecoderId};

/// Checks that a decoder can go into a vehicle, and tells whether it is taken from the stock.
///
/// Without a decoder, it checks that the vehicle came with one.
pub(super) async fn takes_from_stock<U>(
    unit_of_work: &mut U,
    vehicle_id: &OwnedRollingStockId,
    decoder_id: Option<&DecoderId>,
) -> Result<bool, DomainError>
where
    U: DccManagementUowExt,
{
    let mut repo = unit_of_work.decoder_stock_repository();
    let slot = repo
        .find_slot(vehicle_id)
        .await?
        .ok_or_else(|| DomainError::not_found("OwnedRollingStock", vehicle_id.to_string()))?;
    let Some(decoder_id) = decoder_id else {
        return slot.ensure_has_factory_decoder().map(|()| false);
    };
    let stock = load_stock(repo.as_mut(), decoder_id).await?;
    slot.takes_from_stock(&stock)
}
