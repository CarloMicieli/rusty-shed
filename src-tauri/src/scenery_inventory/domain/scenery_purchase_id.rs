use crate::core::domain::identifiers::Identifier;
use crate::impl_identifier_traits;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Strongly-typed identifier for a scenery purchase: `trn:scenery-purchase:{uuid}`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, specta::Type, sqlx::Type)]
#[serde(transparent)]
#[specta(transparent)]
#[sqlx(transparent)]
pub struct SceneryPurchaseId(String);

impl_identifier_traits!(SceneryPurchaseId);

impl AsRef<str> for SceneryPurchaseId {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl Identifier for SceneryPurchaseId {
    const PREFIX: &'static str = "trn:scenery-purchase";

    fn from_string_unchecked(s: String) -> Self {
        SceneryPurchaseId(s)
    }
}

impl Default for SceneryPurchaseId {
    /// Generates a new identifier.
    fn default() -> Self {
        Self::new_from_parts(&[&Uuid::new_v4().to_string()])
    }
}
