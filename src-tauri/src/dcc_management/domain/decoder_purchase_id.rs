use crate::core::domain::identifiers::Identifier;
use crate::impl_identifier_traits;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Strongly-typed identifier for a decoder purchase: `trn:decoder-purchase:{uuid}`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, specta::Type, sqlx::Type)]
#[serde(transparent)]
#[specta(transparent)]
#[sqlx(transparent)]
pub struct DecoderPurchaseId(String);

impl_identifier_traits!(DecoderPurchaseId);

impl AsRef<str> for DecoderPurchaseId {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl Identifier for DecoderPurchaseId {
    const PREFIX: &'static str = "trn:decoder-purchase";

    fn from_string_unchecked(s: String) -> Self {
        DecoderPurchaseId(s)
    }
}

impl Default for DecoderPurchaseId {
    /// Generates a new identifier.
    fn default() -> Self {
        Self::new_from_parts(&[&Uuid::new_v4().to_string()])
    }
}
