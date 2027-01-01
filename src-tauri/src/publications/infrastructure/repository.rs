use crate::core::domain::currency::Currency;
use crate::core::domain::domain_error::DomainError;
use crate::core::domain::language::Language;
use crate::core::domain::localized_text::LocalizedText;
use crate::core::domain::monetary_amount::MonetaryAmount;
use crate::core::infrastructure::unit_of_work::SqliteUnitOfWork;
use crate::publications::domain::{
    Book, Isbn, MagazineIssue, MagazineSeries, MagazineSeriesId, Ownership, Publication,
    PublicationDetails, PublicationEntry, PublicationId, PublicationPeriod, PublicationPurchase,
    PublicationPurchaseView, PublicationRepository, PublicationStatus, PublicationsUowExt,
};
use crate::sellers::domain::seller_id::SellerId;
use chrono::NaiveDate;
use sqlx::SqliteConnection;
use std::collections::HashMap;

/// The columns of every type of publication; those of the other types are NULL.
macro_rules! select_publications {
    ($condition:literal) => {
        concat!(
            "SELECT p.id, p.language, p.pages, p.cover_price_amount, p.cover_price_currency, \
                    b.title, b.publisher, b.isbn, b.edition, b.publication_year, \
                    s.id AS series_id, s.name AS series_name, s.publisher AS series_publisher, i.number, i.period_kind, \
                    i.period_year, i.start_month, i.end_month, \
                    u.status, u.acquired_at, u.notes, \
                    pp.price_amount, pp.price_currency, pp.seller_id, pp.purchase_date, \
                    sl.name AS seller_name \
             FROM publications p \
             LEFT JOIN books b ON b.publication_id = p.id \
             LEFT JOIN magazine_issues i ON i.publication_id = p.id \
             LEFT JOIN magazine_series s ON s.id = i.series_id \
             LEFT JOIN user_publications u ON u.publication_id = p.id \
             LEFT JOIN publication_purchases pp ON pp.publication_id = p.id \
             LEFT JOIN sellers sl ON sl.id = pp.seller_id ",
            $condition
        )
    };
}

#[derive(sqlx::FromRow)]
struct PublicationRow {
    id: PublicationId,
    language: String,
    pages: Option<u32>,
    cover_price_amount: Option<i64>,
    cover_price_currency: Option<String>,
    title: Option<String>,
    publisher: Option<String>,
    isbn: Option<String>,
    edition: Option<String>,
    publication_year: Option<i32>,
    series_id: Option<MagazineSeriesId>,
    series_name: Option<String>,
    series_publisher: Option<String>,
    number: Option<String>,
    period_kind: Option<String>,
    period_year: Option<i32>,
    start_month: Option<u8>,
    end_month: Option<u8>,
    status: Option<String>,
    acquired_at: Option<NaiveDate>,
    notes: Option<String>,
    price_amount: Option<i64>,
    price_currency: Option<String>,
    seller_id: Option<SellerId>,
    purchase_date: Option<NaiveDate>,
    seller_name: Option<String>,
}

impl PublicationRow {
    fn into_entry(
        self,
        authors: Vec<String>,
        description: LocalizedText,
    ) -> Result<PublicationEntry, DomainError> {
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
                MagazineSeries::new(series_id, &name, self.series_publisher)?,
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
                self.publication_year,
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
        let price = to_price(self.price_amount, self.price_currency)?;
        let purchase = match (price, self.purchase_date) {
            (Some(price), Some(purchase_date)) => Some(PublicationPurchaseView {
                price,
                seller_id: self.seller_id,
                seller_name: self.seller_name,
                purchase_date,
            }),
            _ => None,
        };
        let cover_price = to_price(self.cover_price_amount, self.cover_price_currency)?;
        Ok(PublicationEntry {
            publication: Publication::new(
                self.id,
                &self.language,
                self.pages,
                cover_price,
                details,
            )?,
            description,
            ownership,
            purchase,
        })
    }
}

