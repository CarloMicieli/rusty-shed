use super::inputs::{PublicationDetailsInput, PublicationInput};
use crate::core::domain::domain_error::DomainError;
use crate::publications::domain::{
    Book, MagazineIssue, MagazineSeries, MagazineSeriesId, Ownership, Publication,
    PublicationDetails, PublicationId, PublicationRepository, PublicationsUowExt,
};

/// Adds a publication, optionally as owned or wanted, and returns its id.
pub struct CreatePublicationUseCase;

impl CreatePublicationUseCase {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        input: PublicationInput,
        ownership: Option<Ownership>,
    ) -> Result<PublicationId, DomainError>
    where
        U: PublicationsUowExt,
    {
        let mut repo = unit_of_work.publications_repo();
        let ownership = ownership.map(Ownership::validated).transpose()?;
        let details = resolve_details(repo.as_mut(), input.details).await?;

        let mut attempt = 0;
        let id = loop {
            let id = Publication::id_for(&details, attempt);
            if repo.find_by_id(&id).await?.is_none() {
                break id;
            }
            attempt += 1;
        };

        let publication = Publication::new(id, &input.language, input.pages, details)?;
        ensure_unique(repo.as_mut(), &publication).await?;
        repo.insert(&publication).await?;
        if ownership.is_some() {
            repo.set_ownership(&publication.id, ownership.as_ref())
                .await?;
        }
        Ok(publication.id)
    }
}

/// Changes the metadata of a publication; its id and ownership stay the same.
pub struct UpdatePublicationUseCase;

impl UpdatePublicationUseCase {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        id: PublicationId,
        input: PublicationInput,
    ) -> Result<(), DomainError>
    where
        U: PublicationsUowExt,
    {
        let mut repo = unit_of_work.publications_repo();
        let current = repo
            .find_by_id(&id)
            .await?
            .ok_or_else(|| publication_not_found(&id))?
            .publication;

        let details = resolve_details(repo.as_mut(), input.details).await?;
        if details.type_code() != current.details.type_code() {
            return Err(DomainError::business_rule(
                "The type of a publication cannot change",
            ));
        }
        let publication = Publication::new(id, &input.language, input.pages, details)?;
        ensure_unique(repo.as_mut(), &publication).await?;
        repo.update(&publication).await?;
        repo.delete_empty_series().await
    }
}

/// Deletes a publication, and its magazine when that was the last issue.
pub struct DeletePublicationUseCase;

impl DeletePublicationUseCase {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(unit_of_work: &mut U, id: &PublicationId) -> Result<(), DomainError>
    where
        U: PublicationsUowExt,
    {
        let mut repo = unit_of_work.publications_repo();
        if !repo.delete(id).await? {
            return Err(publication_not_found(id));
        }
        repo.delete_empty_series().await
    }
}

/// Marks a publication as owned, wanted or neither, leaving its metadata alone.
pub struct SetPublicationOwnershipUseCase;

impl SetPublicationOwnershipUseCase {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        id: &PublicationId,
        ownership: Option<Ownership>,
    ) -> Result<(), DomainError>
    where
        U: PublicationsUowExt,
    {
        let mut repo = unit_of_work.publications_repo();
        let ownership = ownership.map(Ownership::validated).transpose()?;
        if repo.find_by_id(id).await?.is_none() {
            return Err(publication_not_found(id));
        }
        repo.set_ownership(id, ownership.as_ref()).await
    }
}

/// Renames a magazine, and so all its issues.
pub struct RenameMagazineSeriesUseCase;

impl RenameMagazineSeriesUseCase {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        id: MagazineSeriesId,
        name: &str,
    ) -> Result<(), DomainError>
    where
        U: PublicationsUowExt,
    {
        let mut repo = unit_of_work.publications_repo();
        let series = MagazineSeries::new(id, name)?;
        if repo.find_series_by_id(&series.id).await?.is_none() {
            return Err(DomainError::not_found("Magazine", series.id.to_string()));
        }
        match repo.find_series_by_name(&series.name).await? {
            Some(other) if other.id != series.id => Err(DomainError::conflict(format!(
                "A magazine named '{}' already exists",
                other.name
            ))),
            _ => repo.rename_series(&series).await,
        }
    }
}

