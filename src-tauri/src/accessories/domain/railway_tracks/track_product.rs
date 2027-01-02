use super::track_code::TrackCode;
use super::track_id::TrackId;
use super::track_type::TrackType;
use crate::catalog::domain::manufacturer::ManufacturerId;
use crate::catalog::domain::railway_model::PowerMethod;
use crate::catalog::domain::scale::Scale;
use crate::core::domain::domain_error::DomainError;
use crate::core::domain::identifiers::Identifier;
use crate::core::domain::length::Length;
use crate::core::domain::metadata::Metadata;
use crate::core::domain::validation::ValidationContext;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

/// Domain representation of a track product sold by a manufacturer.
///
/// `TrackProduct` captures the canonical product identity (`track_id`), the
/// manufacturer and product code, physical characteristics (length, radius)
/// and whether the piece includes integrated roadbed. Use this type as the
/// immutable domain model for track products when recording inventory,
/// purchases, or presenting product details in the UI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct TrackProduct {
    /// Canonical TRN identifier for this product (for example `trn:track:man:prod`).
    pub track_id: TrackId,

    /// Manufacturer product code or name (human-facing label supplied by the manufacturer).
    pub product_code: String,

    /// Reference to the manufacturer entity that produces this track product.
    pub manufacturer_id: ManufacturerId,

    /// Whether this track piece includes an integrated roadbed/base.
    pub with_roadbed: bool,

    /// Length for straight track pieces, when applicable.
    pub length: Option<Length>,

    /// Radius for curved track elements, when applicable.
    pub radius: Option<Length>,

    /// The geometric type of the track piece (e.g. Straight, Curve, Turnout).
    pub track_type: TrackType,

    /// The rail profile code (e.g. Code70, Code83) describing the rail height.
    pub track_code: TrackCode,

    /// The modelling scale, when known.
    pub scale: Option<Scale>,

    /// The power method of the track, when known.
    pub power_method: Option<PowerMethod>,

    /// Additional auxiliary metadata associated with the track product
    /// (for example timestamps, owner id or audit information).
    pub metadata: Metadata,
}

impl TrackProduct {
    /// Checks that the length and the radius, when known, are greater than zero.
    pub fn check_measures(
        length: Option<Length>,
        radius: Option<Length>,
    ) -> Result<(), DomainError> {
        let mut context = ValidationContext::default();
        for (field, measure) in [("length", length), ("radius", radius)] {
            if measure.is_some_and(|measure| measure.quantity() <= Decimal::ZERO) {
                context.push_error(field, "invalid", "Must be greater than zero");
            }
        }
        context.finish()
    }

    /// The identifier for a manufacturer's product code.
    ///
    /// Different codes may give the same text, and an identifier stays in use
    /// when its product gets another code, so later attempts add a number.
    pub fn id_for(manufacturer_id: &ManufacturerId, product_code: &str, attempt: u32) -> TrackId {
        let manufacturer = manufacturer_id
            .as_ref()
            .rsplit(':')
            .next()
            .unwrap_or_default();
        let id = TrackId::new_from_parts(&[manufacturer, product_code]);
        // A code of symbols only leaves nothing to build the identifier with
        let id = if id.as_ref().ends_with(':') {
            TrackId::new_from_parts(&[manufacturer, "product"])
        } else {
            id
        };
        match attempt {
            0 => id,
            _ => TrackId(format!("{id}-{}", attempt + 1)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;
    use rstest::rstest;

    #[rstest]
    #[case::unknown(None, None, &[])]
    #[case::with_decimals(Some("111.06"), Some("360.5"), &[])]
    #[case::zero_length(Some("0"), None, &["length"])]
    #[case::negative_radius(None, Some("-5"), &["radius"])]
    #[case::both(Some("-0.01"), Some("0.00"), &["length", "radius"])]
    fn it_should_check_the_measures(
        #[case] length: Option<&str>,
        #[case] radius: Option<&str>,
        #[case] refused: &[&str],
    ) {
        let measure = |text: Option<&str>| {
            text.map(|text| Length::Millimeters(text.parse().expect("a decimal")))
        };

        let fields = match TrackProduct::check_measures(measure(length), measure(radius)) {
            Ok(()) => Vec::new(),
            Err(DomainError::ValidationError { fields, .. }) => {
                let mut fields: Vec<String> = fields.into_keys().collect();
                fields.sort();
                fields
            }
            Err(error) => panic!("unexpected error: {error}"),
        };

        assert_eq!(fields, refused);
    }

    #[rstest]
    #[case::plain("60199", 0, "trn:track:acme:60199")]
    #[case::slugified(" R1 / 30.5 ", 0, "trn:track:acme:r1-305")]
    #[case::second_attempt("60199", 1, "trn:track:acme:60199-2")]
    #[case::third_attempt("60199", 2, "trn:track:acme:60199-3")]
    #[case::symbols_only("***", 0, "trn:track:acme:product")]
    #[case::symbols_only_again("***", 1, "trn:track:acme:product-2")]
    fn it_should_build_the_identifier(
        #[case] product_code: &str,
        #[case] attempt: u32,
        #[case] expected: &str,
    ) {
        let acme = ManufacturerId::new_from_parts(&["acme"]);
        let id = TrackProduct::id_for(&acme, product_code, attempt);
        assert_eq!(id.as_ref(), expected);
    }
}
