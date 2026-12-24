use crate::accessories::railway_tracks::application::UpsertTrackProductTranslationInput;
use crate::accessories::railway_tracks::domain::TrackProductUowExt;
use crate::core::domain::domain_error::DomainError;

/// Use case for creating or replacing one translation for a track product.
pub struct UpsertTrackProductTranslationUseCase;

impl UpsertTrackProductTranslationUseCase {
    /// Executes the use case to upsert one translation row.
    ///
    /// # Returns
    /// Ok(()) on success, or a domain error if the upsert operation fails.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute(
        uow: &mut impl TrackProductUowExt,
        input: UpsertTrackProductTranslationInput,
    ) -> Result<(), DomainError> {
        let mut repo = uow.track_products_repo();

        repo.upsert_translation(
            &input.track_id,
            input.lang,
            input.description,
            input.details,
        )
        .await?;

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
    async fn it_should_forward_the_translation_payload_to_the_repository() {
        let track_id = TrackId::try_from("trn:track:acme:60100").expect("valid track id");
        let expected_track_id = track_id.clone();

        let mut repo = MockTrackProductRepository::new();
        repo.expect_upsert_translation()
            .once()
            .withf(move |id, lang, description, details| {
                id == &expected_track_id
                    && *lang == Language::English
                    && description.as_deref() == Some("Mainline turnout")
                    && details.as_deref() == Some("Large radius")
            })
            .returning(|_, _, _, _| Ok(()));

        let mut uow = FakeTrackProductUow::new(repo);
        let input = UpsertTrackProductTranslationInput {
            track_id,
            lang: Language::English,
            description: Some("Mainline turnout".to_string()),
            details: Some("Large radius".to_string()),
        };

        let result = UpsertTrackProductTranslationUseCase::execute(&mut uow, input).await;

        assert!(result.is_ok(), "{result:?}");
    }

    #[tokio::test]
    async fn it_should_map_a_repository_upsert_error_to_a_domain_error() {
        let track_id = TrackId::try_from("trn:track:acme:60100").expect("valid track id");

        let mut repo = MockTrackProductRepository::new();
        repo.expect_upsert_translation()
            .once()
            .returning(|_, _, _, _| {
                Err(DomainError::infrastructure("db upsert failed".to_string()))
            });

        let mut uow = FakeTrackProductUow::new(repo);
        let input = UpsertTrackProductTranslationInput {
            track_id,
            lang: Language::Italian,
            description: Some("Scambio".to_string()),
            details: None,
        };

        let result = UpsertTrackProductTranslationUseCase::execute(&mut uow, input).await;

        assert!(
            matches!(result, Err(DomainError::Infrastructure { message: ref msg, .. }) if msg.contains("db upsert failed")),
            "{result:?}"
        );
    }
}