fn publication_not_found(id: &PublicationId) -> DomainError {
    DomainError::not_found("Publication", id.to_string())
}

async fn resolve_details(
    repo: &mut dyn PublicationRepository,
    input: PublicationDetailsInput,
) -> Result<PublicationDetails, DomainError> {
    match input {
        PublicationDetailsInput::Book {
            title,
            authors,
            publisher,
            isbn,
            edition,
        } => Book::new(&title, authors, &publisher, isbn, edition).map(PublicationDetails::Book),
        PublicationDetailsInput::Magazine {
            series_name,
            number,
            period,
        } => {
            let series = find_or_create_series(repo, &series_name).await?;
            MagazineIssue::new(series, &number, period).map(PublicationDetails::Magazine)
        }
    }
}

async fn find_or_create_series(
    repo: &mut dyn PublicationRepository,
    name: &str,
) -> Result<MagazineSeries, DomainError> {
    let mut series = MagazineSeries::new(MagazineSeries::id_for(name, 0), name)?;
    if let Some(existing) = repo.find_series_by_name(&series.name).await? {
        return Ok(existing);
    }
    let mut attempt = 0;
    while repo.find_series_by_id(&series.id).await?.is_some() {
        attempt += 1;
        series.id = MagazineSeries::id_for(name, attempt);
    }
    repo.insert_series(&series).await?;
    Ok(series)
}

async fn ensure_unique(
    repo: &mut dyn PublicationRepository,
    publication: &Publication,
) -> Result<(), DomainError> {
    let (same, message) = match &publication.details {
        PublicationDetails::Book(book) => match &book.isbn {
            Some(isbn) => (
                repo.find_id_by_isbn(isbn).await?,
                format!("A book with the ISBN {isbn} already exists"),
            ),
            None => return Ok(()),
        },
        PublicationDetails::Magazine(issue) => (
            repo.find_id_by_issue(&issue.series.id, &issue.number, issue.period.year())
                .await?,
            format!(
                "Issue {} of '{}' already exists",
                issue.number, issue.series.name
            ),
        ),
    };
    match same {
        Some(id) if id != publication.id => Err(DomainError::conflict(message)),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app_uow::testing::MockAppUow;
    use crate::core::domain::identifiers::Identifier;
    use crate::publications::domain::{MockPublicationRepository, PublicationView};

    fn input(isbn: Option<&str>) -> PublicationInput {
        PublicationInput {
            language: "en".to_string(),
            pages: None,
            details: PublicationDetailsInput::Book {
                title: "Steam".to_string(),
                authors: vec!["A".to_string()],
                publisher: "P".to_string(),
                isbn: isbn.map(str::to_string),
                edition: None,
            },
        }
    }

    fn view(id: &PublicationId) -> PublicationView {
        let book = Book::new("Old", vec!["A".to_string()], "P", None, None).unwrap();
        PublicationView {
            publication: Publication::new(id.clone(), "en", None, PublicationDetails::Book(book))
                .unwrap(),
            ownership: None,
        }
    }

    #[tokio::test]
    async fn it_should_find_a_free_identifier() {
        let mut repo = MockPublicationRepository::new();
        repo.expect_find_by_id()
            .times(2)
            .returning(|id| Ok((id.as_ref() == "trn:publication:steam").then(|| view(id))));
        repo.expect_insert().times(1).returning(|_| Ok(()));
        let mut uow = MockAppUow::new().with_publications(repo);

        let id = CreatePublicationUseCase::execute(&mut uow, input(None), None)
            .await
            .unwrap();

        assert_eq!(id.as_ref(), "trn:publication:steam-2");
    }

    #[tokio::test]
    async fn it_should_not_store_an_isbn_already_in_use() {
        let mut repo = MockPublicationRepository::new();
        repo.expect_find_by_id().returning(|id| Ok(Some(view(id))));
        repo.expect_find_id_by_isbn()
            .returning(|_| Ok(Some(PublicationId::new_from_parts(&["other"]))));
        repo.expect_update().times(0);
        let mut uow = MockAppUow::new().with_publications(repo);

        let result = UpdatePublicationUseCase::execute(
            &mut uow,
            PublicationId::new_from_parts(&["steam"]),
            input(Some("9780306406157")),
        )
        .await;

        assert!(matches!(result, Err(DomainError::Conflict { .. })));
    }
}
