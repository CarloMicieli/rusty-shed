use crate::core::domain::{LocalizedField, MonetaryAmount};
use crate::publications::domain::PublicationPeriod;

/// The metadata of a publication as given by the user, not checked yet.
#[derive(Debug, Clone)]
pub struct PublicationInput {
    pub language: String,
    pub pages: Option<u32>,
    pub cover_price: Option<MonetaryAmount>,
    /// The description in one language, blank to remove it. Those in other languages are kept.
    pub description: LocalizedField,
    pub details: PublicationDetailsInput,
}

#[derive(Debug, Clone)]
pub enum PublicationDetailsInput {
    Book {
        title: String,
        authors: Vec<String>,
        publisher: String,
        isbn: Option<String>,
        edition: Option<String>,
        publication_year: Option<i32>,
    },
    Magazine {
        /// The magazine is created when there is none with this name.
        series_name: String,
        /// Of the magazine, and so of all its issues; blank or missing when it has none.
        publisher: Option<String>,
        number: String,
        period: PublicationPeriod,
    },
}
