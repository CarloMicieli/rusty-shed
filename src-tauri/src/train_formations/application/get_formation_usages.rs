use crate::core::domain::domain_error::DomainError;
use crate::train_formations::domain::{FormationUsageView, TrainFormationsUowExt};

/// Lists which formations use which owned vehicles.
pub struct GetFormationUsagesUseCase;

impl GetFormationUsagesUseCase {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U: TrainFormationsUowExt + Send>(
        uow: &mut U,
    ) -> Result<Vec<FormationUsageView>, DomainError> {
        uow.train_formations_repo().get_formation_usages().await
    }
}
