use crate::core::domain::domain_error::DomainError;
use crate::train_formations::domain::TrainFormationsUowExt;
use crate::train_formations::domain::formation::formation_element::RemovedElement;

/// Removes a place from its formation, and returns what is needed to put it back.
pub struct RemoveFormationElementUseCase;

impl RemoveFormationElementUseCase {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U: TrainFormationsUowExt + Send>(
        uow: &mut U,
        element_id: String,
    ) -> Result<RemovedElement, DomainError> {
        let mut repo = uow.train_formations_repo();
        let formation = repo.find_formation_by_element_id(&element_id).await?;
        let element = formation.element(&element_id)?.clone();
        repo.remove_formation_element(&element_id).await?;
        Ok(RemovedElement {
            formation_id: formation.id,
            element,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app_uow::testing::MockAppUow;
    use crate::core::domain::domain_error::DomainError;
    use crate::train_formations::domain::formation::formation_element::FormationElement;
    use crate::train_formations::domain::formation::matching::MatchRule;
    use crate::train_formations::domain::formation::place_details::PlaceDetails;
    use crate::train_formations::domain::formation::train_formation::TrainFormation;
    use crate::train_formations::domain::repository::MockTrainFormationsRepository;
    use pretty_assertions::assert_eq;

    fn formation_with(element_id: &str) -> TrainFormation {
        let mut formation =
            TrainFormation::create("f-1".into(), "Test".into()).expect("create formation");
        formation.add_element(FormationElement {
            id: element_id.into(),
            prototype_id: "pt-1".into(),
            owned_rolling_stock_id: None,
            snapshot: None,
            position_order: 0,
            traction_override: 0,
            match_rule: MatchRule::default(),
            details: PlaceDetails::default(),
            loads: Vec::new(),
        });
        formation
    }

    #[tokio::test]
    async fn it_should_remove_the_element() {
        let mut repo = MockTrainFormationsRepository::new();
        repo.expect_find_formation_by_element_id()
            .returning(|id| Ok(formation_with(id)));
        repo.expect_remove_formation_element()
            .times(1)
            .returning(|_| Ok(()));

        let mut uow = MockAppUow::new().with_train_formations_repo(repo);
        let result = RemoveFormationElementUseCase::execute(&mut uow, "el-1".into()).await;

        let removed = result.expect("remove");
        assert_eq!(removed.formation_id, "f-1");
        assert_eq!(removed.element.id, "el-1");
    }

    #[tokio::test]
    async fn it_should_propagate_a_repository_error() {
        let mut repo = MockTrainFormationsRepository::new();
        repo.expect_find_formation_by_element_id()
            .returning(|id| Ok(formation_with(id)));
        repo.expect_remove_formation_element()
            .times(1)
            .returning(|_| {
                Err(DomainError::NotFound {
                    id: crate::core::domain::ErrorId::generate(),
                    resource: "FormationElement".into(),
                    identifier: "el-404".into(),
                })
            });

        let mut uow = MockAppUow::new().with_train_formations_repo(repo);
        let result = RemoveFormationElementUseCase::execute(&mut uow, "el-404".into()).await;

        assert!(matches!(result, Err(DomainError::NotFound { .. })));
    }
}
