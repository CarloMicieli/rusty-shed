use crate::catalog::domain::railway_model::{RailwayModelId, RailwayModelUowExt};
use crate::core::domain::{Language, LocalizedText, domain_error::DomainError};

/// Input for [`UpdateRailwayModelTexts::execute`].
pub struct UpdateRailwayModelTextsInput {
    pub railway_model_id: RailwayModelId,
    /// The description, in at least one language.
    pub description: LocalizedText,
    pub details: LocalizedText,
}

/// Use case that replaces the texts of a railway model in every language.
pub struct UpdateRailwayModelTexts;

impl UpdateRailwayModelTexts {
    /// Execute the use case. The texts left blank are removed.
    ///
    /// # Errors
    /// - [`DomainError::NotFound`] when no railway model with the given id exists.
    /// - [`DomainError::Validation`] when there is no description in any language.
    /// - [`DomainError::Infrastructure`] on database failure.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        input: UpdateRailwayModelTextsInput,
    ) -> Result<(), DomainError>
    where
        U: RailwayModelUowExt + Send,
    {
        let mut repo = unit_of_work.railway_model_repository();
        let mut model = repo
            .find_by_id(&input.railway_model_id, Language::default())
            .await?
            .ok_or_else(|| {
                DomainError::not_found("RailwayModel", input.railway_model_id.to_string())
            })?;

        model.update_texts(input.description, input.details)?;

        repo.save(&mut model).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::application::testing::FakeUow;
    use crate::catalog::domain::railway_model::{MockRailwayModelRepository, RailwayModel};
    use fake::{Fake, Faker};

    fn input(description: LocalizedText) -> UpdateRailwayModelTextsInput {
        UpdateRailwayModelTextsInput {
            railway_model_id: RailwayModelId::try_from("trn:railway-model:acme:p100")
                .expect("valid id"),
            description,
            details: LocalizedText::default(),
        }
    }

    #[tokio::test]
    async fn it_should_save_the_texts_without_requiring_english() {
        let mut mock = MockRailwayModelRepository::new();
        mock.expect_find_by_id()
            .returning(|_, _| Ok(Some(Faker.fake::<RailwayModel>())));
        mock.expect_save()
            .withf(|model| model.pending_events.len() == Language::ALL.len())
            .times(1)
            .returning(|_| Ok(()));

        let text = LocalizedText::in_language(Language::Italian, "Locomotiva");
        UpdateRailwayModelTexts::execute(&mut FakeUow::with_railway_models_repo(mock), input(text))
            .await
            .expect("should succeed");
    }

    #[tokio::test]
    async fn it_should_refuse_a_model_without_a_description() {
        let mut mock = MockRailwayModelRepository::new();
        mock.expect_find_by_id()
            .returning(|_, _| Ok(Some(Faker.fake::<RailwayModel>())));

        let result = UpdateRailwayModelTexts::execute(
            &mut FakeUow::with_railway_models_repo(mock),
            input(LocalizedText::default()),
        )
        .await;
        assert!(matches!(result, Err(DomainError::Validation { .. })));
    }

    #[tokio::test]
    async fn it_should_return_not_found_when_the_model_is_missing() {
        let mut mock = MockRailwayModelRepository::new();
        mock.expect_find_by_id().returning(|_, _| Ok(None));

        let text = LocalizedText::in_language(Language::Italian, "Locomotiva");
        let result = UpdateRailwayModelTexts::execute(
            &mut FakeUow::with_railway_models_repo(mock),
            input(text),
        )
        .await;
        assert!(matches!(result, Err(DomainError::NotFound { .. })));
    }
}
