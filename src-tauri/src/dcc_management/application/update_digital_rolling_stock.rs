use super::decoder_source::takes_from_stock;
use crate::collecting::domain::OwnedRollingStockId;
use crate::core::domain::domain_error::{DomainError, RefusalReason};
use crate::dcc_management::domain::{
    DccAddress, DccManagementUowExt, DecoderId, DigitalRollingStockId,
};

/// Use case to change the decoder and the DCC address of a digital rolling stock.
pub struct UpdateDigitalRollingStockUseCase;

impl UpdateDigitalRollingStockUseCase {
    /// Saves both, or none when one is refused. What is the same as before doesn't change.
    /// Without an address, the vehicle keeps its decoder and its address is free again.
    ///
    /// # Errors
    /// - [`DomainError::NotFound`] when the rolling stock has no decoder, or a decoder is unknown.
    /// - [`DomainError::Conflict`] when another vehicle has the address, or the decoder doesn't
    ///   fit or is out of stock.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        input: UpdateDigitalRollingStockInput,
    ) -> Result<(), DomainError>
    where
        U: DccManagementUowExt + Send,
    {
        let vehicle_id = OwnedRollingStockId::try_from(input.id.as_ref())
            .map_err(DomainError::invalid_identifier)?;
        let from_stock =
            takes_from_stock(unit_of_work, &vehicle_id, input.decoder_id.as_ref()).await?;

        let mut repo = unit_of_work.digital_rolling_stocks_repository();
        if let Some(address) = input.dcc_address {
            let duplicate = repo
                .check_address_exists(address, Some(input.id.clone()))
                .await?;
            if duplicate.is_duplicate {
                return Err(DomainError::conflict(
                    RefusalReason::AddressInUse,
                    format!("DCC address {} is already in use", *address),
                ));
            }
        }

        let mut rolling_stock = repo
            .find_by_id(&input.id)
            .await?
            .ok_or_else(|| DomainError::not_found("DigitalRollingStock", input.id.to_string()))?;
        if rolling_stock.dcc_address != input.dcc_address {
            rolling_stock.change_dcc_address(input.dcc_address);
        }
        if rolling_stock.decoder_id != input.decoder_id {
            rolling_stock.change_decoder(input.decoder_id, from_stock);
        }
        repo.save(rolling_stock).await
    }
}

/// Input for [`UpdateDigitalRollingStockUseCase`]
#[derive(Debug, Clone)]
pub struct UpdateDigitalRollingStockInput {
    pub id: DigitalRollingStockId,
    /// `None` for an unknown one that came with the vehicle
    pub decoder_id: Option<DecoderId>,
    /// `None` to clear it
    pub dcc_address: Option<DccAddress>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dcc_management::application::CheckDuplicateAddressResult;
    use crate::dcc_management::application::testing::{FakeUow, stock_of};
    use crate::dcc_management::domain::{
        DigitalRollingStock, DigitalRollingStockEvent, MockDigitalRollingStockRepository,
    };
    use rstest::rstest;
    use uuid::Uuid;

    const OLD: &str = "trn:decoder:acme:old";
    const NEW: &str = "trn:decoder:acme:new";

    fn address(value: u16) -> DccAddress {
        DccAddress::new(value).expect("valid address")
    }

    fn decoder(id: &str) -> DecoderId {
        DecoderId::try_from(id).expect("valid id")
    }

    fn input(decoder_id: &str, dcc_address: u16) -> UpdateDigitalRollingStockInput {
        UpdateDigitalRollingStockInput {
            id: DigitalRollingStockId::from_uuid(Uuid::new_v4()),
            decoder_id: Some(decoder(decoder_id)),
            dcc_address: Some(address(dcc_address)),
        }
    }

    /// A repository where the address is free, or not
    fn repository(is_duplicate: bool) -> MockDigitalRollingStockRepository {
        let mut mock = MockDigitalRollingStockRepository::new();
        mock.expect_check_address_exists()
            .times(1)
            .returning(move |_, _| {
                Ok(CheckDuplicateAddressResult {
                    is_duplicate,
                    existing_rolling_stock_id: None,
                })
            });
        mock
    }

