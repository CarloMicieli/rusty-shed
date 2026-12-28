use crate::core::domain::Language;
use crate::core::domain::domain_error::DomainError;
use crate::train_formations::domain::{FormationElementView, TrainFormationsUowExt};

pub struct AssignRollingStockToElementUseCase;

impl AssignRollingStockToElementUseCase {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U: TrainFormationsUowExt + Send>(
        uow: &mut U,
        element_id: String,
        owned_rolling_stock_id: Option<String>,
        lang: Language,
    ) -> Result<FormationElementView, DomainError> {
        let mut repo = uow.train_formations_repo();
        let mut formation = repo.find_formation_by_element_id(&element_id).await?;

        match owned_rolling_stock_id {
            Some(vehicle_id) => {
                let prototype_id = formation.element(&element_id)?.prototype_id.clone();
                let slot = repo.find_slot_requirement(&prototype_id).await?;
                let vehicle = repo.find_owned_vehicle(&vehicle_id).await?;
                formation.assign_rolling_stock(&element_id, &slot, &vehicle)?;
            }
            None => formation.unassign_rolling_stock(&element_id)?,
        }

        repo.save_element_assignment(formation.element(&element_id)?)
            .await?;
        repo.get_formation_element_view(&element_id, lang).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app_uow::testing::MockAppUow;
    use crate::core::domain::domain_error::DomainError;
    use crate::prototypes::domain::classification::RollingStockCategory;
    use crate::prototypes::domain::prototype::{Prototype, PrototypeView};
    use crate::train_formations::domain::formation::assignment::{OwnedVehicle, SlotRequirement};
    use crate::train_formations::domain::formation::formation_element::FormationElement;
    use crate::train_formations::domain::formation::matching::MatchRule;
    use crate::train_formations::domain::formation::place_details::PlaceDetails;
    use crate::train_formations::domain::formation::train_formation::TrainFormation;
    use crate::train_formations::domain::repository::MockTrainFormationsRepository;
    use crate::train_formations::domain::views::{FormationElementView, PlaceDetailsView};
    use pretty_assertions::assert_eq;

    fn make_element_view(id: &str, owned_rolling_stock_id: Option<String>) -> FormationElementView {
        FormationElementView {
            id: id.into(),
            position_order: 0,
            prototype: PrototypeView::new(
                Prototype::for_test("e444", RollingStockCategory::Locomotive, "E.444"),
                "FS".into(),
                0,
                Language::English,
            ),
            owned_rolling_stock_id,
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
        }
    }

    fn make_formation() -> TrainFormation {
        let mut formation =
            TrainFormation::create("f-1".into(), "Test".into()).expect("create formation");
        formation.add_element(FormationElement {
            id: "el-1".into(),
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
    async fn it_should_assign_the_stock_and_return_the_view() {
        let mut repo = MockTrainFormationsRepository::new();
        repo.expect_find_formation_by_element_id()
            .times(1)
            .returning(|_| Ok(make_formation()));
        repo.expect_find_slot_requirement()
            .withf(|prototype_id| prototype_id == "pt-1")
            .times(1)
            .returning(|_| {
                Ok(SlotRequirement {
                    category: RollingStockCategory::Locomotive,
                    series_code: "E.444".into(),
                    company_name: "FS".into(),
                    family_code: None,
                })
            });
        repo.expect_find_owned_vehicle().times(1).returning(|id| {
            Ok(OwnedVehicle {
                id: id.into(),
                category: RollingStockCategory::Locomotive,
                rolling_stock_type: None,
            })
        });
        repo.expect_save_element_assignment()
            .withf(|element| {
                element.owned_rolling_stock_id.as_deref() == Some("ors-1")
                    && element.snapshot.is_some()
            })
            .times(1)
            .returning(|_| Ok(()));
        repo.expect_get_formation_element_view()
            .times(1)
            .returning(|_, _| Ok(make_element_view("el-1", Some("ors-1".into()))));

        let mut uow = MockAppUow::new().with_train_formations_repo(repo);
        let result = AssignRollingStockToElementUseCase::execute(
            &mut uow,
            "el-1".into(),
            Some("ors-1".into()),
            Language::English,
        )
        .await;

        assert!(result.is_ok(), "{result:?}");
        assert_eq!(
            result.unwrap().owned_rolling_stock_id.as_deref(),
            Some("ors-1")
        );
    }

    #[tokio::test]
    async fn it_should_propagate_a_repository_error() {
        let mut repo = MockTrainFormationsRepository::new();
        repo.expect_find_formation_by_element_id()
            .times(1)
            .returning(|_| Ok(make_formation()));
        repo.expect_save_element_assignment()
            .times(1)
            .returning(|_| Err(DomainError::infrastructure("db down")));

        let mut uow = MockAppUow::new().with_train_formations_repo(repo);
        let result = AssignRollingStockToElementUseCase::execute(
            &mut uow,
            "el-1".into(),
            None,
            Language::English,
        )
        .await;

        assert!(matches!(result, Err(DomainError::Infrastructure { .. })));
    }
}
