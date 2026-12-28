use crate::core::domain::Language;
use crate::core::domain::domain_error::DomainError;
use crate::train_formations::domain::formation::formation_element::FormationElement;
use crate::train_formations::domain::formation::matching::MatchRule;
use crate::train_formations::domain::formation::place_details::PlaceDetails;
use crate::train_formations::domain::{FormationElementView, TrainFormationsUowExt};
use uuid::Uuid;

/// The places to add to a formation: as many as `count`, all with the same prototype.
#[derive(Debug, Clone)]
pub struct NewPlaces {
    pub prototype_id: String,
    /// The first place gets it, as a vehicle can't have two.
    pub owned_rolling_stock_id: Option<String>,
    pub match_rule: MatchRule,
    pub count: usize,
    /// How many vehicles stay in front of them; at the end of the train when missing.
    pub position: Option<usize>,
}

pub struct AddFormationElementUseCase;

impl AddFormationElementUseCase {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U: TrainFormationsUowExt + Send>(
        uow: &mut U,
        formation_id: String,
        places: NewPlaces,
        lang: Language,
    ) -> Result<Vec<FormationElementView>, DomainError> {
        let mut repo = uow.train_formations_repo();

        let mut formation = repo.find_formation_by_id(&formation_id).await?;
        let slot = repo.find_slot_requirement(&places.prototype_id).await?;
        let position = places.position.filter(|at| *at < formation.elements.len());

        let mut added = Vec::with_capacity(places.count);
        for _ in 0..places.count {
            let id = Uuid::new_v4().to_string();
            formation.add_element(FormationElement {
                id: id.clone(),
                prototype_id: places.prototype_id.clone(),
                owned_rolling_stock_id: None,
                snapshot: None,
                position_order: formation.elements.len() as i32,
                traction_override: 0,
                match_rule: MatchRule::default(),
                details: PlaceDetails::default(),
                loads: Vec::new(),
            });
            formation.set_match_rule(&id, places.match_rule, &slot)?;
            added.push(id);
        }
        if let (Some(vehicle_id), Some(first)) = (places.owned_rolling_stock_id, added.first()) {
            let vehicle = repo.find_owned_vehicle(&vehicle_id).await?;
            formation.assign_rolling_stock(first, &slot, &vehicle)?;
        }

        for id in &added {
            let element = formation.element(id)?.clone();
            repo.add_formation_element(&formation_id, element).await?;
        }
        if let Some(position) = position {
            let order = formation.move_elements(&added, position)?;
            repo.reorder_formation_elements(&formation_id, order)
                .await?;
        }

        let mut views = Vec::with_capacity(added.len());
        for id in &added {
            views.push(repo.get_formation_element_view(id, lang).await?);
        }
        Ok(views)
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
    use crate::train_formations::domain::formation::train_route::TrainRoute;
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
            route: TrainRoute::default(),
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
            loads: Vec::new(),
            loads_too_long: None,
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
            NewPlaces {
                prototype_id: "pt-1".into(),
                owned_rolling_stock_id: None,
                match_rule: MatchRule::default(),
                count: 1,
                position: None,
            },
            Language::English,
        )
        .await;
        assert!(result.is_ok(), "{result:?}");
    }
}
