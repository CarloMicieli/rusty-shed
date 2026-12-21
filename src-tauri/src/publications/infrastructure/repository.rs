use crate::core::domain::domain_error::DomainError;
use crate::core::infrastructure::unit_of_work::SqliteUnitOfWork;
use crate::publications::domain::{
    Book, Isbn, MagazineIssue, MagazineSeries, MagazineSeriesId, Ownership, Publication,
    PublicationDetails, PublicationId, PublicationPeriod, PublicationRepository, PublicationStatus,
    PublicationView, PublicationsUowExt,
};
use chrono::NaiveDate;
use sqlx::SqliteConnection;
use std::collections::HashMap;

/// The columns of every type of publication; those of the other types are NULL.
macro_rules! select_publications {
    ($condition:literal) => {
        concat!(
            "SELECT p.id, p.language, p.pages, \
                    b.title, b.publisher, b.isbn, b.edition, \
                    s.id AS series_id, s.name AS series_name, i.number, i.period_kind, \
                    i.period_year, i.start_month, i.end_month, \
                    u.status, u.acquired_at, u.notes \
             FROM publications p \
             LEFT JOIN books b ON b.publication_id = p.id \
             LEFT JOIN magazine_issues i ON i.publication_id = p.id \
             LEFT JOIN magazine_series s ON s.id = i.series_id \
             LEFT JOIN user_publications u ON u.publication_id = p.id ",
            $condition
        )
    };
}

#[derive(sqlx::FromRow)]
struct PublicationRow {
    id: PublicationId,
    language: String,
    pages: Option<u32>,
    title: Option<String>,
    publisher: Option<String>,
    isbn: Option<String>,
    edition: Option<String>,
    series_id: Option<MagazineSeriesId>,
    series_name: Option<String>,
    number: Option<String>,
    period_kind: Option<String>,
    period_year: Option<i32>,
    start_month: Option<u8>,
    end_month: Option<u8>,
    status: Option<String>,
    acquired_at: Option<NaiveDate>,
    notes: Option<String>,
}

impl PublicationRow {
    fn into_view(self, authors: Vec<String>) -> Result<PublicationView, DomainError> {
        let incomplete =
            || DomainError::infrastructure(format!("The data of {} is incomplete", self.id));
        let details = if let Some(series_id) = self.series_id {
            let (Some(name), Some(number), Some(kind), Some(year), Some(start), Some(end)) = (
                self.series_name,
                self.number,
                self.period_kind,
                self.period_year,
                self.start_month,
                self.end_month,
            ) else {
                return Err(incomplete());
            };
            PublicationDetails::Magazine(MagazineIssue::new(
                MagazineSeries::new(series_id, &name)?,
                &number,
                PublicationPeriod::from_parts(&kind, year, start, end)?,
            )?)
        } else {
            let (Some(title), Some(publisher)) = (self.title, self.publisher) else {
                return Err(incomplete());
            };
            PublicationDetails::Book(Book::new(
                &title,
                authors,
                &publisher,
                self.isbn,
                self.edition,
            )?)
        };
        let ownership = match self.status {
            Some(status) => Some(Ownership {
                status: PublicationStatus::try_from(status.as_str())?,
                acquired_at: self.acquired_at,
                notes: self.notes,
            }),
            None => None,
        };
        Ok(PublicationView {
            publication: Publication::new(self.id, &self.language, self.pages, details)?,
            ownership,
        })
    }
}

/// SQLite-backed repository for publications.
pub struct SqlitePublicationRepository<'conn> {
    executor: &'conn mut SqliteConnection,
}

impl<'conn> SqlitePublicationRepository<'conn> {
    pub fn new(executor: &'conn mut SqliteConnection) -> Self {
        Self { executor }
    }

    /// Writes the attributes that depend on the type, in place of any earlier ones.
    async fn save_details(&mut self, publication: &Publication) -> Result<(), DomainError> {
        match &publication.details {
            PublicationDetails::Book(book) => self.save_book(&publication.id, book).await,
            PublicationDetails::Magazine(issue) => self.save_issue(&publication.id, issue).await,
        }
    }

