use super::inputs::{PublicationDetailsInput, PublicationInput};
use crate::core::domain::domain_error::{DomainError, RefusalReason};
use crate::core::domain::{Language, LocalizedText};
use crate::publications::domain::{
    Book, MagazineIssue, MagazineSeries, MagazineSeriesId, Ownership, Publication,
    PublicationDetails, PublicationEntry, PublicationId, PublicationPurchase,
    PublicationRepository, PublicationStatus, PublicationsUowExt,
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

        let publication =
            Publication::new(id, &input.language, input.pages, input.cover_price, details)?;
        ensure_unique(repo.as_mut(), &publication).await?;
        repo.insert(&publication).await?;
        save_descriptions(
            repo.as_mut(),
            &publication.id,
            &LocalizedText::default(),
            &input.descriptions,
        )
        .await?;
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
            .ok_or_else(|| publication_not_found(&id))?;

        let details = resolve_details(repo.as_mut(), input.details).await?;
        if details.type_code() != current.publication.details.type_code() {
            return Err(DomainError::business_rule(
                RefusalReason::Other,
                "The type of a publication cannot change",
            ));
        }
        let publication =
            Publication::new(id, &input.language, input.pages, input.cover_price, details)?;
        ensure_unique(repo.as_mut(), &publication).await?;
        repo.update(&publication).await?;
        save_descriptions(
            repo.as_mut(),
            &publication.id,
            &current.description,
            &input.descriptions,
        )
        .await?;
        repo.delete_empty_series().await
    }
}

/// Deletes a publication, and its magazine when that was the last issue.
///
/// A publication with a purchase is refused, like a spare part: the money spent would disappear
/// from the budget of a past year.
pub struct DeletePublicationUseCase;

impl DeletePublicationUseCase {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(unit_of_work: &mut U, id: &PublicationId) -> Result<(), DomainError>
    where
        U: PublicationsUowExt,
    {
        let mut repo = unit_of_work.publications_repo();
        if load(repo.as_mut(), id).await?.purchase.is_some() {
            return Err(DomainError::conflict(
                RefusalReason::InUse,
                format!("The publication {id} has a purchase"),
            ));
        }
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
        let current = load(repo.as_mut(), id).await?;
        let is_owned = ownership
            .as_ref()
            .is_some_and(|ownership| ownership.status == PublicationStatus::Owned);
        if current.purchase.is_some() && !is_owned {
            repo.set_purchase(id, None).await?;
        }
        repo.set_ownership(id, ownership.as_ref()).await
    }
}

/// Records the purchase of a publication, which becomes owned from that day.
pub struct PurchasePublicationUseCase;

impl PurchasePublicationUseCase {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        id: &PublicationId,
        purchase: PublicationPurchase,
    ) -> Result<(), DomainError>
    where
        U: PublicationsUowExt,
    {
        let mut repo = unit_of_work.publications_repo();
        let purchase = purchase.validated()?;
        let current = load(repo.as_mut(), id).await?;
        if current.purchase.is_some() {
            return Err(DomainError::conflict(
                RefusalReason::PurchaseRecorded,
                format!("The purchase of {id} is already recorded"),
            ));
        }
        let ownership = match current.ownership {
            // It was owned before its purchase was recorded
            Some(ownership) if ownership.status == PublicationStatus::Owned => Ownership {
                acquired_at: ownership.acquired_at.or(Some(purchase.purchase_date)),
                ..ownership
            },
            ownership => Ownership {
                status: PublicationStatus::Owned,
                acquired_at: Some(purchase.purchase_date),
                notes: ownership.and_then(|ownership| ownership.notes),
            },
        };
        repo.set_ownership(id, Some(&ownership)).await?;
        repo.set_purchase(id, Some(&purchase)).await
    }
}

/// Corrects the purchase of an owned publication, or removes it.
pub struct SetPublicationPurchaseUseCase;

impl SetPublicationPurchaseUseCase {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        id: &PublicationId,
        purchase: Option<PublicationPurchase>,
    ) -> Result<(), DomainError>
    where
        U: PublicationsUowExt,
    {
        let mut repo = unit_of_work.publications_repo();
        let purchase = purchase.map(PublicationPurchase::validated).transpose()?;
        let current = load(repo.as_mut(), id).await?;
        let is_owned = current
            .ownership
            .is_some_and(|ownership| ownership.status == PublicationStatus::Owned);
        if purchase.is_some() && !is_owned {
            return Err(DomainError::business_rule(
                RefusalReason::Other,
                "Only owned publications have a purchase".to_string(),
            ));
        }
        repo.set_purchase(id, purchase.as_ref()).await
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
        let Some(current) = repo.find_series_by_id(&id).await? else {
            return Err(DomainError::not_found("Magazine", id.to_string()));
        };
        let series = MagazineSeries::new(id, name, current.publisher)?;
        match repo.find_series_by_name(&series.name).await? {
            Some(other) if other.id != series.id => Err(DomainError::conflict(
                RefusalReason::DuplicateName,
                format!("A magazine named '{}' already exists", other.name),
            )),
            _ => repo.update_series(&series).await,
        }
    }
}

