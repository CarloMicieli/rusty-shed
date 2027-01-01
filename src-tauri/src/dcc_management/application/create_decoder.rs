use crate::core::domain::domain_error::{DomainError, RefusalReason};
use crate::dcc_management::domain::{DccManagementUowExt, Decoder, DecoderDetails, DecoderId};

/// Use case to add a decoder that the app does not come with.
pub struct CreateDecoderUseCase;

impl CreateDecoderUseCase {
    /// Adds the decoder and returns its id.
    ///
    /// # Errors
    /// - a validation error when the product code has no letters or digits;
    /// - a conflict when the manufacturer already has a decoder with the code.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        details: DecoderDetails,
    ) -> Result<DecoderId, DomainError>
    where
        U: DccManagementUowExt + Send,
    {
        let decoder = Decoder::new(details)?;
        let mut repo = unit_of_work.digital_rolling_stocks_repository();
        if repo.has_decoder(&decoder).await? {
            return Err(DomainError::conflict(
                RefusalReason::DuplicateCode,
                "The manufacturer already has a decoder with this product code",
            ));
        }
        repo.insert_decoder(&decoder).await?;
        Ok(decoder.id)
    }
}
