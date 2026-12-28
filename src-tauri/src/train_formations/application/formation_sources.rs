//! The sources that the user knows a train from.

use crate::core::domain::domain_error::DomainError;
use crate::train_formations::domain::TrainFormationsUowExt;
use crate::train_formations::domain::formation::formation_source::{
    FormationSource, SourceContent, web_address,
};
use url::Url;
use uuid::Uuid;

/// Adds a source after the ones that a formation has.
pub struct AddFormationSourceUseCase;

impl AddFormationSourceUseCase {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U: TrainFormationsUowExt + Send>(
        uow: &mut U,
        formation_id: String,
        content: SourceContent,
    ) -> Result<FormationSource, DomainError> {
        let source = FormationSource {
            id: Uuid::new_v4().to_string(),
            content: content.checked()?,
        };
        let mut repo = uow.train_formations_repo();
        repo.find_formation_by_id(&formation_id).await?;
        repo.add_formation_source(&formation_id, &source).await?;
        Ok(source)
    }
}

/// Changes what the user wrote about a source.
pub struct UpdateFormationSourceUseCase;

impl UpdateFormationSourceUseCase {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U: TrainFormationsUowExt + Send>(
        uow: &mut U,
        id: String,
        content: SourceContent,
    ) -> Result<FormationSource, DomainError> {
        let mut repo = uow.train_formations_repo();
        let source = FormationSource {
            content: content.checked()?,
            ..repo.find_formation_source(&id).await?
        };
        repo.update_formation_source(&source).await?;
        Ok(source)
    }
}

/// Deletes a source.
pub struct DeleteFormationSourceUseCase;

impl DeleteFormationSourceUseCase {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U: TrainFormationsUowExt + Send>(
        uow: &mut U,
        id: String,
    ) -> Result<(), DomainError> {
        let mut repo = uow.train_formations_repo();
        repo.find_formation_source(&id).await?;
        repo.delete_formation_source(&id).await
    }
}

/// Finds the page that a source links to.
pub struct GetSourceAddressUseCase;

impl GetSourceAddressUseCase {
    /// Checks the link again, as one that is opened must not come from anywhere else.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U: TrainFormationsUowExt + Send>(
        uow: &mut U,
        id: String,
    ) -> Result<Url, DomainError> {
        let source = uow
            .train_formations_repo()
            .find_formation_source(&id)
            .await?;
        web_address(source.content.link.as_deref().unwrap_or_default())
    }
}
