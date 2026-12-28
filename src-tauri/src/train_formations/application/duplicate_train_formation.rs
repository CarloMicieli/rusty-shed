use crate::core::domain::domain_error::DomainError;
use crate::train_formations::domain::formation::formation_source::FormationSource;
use crate::train_formations::domain::formation::train_formation::numbered_name;
use crate::train_formations::domain::{TrainFormationView, TrainFormationsUowExt};
use uuid::Uuid;

/// Copies a formation with all its places, under the first numbered name that is free.
pub struct DuplicateTrainFormationUseCase;

impl DuplicateTrainFormationUseCase {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U: TrainFormationsUowExt + Send>(
        uow: &mut U,
        formation_id: String,
        with_models: bool,
    ) -> Result<TrainFormationView, DomainError> {
        let mut repo = uow.train_formations_repo();
        let original = repo.find_formation_by_id(&formation_id).await?;
        let id = Uuid::new_v4().to_string();

        let mut number = 2;
        let mut name = numbered_name(&original.name, number);
        while repo.find_formation_with_name(&name, &id).await?.is_some() {
            number += 1;
            name = numbered_name(&original.name, number);
        }

        let copy =
            original.duplicate(id.clone(), name, with_models, || Uuid::new_v4().to_string())?;
        repo.save_formation(&copy).await?;
        for element in copy.elements {
            repo.add_formation_element(&id, element).await?;
        }
        for source in repo.get_formation_sources(&formation_id).await? {
            let source = FormationSource {
                id: Uuid::new_v4().to_string(),
                ..source
            };
            repo.add_formation_source(&id, &source).await?;
        }
        repo.get_formation_view(&id).await
    }
}
