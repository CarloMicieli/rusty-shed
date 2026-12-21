use crate::core::domain::identifiers::Identifier;
use crate::impl_identifier_traits;
use serde::{Deserialize, Serialize};

/// Unique identifier of a publication, such as `trn:publication:railway-modeller-issue-125`.
///
/// It is built when the publication is created and never changes afterwards.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, specta::Type, sqlx::Type)]
#[serde(transparent)]
#[specta(transparent)]
#[sqlx(transparent)]
pub struct PublicationId(String);

impl_identifier_traits!(PublicationId);

impl AsRef<str> for PublicationId {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl Identifier for PublicationId {
    const PREFIX: &'static str = "trn:publication";

    fn from_string_unchecked(s: String) -> Self {
        PublicationId(s)
    }
}
