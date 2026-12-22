use crate::core::domain::identifiers::Identifier;
use crate::impl_identifier_traits;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Strongly-typed identifier for a purchase of a spare product: `trn:spare-purchase:{uuid}`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, specta::Type, sqlx::Type)]
#[serde(transparent)]
#[specta(transparent)]
#[sqlx(transparent)]
pub struct SparePurchaseId(String);

impl_identifier_traits!(SparePurchaseId);

impl AsRef<str> for SparePurchaseId {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl Identifier for SparePurchaseId {
    const PREFIX: &'static str = "trn:spare-purchase";

    fn from_string_unchecked(s: String) -> Self {
        SparePurchaseId(s)
    }
}

impl Default for SparePurchaseId {
    /// Generates a new identifier.
    fn default() -> Self {
        Self::new_from_parts(&[&Uuid::new_v4().to_string()])
    }
}
