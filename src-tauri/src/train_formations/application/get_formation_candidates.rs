use crate::core::domain::Language;
use crate::core::domain::domain_error::DomainError;
use crate::train_formations::domain::{FormationCandidateView, TrainFormationsUowExt};

/// Compares the vehicles at home with what a place in a train asks for.
pub struct GetFormationCandidatesUseCase;

impl GetFormationCandidatesUseCase {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U: TrainFormationsUowExt + Send>(
        uow: &mut U,
        element_id: String,
        lang: Language,
    ) -> Result<Vec<FormationCandidateView>, DomainError> {
        uow.train_formations_repo()
            .get_element_candidates(&element_id, lang)
            .await
    }
}
