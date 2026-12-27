use crate::catalog::domain::railway_company::RailwayCompanyId;
use crate::core::domain::domain_error::{DomainError, RefusalReason};
use crate::core::domain::{Language, LocalizedText};
use crate::prototypes::application::manage_prototypes::check_deletable;
use crate::prototypes::domain::livery::{Livery, LiveryId, LiveryUowExt, LiveryView};

/// Use case that lists every livery.
pub struct GetLiveries;

impl GetLiveries {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U: LiveryUowExt + Send>(
        unit_of_work: &mut U,
        lang: Language,
    ) -> Result<Vec<LiveryView>, DomainError> {
        unit_of_work.livery_repository().find_views(lang).await
    }
}

/// Use case that adds a livery to a railway company.
pub struct CreateLivery;

impl CreateLivery {
    /// Fails with [`DomainError::Conflict`] when the company has a livery with one of the names.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U: LiveryUowExt + Send>(
        unit_of_work: &mut U,
        railway_company_id: &RailwayCompanyId,
        name: LocalizedText,
    ) -> Result<LiveryId, DomainError> {
        let company = RailwayCompanyId::try_from(railway_company_id.as_ref())
            .map_err(|error| DomainError::validation(error.to_string()))?;
        let livery = Livery::create(company, name)?;

        let mut repository = unit_of_work.livery_repository();
        let others = repository
            .find_by_company(&livery.railway_company_id)
            .await?;
        check_names(&livery, others.iter())?;
        repository.insert(&livery).await?;
        Ok(livery.id)
    }
}

/// Use case that changes the names of a livery, for every rolling stock that has it.
pub struct UpdateLivery;

impl UpdateLivery {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U: LiveryUowExt + Send>(
        unit_of_work: &mut U,
        id: &LiveryId,
        name: LocalizedText,
    ) -> Result<(), DomainError> {
        let mut repository = unit_of_work.livery_repository();
        let mut livery = repository
            .find_by_id(id)
            .await?
            .ok_or_else(|| DomainError::not_found("Livery", id.to_string()))?;
        livery.rename(name)?;
        let others = repository
            .find_by_company(&livery.railway_company_id)
            .await?;
        check_names(&livery, others.iter().filter(|other| other.id != livery.id))?;
        repository.update(&livery).await
    }
}

/// Use case that deletes a livery of the user that no rolling stock has.
pub struct DeleteLivery;

impl DeleteLivery {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U: LiveryUowExt + Send>(
        unit_of_work: &mut U,
        id: &LiveryId,
    ) -> Result<(), DomainError> {
        let mut repository = unit_of_work.livery_repository();
        let livery = repository
            .find_by_id(id)
            .await?
            .ok_or_else(|| DomainError::not_found("Livery", id.to_string()))?;
        check_deletable(livery.is_custom, repository.find_usage_count(id).await?)?;
        repository.delete(id).await
    }
}

/// Two liveries of a company with the same name in a language could not be told apart.
fn check_names<'a>(
    livery: &Livery,
    mut others: impl Iterator<Item = &'a Livery>,
) -> Result<(), DomainError> {
    let taken = others.find(|other| livery.name.values().any(|name| other.is_called(name)));
    match taken {
        Some(other) => Err(DomainError::conflict(
            RefusalReason::DuplicateName,
            format!("The livery {} has the same name", other.code),
        )),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::domain::identifiers::Identifier;
    use crate::prototypes::application::testing::FakeUow;
    use crate::prototypes::domain::livery::MockLiveryRepository;
    use pretty_assertions::assert_eq;

    fn livery(name: &str) -> Livery {
        Livery::create(RailwayCompanyId::new_from_parts(&["fs"]), italian(name)).expect("valid")
    }

    fn italian(name: &str) -> LocalizedText {
        LocalizedText::in_language(Language::Italian, name)
    }

    fn uow_knowing(liveries: Vec<Livery>) -> FakeUow {
        let mut repository = MockLiveryRepository::new();
        let known = liveries.clone();
        repository
            .expect_find_by_id()
            .returning(move |id| Ok(known.iter().find(|livery| livery.id == *id).cloned()));
        repository
            .expect_find_by_company()
            .returning(move |_| Ok(liveries.clone()));
        repository.expect_insert().returning(|_| Ok(()));
        repository.expect_update().returning(|_| Ok(()));
        FakeUow::with_liveries(repository)
    }

    #[tokio::test]
    async fn it_should_allow_a_name_once_per_company() {
        let company = RailwayCompanyId::new_from_parts(&["fs"]);
        let known = livery("Castano / Isabella");

        let mut uow = uow_knowing(vec![known.clone()]);
        let result = CreateLivery::execute(&mut uow, &company, italian("castano isabella")).await;
        assert!(matches!(result, Err(DomainError::Conflict { .. })));

        let mut uow = uow_knowing(vec![known]);
        let id = CreateLivery::execute(&mut uow, &company, italian("Castano"))
            .await
            .expect("another name");
        assert_eq!(id.as_ref(), "trn:livery:fs-castano");
    }

    #[tokio::test]
    async fn it_should_let_a_livery_keep_its_name() {
        let known = livery("Castano / Isabella");
        let mut uow = uow_knowing(vec![known.clone()]);
        UpdateLivery::execute(&mut uow, &known.id, italian("Castano/Isabella"))
            .await
            .expect("same livery");
    }

    #[tokio::test]
    async fn it_should_not_change_a_missing_livery() {
        let result = UpdateLivery::execute(
            &mut uow_knowing(vec![]),
            &livery("Rosso").id,
            italian("Blu"),
        )
        .await;
        assert!(matches!(result, Err(DomainError::NotFound { .. })));
    }
}
