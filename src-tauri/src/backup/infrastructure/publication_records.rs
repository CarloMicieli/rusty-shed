//! Moves publications between the database and the archive.

use crate::backup::domain::{
    BackupError, BookRecord, DataContainerDto, ImportRecordType, LocalizedTextRecord,
    MagazineIssueRecord, MagazineSeriesRecord, MoneyRecord, PublicationPurchaseRecord,
    PublicationRecord,
};
use crate::backup::infrastructure::import_issues::IssueLog;
use crate::core::domain::currency::Currency;
use crate::core::domain::domain_error::DomainError;
use crate::core::domain::monetary_amount::MonetaryAmount;
use crate::publications::domain::{
    Book, Isbn, MagazineIssue, MagazineSeries, MagazineSeriesId, Ownership, Publication,
    PublicationDetails, PublicationEntry, PublicationId, PublicationPurchase,
    PublicationRepository, PublicationStatus,
};
use crate::publications::infrastructure::SqlitePublicationRepository;
use crate::sellers::domain::seller_id::SellerId;
use sqlx::SqliteConnection;
use std::collections::{HashMap, HashSet};

/// Reads the magazines and publications as they go in the archive.
pub async fn export_publications(
    connection: &mut SqliteConnection,
) -> Result<(Vec<MagazineSeriesRecord>, Vec<PublicationRecord>), DomainError> {
    let mut repo = SqlitePublicationRepository::new(connection);
    let series = repo
        .find_all_series()
        .await?
        .into_iter()
        .map(|series| MagazineSeriesRecord {
            id: series.id.to_string(),
            name: series.name,
            publisher: series.publisher,
        })
        .collect();
    let publications = repo.find_all().await?.into_iter().map(to_record).collect();
    Ok((series, publications))
}

fn to_record(
    PublicationEntry {
        publication,
        description,
        ownership,
        purchase,
    }: PublicationEntry,
) -> PublicationRecord {
    let (book, issue) = match publication.details {
        PublicationDetails::Book(book) => (
            Some(BookRecord {
                title: book.title,
                authors: book.authors,
                publisher: book.publisher,
                isbn: book.isbn.map(|isbn| isbn.to_string()),
                edition: book.edition,
                publication_year: book.publication_year,
            }),
            None,
        ),
        PublicationDetails::Magazine(issue) => (
            None,
            Some(MagazineIssueRecord {
                series_id: issue.series.id.to_string(),
                number: issue.number,
                period: issue.period,
            }),
        ),
    };
    PublicationRecord {
        id: publication.id.to_string(),
        language: publication.language.to_string(),
        pages: publication.pages,
        cover_price: publication.cover_price.as_ref().map(to_money),
        description: (!description.is_empty()).then(|| description.into()),
        book,
        issue,
        ownership: ownership.map(Into::into),
        purchase: purchase.map(|purchase| PublicationPurchaseRecord {
            price: to_money(&purchase.price),
            seller_id: purchase.seller_id.map(|id| id.to_string()),
            purchase_date: purchase.purchase_date,
            conversion: None,
        }),
        image: None,
    }
}

fn to_money(price: &MonetaryAmount) -> MoneyRecord {
    MoneyRecord {
        amount: price.amount.unsigned_abs(),
        currency: price.currency.to_code().to_string(),
    }
}

fn from_money(record: &MoneyRecord) -> Result<MonetaryAmount, DomainError> {
    let currency = Currency::from_code(&record.currency)
        .map_err(|e| DomainError::validation(e.to_string()))?;
    let amount =
        i64::try_from(record.amount).map_err(|e| DomainError::validation(e.to_string()))?;
    Ok(MonetaryAmount::new(amount, currency))
}

