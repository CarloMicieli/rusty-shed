use crate::core::domain::domain_error::{DomainError, RefusalReason};
use crate::train_formations::domain::formation::train_formation::is_same_name;
use crate::train_formations::domain::formation::train_route::TrainRoute;
use crate::train_formations::domain::{TrainFormationView, TrainFormationsUowExt};

pub struct UpdateTrainFormationUseCase;

impl UpdateTrainFormationUseCase {
    #[allow(clippy::too_many_arguments)]
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U: TrainFormationsUowExt + Send>(
        uow: &mut U,
        id: String,
        name: Option<String>,
        category_id: Option<String>,
        start_year: Option<i32>,
        end_year: Option<i32>,
        epoch: Option<String>,
        notes: Option<String>,
        route: TrainRoute,
    ) -> Result<TrainFormationView, DomainError> {
        let mut repo = uow.train_formations_repo();
        let mut formation = repo.find_formation_by_id(&id).await?;

        if let Some(name) = name {
            // Formations that share a name already, from before this check, can still be edited
            if !is_same_name(&name, &formation.name)
                && repo.find_formation_with_name(&name, &id).await?.is_some()
            {
                return Err(DomainError::business_rule(
                    RefusalReason::DuplicateName,
                    "A formation with this name already exists",
                ));
            }
            formation.rename(name)?;
        }

        formation.update_metadata(category_id, start_year, end_year, epoch, notes)?;
        formation.set_route(route);

        repo.save_formation(&formation).await?;
        repo.get_formation_view(&id).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app_uow::testing::MockAppUow;
    use crate::core::domain::domain_error::DomainError;
    use crate::core::domain::metadata::Metadata;
    use crate::train_formations::domain::formation::train_formation::TrainFormation;
    use crate::train_formations::domain::repository::MockTrainFormationsRepository;
    use crate::train_formations::domain::views::TrainFormationView;
    use pretty_assertions::assert_eq;

    fn empty_formation(id: &str) -> TrainFormation {
        TrainFormation {
            id: id.into(),
            name: "Test Formation".into(),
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

    fn make_view(id: &str, name: &str) -> TrainFormationView {
        TrainFormationView {
            id: id.into(),
            name: name.into(),
            category: None,
            start_year: None,
            end_year: None,
            epoch: None,
            notes: None,
            route: TrainRoute::default(),
            element_count: 0,
            has_traction: false,
        }
    }

    #[tokio::test]
    async fn it_should_propagate_not_found() {
        let mut repo = MockTrainFormationsRepository::new();
        repo.expect_find_formation_by_id().times(1).returning(|id| {
            Err(DomainError::NotFound {
                id: crate::core::domain::ErrorId::generate(),
                resource: "TrainFormation".into(),
                identifier: id.to_string(),
            })
        });

        let mut uow = MockAppUow::new().with_train_formations_repo(repo);
        let result = UpdateTrainFormationUseCase::execute(
            &mut uow,
            "non-existent".into(),
            Some("New Name".into()),
            None,
            None,
            None,
            None,
            None,
            TrainRoute::default(),
        )
        .await;

        assert!(
            matches!(result, Err(DomainError::NotFound { .. })),
            "must propagate NotFound, got {result:?}"
        );
    }

    #[tokio::test]
    async fn it_should_return_the_updated_view() {
        let formation = empty_formation("f-1");

        let mut repo = MockTrainFormationsRepository::new();
        repo.expect_find_formation_by_id()
            .times(1)
            .return_once(|_| Ok(formation));
        repo.expect_find_formation_with_name()
            .withf(|name, except| name == "Renamed" && except == "f-1")
            .returning(|_, _| Ok(None));
        repo.expect_save_formation().times(1).returning(|_| Ok(()));
        repo.expect_get_formation_view()
            .times(1)
            .returning(|_| Ok(make_view("f-1", "Renamed")));

        let mut uow = MockAppUow::new().with_train_formations_repo(repo);
        let result = UpdateTrainFormationUseCase::execute(
            &mut uow,
            "f-1".into(),
            Some("Renamed".into()),
            None,
            None,
            None,
            None,
            None,
            TrainRoute::default(),
        )
        .await;

        assert!(result.is_ok(), "{result:?}");
        assert_eq!(result.unwrap().name, "Renamed");
    }
}
