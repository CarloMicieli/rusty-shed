//! Strongly-typed identifier for the `Livery` catalog domain entity.

use crate::core::domain::identifiers::Identifier;
use crate::impl_identifier_traits;
use serde::{Deserialize, Serialize};

/// Strongly-typed identifier for a livery in the catalog domain.
///
/// `LiveryId` wraps a string value and provides a distinct type instead of
/// using plain strings everywhere. This improves type safety and makes intent
/// explicit in function signatures and data structures.
///
/// The identifier follows the TRN format: `trn:livery:{railway}-{colours}`.
/// All identifiers are automatically slugified and validated.
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Serialize,
    Deserialize,
    specta::Type,
    sqlx::Type,
)]
#[serde(transparent)]
#[specta(transparent)]
#[sqlx(transparent)]
pub struct LiveryId(String);

impl_identifier_traits!(LiveryId);

impl AsRef<str> for LiveryId {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl Identifier for LiveryId {
    const PREFIX: &'static str = "trn:livery";

    fn from_string_unchecked(s: String) -> Self {
        LiveryId(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn it_should_new_from_parts() {
        let id = LiveryId::new_from_parts(&["fs-castano-isabella"]);
        assert_eq!(id.as_ref(), "trn:livery:fs-castano-isabella");
    }

    #[test]
    fn it_should_try_from_str_success() {
        let id =
            LiveryId::try_from("trn:livery:fs-castano-isabella").expect("expected valid livery id");
        assert_eq!(id.as_ref(), "trn:livery:fs-castano-isabella");
    }

    #[test]
    fn it_should_try_from_str_empty_fails() {
        let err = LiveryId::try_from("").expect_err("empty livery id should fail");
        let msg = format!("{}", err);
        assert!(msg.contains("Invalid prefix"));
    }

    #[test]
    fn it_should_try_from_str_invalid_prefix_fails() {
        let err = LiveryId::try_from("trn:other:test").expect_err("wrong prefix should fail");
        let msg = format!("{}", err);
        assert!(msg.contains("Invalid prefix"));
    }

    #[test]
    fn it_should_display_outputs_inner_string() {
        let id = LiveryId::new_from_parts(&["db-verkehrsrot"]);
        assert_eq!(id.to_string(), "trn:livery:db-verkehrsrot");
    }

    #[test]
    fn it_should_serde_roundtrip_as_string() {
        let id = LiveryId::new_from_parts(&["sbb-grun"]);
        let s = serde_json::to_string(&id).expect("serialize");
        assert_eq!(s, "\"trn:livery:sbb-grun\"");
        let de: LiveryId = serde_json::from_str(&s).expect("deserialize");
        assert_eq!(de, id);
    }
}
