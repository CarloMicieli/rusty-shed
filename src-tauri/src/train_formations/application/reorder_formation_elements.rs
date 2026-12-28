use crate::core::domain::Language;
use crate::core::domain::domain_error::{DomainError, RefusalReason};
use crate::train_formations::domain::{TrainFormationDetail, TrainFormationsUowExt};

pub struct ReorderFormationElementsUseCase;

impl ReorderFormationElementsUseCase {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U: TrainFormationsUowExt + Send>(
        uow: &mut U,
        formation_id: String,
        element_ids: Vec<String>,
        lang: Language,
    ) -> Result<TrainFormationDetail, DomainError> {
        let mut repo = uow.train_formations_repo();

        // Verify formation exists and element IDs belong to it
        let formation = repo.find_formation_by_id(&formation_id).await?;
        let existing_ids: std::collections::HashSet<&str> =
            formation.elements.iter().map(|e| e.id.as_str()).collect();

        for eid in &element_ids {
            if !existing_ids.contains(eid.as_str()) {
                return Err(DomainError::NotFound {
                    id: crate::core::domain::ErrorId::generate(),
                    resource: "FormationElement".into(),
                    identifier: eid.clone(),
                });
            }
        }

        if element_ids.len() != formation.elements.len() {
            return Err(DomainError::business_rule(
                RefusalReason::Other,
                "element_ids must contain exactly all elements of the formation",
            ));
        }

        repo.reorder_formation_elements(&formation_id, element_ids)
            .await?;
        repo.get_formation_detail(&formation_id, lang).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app_uow::testing::MockAppUow;
    use crate::core::domain::domain_error::DomainError;
    use crate::core::domain::metadata::Metadata;
    use crate::train_formations::domain::formation::formation_element::FormationElement;
    use crate::train_formations::domain::formation::matching::MatchRule;
    use crate::train_formations::domain::formation::place_details::PlaceDetails;
    use crate::train_formations::domain::formation::train_formation::TrainFormation;
    use crate::train_formations::domain::formation::train_route::TrainRoute;
    use crate::train_formations::domain::repository::MockTrainFormationsRepository;
    use crate::train_formations::domain::views::TrainFormationDetail;

    fn make_formation(id: &str, element_ids: &[&str]) -> TrainFormation {
        let elements = element_ids
            .iter()
            .enumerate()
            .map(|(i, eid)| FormationElement {
                id: eid.to_string(),
                prototype_id: "pt-1".into(),
                owned_rolling_stock_id: None,
                snapshot: None,
                position_order: i as i32,
                traction_override: 0,
                match_rule: MatchRule::default(),
                details: PlaceDetails::default(),
                loads: Vec::new(),
            })
            .collect();
        TrainFormation {
            id: id.into(),
            name: "Test".into(),
            category_id: None,
            start_year: None,
            end_year: None,
            epoch: None,
            notes: None,
            route: TrainRoute::default(),
            elements,
            pending_events: vec![],
            metadata: Metadata::default(),
        }
    }

    fn make_detail(id: &str) -> TrainFormationDetail {
        TrainFormationDetail {
            id: id.into(),
            name: "Test".into(),
            category: None,
            start_year: None,
            end_year: None,
            epoch: None,
            notes: None,
            route: TrainRoute::default(),
            sources: vec![],
            elements: vec![],
            has_traction: false,
        }
    }

    #[tokio::test]
    async fn it_should_reject_an_unknown_element_id() {
        let formation = make_formation("f-1", &["el-1", "el-2"]);
        let mut repo = MockTrainFormationsRepository::new();
        repo.expect_find_formation_by_id()
            .times(1)
            .return_once(|_| Ok(formation));

        let mut uow = MockAppUow::new().with_train_formations_repo(repo);
        let result = ReorderFormationElementsUseCase::execute(
            &mut uow,
            "f-1".into(),
            vec!["el-1".into(), "el-UNKNOWN".into()],
            Language::English,
        )
        .await;

        assert!(
            matches!(result, Err(DomainError::NotFound { .. })),
            "unknown element must return NotFound, got {result:?}"
        );
    }

    #[tokio::test]
    async fn it_should_reject_a_count_mismatch() {
        let formation = make_formation("f-1", &["el-1", "el-2"]);
        let mut repo = MockTrainFormationsRepository::new();
        repo.expect_find_formation_by_id()
            .times(1)
            .return_once(|_| Ok(formation));

        let mut uow = MockAppUow::new().with_train_formations_repo(repo);
        let result = ReorderFormationElementsUseCase::execute(
            &mut uow,
            "f-1".into(),
            vec!["el-1".into()],
            Language::English,
        )
        .await;

        assert!(
            matches!(result, Err(DomainError::BusinessRule { .. })),
            "partial element list must return BusinessRule, got {result:?}"
        );
    }

    #[tokio::test]
    async fn it_should_return_the_detail_after_a_valid_reorder() {
        let formation = make_formation("f-1", &["el-1", "el-2"]);
        let detail = make_detail("f-1");

        let mut repo = MockTrainFormationsRepository::new();
        repo.expect_find_formation_by_id()
            .times(1)
            .return_once(|_| Ok(formation));
        repo.expect_reorder_formation_elements()
            .times(1)
            .returning(|_, _| Ok(()));
        repo.expect_get_formation_detail()
            .times(1)
            .return_once(|_, _| Ok(detail));

        let mut uow = MockAppUow::new().with_train_formations_repo(repo);
        let result = ReorderFormationElementsUseCase::execute(
            &mut uow,
            "f-1".into(),
            vec!["el-2".into(), "el-1".into()],
            Language::English,
        )
        .await;

        assert!(result.is_ok(), "valid reorder must succeed: {result:?}");
    }
}