fn to_price(
    amount: Option<i64>,
    currency: Option<String>,
) -> Result<Option<MonetaryAmount>, DomainError> {
    let (Some(amount), Some(currency)) = (amount, currency) else {
        return Ok(None);
    };
    let currency =
        Currency::from_code(&currency).map_err(|e| DomainError::infrastructure(e.to_string()))?;
    Ok(Some(MonetaryAmount::new(amount, currency)))
}

fn add_text(text: &mut LocalizedText, code: &str, description: String) -> Result<(), DomainError> {
    let language = Language::try_from(code).map_err(DomainError::infrastructure)?;
    text.set(language, Some(description));
    Ok(())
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
            "INSERT INTO books \
             (publication_id, title, publisher, isbn, edition, publication_year) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6) \
             ON CONFLICT (publication_id) DO UPDATE SET title = excluded.title, \
                 publisher = excluded.publisher, isbn = excluded.isbn, edition = excluded.edition, \
                 publication_year = excluded.publication_year",
        )
        .bind(id)
        .bind(&book.title)
        .bind(&book.publisher)
        .bind(&book.isbn)
        .bind(&book.edition)
        .bind(book.publication_year)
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

type SeriesRow = (MagazineSeriesId, String, Option<String>);

fn to_series((id, name, publisher): SeriesRow) -> MagazineSeries {
    MagazineSeries {
        id,
        name,
        publisher,
    }
}

