use crate::core::domain::domain_error::DomainError;
use crate::train_formations::domain::TrainFormationsUowExt;

pub struct RemoveFormationElementUseCase;

impl RemoveFormationElementUseCase {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U: TrainFormationsUowExt + Send>(
        uow: &mut U,
        element_id: String,
    ) -> Result<(), DomainError> {
        uow.train_formations_repo()
            .remove_formation_element(&element_id)
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app_uow::testing::MockAppUow;
    use crate::core::domain::domain_error::DomainError;
    use crate::train_formations::domain::repository::MockTrainFormationsRepository;

    #[tokio::test]
    async fn it_should_remove_the_element() {
        let mut repo = MockTrainFormationsRepository::new();
        repo.expect_remove_formation_element()
            .times(1)
            .returning(|_| Ok(()));

        let mut uow = MockAppUow::new().with_train_formations_repo(repo);
        let result = RemoveFormationElementUseCase::execute(&mut uow, "el-1".into()).await;

        assert!(result.is_ok(), "{result:?}");
    }

    #[tokio::test]
    async fn it_should_propagate_a_repository_error() {
        let mut repo = MockTrainFormationsRepository::new();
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