fn publication_not_found(id: &PublicationId) -> DomainError {
    DomainError::not_found("Publication", id.to_string())
}

async fn load(
    repo: &mut dyn PublicationRepository,
    id: &PublicationId,
) -> Result<PublicationEntry, DomainError> {
    repo.find_by_id(id)
        .await?
        .ok_or_else(|| publication_not_found(id))
}

/// Writes the description in the languages where it changed; a blank text removes it.
async fn save_descriptions(
    repo: &mut dyn PublicationRepository,
    id: &PublicationId,
    current: &LocalizedText,
    descriptions: &LocalizedText,
) -> Result<(), DomainError> {
    let descriptions = descriptions.trimmed();
    for language in Language::ALL {
        let text = descriptions.get(language);
        if text != current.get(language) {
            repo.set_description(id, language, text).await?;
        }
    }
    Ok(())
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
            publication_year,
        } => Book::new(&title, authors, &publisher, isbn, edition, publication_year)
            .map(PublicationDetails::Book),
        PublicationDetailsInput::Magazine {
            series_name,
            publisher,
            number,
            period,
        } => {
            let series = save_series(repo, &series_name, publisher).await?;
            MagazineIssue::new(series, &number, period).map(PublicationDetails::Magazine)
        }
    }
}

/// The magazine with the given name, which is created if it is missing. Its publisher changes
/// for all the issues.
async fn save_series(
    repo: &mut dyn PublicationRepository,
    name: &str,
    publisher: Option<String>,
) -> Result<MagazineSeries, DomainError> {
    let mut series = MagazineSeries::new(MagazineSeries::id_for(name, 0), name, publisher)?;
    if let Some(mut existing) = repo.find_series_by_name(&series.name).await? {
        if existing.publisher != series.publisher {
            existing.publisher = series.publisher;
            repo.update_series(&existing).await?;
        }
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
        Some(id) if id != publication.id => {
            Err(DomainError::conflict(RefusalReason::AlreadyExists, message))
        }
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app_uow::testing::MockAppUow;
    use crate::core::domain::identifiers::Identifier;
    use crate::publications::domain::MockPublicationRepository;
    use pretty_assertions::assert_eq;

    fn input(isbn: Option<&str>) -> PublicationInput {
        PublicationInput {
            language: "en".to_string(),
            pages: None,
            cover_price: None,
            descriptions: LocalizedText {
                en: Some(" Engines ".to_string()),
                it: Some(" ".to_string()),
                ..Default::default()
            },
            details: PublicationDetailsInput::Book {
                title: "Steam".to_string(),
                authors: vec!["A".to_string()],
                publisher: "P".to_string(),
                isbn: isbn.map(str::to_string),
                edition: None,
                publication_year: None,
            },
        }
    }

    fn entry(id: &PublicationId) -> PublicationEntry {
        let book = Book::new("Old", vec!["A".to_string()], "P", None, None, None).unwrap();
        let details = PublicationDetails::Book(book);
        PublicationEntry {
            publication: Publication::new(id.clone(), "en", None, None, details).unwrap(),
            description: LocalizedText::default(),
            ownership: None,
            purchase: None,
        }
    }

    #[tokio::test]
    async fn it_should_find_a_free_identifier() {
        let mut repo = MockPublicationRepository::new();
        repo.expect_find_by_id()
            .times(2)
            .returning(|id| Ok((id.as_ref() == "trn:publication:steam").then(|| entry(id))));
        repo.expect_insert().times(1).returning(|_| Ok(()));
        repo.expect_set_description()
            .withf(|_, language, text| *language == Language::English && *text == Some("Engines"))
            .times(1)
            .returning(|_, _, _| Ok(()));
        let mut uow = MockAppUow::new().with_publications(repo);

        let id = CreatePublicationUseCase::execute(&mut uow, input(None), None)
            .await
            .unwrap();

        assert_eq!(id.as_ref(), "trn:publication:steam-2");
    }

    #[tokio::test]
    async fn it_should_write_only_the_descriptions_that_changed() {
        let mut repo = MockPublicationRepository::new();
        repo.expect_find_by_id().returning(|id| {
            Ok(Some(PublicationEntry {
                description: LocalizedText {
                    en: Some("Engines".to_string()),
                    it: Some("Locomotive".to_string()),
                    ..Default::default()
                },
                ..entry(id)
            }))
        });
        repo.expect_update().returning(|_| Ok(()));
        repo.expect_delete_empty_series().returning(|| Ok(()));
        repo.expect_set_description()
            .withf(|_, language, text| *language == Language::Italian && text.is_none())
            .times(1)
            .returning(|_, _, _| Ok(()));
        let mut uow = MockAppUow::new().with_publications(repo);

        let id = PublicationId::new_from_parts(&["steam"]);
        UpdatePublicationUseCase::execute(&mut uow, id, input(None))
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn it_should_not_store_an_isbn_already_in_use() {
        let mut repo = MockPublicationRepository::new();
        repo.expect_find_by_id().returning(|id| Ok(Some(entry(id))));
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
