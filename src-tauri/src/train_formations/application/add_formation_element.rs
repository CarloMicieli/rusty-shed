use crate::core::domain::Language;
use crate::core::domain::domain_error::DomainError;
use crate::train_formations::domain::formation::formation_element::FormationElement;
use crate::train_formations::domain::formation::matching::MatchRule;
use crate::train_formations::domain::formation::place_details::PlaceDetails;
use crate::train_formations::domain::{FormationElementView, TrainFormationsUowExt};
use uuid::Uuid;

pub struct AddFormationElementUseCase;

impl AddFormationElementUseCase {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U: TrainFormationsUowExt + Send>(
        uow: &mut U,
        formation_id: String,
        prototype_id: String,
        owned_rolling_stock_id: Option<String>,
        match_rule: MatchRule,
        lang: Language,
    ) -> Result<FormationElementView, DomainError> {
        let element_id = Uuid::new_v4().to_string();

        let mut repo = uow.train_formations_repo();

        let mut formation = repo.find_formation_by_id(&formation_id).await?;
        let slot = repo.find_slot_requirement(&prototype_id).await?;

        formation.add_element(FormationElement {
            id: element_id.clone(),
            prototype_id,
            owned_rolling_stock_id: None,
            snapshot: None,
            position_order: formation.elements.len() as i32,
            traction_override: 0,
            match_rule: MatchRule::default(),
            details: PlaceDetails::default(),
        });
        formation.set_match_rule(&element_id, match_rule, &slot)?;
        if let Some(vehicle_id) = owned_rolling_stock_id {
            let vehicle = repo.find_owned_vehicle(&vehicle_id).await?;
            formation.assign_rolling_stock(&element_id, &slot, &vehicle)?;
        }

        let element = formation.element(&element_id)?.clone();
        repo.add_formation_element(&formation_id, element).await?;
        repo.get_formation_element_view(&element_id, lang).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app_uow::testing::MockAppUow;
    use crate::core::domain::metadata::Metadata;
    use crate::prototypes::domain::classification::RollingStockCategory;
    use crate::prototypes::domain::prototype::{Prototype, PrototypeView};
    use crate::train_formations::domain::formation::assignment::SlotRequirement;
    use crate::train_formations::domain::formation::train_formation::TrainFormation;
    use crate::train_formations::domain::repository::MockTrainFormationsRepository;
    use crate::train_formations::domain::views::{FormationElementView, PlaceDetailsView};

    fn empty_formation(id: &str) -> TrainFormation {
        TrainFormation {
            id: id.into(),
            name: "Test".into(),
            category_id: None,
            start_year: None,
            end_year: None,
            epoch: None,
            notes: None,
            elements: vec![],
            pending_events: vec![],
            metadata: Metadata::default(),
        }
    }

    fn make_element_view(id: &str) -> FormationElementView {
        FormationElementView {
            id: id.into(),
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
            is_traction_slot: true,
        }
    }

    #[tokio::test]
    async fn it_should_return_the_element_view() {
        let formation = empty_formation("f-1");
        let element_view = make_element_view("el-new");

        let mut repo = MockTrainFormationsRepository::new();
        repo.expect_find_formation_by_id()
            .times(1)
            .return_once(|_| Ok(formation));
        repo.expect_find_slot_requirement()
            .times(1)
            .return_once(|_| {
                Ok(SlotRequirement {
                    category: RollingStockCategory::Locomotive,
                    series_code: "E.444".into(),
                    company_name: "FS".into(),
                    family_code: None,
                })
            });
        repo.expect_add_formation_element()
            .times(1)
            .returning(|_, _| Ok(()));
        repo.expect_get_formation_element_view()
            .times(1)
            .return_once(|_, _| Ok(element_view));

        let mut uow = MockAppUow::new().with_train_formations_repo(repo);
        let result = AddFormationElementUseCase::execute(
            &mut uow,
            "f-1".into(),
            "pt-1".into(),
            None,
            MatchRule::default(),
            Language::English,
        )
        .await;
        assert!(result.is_ok(), "{result:?}");
    }
}
