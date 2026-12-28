use super::create_formation_category::ensure_free_name;
use crate::core::domain::domain_error::DomainError;
use crate::train_formations::domain::formation_category::formation_category::category_name;
use crate::train_formations::domain::{FormationCategoryView, TrainFormationsUowExt};

pub struct RenameFormationCategoryUseCase;

impl RenameFormationCategoryUseCase {
    /// Renames a category of the user, also in the formations that have it.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U: TrainFormationsUowExt + Send>(
        uow: &mut U,
        id: String,
        name: String,
    ) -> Result<FormationCategoryView, DomainError> {
        let name = category_name(&name)?;
        let mut repo = uow.train_formations_repo();
        let category = repo.find_category(&id).await?;
        category.ensure_custom()?;
        ensure_free_name(&mut *repo, &name, &id).await?;
        repo.rename_formation_category(&id, &name).await?;
        Ok(FormationCategoryView { name, ..category })
    }
}