/// The ids of the publications here, by their id in the archive.
///
/// A publication is already present when one here has the same id, the same ISBN,
/// or is the same issue of the same magazine; it may have got another id here.
pub async fn local_publication_ids<'d>(
    connection: &mut SqliteConnection,
    data: &'d DataContainerDto,
) -> Result<HashMap<&'d str, PublicationId>, BackupError> {
    let mut repo = SqlitePublicationRepository::new(connection);
    let series = local_series(&mut repo, data).await?;
    let mut local_ids = HashMap::new();
    for record in &data.publications {
        let same = if let Some(isbn) = record.book.as_ref().and_then(|book| book.isbn.as_ref()) {
            let isbn = Isbn::parse(isbn).map_err(|e| invalid(&record.id, e))?;
            repo.find_id_by_isbn(&isbn).await.map_err(database_error)?
        } else if let Some(issue) = &record.issue
            && let Some(series) = series.get(issue.series_id.as_str())
        {
            repo.find_id_by_issue(&series.id, issue.number.trim(), issue.period.year())
                .await
                .map_err(database_error)?
        } else {
            None
        };
        let local_id = match same {
            Some(id) => Some(id),
            None => {
                let id = publication_id(record)?;
                let found = repo.find_by_id(&id).await.map_err(database_error)?;
                found.map(|_| id)
            }
        };
        if let Some(id) = local_id {
            local_ids.insert(record.id.as_str(), id);
        }
    }
    Ok(local_ids)
}

/// Adds the publications in `new_ids`, along with the magazines they need, and tells how many.
///
/// One that is not valid is reported, and does not stop the others.
pub async fn persist_publications(
    connection: &mut SqliteConnection,
    data: &DataContainerDto,
    new_ids: &HashSet<String>,
    log: &mut IssueLog,
) -> Result<u32, BackupError> {
    let mut repo = SqlitePublicationRepository::new(connection);
    let mut series = local_series(&mut repo, data).await?;
    let mut added = 0;
    for record in &data.publications {
        if !new_ids.contains(&record.id) {
            continue;
        }
        let label = match (&record.book, &record.issue) {
            (Some(book), _) => book.title.clone(),
            (None, Some(issue)) => {
                let magazine = data
                    .magazine_series
                    .iter()
                    .find(|s| s.id == issue.series_id);
                format!("{} {}", magazine.map_or("", |s| &s.name), issue.number)
            }
            (None, None) => record.id.clone(),
        };
        let publication = publication(&mut repo, data, record, &mut series).await;
        let (publication, ownership, purchase) = match publication {
            Err(error @ BackupError::DatabaseError(_)) => return Err(error),
            publication => {
                match log.known(ImportRecordType::Publications, label.trim(), publication) {
                    Some(publication) => publication,
                    None => continue,
                }
            }
        };
        repo.insert(&publication).await.map_err(database_error)?;
        added += 1;
        if let Some(description) = &record.description {
            for language in LocalizedTextRecord::LANGUAGES {
                let text = description.get(language);
                repo.set_description(&publication.id, language, text)
                    .await
                    .map_err(database_error)?;
            }
        }
        if ownership.is_some() {
            repo.set_ownership(&publication.id, ownership.as_ref())
                .await
                .map_err(database_error)?;
        }
        if purchase.is_some() {
            repo.set_purchase(&publication.id, purchase.as_ref())
                .await
                .map_err(database_error)?;
        }
    }
    Ok(added)
}

/// A publication, whether it is owned or wanted, and how it was bought
type ArchivedPublication = (Publication, Option<Ownership>, Option<PublicationPurchase>);

