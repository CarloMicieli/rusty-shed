use crate::core::domain::domain_error::{DomainError, RefusalReason};
use crate::train_formations::domain::formation::train_formation::TrainFormation;
use crate::train_formations::domain::formation::train_route::TrainRoute;
use crate::train_formations::domain::{TrainFormationView, TrainFormationsUowExt};

pub struct CreateTrainFormationUseCase;

impl CreateTrainFormationUseCase {
    #[allow(clippy::too_many_arguments)]
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U: TrainFormationsUowExt + Send>(
        uow: &mut U,
        name: String,
        category_id: Option<String>,
        start_year: Option<i32>,
        end_year: Option<i32>,
        epoch: Option<String>,
        notes: Option<String>,
        route: TrainRoute,
    ) -> Result<TrainFormationView, DomainError> {
        let id = uuid::Uuid::new_v4().to_string();
        let mut formation = TrainFormation::create(id.clone(), name)?;

        formation.update_metadata(category_id, start_year, end_year, epoch, notes)?;
        formation.set_route(route);

        let mut repo = uow.train_formations_repo();
        if repo
            .find_formation_with_name(&formation.name, &id)
            .await?
            .is_some()
        {
            return Err(DomainError::business_rule(
                RefusalReason::DuplicateName,
                "A formation with this name already exists",
            ));
        }
        repo.save_formation(&formation).await?;
        repo.get_formation_view(&id).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app_uow::testing::MockAppUow;
    use crate::train_formations::domain::repository::MockTrainFormationsRepository;
    use crate::train_formations::domain::views::TrainFormationView;
    use pretty_assertions::assert_eq;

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

    #[test]
    fn it_should_reject_an_empty_name_in_the_domain() {
        let result =
            crate::train_formations::domain::formation::train_formation::TrainFormation::create(
                "f-1".into(),
                "".into(),
            );
        assert!(result.is_err(), "empty name must fail domain validation");
    }

    #[tokio::test]
    async fn it_should_return_the_view() {
        let mut repo = MockTrainFormationsRepository::new();
        repo.expect_find_formation_with_name()
            .returning(|_, _| Ok(None));
        repo.expect_save_formation().times(1).returning(|_| Ok(()));
        repo.expect_get_formation_view()
            .times(1)
            .returning(|_| Ok(make_view("f-1", "EuroCity Gottardo")));

        let mut uow = MockAppUow::new().with_train_formations_repo(repo);
        let result = CreateTrainFormationUseCase::execute(
            &mut uow,
            "EuroCity Gottardo".into(),
            None,
            Some(1975),
            Some(1985),
            Some("IV".into()),
            None,
            TrainRoute::default(),
        )
        .await;

        assert!(result.is_ok(), "valid args must succeed: {result:?}");
        assert_eq!(result.unwrap().name, "EuroCity Gottardo");
    }

    #[tokio::test]
    async fn it_should_propagate_a_repository_error() {
        let mut repo = MockTrainFormationsRepository::new();
        repo.expect_find_formation_with_name()
            .returning(|_, _| Ok(None));
        repo.expect_save_formation().times(1).returning(|_| {
            Err(crate::core::domain::domain_error::DomainError::infrastructure("db down"))
        });

        let mut uow = MockAppUow::new().with_train_formations_repo(repo);
        let result = CreateTrainFormationUseCase::execute(
            &mut uow,
            "EuroCity".into(),
            None,
            None,
            None,
            None,
            None,
            TrainRoute::default(),
        )
        .await;
        assert!(result.is_err());
    }
}
