use crate::core::domain::Language;
use crate::core::domain::domain_error::DomainError;
use crate::train_formations::domain::TrainFormationsUowExt;
use crate::train_formations::domain::missing_models::{MissingModelView, group_missing};

/// Lists the vehicles that the formations still need a model of.
pub struct GetMissingModelsUseCase;

impl GetMissingModelsUseCase {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U: TrainFormationsUowExt + Send>(
        uow: &mut U,
        lang: Language,
    ) -> Result<Vec<MissingModelView>, DomainError> {
        let places = uow.train_formations_repo().get_missing_places(lang).await?;
        Ok(group_missing(places))
    }
}
