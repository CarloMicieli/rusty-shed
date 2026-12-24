use crate::catalog::domain::railway_model::{RailwayModelId, RailwayModelUowExt, TotalLength};
use crate::core::domain::Language;
use crate::core::domain::domain_error::DomainError;

/// Input for [`UpdateRailwayModelTotalLength::execute`].
pub struct UpdateRailwayModelTotalLengthInput {
    /// The railway model to update.
    pub railway_model_id: RailwayModelId,
    /// Length of the whole set, or `None` to clear it.
    pub total_length: Option<TotalLength>,
}

/// Use case that records the length of a whole set, as its maker states it.
pub struct UpdateRailwayModelTotalLength;

impl UpdateRailwayModelTotalLength {
    /// Execute the use case.
    ///
    /// Passing `None` as `total_length` clears the existing value.
    ///
    /// # Errors
    /// - [`DomainError::Validation`] when the model does not have several rolling stocks.
    /// - [`DomainError::NotFound`] when no railway model with the given id exists.
    /// - [`DomainError::Infrastructure`] on database failure.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        input: UpdateRailwayModelTotalLengthInput,
    ) -> Result<(), DomainError>
    where
        U: RailwayModelUowExt + Send,
    {
        let mut repo = unit_of_work.railway_model_repository();

        let mut model = repo
            .find_by_id(&input.railway_model_id, Language::English)
            .await?
            .ok_or_else(|| DomainError::NotFound {
                id: crate::core::domain::ErrorId::generate(),
                resource: "RailwayModel".to_string(),
                identifier: input.railway_model_id.to_string(),
            })?;

        model.update_total_length(input.total_length)?;

        repo.save(&mut model).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::application::testing::FakeUow;
    use crate::catalog::domain::railway_model::MockRailwayModelRepository;

    #[tokio::test]
    async fn it_should_return_not_found_when_the_model_is_missing() {
        let mut mock = MockRailwayModelRepository::new();
        mock.expect_find_by_id().times(1).returning(|_, _| Ok(None));
        mock.expect_save().times(0);
        let mut uow = FakeUow::with_railway_models_repo(mock);

        let result = UpdateRailwayModelTotalLength::execute(
            &mut uow,
            UpdateRailwayModelTotalLengthInput {
                railway_model_id: RailwayModelId::try_from("trn:railway-model:acme:p999")
                    .expect("valid railway model id"),
                total_length: None,
            },
        )
        .await;

        assert!(matches!(result, Err(DomainError::NotFound { .. })));
    }
}
