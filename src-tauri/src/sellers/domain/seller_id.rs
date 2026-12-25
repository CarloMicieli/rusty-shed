use crate::core::domain::identifiers::Identifier;
use crate::impl_identifier_traits;
use serde::{Deserialize, Serialize};

/// Strongly-typed identifier for a seller. Format: `trn:seller:{slug}`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, specta::Type, sqlx::Type)]
#[sqlx(transparent)]
#[serde(transparent)]
#[specta(transparent)]
pub struct SellerId(pub String);

impl_identifier_traits!(SellerId);

impl AsRef<str> for SellerId {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl Identifier for SellerId {
    const PREFIX: &'static str = "trn:seller";

    fn from_string_unchecked(s: String) -> Self {
        SellerId(s)
    }
}

impl SellerId {
    /// Gives the id of a new seller: the slug of its name, followed by a number when the slug is
    /// taken, for example by a seller that was renamed and kept its id.
    pub fn next_available(name: &str, is_taken: impl Fn(&SellerId) -> bool) -> Self {
        let slug = SellerId::new_from_parts(&[name]);
        let mut id = slug.clone();
        let mut suffix = 2;
        while is_taken(&id) {
            id = SellerId(format!("{slug}-{suffix}"));
            suffix += 1;
        }
        id
    }
}

/// Garde validator: rejects a `&str` that cannot be parsed as a `SellerId`.
pub fn validate_seller_trn(value: &str, _: &()) -> garde::Result {
    SellerId::try_from(value)
        .map(|_| ())
        .map_err(|_| garde::Error::new("error_invalid_seller_id"))
}

/// Garde validator: accepts `None`; rejects `Some(s)` that cannot be parsed as a `SellerId`.
pub fn validate_opt_seller_trn(value: &Option<String>, _: &()) -> garde::Result {
    match value {
        Some(s) => validate_seller_trn(s, &()),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn it_should_new_from_parts_creates_expected_slug() {
        let id = SellerId::new_from_parts(&["My Shop"]);
        let expected = "trn:seller:my-shop";
        assert_eq!(id.as_ref(), expected);
    }

    #[test]
    fn it_should_number_the_id_when_the_slug_is_taken() {
        let taken = ["trn:seller:my-shop", "trn:seller:my-shop-2"];
        let id = SellerId::next_available("My Shop", |id| taken.contains(&id.as_ref()));
        assert_eq!(id.as_ref(), "trn:seller:my-shop-3");
    }

    #[test]
    fn it_should_try_from_str_empty_fails() {
        let res = SellerId::try_from("");
        assert!(res.is_err());
    }

    #[test]
    fn it_should_try_from_str_ok() {
        let s = "trn:seller:foo";
        let id = SellerId::try_from(s).unwrap();
        assert_eq!(id.as_ref(), s);
    }

    #[test]
    fn it_should_try_from_string_ok() {
        let s = "trn:seller:bar".to_string();
        let id = SellerId::try_from(s.clone()).unwrap();
        assert_eq!(id.to_string(), s);
    }

    #[test]
    fn it_should_display_outputs_inner() {
        let id = SellerId::new_from_parts(&["baz"]);
        assert_eq!(format!("{}", id), "trn:seller:baz");
    }
}
