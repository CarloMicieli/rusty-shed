use crate::core::domain::domain_error::DomainError;
use crate::train_formations::domain::{FormationCategoryView, TrainFormationsUowExt};

pub struct CreateFormationCategoryUseCase;

impl CreateFormationCategoryUseCase {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U: TrainFormationsUowExt + Send>(
        uow: &mut U,
        name: String,
    ) -> Result<FormationCategoryView, DomainError> {
        let id = uuid::Uuid::new_v4().to_string();
        uow.train_formations_repo()
            .create_formation_category(&id, &name)
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app_uow::testing::MockAppUow;
    use crate::train_formations::domain::repository::MockTrainFormationsRepository;
    use crate::train_formations::domain::views::FormationCategoryView;
    use pretty_assertions::assert_eq;

    fn make_category(id: &str, name: &str) -> FormationCategoryView {
        FormationCategoryView {
            id: id.into(),
            name: name.into(),
            is_custom: true,
        }
    }

    #[tokio::test]
    async fn it_should_return_the_category_view() {
        let cat = make_category("cat-new", "Freight Consists");
        let mut repo = MockTrainFormationsRepository::new();
        repo.expect_create_formation_category()
            .times(1)
            .return_once(|_, _| Ok(cat));

        let mut uow = MockAppUow::new().with_train_formations_repo(repo);
        let result =
            CreateFormationCategoryUseCase::execute(&mut uow, "Freight Consists".into()).await;
        assert!(result.is_ok(), "{result:?}");
        assert_eq!(result.unwrap().name, "Freight Consists");
    }
}
