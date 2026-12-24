use crate::core::domain::identifiers::Identifier;
use crate::impl_identifier_traits;
use serde::{Deserialize, Serialize};

/// Strongly-typed identifier for a scenery product.
///
/// The canonical form is `trn:scenery:{manufacturer}:{product_code}`. It is
/// assigned when the product is created and does not follow later changes.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, specta::Type, sqlx::Type)]
#[serde(transparent)]
#[specta(transparent)]
#[sqlx(transparent)]
pub struct SceneryId(String);

impl_identifier_traits!(SceneryId);

impl AsRef<str> for SceneryId {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl Identifier for SceneryId {
    const PREFIX: &'static str = "trn:scenery";

    fn from_string_unchecked(s: String) -> Self {
        SceneryId(s)
    }
}
