use crate::core::domain::Language;
use crate::core::domain::domain_error::DomainError;
use crate::train_formations::application::assign_rolling_stock_to_element::AssignRollingStockToElementUseCase;
use crate::train_formations::domain::{FormationElementView, TrainFormationsUowExt};

/// Assigns a vehicle to a slot and frees the slots that it has in all the other formations.
///
/// The caller commits both changes together, or neither of them.
pub struct MoveRollingStockToElementUseCase;

impl MoveRollingStockToElementUseCase {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U: TrainFormationsUowExt + Send>(
        uow: &mut U,
        element_id: String,
        owned_rolling_stock_id: String,
        lang: Language,
    ) -> Result<FormationElementView, DomainError> {
        {
            let mut repo = uow.train_formations_repo();
            let target = repo.find_formation_by_element_id(&element_id).await?;
            for mut formation in repo
                .find_formations_with_vehicle(&owned_rolling_stock_id)
                .await?
            {
                // Its own rules decide about a slot of the same formation
                if formation.id == target.id {
                    continue;
                }
                let freed = formation.release_rolling_stock(&owned_rolling_stock_id)?;
                repo.save_element_assignment(formation.element(&freed)?)
                    .await?;
            }
        }
        AssignRollingStockToElementUseCase::execute(
            uow,
            element_id,
            Some(owned_rolling_stock_id),
            lang,
        )
        .await
    }
}
