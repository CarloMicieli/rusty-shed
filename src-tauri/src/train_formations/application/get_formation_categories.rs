use crate::core::domain::domain_error::DomainError;
use crate::train_formations::domain::{FormationCategoryView, TrainFormationsUowExt};

pub struct GetFormationCategoriesUseCase;

impl GetFormationCategoriesUseCase {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U: TrainFormationsUowExt + Send>(
        uow: &mut U,
    ) -> Result<Vec<FormationCategoryView>, DomainError> {
        uow.train_formations_repo().get_all_categories().await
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
    async fn it_should_return_the_categories() {
        let cat = make_category("cat-1", "EMU Trains");
        let mut repo = MockTrainFormationsRepository::new();
        repo.expect_get_all_categories()
            .times(1)
            .return_once(|| Ok(vec![cat]));

        let mut uow = MockAppUow::new().with_train_formations_repo(repo);
        let result = GetFormationCategoriesUseCase::execute(&mut uow).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 1);
    }
}
