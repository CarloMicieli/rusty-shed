use crate::core::domain::identifiers::Identifier;
use crate::impl_identifier_traits;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Strongly-typed identifier for a scenery inventory: `trn:scenery-inventory:{uuid}`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, specta::Type, sqlx::Type)]
#[serde(transparent)]
#[specta(transparent)]
#[sqlx(transparent)]
pub struct SceneryInventoryId(String);

impl_identifier_traits!(SceneryInventoryId);

impl AsRef<str> for SceneryInventoryId {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl Identifier for SceneryInventoryId {
    const PREFIX: &'static str = "trn:scenery-inventory";

    fn from_string_unchecked(s: String) -> Self {
        SceneryInventoryId(s)
    }
}

impl Default for SceneryInventoryId {
    /// Generates a new identifier.
    fn default() -> Self {
        Self::new_from_parts(&[&Uuid::new_v4().to_string()])
    }
}
