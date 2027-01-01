use crate::core::domain::{LocalizedField, MonetaryAmount};
use crate::publications::application::{PublicationDetailsInput, PublicationInput};
use crate::publications::domain::{
    MagazineSeriesId, Ownership, PublicationId, PublicationPeriod, PublicationPurchase,
};
use garde::Validate;
use serde::Deserialize;

/// The metadata of a publication; the domain checks it.
#[derive(Debug, Clone, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct PublicationArgs {
    /// ISO 639-1 code.
    pub language: String,
    pub pages: Option<u32>,
    /// The list price printed on it, which is no spending.
    pub cover_price: Option<MonetaryAmount>,
    /// The description in one language, blank to remove it. Those in other languages are kept.
    pub description: LocalizedField,
    pub details: PublicationDetailsArgs,
}

#[derive(Debug, Clone, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct BookArgs {
    pub title: String,
    pub authors: Vec<String>,
    pub publisher: String,
    /// ISBN-10 or ISBN-13.
    pub isbn: Option<String>,
    pub edition: Option<String>,
    /// The year it came out.
    pub publication_year: Option<i32>,
}

#[derive(Debug, Clone, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct MagazineIssueArgs {
    /// The magazine is created when there is none with this name.
    pub series_name: String,
    /// The publisher of the magazine, which changes for all its issues. Missing when not known.
    pub publisher: Option<String>,
    pub number: String,
    pub period: PublicationPeriod,
}

#[derive(Debug, Clone, Deserialize, specta::Type)]
#[serde(tag = "type", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PublicationDetailsArgs {
    Book(BookArgs),
    Magazine(MagazineIssueArgs),
}

#[derive(Debug, Clone, Deserialize, specta::Type, Validate)]
#[garde(allow_unvalidated)]
#[serde(rename_all = "camelCase")]
pub struct CreatePublicationArgs {
    pub publication: PublicationArgs,
    /// `None` when it is neither owned nor wanted.
    pub ownership: Option<Ownership>,
    /// What was paid for an owned one, if it is known.
    #[garde(dive)]
    pub purchase: Option<PublicationPurchase>,
}

#[derive(Debug, Clone, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SetPublicationOwnershipArgs {
    pub id: PublicationId,
    /// `None` when it is neither owned nor wanted.
    pub ownership: Option<Ownership>,
}

#[derive(Debug, Clone, Deserialize, specta::Type, Validate)]
#[garde(allow_unvalidated)]
#[serde(rename_all = "camelCase")]
pub struct SetPublicationPurchaseArgs {
    pub id: PublicationId,
    /// `None` removes the purchase; the publication stays owned.
    #[garde(dive)]
    pub purchase: Option<PublicationPurchase>,
}

#[derive(Debug, Clone, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct RenameMagazineSeriesArgs {
    pub id: MagazineSeriesId,
    pub new_name: String,
}

impl From<PublicationArgs> for PublicationInput {
    fn from(args: PublicationArgs) -> Self {
        Self {
            language: args.language,
            pages: args.pages,
            cover_price: args.cover_price,
            description: args.description,
            details: match args.details {
                PublicationDetailsArgs::Book(book) => PublicationDetailsInput::Book {
                    title: book.title,
                    authors: book.authors,
                    publisher: book.publisher,
                    isbn: book.isbn,
                    edition: book.edition,
                    publication_year: book.publication_year,
                },
                PublicationDetailsArgs::Magazine(issue) => PublicationDetailsInput::Magazine {
                    series_name: issue.series_name,
                    publisher: issue.publisher,
                    number: issue.number,
                    period: issue.period,
                },
            },
        }
    }
}
