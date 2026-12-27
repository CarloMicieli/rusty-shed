use crate::core::domain::identifiers::Identifier;
use crate::impl_identifier_traits;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Strongly-typed identifier for a price tracked on a wishlist item.
///
/// Wraps a formatted `String` of the form `trn:tracked-price:{uuid}`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, specta::Type, sqlx::Type)]
#[sqlx(transparent)]
#[serde(transparent)]
#[specta(transparent)]
pub struct TrackedPriceId(pub String);

impl_identifier_traits!(TrackedPriceId);

impl TrackedPriceId {
    /// Create a new `TrackedPriceId` from a given `Uuid`.
    ///
    /// # Parameters
    /// - `id`: the UUID to create the TrackedPriceId from
    ///
    /// # Returns
    /// A new `TrackedPriceId` instance with a TRN.
    pub fn from_uuid(id: &Uuid) -> Self {
        TrackedPriceId::new_from_parts(&[&id.to_string()])
    }
}

impl AsRef<str> for TrackedPriceId {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl Identifier for TrackedPriceId {
    const PREFIX: &'static str = "trn:tracked-price";

    fn from_string_unchecked(s: String) -> Self {
        TrackedPriceId(s)
    }
}

/// Garde validator: rejects a `&str` that cannot be parsed as a `TrackedPriceId`.
pub fn validate_tracked_price_id(value: &str, _: &()) -> garde::Result {
    TrackedPriceId::try_from(value)
        .map(|_| ())
        .map_err(|_| garde::Error::new("error_invalid_tracked_price_id"))
}

/// Generate a new `TrackedPriceId` using a random `Uuid`.
///
/// The default value is a namespaced string of the form `trn:tracked-price:{uuid}`.
impl Default for TrackedPriceId {
    fn default() -> Self {
        TrackedPriceId::from_uuid(&Uuid::new_v4())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;
    use pretty_assertions::assert_ne;

    #[test]
    fn it_should_try_from_str_success() {
        let trn = "trn:tracked-price:550e8400-e29b-41d4-a716-446655440000";
        let id = TrackedPriceId::try_from(trn).expect("expected valid id");
        assert_eq!(id.to_string(), trn);
    }

    #[test]
    fn it_should_try_from_str_invalid_fails() {
        let err = TrackedPriceId::try_from("").expect_err("invalid uuid should fail");
        let msg = format!("{}", err);
        assert!(msg.contains("Invalid prefix") || msg.contains("invalid UUID"));
    }

    #[test]
    fn it_should_serde_roundtrip() {
        let trn = "trn:tracked-price:550e8400-e29b-41d4-a716-446655440000";
        let id = TrackedPriceId::try_from(trn).unwrap();
        let s = serde_json::to_string(&id).expect("serialize");
        let de: TrackedPriceId = serde_json::from_str(&s).expect("deserialize");
        assert_eq!(de, id);
    }

    #[test]
    fn it_should_try_from_string_success() {
        let trn = String::from("trn:tracked-price:550e8400-e29b-41d4-a716-446655440000");
        let id = TrackedPriceId::try_from(trn).expect("expected valid id from String");
        assert_eq!(
            id.to_string(),
            "trn:tracked-price:550e8400-e29b-41d4-a716-446655440000"
        );
    }

    #[test]
    fn it_should_default_generates_random_uuid() {
        let id = TrackedPriceId::default();
        assert_ne!(id.0, format!("trn:tracked-price:{}", uuid::Uuid::nil()));
    }

    #[test]
    fn it_should_display_outputs_uuid() {
        let trn = "trn:tracked-price:550e8400-e29b-41d4-a716-446655440000";
        let id = TrackedPriceId::try_from(trn).unwrap();
        assert_eq!(format!("{}", id), trn);
    }
}
