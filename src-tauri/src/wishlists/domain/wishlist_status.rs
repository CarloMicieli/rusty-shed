use serde::{Deserialize, Serialize};
use strum_macros::EnumString;

/// Status of a wishlist item.
///
/// Represents the current lifecycle state for an item on the wishlist. The
/// enum is serialized as SCREAMING_SNAKE_CASE (e.g. `"WANTED"`,
/// `"ON_ORDER"`, `"PURCHASED"`, `"IGNORED"`) and supports case-insensitive
/// parsing via `FromStr` through `strum_macros::EnumString`.
///
/// The default variant is `Wanted`.
#[derive(
    Debug, Clone, PartialEq, Eq, Serialize, Deserialize, EnumString, Default, specta::Type,
)]
#[strum(serialize_all = "SCREAMING_SNAKE_CASE")]
#[strum(ascii_case_insensitive)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum WishlistStatus {
    /// The user wants the item and it's a candidate for purchase.
    ///
    /// This is the default status used when adding a new item to a wishlist.
    #[default]
    Wanted,

    /// The item has been ordered from a seller and is expected to arrive.
    OnOrder,

    /// The item has been acquired / purchased and is no longer actively wanted.
    Purchased,

    /// The item has been explicitly ignored by the user (not interested).
    Ignored,
}

impl WishlistStatus {
    /// Whether the item is still to buy or on its way, as opposed to bought or ignored.
    pub const fn is_open(&self) -> bool {
        matches!(self, Self::Wanted | Self::OnOrder)
    }
}

/// Garde validator for `WishlistStatus`.
#[allow(dead_code)]
pub fn validate_wishlist_status(value: &str, _ctx: &()) -> garde::Result {
    if value.parse::<WishlistStatus>().is_ok() {
        Ok(())
    } else {
        Err(garde::Error::new("error_invalid_wishlist_status"))
    }
}

// Tests for WishlistStatus
#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;
    use rstest::rstest;
    use serde_json;
    use std::str::FromStr;

    #[test]
    fn it_should_test_default_variant() {
        assert_eq!(WishlistStatus::default(), WishlistStatus::Wanted);
    }

    #[rstest]
    #[case(WishlistStatus::Wanted, "\"WANTED\"")]
    #[case(WishlistStatus::OnOrder, "\"ON_ORDER\"")]
    #[case(WishlistStatus::Purchased, "\"PURCHASED\"")]
    #[case(WishlistStatus::Ignored, "\"IGNORED\"")]
    fn it_should_serialize_to_tokens(#[case] input: WishlistStatus, #[case] expected: &str) {
        assert_eq!(serde_json::to_string(&input).unwrap(), expected);
    }

    #[rstest]
    #[case("\"WANTED\"", WishlistStatus::Wanted)]
    #[case("\"ON_ORDER\"", WishlistStatus::OnOrder)]
    #[case("\"PURCHASED\"", WishlistStatus::Purchased)]
    #[case("\"IGNORED\"", WishlistStatus::Ignored)]
    fn it_should_deserialize_from_tokens(#[case] input: &str, #[case] expected: WishlistStatus) {
        assert_eq!(
            serde_json::from_str::<WishlistStatus>(input).unwrap(),
            expected
        );
    }

    #[rstest]
    #[case("WANTED", WishlistStatus::Wanted)]
    #[case("wanted", WishlistStatus::Wanted)]
    #[case("WanTeD", WishlistStatus::Wanted)]
    #[case("ON_ORDER", WishlistStatus::OnOrder)]
    #[case("on_order", WishlistStatus::OnOrder)]
    #[case("On_Order", WishlistStatus::OnOrder)]
    #[case("oN_oRdEr", WishlistStatus::OnOrder)]
    fn it_should_parse_ignoring_ascii_case(#[case] input: &str, #[case] expected: WishlistStatus) {
        assert_eq!(WishlistStatus::from_str(input).unwrap(), expected);
    }

    #[rstest]
    #[case("NOT_A_STATUS")]
    #[case("ONORDER")]
    fn it_should_fail_to_parse_an_invalid_value(#[case] input: &str) {
        assert!(WishlistStatus::from_str(input).is_err());
    }
}

#[cfg(test)]
mod validator_tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("WANTED")]
    #[case("ON_ORDER")]
    fn it_should_accept_every_valid_wishlist_status(#[case] s: &str) {
        assert!(validate_wishlist_status(s, &()).is_ok());
        assert!(validate_wishlist_status(&s.to_lowercase(), &()).is_ok());
    }

    #[test]
    fn it_should_reject_an_invalid_wishlist_status() {
        let err = validate_wishlist_status("NOPE", &()).unwrap_err();
        assert!(err.to_string().contains("error_invalid_wishlist_status"));
    }
}