    #[rstest]
    #[case::both(NEW, 500, 2)]
    #[case::only_the_decoder(NEW, 10, 1)]
    #[case::only_the_address(OLD, 500, 1)]
    #[case::nothing(OLD, 10, 0)]
    #[tokio::test]
    async fn it_should_save_what_changed_at_once(
        #[case] decoder_id: &'static str,
        #[case] dcc_address: u16,
        #[case] events: usize,
    ) {
        let mut mock = repository(false);
        mock.expect_find_by_id().times(1).returning(|id| {
            Ok(Some(DigitalRollingStock::reconstitute(
                id.clone(),
                OwnedRollingStockId::from(Uuid::new_v4()),
                Some(address(10)),
                Some(decoder(OLD)),
            )))
        });
        mock.expect_save()
            .times(1)
            .withf(move |saved: &DigitalRollingStock| {
                saved.dcc_address == Some(address(dcc_address))
                    && saved.decoder_id == Some(decoder(decoder_id))
                    && saved.pending_events.len() == events
            })
            .returning(|_| Ok(()));
        let mut uow = FakeUow::new(mock).with_stock(stock_of(1));

        UpdateDigitalRollingStockUseCase::execute(&mut uow, input(decoder_id, dcc_address))
            .await
            .expect("should save");
    }

    #[tokio::test]
    async fn it_should_clear_the_address_and_keep_the_decoder() {
        // No address to look for among the other vehicles
        let mut mock = MockDigitalRollingStockRepository::new();
        mock.expect_find_by_id().times(1).returning(|id| {
            Ok(Some(DigitalRollingStock::reconstitute(
                id.clone(),
                OwnedRollingStockId::from(Uuid::new_v4()),
                Some(address(10)),
                Some(decoder(OLD)),
            )))
        });
        mock.expect_save()
            .times(1)
            .withf(|saved: &DigitalRollingStock| {
                saved.decoder_id == Some(decoder(OLD))
                    && matches!(
                        saved.pending_events.as_slice(),
                        [DigitalRollingStockEvent::DccAddressChanged { dcc_address: None }]
                    )
            })
            .returning(|_| Ok(()));
        let mut uow = FakeUow::new(mock).with_stock(stock_of(1));
        let input = UpdateDigitalRollingStockInput {
            dcc_address: None,
            ..input(OLD, 10)
        };

        UpdateDigitalRollingStockUseCase::execute(&mut uow, input)
            .await
            .expect("should save");
    }

    #[tokio::test]
    async fn it_should_return_not_found_when_target_missing() {
        let mut mock = repository(false);
        mock.expect_find_by_id().times(1).returning(|_| Ok(None));
        let mut uow = FakeUow::new(mock).with_stock(stock_of(1));

        let result = UpdateDigitalRollingStockUseCase::execute(&mut uow, input(NEW, 1)).await;

        assert!(matches!(result, Err(DomainError::NotFound { .. })));
    }

    #[tokio::test]
    async fn it_should_reject_duplicate_dcc_address() {
        let mut uow = FakeUow::new(repository(true)).with_stock(stock_of(1));

        let result = UpdateDigitalRollingStockUseCase::execute(&mut uow, input(NEW, 1)).await;

        assert!(matches!(
            result,
            Err(DomainError::Conflict {
                reason: RefusalReason::AddressInUse,
                ..
            })
        ));
    }

    #[tokio::test]
    async fn it_should_refuse_a_decoder_that_is_out_of_stock() {
        let mut uow =
            FakeUow::new(MockDigitalRollingStockRepository::new()).with_stock(stock_of(0));

        let result = UpdateDigitalRollingStockUseCase::execute(&mut uow, input(NEW, 1)).await;

        assert!(matches!(
            result,
            Err(DomainError::Conflict {
                reason: RefusalReason::OutOfStock,
                ..
            })
        ));
    }
}
