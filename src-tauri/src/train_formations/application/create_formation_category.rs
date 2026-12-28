use crate::core::domain::domain_error::{DomainError, RefusalReason};
use crate::train_formations::domain::formation_category::formation_category::category_name;
use crate::train_formations::domain::{
    FormationCategoryView, TrainFormationsRepository, TrainFormationsUowExt,
};

pub struct CreateFormationCategoryUseCase;

impl CreateFormationCategoryUseCase {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U: TrainFormationsUowExt + Send>(
        uow: &mut U,
        name: String,
    ) -> Result<FormationCategoryView, DomainError> {
        let id = uuid::Uuid::new_v4().to_string();
        let name = category_name(&name)?;
        let mut repo = uow.train_formations_repo();
        ensure_free_name(&mut *repo, &name, &id).await?;
        repo.create_formation_category(&id, &name).await
    }
}

/// Refuses the name of another category, whatever the case of the letters.
pub(super) async fn ensure_free_name(
    repo: &mut dyn TrainFormationsRepository,
    name: &str,
    id: &str,
) -> Result<(), DomainError> {
    if repo.find_category_with_name(name, id).await?.is_some() {
        return Err(DomainError::business_rule(
            RefusalReason::DuplicateName,
            "A category with this name already exists",
        ));
    }
    Ok(())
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
        repo.expect_find_category_with_name()
            .returning(|_, _| Ok(None));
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
