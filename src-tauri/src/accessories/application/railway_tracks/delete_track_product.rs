use crate::accessories::application::railway_tracks::DeleteTrackProductInput;
use crate::accessories::domain::railway_tracks::TrackProductUowExt;
use crate::core::domain::domain_error::DomainError;

/// Use case for deleting an existing track product.
pub struct DeleteTrackProductUseCase;

impl DeleteTrackProductUseCase {
    /// Executes the use case to delete a track product.
    ///
    /// # Returns
    /// Ok(()) on success, or a domain error if the product does not exist or deletion fails.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute(
        uow: &mut impl TrackProductUowExt,
        input: DeleteTrackProductInput,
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

        repo.delete_track(&input.track_id).await?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::accessories::domain::railway_tracks::{
        MockTrackProductRepository, TrackCode, TrackId, TrackProduct, TrackProductRepository,
        TrackProductUowExt, TrackType,
    };
    use crate::catalog::domain::manufacturer::ManufacturerId;
    use crate::core::domain::metadata::Metadata;

    struct FakeTrackProductUow {
        repo: Option<MockTrackProductRepository>,
    }

    impl FakeTrackProductUow {
        fn new(repo: MockTrackProductRepository) -> Self {
            Self { repo: Some(repo) }
        }
    }

    impl TrackProductUowExt for FakeTrackProductUow {
        fn track_products_repo(&mut self) -> Box<dyn TrackProductRepository + '_> {
            Box::new(
                self.repo
                    .take()
                    .expect("test setup error: repository already taken"),
            )
        }
    }

    fn sample_track_product() -> TrackProduct {
        TrackProduct {
            track_id: TrackId::try_from("trn:track:acme:60100").expect("valid track id"),
            product_code: "60100".to_string(),
            manufacturer_id: ManufacturerId::try_from("trn:manufacturer:acme")
                .expect("valid manufacturer id"),
            with_roadbed: false,
            length: None,
            radius: None,
            track_type: TrackType::Straight,
            track_code: TrackCode::Code83,
            metadata: Metadata::default(),
        }
    }

    #[tokio::test]
    async fn it_should_return_not_found_when_the_track_does_not_exist() {
        let track_id = TrackId::try_from("trn:track:acme:60100").expect("valid track id");

        let mut repo = MockTrackProductRepository::new();
        repo.expect_find_by_id().once().returning(|_| Ok(None));
        repo.expect_delete_track().never();

        let mut uow = FakeTrackProductUow::new(repo);
        let input = DeleteTrackProductInput { track_id };

        let result = DeleteTrackProductUseCase::execute(&mut uow, input).await;

        assert!(
            matches!(result, Err(DomainError::NotFound { .. })),
            "{result:?}"
        );
    }

    #[tokio::test]
    async fn it_should_delete_an_existing_track() {
        let track_id = TrackId::try_from("trn:track:acme:60100").expect("valid track id");
        let expected_track_id = track_id.clone();

        let mut repo = MockTrackProductRepository::new();
        repo.expect_find_by_id()
            .once()
            .returning(|_| Ok(Some(sample_track_product())));
        repo.expect_delete_track()
            .once()
            .withf(move |id| id == &expected_track_id)
            .returning(|_| Ok(()));

        let mut uow = FakeTrackProductUow::new(repo);
        let input = DeleteTrackProductInput { track_id };

        let result = DeleteTrackProductUseCase::execute(&mut uow, input).await;

        assert!(result.is_ok(), "{result:?}");
    }

    #[tokio::test]
    async fn it_should_map_a_repository_delete_error_to_a_domain_error() {
        let track_id = TrackId::try_from("trn:track:acme:60100").expect("valid track id");

        let mut repo = MockTrackProductRepository::new();
        repo.expect_find_by_id()
            .once()
            .returning(|_| Ok(Some(sample_track_product())));
        repo.expect_delete_track()
            .once()
            .returning(|_| Err(DomainError::infrastructure("db write failed".to_string())));

        let mut uow = FakeTrackProductUow::new(repo);
        let input = DeleteTrackProductInput { track_id };

        let result = DeleteTrackProductUseCase::execute(&mut uow, input).await;

        assert!(
            matches!(result, Err(DomainError::Infrastructure { message: ref msg, .. }) if msg.contains("db write failed")),
            "{result:?}"
        );
    }
}