    async fn save_book(&mut self, id: &PublicationId, book: &Book) -> Result<(), DomainError> {
        sqlx::query(
            "INSERT INTO books (publication_id, title, publisher, isbn, edition) \
             VALUES (?1, ?2, ?3, ?4, ?5) \
             ON CONFLICT (publication_id) DO UPDATE SET title = excluded.title, \
                 publisher = excluded.publisher, isbn = excluded.isbn, edition = excluded.edition",
        )
        .bind(id)
        .bind(&book.title)
        .bind(&book.publisher)
        .bind(&book.isbn)
        .bind(&book.edition)
        .execute(&mut *self.executor)
        .await?;
        sqlx::query("DELETE FROM book_authors WHERE publication_id = ?1")
            .bind(id)
            .execute(&mut *self.executor)
            .await?;
        for (position, name) in (0_i64..).zip(&book.authors) {
            sqlx::query(
                "INSERT INTO book_authors (publication_id, position, name) VALUES (?1, ?2, ?3)",
            )
            .bind(id)
            .bind(position)
            .bind(name)
            .execute(&mut *self.executor)
            .await?;
        }
        Ok(())
    }

    async fn save_issue(
        &mut self,
        id: &PublicationId,
        issue: &MagazineIssue,
    ) -> Result<(), DomainError> {
        let (start, end) = issue.period.months();
        sqlx::query(
            "INSERT INTO magazine_issues \
             (publication_id, series_id, number, period_kind, period_year, start_month, end_month) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7) \
             ON CONFLICT (publication_id) DO UPDATE SET series_id = excluded.series_id, \
                 number = excluded.number, period_kind = excluded.period_kind, \
                 period_year = excluded.period_year, start_month = excluded.start_month, \
                 end_month = excluded.end_month",
        )
        .bind(id)
        .bind(&issue.series.id)
        .bind(&issue.number)
        .bind(issue.period.kind())
        .bind(issue.period.year())
        .bind(start)
        .bind(end)
        .execute(&mut *self.executor)
        .await?;
        Ok(())
    }
}

fn to_series((id, name): (MagazineSeriesId, String)) -> MagazineSeries {
    MagazineSeries { id, name }
}

