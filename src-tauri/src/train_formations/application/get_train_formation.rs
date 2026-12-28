use crate::core::domain::Language;
use crate::core::domain::domain_error::DomainError;
use crate::train_formations::domain::{TrainFormationDetail, TrainFormationsUowExt};

pub struct GetTrainFormationUseCase;

impl GetTrainFormationUseCase {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U: TrainFormationsUowExt + Send>(
        uow: &mut U,
        id: String,
        lang: Language,
    ) -> Result<TrainFormationDetail, DomainError> {
        uow.train_formations_repo()
            .get_formation_detail(&id, lang)
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app_uow::testing::MockAppUow;
    use crate::core::domain::domain_error::DomainError;
    use crate::prototypes::domain::classification::RollingStockCategory;
    use crate::prototypes::domain::prototype::{Prototype, PrototypeView};
    use crate::train_formations::domain::formation::matching::MatchRule;
    use crate::train_formations::domain::formation::train_route::TrainRoute;
    use crate::train_formations::domain::repository::MockTrainFormationsRepository;
    use crate::train_formations::domain::views::{
        FormationElementView, PlaceDetailsView, TrainFormationDetail,
    };
    use pretty_assertions::assert_eq;

    fn make_detail() -> TrainFormationDetail {
        TrainFormationDetail {
            id: "f-1".into(),
            name: "EuroCity".into(),
            category: None,
            start_year: None,
            end_year: None,
            epoch: Some("V".into()),
            notes: None,
            route: TrainRoute::default(),
            sources: vec![],
            elements: vec![FormationElementView {
                id: "el-1".into(),
                position_order: 0,
                prototype: PrototypeView::new(
                    Prototype::for_test("e444", RollingStockCategory::Locomotive, "E.444"),
                    "FS".into(),
                    0,
                    Language::English,
                ),
                owned_rolling_stock_id: None,
                snapshot_series_code: None,
                snapshot_company_name: None,
                assigned_model: None,
                assigned_vehicle: None,
                stock_not_found: false,
                traction_override: 0,
                match_rule: MatchRule::default(),
                details: PlaceDetailsView::default(),
                loads: Vec::new(),
                loads_too_long: None,
                is_traction_slot: true,
            }],
            has_traction: true,
        }
    }

    #[tokio::test]
    async fn it_should_return_the_formation_detail() {
        let mut repo = MockTrainFormationsRepository::new();
        repo.expect_get_formation_detail()
            .times(1)
            .return_once(|_, _| Ok(make_detail()));

        let mut uow = MockAppUow::new().with_train_formations_repo(repo);
        let result =
            GetTrainFormationUseCase::execute(&mut uow, "f-1".into(), Language::English).await;

        assert!(result.is_ok(), "{result:?}");
        assert_eq!(result.unwrap().elements.len(), 1);
    }

    #[tokio::test]
    async fn it_should_propagate_not_found() {
        let mut repo = MockTrainFormationsRepository::new();
        repo.expect_get_formation_detail()
            .times(1)
            .returning(|id, _| {
                Err(DomainError::NotFound {
                    id: crate::core::domain::ErrorId::generate(),
                    resource: "TrainFormation".into(),
                    identifier: id.into(),
                })
            });

        let mut uow = MockAppUow::new().with_train_formations_repo(repo);
        let result =
            GetTrainFormationUseCase::execute(&mut uow, "f-missing".into(), Language::English)
                .await;

        assert!(matches!(result, Err(DomainError::NotFound { .. })));
    }
}
