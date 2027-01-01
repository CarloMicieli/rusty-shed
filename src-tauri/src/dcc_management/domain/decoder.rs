use crate::catalog::domain::manufacturer::ManufacturerId;
use crate::catalog::domain::railway_model::DccInterface;
use crate::core::domain::domain_error::DomainError;
use crate::core::domain::identifiers::{Identifier, slugify_entity_name};
use crate::dcc_management::domain::{DecoderId, DecoderType, DigitalProtocol};
use serde::{Deserialize, Serialize};

/// A Decoder models a real-world model-railway decoder product.
///
/// In the application domain a decoder is the canonical master record for a
/// specific manufacturer product (for example an ESU LokPilot model). It
/// captures the identity and capabilities of the physical module that can be
/// installed into locomotives and other rolling stock.
///
/// Important points for developers:
/// - `Decoder` instances are stored centrally so many `OwnedRollingStock`
///   records can reference the same decoder model via `installed_decoder_id`.
/// - The `id` is a stable URN that identifies the product (example:
///   `trn:decoder:esu:54621`). Use that URN when linking or displaying decoder
///   information.
///
/// Fields (plain language):
/// - `id` — stable product identifier (URN) for the decoder model.
/// - `manufacturer_id` — reference to the manufacturer entry.
/// - `product_code` — human-facing product code or name from the manufacturer.
/// - `decoder_type` — functional family (e.g. plain, sound).
/// - `protocol` — digital protocol(s) the decoder supports (DCC, etc.).
/// - `decoder_interface` — the physical DCC interface the decoder exposes.
///
/// This struct is primarily used when recording which decoder model is
/// installed into a piece of rolling stock and when presenting decoder details
/// to the user (for example in an equipment detail view).
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[serde(rename_all = "camelCase")]
pub struct Decoder {
    /// Unique identifier (URN) for this decoder.
    pub id: DecoderId,

    /// Reference to the manufacturer (foreign key to `manufacturers.id`).
    pub manufacturer_id: ManufacturerId,

    /// Product code as provided by the manufacturer (human-readable).
    pub product_code: String,

    /// The functional type of the decoder (plain, sound, etc.).
    pub decoder_type: DecoderType,

    /// The communication protocol implemented by this decoder.
    pub protocol: DigitalProtocol,

    /// The physical DCC interface the decoder exposes (if any).
    pub decoder_interface: DccInterface,
}

/// What the user enters about a decoder.
#[derive(Debug, Clone)]
pub struct DecoderDetails {
    pub manufacturer_id: ManufacturerId,
    pub product_code: String,
    pub decoder_type: DecoderType,
    pub protocol: DigitalProtocol,
    pub decoder_interface: DccInterface,
}

impl Decoder {
    /// Describes a decoder that the app does not come with.
    ///
    /// Its id is made like those of the seed. When a later version of the app brings the same
    /// decoder, it takes the place of this one and keeps its purchases.
    ///
    /// # Errors
    /// Returns a validation error when the product code has no letters or digits.
    pub fn new(details: DecoderDetails) -> Result<Self, DomainError> {
        let product_code = details.product_code.trim().to_string();
        if slugify_entity_name(&product_code).is_empty() {
            return Err(DomainError::validation(
                "The product code of a decoder needs letters or digits",
            ));
        }
        let manufacturer = details.manufacturer_id.to_string();
        let manufacturer = manufacturer.rsplit(':').next().unwrap_or_default();
        Ok(Self {
            id: DecoderId::new_from_parts(&[manufacturer, &product_code]),
            manufacturer_id: details.manufacturer_id,
            product_code,
            decoder_type: details.decoder_type,
            protocol: details.protocol,
            decoder_interface: details.decoder_interface,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    fn details(product_code: &str) -> DecoderDetails {
        DecoderDetails {
            manufacturer_id: ManufacturerId::try_from("trn:manufacturer:zimo").unwrap(),
            product_code: product_code.to_string(),
            decoder_type: DecoderType::Sound,
            protocol: DigitalProtocol::Dcc,
            decoder_interface: DccInterface::Plux22,
        }
    }

    #[test]
    fn it_should_name_a_decoder_after_its_manufacturer_and_code() {
        let decoder = Decoder::new(details(" MS 450 ")).expect("valid decoder");

        assert_eq!(decoder.id.as_ref(), "trn:decoder:zimo:ms-450");
        assert_eq!(decoder.product_code, "MS 450");
    }

    #[test]
    fn it_should_reject_a_product_code_without_letters_or_digits() {
        assert!(Decoder::new(details(" - ")).is_err());
    }
}
