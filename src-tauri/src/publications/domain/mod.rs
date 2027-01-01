mod isbn;
mod magazine_series;
mod missing_issues;
mod ownership;
mod publication;
mod publication_id;
mod publication_language;
mod publication_period;
mod purchase;
mod repository;

pub use isbn::Isbn;
pub use magazine_series::{MagazineSeries, MagazineSeriesId, MagazineSeriesView};
pub use missing_issues::{MissingIssues, find_missing_issues};
pub use ownership::{Ownership, PublicationStatus};
pub use publication::{
    Book, MagazineIssue, Publication, PublicationDetails, PublicationEntry, PublicationView,
};
pub use publication_id::PublicationId;
pub use publication_language::PublicationLanguage;
pub use publication_period::PublicationPeriod;
pub use purchase::{PublicationPurchase, PublicationPurchaseView};
pub use repository::{PublicationRepository, PublicationsUowExt};

#[cfg(test)]
pub use repository::MockPublicationRepository;

use crate::core::domain::domain_error::DomainError;

/// Trims a text that must be given.
fn required(text: &str, what: &str) -> Result<String, DomainError> {
    let text = text.trim();
    if text.is_empty() {
        return Err(DomainError::validation_general(format!(
            "{what} is required"
        )));
    }
    Ok(text.to_string())
}

/// Trims a text that may be missing or blank.
fn optional(text: Option<String>) -> Option<String> {
    text.map(|text| text.trim().to_string())
        .filter(|text| !text.is_empty())
}

/// A single identifier segment for `text`, told apart by the attempt number.
///
/// Identifiers become the names of the cover files, hence the limit in length.
fn id_segment(text: &str, fallback: &str, attempt: u32) -> String {
    const MAX_LENGTH: usize = 100;

    let mut slug = crate::core::domain::identifiers::slugify_entity_name(text);
    // Slugs are plain ASCII, so any position is a character boundary
    slug.truncate(MAX_LENGTH);
    let slug = match slug.trim_end_matches('-') {
        "" => fallback,
        slug => slug,
    };
    match attempt {
        0 => slug.to_string(),
        _ => format!("{slug}-{}", attempt + 1),
    }
}
