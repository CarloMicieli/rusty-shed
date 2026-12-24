use crate::core::domain::identifiers::Identifier;
use crate::impl_identifier_traits;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Strongly-typed identifier for a spare product: `trn:spare-product:{uuid}`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, specta::Type, sqlx::Type)]
#[serde(transparent)]
#[specta(transparent)]
#[sqlx(transparent)]
pub struct SpareProductId(String);

impl_identifier_traits!(SpareProductId);

impl AsRef<str> for SpareProductId {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl Identifier for SpareProductId {
    const PREFIX: &'static str = "trn:spare-product";

    fn from_string_unchecked(s: String) -> Self {
        SpareProductId(s)
    }
}

impl Default for SpareProductId {
    /// Generates a new identifier.
    fn default() -> Self {
        Self::new_from_parts(&[&Uuid::new_v4().to_string()])
    }
}
