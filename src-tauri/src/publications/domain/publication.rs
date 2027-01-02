use super::publication_period::PUBLICATION_YEARS;
use super::{
    Isbn, MagazineSeries, Ownership, PublicationId, PublicationLanguage, PublicationPeriod,
    PublicationPurchaseView, id_segment, optional, required,
};
use crate::core::domain::domain_error::DomainError;
use crate::core::domain::identifiers::Identifier;
use crate::core::domain::{Language, LocalizedField, LocalizedText, MonetaryAmount};
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct Book {
    pub title: String,
    /// At least one, in the order they are credited.
    pub authors: Vec<String>,
    pub publisher: String,
    pub isbn: Option<Isbn>,
    pub edition: Option<String>,
    /// The year it came out, not the one it was bought in.
    pub publication_year: Option<i32>,
}

impl Book {
    pub fn new(
        title: &str,
        authors: Vec<String>,
        publisher: &str,
        isbn: Option<String>,
        edition: Option<String>,
        publication_year: Option<i32>,
    ) -> Result<Self, DomainError> {
        let authors: Vec<String> = authors
            .into_iter()
            .filter_map(|author| optional(Some(author)))
            .collect();
        if authors.is_empty() {
            return Err(DomainError::validation_general(
                "At least one author is required",
            ));
        }
        if publication_year.is_some_and(|year| !PUBLICATION_YEARS.contains(&year)) {
            return Err(DomainError::validation_general(
                "The publication year is not valid",
            ));
        }
        Ok(Self {
            title: required(title, "Title")?,
            authors,
            publisher: required(publisher, "Publisher")?,
            isbn: optional(isbn).map(|isbn| Isbn::parse(&isbn)).transpose()?,
            edition: optional(edition),
            publication_year,
        })
    }
}

/// One issue of a magazine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct MagazineIssue {
    pub series: MagazineSeries,
    /// Usually a number, but special issues may have anything else.
    pub number: String,
    pub period: PublicationPeriod,
}

impl MagazineIssue {
    pub fn new(
        series: MagazineSeries,
        number: &str,
        period: PublicationPeriod,
    ) -> Result<Self, DomainError> {
        Ok(Self {
            series,
            number: required(number, "Issue number")?,
            period: period.validated()?,
        })
    }
}

/// The attributes that depend on the type of the publication.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(tag = "type", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PublicationDetails {
    Book(Book),
    Magazine(MagazineIssue),
}

impl PublicationDetails {
    /// The code of the type in the database and in archives.
    pub fn type_code(&self) -> &'static str {
        match self {
            Self::Book(_) => "BOOK",
            Self::Magazine(_) => "MAGAZINE",
        }
    }
}

/// A book or a magazine issue, whether or not the user has it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct Publication {
    pub id: PublicationId,
    pub language: PublicationLanguage,
    pub pages: Option<u32>,
    /// The list price printed on it. It is not what the user paid, so it is no spending.
    pub cover_price: Option<MonetaryAmount>,
    pub details: PublicationDetails,
}

impl Publication {
    pub fn new(
        id: PublicationId,
        language: &str,
        pages: Option<u32>,
        cover_price: Option<MonetaryAmount>,
        details: PublicationDetails,
    ) -> Result<Self, DomainError> {
        if pages.is_some_and(|pages| pages == 0 || pages > i32::MAX as u32) {
            return Err(DomainError::validation_general(
                "The number of pages must be greater than zero",
            ));
        }
        if cover_price.as_ref().is_some_and(|price| price.amount <= 0) {
            return Err(DomainError::validation_general(
                "The cover price must be greater than zero",
            ));
        }
        Ok(Self {
            id,
            language: PublicationLanguage::parse(language)?,
            pages,
            cover_price,
            details,
        })
    }

    /// The identifier for a new publication; later attempts give other ones.
    pub fn id_for(details: &PublicationDetails, attempt: u32) -> PublicationId {
        let segment = match details {
            PublicationDetails::Book(book) => id_segment(&book.title, "book", attempt),
            PublicationDetails::Magazine(issue) => id_segment(
                &format!("{} issue {}", issue.series.name, issue.number),
                "issue",
                attempt,
            ),
        };
        PublicationId::new_from_parts(&[&segment])
    }
}

/// A publication as it is stored, with its texts in every language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublicationEntry {
    pub publication: Publication,
    /// What it is about. Not related to the language it is printed in.
    pub description: LocalizedText,
    /// `None` when it is neither owned nor wanted.
    pub ownership: Option<Ownership>,
    /// Only for owned publications, when what was paid is known.
    pub purchase: Option<PublicationPurchaseView>,
}

