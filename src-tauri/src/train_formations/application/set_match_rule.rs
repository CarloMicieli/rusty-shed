use crate::core::domain::Language;
use crate::core::domain::domain_error::DomainError;
use crate::train_formations::domain::formation::matching::MatchRule;
use crate::train_formations::domain::{FormationElementView, TrainFormationsUowExt};

/// Chooses whether a place needs its very prototype, or accepts the whole family of it.
pub struct SetMatchRuleUseCase;

impl SetMatchRuleUseCase {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U: TrainFormationsUowExt + Send>(
        uow: &mut U,
        element_id: String,
        match_rule: MatchRule,
        lang: Language,
    ) -> Result<FormationElementView, DomainError> {
        let mut repo = uow.train_formations_repo();
        let mut formation = repo.find_formation_by_element_id(&element_id).await?;
        let prototype_id = formation.element(&element_id)?.prototype_id.clone();
        let slot = repo.find_slot_requirement(&prototype_id).await?;

        formation.set_match_rule(&element_id, match_rule, &slot)?;
        repo.save_element_match_rule(formation.element(&element_id)?)
            .await?;
        repo.get_formation_element_view(&element_id, lang).await
    }
}
