use crate::core::domain::length::Length;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// The length of a whole set over its buffers, as its maker states it.
///
/// It is measured on the coupled set, so it can differ from the sum of the lengths of the vehicles.
#[derive(Debug, Eq, PartialEq, Copy, Clone, Serialize, Deserialize, specta::Type)]
pub struct TotalLength(
    #[serde(with = "crate::core::domain::length::serde::millimeters")]
    #[specta(type = Decimal)]
    Length,
);

impl TotalLength {
    /// Creates a total length from a value in millimeters.
    ///
    /// # Errors
    ///
    /// Returns [`TotalLengthError::NonPositiveValue`] when `value` is zero or negative.
    pub fn from_millimeters(value: Decimal) -> Result<Self, TotalLengthError> {
        if value > Decimal::ZERO {
            Ok(Self(Length::Millimeters(value)))
        } else {
            Err(TotalLengthError::NonPositiveValue)
        }
    }

    /// The value in millimeters.
    pub fn millimeters(&self) -> Decimal {
        self.0.quantity()
    }
}

/// Errors that can occur when creating a [`TotalLength`].
#[derive(Debug, Eq, PartialEq, Error)]
pub enum TotalLengthError {
    #[error("total length must be positive")]
    NonPositiveValue,
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;
    use rstest::rstest;
    use rust_decimal_macros::dec;

    #[test]
    fn it_should_create_a_total_length() {
        let length = TotalLength::from_millimeters(dec!(919)).expect("919 mm is a valid length");
        assert_eq!(length.millimeters(), dec!(919));
    }

    #[rstest]
    #[case(dec!(0))]
    #[case(dec!(-1))]
    fn it_should_refuse_lengths_that_are_not_positive(#[case] value: Decimal) {
        assert_eq!(
            TotalLength::from_millimeters(value),
            Err(TotalLengthError::NonPositiveValue)
        );
    }

    #[test]
    fn it_should_serialize_as_a_number() {
        let length = TotalLength::from_millimeters(dec!(919.5)).expect("valid length");
        assert_eq!(serde_json::to_string(&length).expect("valid JSON"), "919.5");
    }
}
