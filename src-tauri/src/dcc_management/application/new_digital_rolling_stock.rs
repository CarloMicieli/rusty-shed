use super::decoder_source::takes_from_stock;
use crate::collecting::domain::OwnedRollingStockId;
use crate::core::domain::IdProvider;
use crate::core::domain::domain_error::{DomainError, RefusalReason};
use crate::dcc_management::domain::{
    DccAddress, DccManagementUowExt, DecoderId, DigitalRollingStock, DigitalRollingStockId,
};
use uuid::Uuid;

/// Use case to create a new DigitalRollingStock aggregate.
pub struct NewDigitalRollingStockUseCase;

impl NewDigitalRollingStockUseCase {
    /// Execute the use case to create a new `DigitalRollingStock` aggregate.
    ///
    /// # Parameters
    /// - `unit_of_work`: Unit of work providing repository access required by the use case.
    /// - `id_provider`: Provider used to obtain a new `DigitalRollingStockId`.
    /// - `input`: `NewDigitalRollingStockInput` containing initial aggregate data.
    ///
    /// # Returns
    /// - `Ok(DigitalRollingStockId)` with the created aggregate id on success.
    /// - `Err(DomainError)` when the address is taken, the decoder doesn't fit or is out of
    ///   stock, or persistence fails.
    ///
    /// # Type Parameters
    /// - `U`: Unit-of-work type that implements `DccManagementUowExt` and `Send`.
    /// - `P`: `IdProvider` implementation that yields `DigitalRollingStockId` values.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U, P>(
        unit_of_work: &mut U,
        id_provider: P,
        input: NewDigitalRollingStockInput,
    ) -> Result<DigitalRollingStockId, DomainError>
    where
        U: DccManagementUowExt + Send,
        P: IdProvider<DigitalRollingStockId>,
    {
        let from_stock = takes_from_stock(
            unit_of_work,
            &input.owned_rolling_stock_id,
            input.decoder_id.as_ref(),
        )
        .await?;

        let mut repo = unit_of_work.digital_rolling_stocks_repository();

        let id = input
            .owned_rolling_stock_id
            .as_ref()
            .rsplit(':')
            .next()
            .and_then(|tail| Uuid::parse_str(tail).ok())
            .map(DigitalRollingStockId::from_uuid)
            .unwrap_or_else(|| id_provider.next_id());

        // The vehicle may already use this address itself
        let dup = repo
            .check_address_exists(input.dcc_address, Some(id.clone()))
            .await?;
        if dup.is_duplicate {
            return Err(DomainError::conflict(
                RefusalReason::AddressInUse,
                format!("DCC address {} is already in use", *input.dcc_address),
            ));
        }

        let drs = DigitalRollingStock::new(
            id.clone(),
            input.owned_rolling_stock_id,
            input.dcc_address,
            input.decoder_id,
            from_stock,
        );

        repo.save(drs).await.map(|_| id)
    }
}

/// Input for creating a new digital rolling stock
#[derive(Debug, Clone)]
pub struct NewDigitalRollingStockInput {
    /// The owned rolling stock id associated with the digital rolling stock
    pub owned_rolling_stock_id: OwnedRollingStockId,
    /// The DCC address assigned to the digital rolling stock
    pub dcc_address: DccAddress,
    /// The decoder id assigned to the digital rolling stock, or `None` for an unknown one that
    /// came with it
    pub decoder_id: Option<DecoderId>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collecting::domain::OwnedRollingStockId;
    use crate::core::domain::test_utils::MockIdProvider;
    use crate::dcc_management::application::CheckDuplicateAddressResult;
    use crate::dcc_management::domain::DigitalRollingStockId;
    use crate::dcc_management::domain::MockDigitalRollingStockRepository;
    use crate::dcc_management::domain::{DccAddress, DecoderId};
    use pretty_assertions::assert_eq;
    use uuid::Uuid;

    use crate::dcc_management::application::testing::{FakeUow, stock_of};

    #[tokio::test]
    async fn it_should_create_new_digital_rolling_stock() {
        let mut mock = MockDigitalRollingStockRepository::new();

        mock.expect_check_address_exists()
            .times(1)
            .returning(|_, _| {
                Ok(CheckDuplicateAddressResult {
                    is_duplicate: false,
                    existing_rolling_stock_id: None,
                })
            });

        mock.expect_save()
            .times(1)
            .withf(|drs: &DigitalRollingStock| drs.pending_events.len() == 1)
            .returning(|_| Ok(()));

        let mut uow = FakeUow::new(mock).with_stock(stock_of(1));

        let fixed_id = DigitalRollingStockId::from_uuid(Uuid::new_v4());
        let id_provider = MockIdProvider::new(fixed_id.clone());
        let owned_uuid = Uuid::new_v4();
        let expected_id = DigitalRollingStockId::from_uuid(owned_uuid);

        let input = NewDigitalRollingStockInput {
            owned_rolling_stock_id: OwnedRollingStockId::from(owned_uuid),
            dcc_address: DccAddress::new(123).unwrap(),
            decoder_id: Some(DecoderId::try_from("trn:decoder:acme:d-100").unwrap()),
        };

        let returned = NewDigitalRollingStockUseCase::execute(&mut uow, id_provider, input)
            .await
            .expect("execute should succeed");

        assert_eq!(returned, expected_id);
    }

    #[tokio::test]
    async fn it_should_reject_duplicate_dcc_address() {
        let mut mock = MockDigitalRollingStockRepository::new();

        mock.expect_check_address_exists()
            .times(1)
            .returning(|_, _| {
                Ok(CheckDuplicateAddressResult {
                    is_duplicate: true,
                    existing_rolling_stock_id: None,
                })
            });

        let mut uow = FakeUow::new(mock).with_stock(stock_of(1));

        let fixed_id = DigitalRollingStockId::from_uuid(Uuid::new_v4());
        let id_provider = MockIdProvider::new(fixed_id.clone());

        let input = NewDigitalRollingStockInput {
            owned_rolling_stock_id: OwnedRollingStockId::from(Uuid::new_v4()),
            dcc_address: DccAddress::new(123).unwrap(),
            decoder_id: Some(DecoderId::try_from("trn:decoder:acme:d-100").unwrap()),
        };

        let res = NewDigitalRollingStockUseCase::execute(&mut uow, id_provider, input).await;
        assert!(matches!(res, Err(DomainError::Conflict { .. })));
    }
}