impl PublicationEntry {
    /// The publication with its description in the given language, or else in another one.
    pub fn into_view(self, language: Language) -> PublicationView {
        PublicationView {
            description: LocalizedField::resolve(&self.description, language),
            descriptions: self.description,
            publication: self.publication,
            ownership: self.ownership,
            purchase: self.purchase,
        }
    }
}

/// A publication together with what the user has to do with it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct PublicationView {
    pub publication: Publication,
    /// What it is about, in the language of the user or else in another one.
    pub description: Option<LocalizedField>,
    /// The description in every language, to edit it.
    pub descriptions: LocalizedText,
    /// `None` when it is neither owned nor wanted.
    pub ownership: Option<Ownership>,
    /// Only for owned publications, when what was paid is known.
    pub purchase: Option<PublicationPurchaseView>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::domain::Currency;
    use pretty_assertions::assert_eq;
    use rstest::rstest;

    fn book(title: &str, authors: &[&str], isbn: Option<&str>) -> Result<Book, DomainError> {
        Book::new(
            title,
            authors.iter().map(ToString::to_string).collect(),
            " Ian Allan ",
            isbn.map(str::to_string),
            Some(" ".to_string()),
            None,
        )
    }

    fn issue(series: &str, number: &str) -> PublicationDetails {
        let series = MagazineSeries::new(MagazineSeries::id_for(series, 0), series, None).unwrap();
        let period = PublicationPeriod::Year { year: 2025 };
        PublicationDetails::Magazine(MagazineIssue::new(series, number, period).unwrap())
    }

    #[test]
    fn it_should_trim_texts() {
        let book = book(" Steam ", &[" A ", "", "B"], Some(" ")).unwrap();
        assert_eq!(book.title, "Steam");
        assert_eq!(book.authors, ["A", "B"]);
        assert_eq!(book.publisher, "Ian Allan");
        assert_eq!((book.isbn, book.edition), (None, None));
    }

    #[test]
    fn it_should_reject_invalid_books() {
        assert!(book(" ", &["A"], None).is_err());
        assert!(book("Steam", &[" "], None).is_err());
        assert!(book("Steam", &["A"], Some("123")).is_err());
    }

    #[rstest]
    #[case(1799, false)]
    #[case(1800, true)]
    #[case(9999, true)]
    #[case(10_000, false)]
    fn it_should_only_accept_a_year_with_four_digits(#[case] year: i32, #[case] is_valid: bool) {
        let authors = vec!["A".to_string()];
        let book = Book::new("Steam", authors, "P", None, None, Some(year));
        assert_eq!(book.is_ok(), is_valid);
    }

    #[rstest]
    #[case("en", Some(0))]
    #[case("en", Some(u32::MAX))]
    #[case("xx", None)]
    fn it_should_reject_invalid_attributes(#[case] language: &str, #[case] pages: Option<u32>) {
        let details = issue("Railway Modeller", "125");
        let id = Publication::id_for(&details, 0);
        assert!(Publication::new(id, language, pages, None, details).is_err());
    }

    #[rstest]
    #[case(1, true)]
    #[case(0, false)]
    #[case(-1, false)]
    fn it_should_only_accept_a_cover_price_above_zero(#[case] amount: i64, #[case] is_valid: bool) {
        let details = issue("Railway Modeller", "125");
        let id = Publication::id_for(&details, 0);
        let price = MonetaryAmount::new(amount, Currency::EUR);
        let publication = Publication::new(id, "en", None, Some(price), details);
        assert_eq!(publication.is_ok(), is_valid);
    }

    #[test]
    fn it_should_build_readable_identifiers() {
        let id = |details: &PublicationDetails, attempt| {
            Publication::id_for(details, attempt).to_string()
        };
        let modeller = issue("Railway Modeller", "125");
        assert_eq!(
            id(&modeller, 0),
            "trn:publication:railway-modeller-issue-125"
        );
        assert_eq!(
            id(&modeller, 1),
            "trn:publication:railway-modeller-issue-125-2"
        );

        let symbols = PublicationDetails::Book(book("???", &["A"], None).unwrap());
        assert_eq!(id(&symbols, 0), "trn:publication:book");
        let long = PublicationDetails::Book(book(&"steam ".repeat(80), &["A"], None).unwrap());
        assert!(id(&long, 0).len() < 130);
    }
}
