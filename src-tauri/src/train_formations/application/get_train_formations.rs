use crate::core::domain::domain_error::DomainError;
use crate::train_formations::domain::{TrainFormationSummary, TrainFormationsUowExt};

pub struct GetTrainFormationsUseCase;

impl GetTrainFormationsUseCase {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U: TrainFormationsUowExt + Send>(
        uow: &mut U,
    ) -> Result<Vec<TrainFormationSummary>, DomainError> {
        uow.train_formations_repo()
            .get_all_formation_summaries()
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app_uow::testing::MockAppUow;
    use crate::train_formations::domain::formation::train_route::TrainRoute;
    use crate::train_formations::domain::repository::MockTrainFormationsRepository;
    use crate::train_formations::domain::views::TrainFormationSummary;
    use pretty_assertions::assert_eq;

    fn make_summary(id: &str, name: &str) -> TrainFormationSummary {
        TrainFormationSummary {
            id: id.into(),
            name: name.into(),
            category: None,
            start_year: None,
            end_year: None,
            epoch: None,
            route: TrainRoute::default(),
            element_count: 0,
            has_traction: false,
            owned_count: 0,
            planned_count: 0,
        }
    }

    #[tokio::test]
    async fn it_should_return_an_empty_list() {
        let mut repo = MockTrainFormationsRepository::new();
        repo.expect_get_all_formation_summaries()
            .times(1)
            .returning(|| Ok(vec![]));

        let mut uow = MockAppUow::new().with_train_formations_repo(repo);
        let result = GetTrainFormationsUseCase::execute(&mut uow).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_empty());
    }

    #[tokio::test]
    async fn it_should_return_all_summaries() {
        let summary = make_summary("f-1", "Test Formation");
        let mut repo = MockTrainFormationsRepository::new();
        repo.expect_get_all_formation_summaries()
            .times(1)
            .return_once(|| Ok(vec![summary]));

        let mut uow = MockAppUow::new().with_train_formations_repo(repo);
        let result = GetTrainFormationsUseCase::execute(&mut uow).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 1);
    }
}
