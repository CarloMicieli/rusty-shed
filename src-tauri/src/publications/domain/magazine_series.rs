use super::{MissingIssues, id_segment, optional, required};
use crate::core::domain::domain_error::DomainError;
use crate::core::domain::identifiers::Identifier;
use crate::impl_identifier_traits;
use serde::{Deserialize, Serialize};

/// Unique identifier of a magazine, such as `trn:magazine-series:railway-modeller`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, specta::Type, sqlx::Type)]
#[serde(transparent)]
#[specta(transparent)]
#[sqlx(transparent)]
pub struct MagazineSeriesId(String);

impl_identifier_traits!(MagazineSeriesId);

impl AsRef<str> for MagazineSeriesId {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl Identifier for MagazineSeriesId {
    const PREFIX: &'static str = "trn:magazine-series";

    fn from_string_unchecked(s: String) -> Self {
        MagazineSeriesId(s)
    }
}

/// A magazine, as opposed to one of its issues.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct MagazineSeries {
    pub id: MagazineSeriesId,
    pub name: String,
    /// The same for all its issues.
    pub publisher: Option<String>,
}

impl MagazineSeries {
    pub fn new(
        id: MagazineSeriesId,
        name: &str,
        publisher: Option<String>,
    ) -> Result<Self, DomainError> {
        Ok(Self {
            id,
            name: required(name, "Magazine name")?,
            publisher: optional(publisher),
        })
    }

    /// The identifier for a new magazine; later attempts give other ones.
    pub fn id_for(name: &str, attempt: u32) -> MagazineSeriesId {
        MagazineSeriesId::new_from_parts(&[&id_segment(name, "magazine", attempt)])
    }
}

/// A magazine with the gaps in the numbers of its issues.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct MagazineSeriesView {
    pub id: MagazineSeriesId,
    pub name: String,
    pub publisher: Option<String>,
    pub missing: Vec<MissingIssues>,
}