/// The publication of a record, whose magazine is added if it is not here.
async fn publication<'d>(
    repo: &mut SqlitePublicationRepository<'_>,
    data: &DataContainerDto,
    record: &'d PublicationRecord,
    series: &mut HashMap<&'d str, MagazineSeries>,
) -> Result<ArchivedPublication, BackupError> {
    let details = match (&record.book, &record.issue) {
        (Some(book), None) => Book::new(
            &book.title,
            book.authors.clone(),
            &book.publisher,
            book.isbn.clone(),
            book.edition.clone(),
            book.publication_year,
        )
        .map(PublicationDetails::Book),
        (None, Some(issue)) => {
            let series = match series.get(issue.series_id.as_str()) {
                Some(series) => series.clone(),
                None => {
                    let new = archived_series(data, &issue.series_id)?;
                    repo.insert_series(&new).await.map_err(database_error)?;
                    series.insert(issue.series_id.as_str(), new.clone());
                    new
                }
            };
            MagazineIssue::new(series, &issue.number, issue.period)
                .map(PublicationDetails::Magazine)
        }
        _ => Err(DomainError::validation(
            "It must be either a book or a magazine issue",
        )),
    }
    .map_err(|e| invalid(&record.id, e))?;
    let ownership = record
        .ownership
        .clone()
        .map(|record| Ownership::from(record).validated())
        .transpose()
        .map_err(|e| invalid(&record.id, e))?;
    let purchase = purchase(record, ownership.as_ref()).map_err(|e| invalid(&record.id, e))?;
    let id = publication_id(record)?;
    let cover_price = record
        .cover_price
        .as_ref()
        .map(from_money)
        .transpose()
        .map_err(|e| invalid(&record.id, e))?;
    let publication = Publication::new(id, &record.language, record.pages, cover_price, details)
        .map_err(|e| invalid(&record.id, e))?;
    Ok((publication, ownership, purchase))
}

fn purchase(
    record: &PublicationRecord,
    ownership: Option<&Ownership>,
) -> Result<Option<PublicationPurchase>, DomainError> {
    let Some(purchase) = &record.purchase else {
        return Ok(None);
    };
    if ownership.is_none_or(|ownership| ownership.status != PublicationStatus::Owned) {
        return Err(DomainError::validation(
            "Only owned publications have a purchase",
        ));
    }
    let seller_id = purchase
        .seller_id
        .as_deref()
        .map(SellerId::try_from)
        .transpose()
        .map_err(|e| DomainError::validation(e.to_string()))?;
    PublicationPurchase {
        price: from_money(&purchase.price)?,
        seller_id,
        purchase_date: purchase.purchase_date,
    }
    .validated()
    .map(Some)
}

/// The magazines of the archive that are already here, by their id in the archive.
///
/// The name decides; one renamed here is still recognised by its id.
async fn local_series<'d>(
    repo: &mut SqlitePublicationRepository<'_>,
    data: &'d DataContainerDto,
) -> Result<HashMap<&'d str, MagazineSeries>, BackupError> {
    let mut found = HashMap::new();
    for record in &data.magazine_series {
        let by_name = repo
            .find_series_by_name(record.name.trim())
            .await
            .map_err(database_error)?;
        let local = match by_name {
            Some(series) => Some(series),
            None => {
                let id = series_id(&record.id)?;
                repo.find_series_by_id(&id).await.map_err(database_error)?
            }
        };
        if let Some(series) = local {
            found.insert(record.id.as_str(), series);
        }
    }
    Ok(found)
}

fn archived_series(data: &DataContainerDto, id: &str) -> Result<MagazineSeries, BackupError> {
    let record = data
        .magazine_series
        .iter()
        .find(|series| series.id == id)
        .ok_or_else(|| BackupError::InvalidInput(format!("'{id}' not found in the package")))?;
    MagazineSeries::new(series_id(id)?, &record.name, record.publisher.clone())
        .map_err(|e| invalid(id, e))
}

fn publication_id(record: &PublicationRecord) -> Result<PublicationId, BackupError> {
    PublicationId::try_from(&record.id).map_err(|e| BackupError::InvalidInput(e.to_string()))
}

fn series_id(id: &str) -> Result<MagazineSeriesId, BackupError> {
    MagazineSeriesId::try_from(id).map_err(|e| BackupError::InvalidInput(e.to_string()))
}

fn invalid(id: &str, error: DomainError) -> BackupError {
    BackupError::InvalidInput(format!("{id}: {error}"))
}

fn database_error(error: DomainError) -> BackupError {
    BackupError::DatabaseError(error.to_string())
}
