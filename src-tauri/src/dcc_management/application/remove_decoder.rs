use crate::core::domain::domain_error::DomainError;
use crate::dcc_management::domain::{DccManagementUowExt, DigitalRollingStockId};

/// Use case to take the decoder out of a vehicle, which frees its DCC address.
pub struct RemoveDecoderUseCase;

impl RemoveDecoderUseCase {
    /// Execute the use case to remove the decoder of a `DigitalRollingStock`.
    ///
    /// # Parameters
    /// - `unit_of_work`: Unit of work providing repository access required by the use case.
    /// - `input`: `RemoveDecoderInput` containing the target `DigitalRollingStock` id.
    ///
    /// # Returns
    /// - `Ok(())` when the removal is persisted successfully.
    /// - `Err(DomainError)` when the target cannot be found or a repository error occurs.
    ///
    /// # Type Parameters
    /// - `U`: Unit-of-work type that implements `DccManagementUowExt` and `Send`.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        input: RemoveDecoderInput,
    ) -> Result<(), DomainError>
    where
        U: DccManagementUowExt + Send,
    {
        let mut repo = unit_of_work.digital_rolling_stocks_repository();

        let maybe = repo.find_by_id(&input.id).await?;
        let mut drs = maybe.ok_or_else(|| DomainError::NotFound {
            id: crate::core::domain::ErrorId::generate(),
            resource: "DigitalRollingStock".to_string(),
            identifier: input.id.to_string(),
        })?;

        drs.remove_decoder();

        repo.save(drs).await
    }
}

/// Input for removing a decoder
#[derive(Debug, Clone)]
pub struct RemoveDecoderInput {
    /// The digital rolling stock id whose decoder is to be removed
    pub id: DigitalRollingStockId,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collecting::domain::OwnedRollingStockId;
    use crate::dcc_management::application::testing::FakeUow;
    use crate::dcc_management::domain::{
        DccAddress, DecoderId, DigitalRollingStock, DigitalRollingStockEvent,
        MockDigitalRollingStockRepository,
    };
    use uuid::Uuid;

    #[tokio::test]
    async fn it_should_remove_the_decoder_and_emit_event() {
        let id = DigitalRollingStockId::from_uuid(Uuid::new_v4());
        let existing = DigitalRollingStock::reconstitute(
            id.clone(),
            OwnedRollingStockId::from(Uuid::new_v4()),
            Some(DccAddress::new(10).expect("valid address")),
            Some(DecoderId::try_from("trn:decoder:acme:d-100").expect("valid decoder id")),
        );

        let mut mock = MockDigitalRollingStockRepository::new();
        mock.expect_find_by_id()
            .times(1)
            .returning(move |_| Ok(Some(existing.clone())));
        mock.expect_save()
            .times(1)
            .withf(|drs: &DigitalRollingStock| {
                matches!(
                    drs.pending_events.as_slice(),
                    [DigitalRollingStockEvent::DecoderRemoved]
                )
            })
            .returning(|_| Ok(()));

        RemoveDecoderUseCase::execute(&mut FakeUow::new(mock), RemoveDecoderInput { id })
            .await
            .expect("remove decoder should succeed");
    }

    #[tokio::test]
    async fn it_should_return_not_found_when_target_missing() {
        let mut mock = MockDigitalRollingStockRepository::new();
        mock.expect_find_by_id().times(1).returning(|_| Ok(None));

        let input = RemoveDecoderInput {
            id: DigitalRollingStockId::from_uuid(Uuid::new_v4()),
        };
        let res = RemoveDecoderUseCase::execute(&mut FakeUow::new(mock), input).await;
        assert!(matches!(res, Err(DomainError::NotFound { .. })));
    }
}