#[async_trait::async_trait]
impl PublicationRepository for SqlitePublicationRepository<'_> {
    async fn find_all(&mut self) -> Result<Vec<PublicationEntry>, DomainError> {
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
        let texts: Vec<(PublicationId, String, String)> = sqlx::query_as(
            "SELECT publication_id, language_code, description FROM publication_translations",
        )
        .fetch_all(&mut *self.executor)
        .await?;
        let mut descriptions: HashMap<PublicationId, LocalizedText> = HashMap::new();
        for (id, code, description) in texts {
            add_text(descriptions.entry(id).or_default(), &code, description)?;
        }
        rows.into_iter()
            .map(|row| {
                let authors = authors.remove(&row.id).unwrap_or_default();
                let description = descriptions.remove(&row.id).unwrap_or_default();
                row.into_entry(authors, description)
            })
            .collect()
    }

    async fn find_by_id(
        &mut self,
        id: &PublicationId,
    ) -> Result<Option<PublicationEntry>, DomainError> {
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
        let texts: Vec<(String, String)> = sqlx::query_as(
            "SELECT language_code, description FROM publication_translations \
             WHERE publication_id = ?1",
        )
        .bind(id)
        .fetch_all(&mut *self.executor)
        .await?;
        let mut description = LocalizedText::default();
        for (code, text) in texts {
            add_text(&mut description, &code, text)?;
        }
        row.into_entry(authors, description).map(Some)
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
        let price = publication.cover_price.as_ref();
        sqlx::query(
            "INSERT INTO publications \
             (id, type, language, pages, cover_price_amount, cover_price_currency) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        )
        .bind(&publication.id)
        .bind(publication.details.type_code())
        .bind(&publication.language)
        .bind(publication.pages)
        .bind(price.map(|price| price.amount))
        .bind(price.map(|price| price.currency.to_code()))
        .execute(&mut *self.executor)
        .await?;
        self.save_details(publication).await
    }

    async fn update(&mut self, publication: &Publication) -> Result<(), DomainError> {
        let price = publication.cover_price.as_ref();
        let updated = sqlx::query(
            "UPDATE publications SET language = ?3, pages = ?4, \
                 cover_price_amount = ?5, cover_price_currency = ?6, \
                 updated_at = CURRENT_TIMESTAMP, version = version + 1 \
             WHERE id = ?1 AND type = ?2",
        )
        .bind(&publication.id)
        .bind(publication.details.type_code())
        .bind(&publication.language)
        .bind(publication.pages)
        .bind(price.map(|price| price.amount))
        .bind(price.map(|price| price.currency.to_code()))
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

    async fn set_description<'a>(
        &mut self,
        id: &PublicationId,
        language: Language,
        description: Option<&'a str>,
    ) -> Result<(), DomainError> {
        let Some(description) = description else {
            sqlx::query(
                "DELETE FROM publication_translations \
                 WHERE publication_id = ?1 AND language_code = ?2",
            )
            .bind(id)
            .bind(language.to_string())
            .execute(&mut *self.executor)
            .await?;
            return Ok(());
        };
        sqlx::query(
            "INSERT INTO publication_translations (publication_id, language_code, description) \
             VALUES (?1, ?2, ?3) \
             ON CONFLICT (publication_id, language_code) DO UPDATE SET \
                 description = excluded.description, updated_at = CURRENT_TIMESTAMP",
        )
        .bind(id)
        .bind(language.to_string())
        .bind(description)
        .execute(&mut *self.executor)
        .await?;
        Ok(())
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

    async fn set_purchase<'a>(
        &mut self,
        id: &PublicationId,
        purchase: Option<&'a PublicationPurchase>,
    ) -> Result<(), DomainError> {
        let Some(purchase) = purchase else {
            sqlx::query("DELETE FROM publication_purchases WHERE publication_id = ?1")
                .bind(id)
                .execute(&mut *self.executor)
                .await?;
            return Ok(());
        };
        sqlx::query(
            "INSERT INTO publication_purchases \
             (publication_id, price_amount, price_currency, seller_id, purchase_date) \
             VALUES (?1, ?2, ?3, ?4, ?5) \
             ON CONFLICT (publication_id) DO UPDATE SET price_amount = excluded.price_amount, \
                 price_currency = excluded.price_currency, seller_id = excluded.seller_id, \
                 purchase_date = excluded.purchase_date",
        )
        .bind(id)
        .bind(purchase.price.amount)
        .bind(purchase.price.currency.to_code())
        .bind(&purchase.seller_id)
        .bind(purchase.purchase_date)
        .execute(&mut *self.executor)
        .await?;
        Ok(())
    }

    async fn find_all_series(&mut self) -> Result<Vec<MagazineSeries>, DomainError> {
        let rows: Vec<SeriesRow> =
            sqlx::query_as("SELECT id, name, publisher FROM magazine_series ORDER BY name")
                .fetch_all(&mut *self.executor)
                .await?;
        Ok(rows.into_iter().map(to_series).collect())
    }

    async fn find_series_by_id(
        &mut self,
        id: &MagazineSeriesId,
    ) -> Result<Option<MagazineSeries>, DomainError> {
        let row = sqlx::query_as("SELECT id, name, publisher FROM magazine_series WHERE id = ?1")
            .bind(id)
            .fetch_optional(&mut *self.executor)
            .await?;
        Ok(row.map(to_series))
    }

    async fn find_series_by_name(
        &mut self,
        name: &str,
    ) -> Result<Option<MagazineSeries>, DomainError> {
        let row = sqlx::query_as("SELECT id, name, publisher FROM magazine_series WHERE name = ?1")
            .bind(name)
            .fetch_optional(&mut *self.executor)
            .await?;
        Ok(row.map(to_series))
    }

    async fn insert_series(&mut self, series: &MagazineSeries) -> Result<(), DomainError> {
        sqlx::query("INSERT INTO magazine_series (id, name, publisher) VALUES (?1, ?2, ?3)")
            .bind(&series.id)
            .bind(&series.name)
            .bind(&series.publisher)
            .execute(&mut *self.executor)
            .await?;
        Ok(())
    }

    async fn update_series(&mut self, series: &MagazineSeries) -> Result<(), DomainError> {
        sqlx::query(
            "UPDATE magazine_series \
             SET name = ?2, publisher = ?3, updated_at = CURRENT_TIMESTAMP WHERE id = ?1",
        )
        .bind(&series.id)
        .bind(&series.name)
        .bind(&series.publisher)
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::publications::domain::PublicationLanguage;
    use pretty_assertions::assert_eq;
    use sqlx::SqlitePool;

    const BOOK: &str = "trn:publication:freight-cars";
    const PLAIN_BOOK: &str = "trn:publication:le-locomotive";
    const ISSUE: &str = "trn:publication:railway-modeller-issue-125a";
    const SERIES: &str = "trn:magazine-series:railway-modeller";

    fn id(value: &str) -> PublicationId {
        PublicationId::try_from(value).expect("valid id")
    }

    fn series_id(value: &str) -> MagazineSeriesId {
        MagazineSeriesId::try_from(value).expect("valid id")
    }

    fn railway_modeller() -> MagazineSeries {
        MagazineSeries {
            id: series_id(SERIES),
            name: "Railway Modeller".to_string(),
            publisher: None,
        }
    }

    fn book(value: &str, isbn: Option<&str>) -> Publication {
        Publication {
            id: id(value),
            language: PublicationLanguage::parse("de").expect("valid language"),
            pages: Some(120),
            cover_price: Some(MonetaryAmount::new(2_950, Currency::CHF)),
            details: PublicationDetails::Book(Book {
                title: "Güterwagen".to_string(),
                authors: vec!["Zoe Smith".to_string(), "Hans Müller".to_string()],
                publisher: "Bahn Verlag".to_string(),
                isbn: isbn.map(|isbn| Isbn::parse(isbn).expect("valid ISBN")),
                edition: Some("Third".to_string()),
                publication_year: Some(1987),
            }),
        }
    }

    fn issue(value: &str, number: &str, period: PublicationPeriod) -> Publication {
        Publication {
            id: id(value),
            language: PublicationLanguage::parse("en").expect("valid language"),
            pages: None,
            cover_price: None,
            details: PublicationDetails::Magazine(MagazineIssue {
                series: railway_modeller(),
                number: number.to_string(),
                period,
            }),
        }
    }

    async fn count(conn: &mut SqliteConnection, table: &str) -> i64 {
        sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT COUNT(*) FROM {table}")))
            .fetch_one(conn)
            .await
            .expect("should count")
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_publications.sql")
    )]
    async fn it_should_find_book_by_id(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqlitePublicationRepository::new(&mut conn);

        let view = repository
            .find_by_id(&id(BOOK))
            .await
            .expect("should run query without errors");

        assert_eq!(
            view,
            Some(PublicationEntry {
                publication: Publication {
                    id: id(BOOK),
                    language: PublicationLanguage::parse("en").expect("valid language"),
                    pages: Some(320),
                    cover_price: None,
                    details: PublicationDetails::Book(Book {
                        title: "Freight Cars".to_string(),
                        authors: vec!["Zoe Smith".to_string(), "Adam Brown".to_string()],
                        publisher: "Rail Press".to_string(),
                        isbn: Some(Isbn::parse("9780306406157").expect("valid ISBN")),
                        edition: Some("Second".to_string()),
                        publication_year: None,
                    }),
                },
                description: LocalizedText::default(),
                ownership: Some(Ownership {
                    status: PublicationStatus::Owned,
                    acquired_at: NaiveDate::from_ymd_opt(2025, 1, 10),
                    notes: Some("Signed copy".to_string()),
                }),
                purchase: None,
            })
        );
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_publications.sql")
    )]
    async fn it_should_find_magazine_issue_by_id(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqlitePublicationRepository::new(&mut conn);

        let view = repository
            .find_by_id(&id(ISSUE))
            .await
            .expect("should run query without errors")
            .expect("should find the issue");

        assert_eq!(
            view.publication.details,
            PublicationDetails::Magazine(MagazineIssue {
                series: railway_modeller(),
                number: "125A".to_string(),
                period: PublicationPeriod::MonthRange {
                    year: 2024,
                    start: 7,
                    end: 8,
                },
            })
        );
        assert_eq!(
            view.ownership,
            Some(Ownership {
                status: PublicationStatus::Wanted,
                acquired_at: None,
                notes: None,
            })
        );
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_publications.sql")
    )]
    async fn it_should_find_all_publications_with_their_own_authors(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqlitePublicationRepository::new(&mut conn);

        let views = repository
            .find_all()
            .await
            .expect("should run query without errors");

        let found: Vec<(&str, Vec<&str>, bool)> = views
            .iter()
            .map(|view| {
                let authors = match &view.publication.details {
                    PublicationDetails::Book(book) => {
                        book.authors.iter().map(String::as_str).collect()
                    }
                    PublicationDetails::Magazine(_) => Vec::new(),
                };
                (
                    view.publication.id.as_ref(),
                    authors,
                    view.ownership.is_some(),
                )
            })
            .collect();
        assert_eq!(
            found,
            [
                (BOOK, vec!["Zoe Smith", "Adam Brown"], true),
                (PLAIN_BOOK, vec!["Mario Rossi"], false),
                (ISSUE, vec![], true),
            ]
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_find_nothing_in_empty_tables(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqlitePublicationRepository::new(&mut conn);

        assert_eq!(repository.find_all().await.expect("all"), []);
        assert_eq!(repository.find_by_id(&id(BOOK)).await.expect("by id"), None);
        assert_eq!(repository.find_all_series().await.expect("series"), []);
        assert_eq!(
            repository
                .find_series_by_id(&series_id(SERIES))
                .await
                .expect("series by id"),
            None
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_report_a_publication_without_details(pool: SqlitePool) {
        sqlx::query("INSERT INTO publications (id, type, language) VALUES (?1, 'BOOK', 'en')")
            .bind(BOOK)
            .execute(&pool)
            .await
            .expect("should insert");
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqlitePublicationRepository::new(&mut conn);

        let result = repository.find_by_id(&id(BOOK)).await;

        assert!(matches!(result, Err(DomainError::Infrastructure { .. })));
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_publications.sql")
    )]
    async fn it_should_find_id_by_isbn(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqlitePublicationRepository::new(&mut conn);

        for (isbn, expected) in [
            ("0-306-40615-2", Some(id(BOOK))),
            ("978-3-16-148410-0", None),
        ] {
            let isbn = Isbn::parse(isbn).expect("valid ISBN");
            let found = repository.find_id_by_isbn(&isbn).await.expect("query");
            assert_eq!(found, expected, "{isbn}");
        }
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_publications.sql")
    )]
    async fn it_should_find_id_by_issue(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqlitePublicationRepository::new(&mut conn);

        for (series, number, year, expected) in [
            (SERIES, "125A", 2024, Some(id(ISSUE))),
            (SERIES, "125a", 2024, Some(id(ISSUE))),
            (SERIES, "125A", 2023, None),
            (SERIES, "126", 2024, None),
            ("trn:magazine-series:tutto-treno", "125A", 2024, None),
        ] {
            let found = repository
                .find_id_by_issue(&series_id(series), number, year)
                .await
                .expect("query");
            assert_eq!(found, expected, "{series} {number} {year}");
        }
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_publications.sql")
    )]
    async fn it_should_insert_publications_of_every_type(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqlitePublicationRepository::new(&mut conn);
        let month = PublicationPeriod::Month {
            year: 2024,
            month: 2,
        };
        let quarter = PublicationPeriod::Quarter {
            year: 2024,
            quarter: 3,
        };

        for publication in [
            book("trn:publication:new-book", Some("9783161484100")),
            issue("trn:publication:month", "126", month),
            issue("trn:publication:quarter", "127", quarter),
            // The number of an issue of another year
            issue(
                "trn:publication:year",
                "125A",
                PublicationPeriod::Year { year: 2025 },
            ),
        ] {
            repository.insert(&publication).await.expect("insert");

            let found = repository.find_by_id(&publication.id).await.expect("find");
            assert_eq!(
                found,
                Some(PublicationEntry {
                    publication,
                    description: LocalizedText::default(),
                    ownership: None,
                    purchase: None,
                })
            );
        }
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_publications.sql")
    )]
    async fn it_should_refuse_duplicates_and_unknown_series(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqlitePublicationRepository::new(&mut conn);
        let period = PublicationPeriod::Year { year: 2024 };
        let mut unknown_series = issue("trn:publication:unknown-series", "1", period);
        if let PublicationDetails::Magazine(issue) = &mut unknown_series.details {
            issue.series.id = series_id("trn:magazine-series:unknown");
        }

        for publication in [
            book(BOOK, None),
            book("trn:publication:same-isbn", Some("9780306406157")),
            issue("trn:publication:same-issue", "125a", period),
            unknown_series,
        ] {
            let result = repository.insert(&publication).await;
            assert!(result.is_err(), "{}", publication.id);
        }
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_publications.sql")
    )]
    async fn it_should_update_metadata_and_keep_the_ownership(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqlitePublicationRepository::new(&mut conn);
        let period = PublicationPeriod::Month {
            year: 2025,
            month: 12,
        };

        for publication in [book(BOOK, None), issue(ISSUE, "130", period)] {
            let before = repository
                .find_by_id(&publication.id)
                .await
                .expect("find")
                .expect("should exist");
            repository.update(&publication).await.expect("update");

            let found = repository.find_by_id(&publication.id).await.expect("find");
            assert_eq!(
                found,
                Some(PublicationEntry {
                    publication,
                    description: LocalizedText::default(),
                    ownership: before.ownership,
                    purchase: before.purchase,
                })
            );
        }
        let versions: Vec<i64> = sqlx::query_scalar("SELECT version FROM publications ORDER BY id")
            .fetch_all(&mut *conn)
            .await
            .expect("versions");
        assert_eq!(versions, [1, 0, 1]);
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_publications.sql")
    )]
    async fn it_should_not_update_a_missing_publication_or_its_type(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqlitePublicationRepository::new(&mut conn);

        for value in ["trn:publication:missing", ISSUE] {
            let result = repository.update(&book(value, None)).await;
            assert!(
                matches!(result, Err(DomainError::NotFound { .. })),
                "{value}"
            );
        }
        assert_eq!(count(&mut conn, "books").await, 2);
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_publications.sql")
    )]
    async fn it_should_delete_publications_with_everything_about_them(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqlitePublicationRepository::new(&mut conn);

        repository
            .set_description(&id(BOOK), Language::English, Some("About wagons"))
            .await
            .expect("describe");
        assert!(repository.delete(&id(BOOK)).await.expect("delete book"));
        assert!(repository.delete(&id(ISSUE)).await.expect("delete issue"));
        assert!(!repository.delete(&id(BOOK)).await.expect("delete again"));

        assert_eq!(repository.find_by_id(&id(BOOK)).await.expect("find"), None);
        for (table, expected) in [
            ("publications", 1),
            ("books", 1),
            ("book_authors", 1),
            ("magazine_issues", 0),
            ("user_publications", 0),
            ("publication_translations", 0),
            ("magazine_series", 3),
        ] {
            assert_eq!(count(&mut conn, table).await, expected, "{table}");
        }
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_publications.sql")
    )]
    async fn it_should_describe_a_publication_in_each_language(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqlitePublicationRepository::new(&mut conn);
        let text = |en: Option<&str>, it: Option<&str>| LocalizedText {
            en: en.map(str::to_string),
            it: it.map(str::to_string),
            ..Default::default()
        };

        for (language, description, expected) in [
            (Language::English, Some("Old"), text(Some("Old"), None)),
            (Language::English, Some("New"), text(Some("New"), None)),
            (
                Language::Italian,
                Some("Carri"),
                text(Some("New"), Some("Carri")),
            ),
            (Language::English, None, text(None, Some("Carri"))),
        ] {
            repository
                .set_description(&id(BOOK), language, description)
                .await
                .expect("set description");
            let found = repository.find_by_id(&id(BOOK)).await.expect("find");
            assert_eq!(found.expect("should exist").description, expected);
            let all = repository.find_all().await.expect("find all");
            assert_eq!(all[0].description, expected);
            assert_eq!(all[1].description, LocalizedText::default());
        }
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_publications.sql")
    )]
    async fn it_should_refuse_half_a_cover_price(pool: SqlitePool) {
        for change in [
            "cover_price_amount = 100",
            "cover_price_currency = 'EUR'",
            "cover_price_amount = 0, cover_price_currency = 'EUR'",
            "cover_price_amount = 100, cover_price_currency = 'XXX'",
        ] {
            let sql = format!("UPDATE publications SET {change}");
            let result = sqlx::query(sqlx::AssertSqlSafe(sql)).execute(&pool).await;
            assert!(result.is_err(), "{change}");
        }
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_publications.sql")
    )]
    async fn it_should_set_replace_and_remove_the_ownership(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqlitePublicationRepository::new(&mut conn);
        let wanted = Ownership {
            status: PublicationStatus::Wanted,
            acquired_at: None,
            notes: Some("Any edition".to_string()),
        };
        let owned = Ownership {
            status: PublicationStatus::Owned,
            acquired_at: NaiveDate::from_ymd_opt(2026, 2, 3),
            notes: None,
        };

        for ownership in [Some(wanted), Some(owned), None] {
            repository
                .set_ownership(&id(PLAIN_BOOK), ownership.as_ref())
                .await
                .expect("set ownership");
            let view = repository
                .find_by_id(&id(PLAIN_BOOK))
                .await
                .expect("find")
                .expect("should exist");
            assert_eq!(view.ownership, ownership);
        }

        let missing = id("trn:publication:missing");
        let ownership = Ownership {
            status: PublicationStatus::Wanted,
            acquired_at: None,
            notes: None,
        };
        let result = repository.set_ownership(&missing, Some(&ownership)).await;
        assert!(result.is_err());
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_publications.sql")
    )]
    async fn it_should_find_series(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqlitePublicationRepository::new(&mut conn);

        let all = repository.find_all_series().await.expect("all series");
        let names: Vec<&str> = all.iter().map(|series| series.name.as_str()).collect();
        assert_eq!(names, ["No Issues", "Railway Modeller", "Tutto Treno"]);

        let by_id = repository.find_series_by_id(&series_id(SERIES)).await;
        assert_eq!(by_id.expect("by id"), Some(railway_modeller()));
        let by_name = repository.find_series_by_name("RAILWAY modeller").await;
        assert_eq!(by_name.expect("by name"), Some(railway_modeller()));
        let missing = repository.find_series_by_name("Railway").await;
        assert_eq!(missing.expect("by name"), None);
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_publications.sql")
    )]
    async fn it_should_insert_and_update_series(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqlitePublicationRepository::new(&mut conn);
        let mut series = MagazineSeries {
            id: series_id("trn:magazine-series:new"),
            name: "New".to_string(),
            publisher: Some("Peco".to_string()),
        };

        repository.insert_series(&series).await.expect("insert");
        let found = repository.find_series_by_id(&series.id).await;
        assert_eq!(found.expect("find"), Some(series.clone()));
        series.name = "Renamed".to_string();
        series.publisher = None;
        repository.update_series(&series).await.expect("update");
        let found = repository.find_series_by_id(&series.id).await;
        assert_eq!(found.expect("find"), Some(series.clone()));

        // Names are unique, ignoring case
        series.name = "tutto treno".to_string();
        assert!(repository.update_series(&series).await.is_err());
        series.id = series_id("trn:magazine-series:other");
        assert!(repository.insert_series(&series).await.is_err());
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_publications.sql")
    )]
    async fn it_should_delete_only_the_series_without_issues(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqlitePublicationRepository::new(&mut conn);

        repository.delete_empty_series().await.expect("delete");

        let left = repository.find_all_series().await.expect("all series");
        assert_eq!(left, [railway_modeller()]);
    }
}
