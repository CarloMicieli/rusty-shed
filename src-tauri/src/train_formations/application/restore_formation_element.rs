use crate::core::domain::Language;
use crate::core::domain::domain_error::DomainError;
use crate::train_formations::domain::formation::formation_element::RemovedElement;
use crate::train_formations::domain::{FormationElementView, TrainFormationsUowExt};

/// Undoes the removal of a place: it comes back where it was, with its model and its details.
pub struct RestoreFormationElementUseCase;

impl RestoreFormationElementUseCase {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U: TrainFormationsUowExt + Send>(
        uow: &mut U,
        removed: RemovedElement,
        lang: Language,
    ) -> Result<FormationElementView, DomainError> {
        let RemovedElement {
            formation_id,
            element,
        } = removed;
        let mut repo = uow.train_formations_repo();
        let mut formation = repo.find_formation_by_id(&formation_id).await?;
        // The repository only appends
        let mut last = element.clone();
        last.position_order = formation.elements.len() as i32;
        let order = formation.restore_element(element)?;

        let id = last.id.clone();
        repo.add_formation_element(&formation_id, last).await?;
        repo.reorder_formation_elements(&formation_id, order)
            .await?;
        repo.get_formation_element_view(&id, lang).await
    }
}