#[async_trait::async_trait]
impl PublicationRepository for SqlitePublicationRepository<'_> {
    async fn find_all(&mut self) -> Result<Vec<PublicationView>, DomainError> {
        let rows: Vec<PublicationRow> = sqlx::query_as(select_publications!("ORDER BY p.id"))
            .fetch_all(&mut *self.executor)
            .await?;
        let all_authors: Vec<(PublicationId, String)> = sqlx::query_as(
            "SELECT publication_id, name FROM book_authors ORDER BY publication_id, position",
        )
        .fetch_all(&mut *self.executor)
        .await?;
        let mut authors: HashMap<PublicationId, Vec<String>> = HashMap::new();
        for (id, name) in all_authors {
            authors.entry(id).or_default().push(name);
        }
        rows.into_iter()
            .map(|row| {
                let authors = authors.remove(&row.id).unwrap_or_default();
                row.into_view(authors)
            })
            .collect()
    }

    async fn find_by_id(
        &mut self,
        id: &PublicationId,
    ) -> Result<Option<PublicationView>, DomainError> {
        let row: Option<PublicationRow> = sqlx::query_as(select_publications!("WHERE p.id = ?1"))
            .bind(id)
            .fetch_optional(&mut *self.executor)
            .await?;
        let Some(row) = row else {
            return Ok(None);
        };
        let authors = sqlx::query_scalar(
            "SELECT name FROM book_authors WHERE publication_id = ?1 ORDER BY position",
        )
        .bind(id)
        .fetch_all(&mut *self.executor)
        .await?;
        row.into_view(authors).map(Some)
    }

    async fn find_id_by_isbn(&mut self, isbn: &Isbn) -> Result<Option<PublicationId>, DomainError> {
        let id = sqlx::query_scalar("SELECT publication_id FROM books WHERE isbn = ?1")
            .bind(isbn)
            .fetch_optional(&mut *self.executor)
            .await?;
        Ok(id)
    }

    async fn find_id_by_issue(
        &mut self,
        series_id: &MagazineSeriesId,
        number: &str,
        year: i32,
    ) -> Result<Option<PublicationId>, DomainError> {
        let id = sqlx::query_scalar(
            "SELECT publication_id FROM magazine_issues \
             WHERE series_id = ?1 AND number = ?2 AND period_year = ?3",
        )
        .bind(series_id)
        .bind(number)
        .bind(year)
        .fetch_optional(&mut *self.executor)
        .await?;
        Ok(id)
    }

    async fn insert(&mut self, publication: &Publication) -> Result<(), DomainError> {
        sqlx::query("INSERT INTO publications (id, type, language, pages) VALUES (?1, ?2, ?3, ?4)")
            .bind(&publication.id)
            .bind(publication.details.type_code())
            .bind(&publication.language)
            .bind(publication.pages)
            .execute(&mut *self.executor)
            .await?;
        self.save_details(publication).await
    }

    async fn update(&mut self, publication: &Publication) -> Result<(), DomainError> {
        let updated = sqlx::query(
            "UPDATE publications SET language = ?3, pages = ?4, \
                 updated_at = CURRENT_TIMESTAMP, version = version + 1 \
             WHERE id = ?1 AND type = ?2",
        )
        .bind(&publication.id)
        .bind(publication.details.type_code())
        .bind(&publication.language)
        .bind(publication.pages)
        .execute(&mut *self.executor)
        .await?
        .rows_affected();
        if updated == 0 {
            return Err(DomainError::not_found(
                "Publication",
                publication.id.to_string(),
            ));
        }
        self.save_details(publication).await
    }

    async fn delete(&mut self, id: &PublicationId) -> Result<bool, DomainError> {
        let deleted = sqlx::query("DELETE FROM publications WHERE id = ?1")
            .bind(id)
            .execute(&mut *self.executor)
            .await?
            .rows_affected();
        Ok(deleted > 0)
    }

    async fn set_ownership<'a>(
        &mut self,
        id: &PublicationId,
        ownership: Option<&'a Ownership>,
    ) -> Result<(), DomainError> {
        let Some(ownership) = ownership else {
            sqlx::query("DELETE FROM user_publications WHERE publication_id = ?1")
                .bind(id)
                .execute(&mut *self.executor)
                .await?;
            return Ok(());
        };
        sqlx::query(
            "INSERT INTO user_publications (publication_id, status, acquired_at, notes) \
             VALUES (?1, ?2, ?3, ?4) \
             ON CONFLICT (publication_id) DO UPDATE SET status = excluded.status, \
                 acquired_at = excluded.acquired_at, notes = excluded.notes, \
                 updated_at = CURRENT_TIMESTAMP",
        )
        .bind(id)
        .bind(ownership.status.as_code())
        .bind(ownership.acquired_at)
        .bind(&ownership.notes)
        .execute(&mut *self.executor)
        .await?;
        Ok(())
    }

    async fn find_all_series(&mut self) -> Result<Vec<MagazineSeries>, DomainError> {
        let rows: Vec<(MagazineSeriesId, String)> =
            sqlx::query_as("SELECT id, name FROM magazine_series ORDER BY name")
                .fetch_all(&mut *self.executor)
                .await?;
        Ok(rows.into_iter().map(to_series).collect())
    }

    async fn find_series_by_id(
        &mut self,
        id: &MagazineSeriesId,
    ) -> Result<Option<MagazineSeries>, DomainError> {
        let row = sqlx::query_as("SELECT id, name FROM magazine_series WHERE id = ?1")
            .bind(id)
            .fetch_optional(&mut *self.executor)
            .await?;
        Ok(row.map(to_series))
    }

    async fn find_series_by_name(
        &mut self,
        name: &str,
    ) -> Result<Option<MagazineSeries>, DomainError> {
        let row = sqlx::query_as("SELECT id, name FROM magazine_series WHERE name = ?1")
            .bind(name)
            .fetch_optional(&mut *self.executor)
            .await?;
        Ok(row.map(to_series))
    }

    async fn insert_series(&mut self, series: &MagazineSeries) -> Result<(), DomainError> {
        sqlx::query("INSERT INTO magazine_series (id, name) VALUES (?1, ?2)")
            .bind(&series.id)
            .bind(&series.name)
            .execute(&mut *self.executor)
            .await?;
        Ok(())
    }

    async fn rename_series(&mut self, series: &MagazineSeries) -> Result<(), DomainError> {
        sqlx::query(
            "UPDATE magazine_series SET name = ?2, updated_at = CURRENT_TIMESTAMP WHERE id = ?1",
        )
        .bind(&series.id)
        .bind(&series.name)
        .execute(&mut *self.executor)
        .await?;
        Ok(())
    }

    async fn delete_empty_series(&mut self) -> Result<(), DomainError> {
        sqlx::query(
            "DELETE FROM magazine_series \
             WHERE id NOT IN (SELECT series_id FROM magazine_issues)",
        )
        .execute(&mut *self.executor)
        .await?;
        Ok(())
    }
}

impl PublicationsUowExt for SqliteUnitOfWork {
    fn publications_repo(&mut self) -> Box<dyn PublicationRepository + '_> {
        Box::new(SqlitePublicationRepository::new(&mut self.tx))
    }
}
