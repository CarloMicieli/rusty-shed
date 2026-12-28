use crate::core::domain::domain_error::{DomainError, RefusalReason};
use crate::train_formations::domain::TrainFormationsUowExt;

pub struct DeleteFormationCategoryUseCase;

impl DeleteFormationCategoryUseCase {
    /// Deletes a category of the user, unless a formation has it.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U: TrainFormationsUowExt + Send>(
        uow: &mut U,
        id: String,
    ) -> Result<(), DomainError> {
        let mut repo = uow.train_formations_repo();
        repo.find_category(&id).await?.ensure_custom()?;
        // The database would only take the category away from the formations
        if repo.is_category_in_use(&id).await? {
            return Err(DomainError::business_rule(
                RefusalReason::InUse,
                "The category is used by a formation",
            ));
        }
        repo.delete_formation_category(&id).await
    }
}
