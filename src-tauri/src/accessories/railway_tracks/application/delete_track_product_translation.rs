use crate::accessories::railway_tracks::application::DeleteTrackProductTranslationInput;
use crate::accessories::railway_tracks::domain::TrackProductUowExt;
use crate::core::domain::domain_error::DomainError;

/// Use case for deleting one translation for a track product.
pub struct DeleteTrackProductTranslationUseCase;

impl DeleteTrackProductTranslationUseCase {
    /// Executes the use case to delete one translation row.
    ///
    /// # Returns
    /// Ok(()) on success, or a domain error if deletion fails.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute(
        uow: &mut impl TrackProductUowExt,
        input: DeleteTrackProductTranslationInput,
    ) -> Result<(), DomainError> {
        let mut repo = uow.track_products_repo();

        repo.delete_translation(&input.track_id, input.lang).await?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::accessories::railway_tracks::domain::{
        MockTrackProductRepository, TrackId, TrackProductRepository, TrackProductUowExt,
    };
    use crate::core::domain::Language;
    use crate::core::domain::domain_error::DomainError;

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

    #[tokio::test]
    async fn it_should_delete_the_translation_of_the_requested_language() {
        let track_id = TrackId::try_from("trn:track:acme:60100").expect("valid track id");
        let expected_track_id = track_id.clone();

        let mut repo = MockTrackProductRepository::new();
        repo.expect_delete_translation()
            .once()
            .withf(move |id, lang| id == &expected_track_id && *lang == Language::Italian)
            .returning(|_, _| Ok(()));

        let mut uow = FakeTrackProductUow::new(repo);
        let input = DeleteTrackProductTranslationInput {
            track_id,
            lang: Language::Italian,
        };

        let result = DeleteTrackProductTranslationUseCase::execute(&mut uow, input).await;

        assert!(result.is_ok(), "{result:?}");
    }

    #[tokio::test]
    async fn it_should_map_a_repository_error_to_a_domain_error() {
        let track_id = TrackId::try_from("trn:track:acme:60100").expect("valid track id");

        let mut repo = MockTrackProductRepository::new();
        repo.expect_delete_translation()
            .once()
            .returning(|_, _| Err(DomainError::infrastructure("db delete failed".to_string())));

        let mut uow = FakeTrackProductUow::new(repo);
        let input = DeleteTrackProductTranslationInput {
            track_id,
            lang: Language::English,
        };

        let result = DeleteTrackProductTranslationUseCase::execute(&mut uow, input).await;

        assert!(
            matches!(result, Err(DomainError::Infrastructure { message: ref msg, .. }) if msg.contains("db delete failed")),
            "{result:?}"
        );
    }
}
