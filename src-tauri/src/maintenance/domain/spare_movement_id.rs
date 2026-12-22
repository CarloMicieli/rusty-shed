use crate::core::domain::identifiers::Identifier;
use crate::impl_identifier_traits;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Strongly-typed identifier for a stock movement of a spare product: `trn:spare-movement:{uuid}`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, specta::Type, sqlx::Type)]
#[serde(transparent)]
#[specta(transparent)]
#[sqlx(transparent)]
pub struct SpareMovementId(String);

impl_identifier_traits!(SpareMovementId);

impl AsRef<str> for SpareMovementId {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl Identifier for SpareMovementId {
    const PREFIX: &'static str = "trn:spare-movement";

    fn from_string_unchecked(s: String) -> Self {
        SpareMovementId(s)
    }
}

impl Default for SpareMovementId {
    /// Generates a new identifier.
    fn default() -> Self {
        Self::new_from_parts(&[&Uuid::new_v4().to_string()])
    }
}
