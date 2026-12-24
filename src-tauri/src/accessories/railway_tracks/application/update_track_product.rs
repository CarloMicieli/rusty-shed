use crate::accessories::railway_tracks::application::UpdateTrackProductInput;
use crate::accessories::railway_tracks::domain::{TrackProduct, TrackProductUowExt};
use crate::core::domain::domain_error::DomainError;
use crate::core::domain::metadata::Metadata;

/// Use case for updating an existing track product in the catalog.
pub struct UpdateTrackProductUseCase;

impl UpdateTrackProductUseCase {
    /// Executes the use case to update a track product.
    ///
    /// # Returns
    /// Ok(()) on success, or a domain error if the product does not exist or update fails.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute(
        uow: &mut impl TrackProductUowExt,
        input: UpdateTrackProductInput,
    ) -> Result<(), DomainError> {
        let mut repo = uow.track_products_repo();

        let existing = repo.find_by_id(&input.track_id).await?;
        if existing.is_none() {
            return Err(DomainError::NotFound {
                id: crate::core::domain::ErrorId::generate(),
                resource: "TrackProduct".to_string(),
                identifier: input.track_id.to_string(),
            });
        }

        let track_product = TrackProduct {
            track_id: input.track_id,
            product_code: input.product_code,
            manufacturer_id: input.manufacturer_id,
            with_roadbed: input.with_roadbed,
            length: input.length,
            radius: input.radius,
            track_type: input.track_type,
            track_code: input.track_code,
            metadata: Metadata::default(),
        };

        repo.update_track(&track_product).await?;

        Ok(())
    }
}
