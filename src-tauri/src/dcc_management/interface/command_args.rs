use crate::catalog::domain::manufacturer::ManufacturerId;
use crate::catalog::domain::railway_model::DccInterface;
use crate::collecting::domain::OwnedRollingStockId;
use crate::core::domain::domain_error::DomainError;
use crate::core::domain::identifiers::validate_entity_name;
use crate::core::domain::monetary_amount::MonetaryAmount;
use crate::core::domain::validation::{ValidationContext, validate_not_future_date};
use crate::dcc_management::application::DecoderPurchaseInput;
use crate::dcc_management::application::new_digital_rolling_stock::NewDigitalRollingStockInput;
use crate::dcc_management::application::remove_decoder::RemoveDecoderInput;
use crate::dcc_management::application::update_digital_rolling_stock::UpdateDigitalRollingStockInput;
use crate::dcc_management::domain::{
    DccAddress, DecoderDetails, DecoderId, DecoderType, DigitalProtocol, DigitalRollingStockId,
};
use crate::sellers::domain::seller_id::SellerId;
use chrono::NaiveDate;
use garde::Validate;
use serde::Deserialize;

/// Arguments for creating a new Digital Rolling Stock.
#[derive(Debug, Clone, Deserialize, specta::Type, Validate)]
#[garde(allow_unvalidated)]
#[serde(rename_all = "camelCase")]
pub struct NewDigitalRollingStockArgs {
    /// The owned rolling stock id.
    pub owned_rolling_stock_id: String,
    /// The DCC address.
    pub dcc_address: u16,
    /// The decoder id, or none for an unknown decoder that came with the vehicle.
    pub decoder_id: Option<String>,
}

/// Response for created digital rolling stock: returns the new id.
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
pub struct ResponseNewDigitalRollingStock {
    /// The new digital rolling stock id.
    pub id: DigitalRollingStockId,
}

/// Decoder transport contract.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct Decoder {
    pub id: DecoderId,
    pub manufacturer_id: ManufacturerId,
    pub product_code: String,
    pub decoder_type: DecoderType,
    pub protocol: DigitalProtocol,
    pub decoder_interface: DccInterface,
}

impl From<crate::dcc_management::domain::Decoder> for Decoder {
    fn from(value: crate::dcc_management::domain::Decoder) -> Self {
        Self {
            id: value.id,
            manufacturer_id: value.manufacturer_id,
            product_code: value.product_code,
            decoder_type: value.decoder_type,
            protocol: value.protocol,
            decoder_interface: value.decoder_interface,
        }
    }
}

/// Arguments for adding a decoder that the app does not come with.
#[derive(Debug, Clone, Deserialize, specta::Type, Validate)]
#[serde(rename_all = "camelCase")]
pub struct NewDecoderArgs {
    #[garde(skip)]
    pub manufacturer_id: ManufacturerId,
    #[garde(length(chars, min = 1, max = 100), custom(validate_entity_name))]
    pub product_code: String,
    #[garde(skip)]
    pub decoder_type: DecoderType,
    #[garde(skip)]
    pub protocol: DigitalProtocol,
    #[garde(skip)]
    pub decoder_interface: DccInterface,
}

impl From<NewDecoderArgs> for DecoderDetails {
    fn from(args: NewDecoderArgs) -> Self {
        Self {
            manufacturer_id: args.manufacturer_id,
            product_code: args.product_code,
            decoder_type: args.decoder_type,
            protocol: args.protocol,
            decoder_interface: args.decoder_interface,
        }
    }
}

/// Arguments for changing the decoder and the DCC address of a vehicle.
#[derive(Debug, Clone, Deserialize, specta::Type, Validate)]
#[garde(allow_unvalidated)]
#[serde(rename_all = "camelCase")]
pub struct UpdateDigitalRollingStockArgs {
    /// The digital rolling stock id.
    pub id: String,
    /// The decoder id, or none for an unknown decoder that came with the vehicle.
    pub decoder_id: Option<String>,
    /// The DCC address, or none to clear it and keep the decoder.
    pub dcc_address: Option<u16>,
}

/// Arguments for removing a decoder.
#[derive(Debug, Clone, Deserialize, specta::Type, Validate)]
#[garde(allow_unvalidated)]
#[serde(rename_all = "camelCase")]
pub struct RemoveDecoderArgs {
    /// The digital rolling stock id.
    pub id: String,
}

/// The content of a decoder purchase.
#[derive(Debug, Clone, Deserialize, specta::Type, Validate)]
#[garde(allow_unvalidated)]
#[serde(rename_all = "camelCase")]
pub struct DecoderPurchaseArgs {
    pub decoder_id: DecoderId,
    pub quantity: i64,
    /// Amount paid for each unit.
    pub unit_price: MonetaryAmount,
    pub seller_id: Option<SellerId>,
    #[garde(custom(validate_not_future_date))]
    pub purchase_date: NaiveDate,
}

impl From<DecoderPurchaseArgs> for DecoderPurchaseInput {
    fn from(args: DecoderPurchaseArgs) -> Self {
        Self {
            decoder_id: args.decoder_id,
            quantity: args.quantity,
            unit_price: args.unit_price,
            seller_id: args.seller_id,
            purchase_date: args.purchase_date,
        }
    }
}

// TryFrom conversions
impl TryFrom<NewDigitalRollingStockArgs> for NewDigitalRollingStockInput {
    type Error = DomainError;

    fn try_from(input: NewDigitalRollingStockArgs) -> Result<Self, Self::Error> {
        let mut ctx = ValidationContext::default();

        let owned_rolling_stock_id = ctx.validate_try_from::<OwnedRollingStockId>(
            "owned_rolling_stock_id",
            input.owned_rolling_stock_id,
        );

        let dcc_address = ctx.collect("dcc_address", DccAddress::new(input.dcc_address));

        let decoder_id = input
            .decoder_id
            .and_then(|id| ctx.validate_try_from::<DecoderId>("decoder_id", id));

        ctx.finish()?;

        let (Some(owned_rolling_stock_id), Some(dcc_address)) =
            (owned_rolling_stock_id, dcc_address)
        else {
            return Err(DomainError::validation(
                "digital rolling stock input is incomplete after validation",
            ));
        };

        Ok(NewDigitalRollingStockInput {
            owned_rolling_stock_id,
            dcc_address,
            decoder_id,
        })
    }
}

impl TryFrom<UpdateDigitalRollingStockArgs> for UpdateDigitalRollingStockInput {
    type Error = DomainError;

    fn try_from(input: UpdateDigitalRollingStockArgs) -> Result<Self, Self::Error> {
        let mut ctx = ValidationContext::default();

        let id = ctx.validate_try_from::<DigitalRollingStockId>("id", input.id);
        let decoder_id = input
            .decoder_id
            .and_then(|id| ctx.validate_try_from::<DecoderId>("decoder_id", id));
        let dcc_address = input
            .dcc_address
            .and_then(|address| ctx.collect("dcc_address", DccAddress::new(address)));

        ctx.finish()?;

        let Some(id) = id else {
            return Err(DomainError::validation(
                "decoder input is incomplete after validation",
            ));
        };

        Ok(UpdateDigitalRollingStockInput {
            id,
            decoder_id,
            dcc_address,
        })
    }
}

impl TryFrom<RemoveDecoderArgs> for RemoveDecoderInput {
    type Error = DomainError;

    fn try_from(input: RemoveDecoderArgs) -> Result<Self, Self::Error> {
        let mut ctx = ValidationContext::default();

        let id = ctx.validate_try_from::<DigitalRollingStockId>("id", input.id);

        ctx.finish()?;

        let Some(id) = id else {
            return Err(DomainError::validation(
                "decoder removal input is incomplete after validation",
            ));
        };

        Ok(RemoveDecoderInput { id })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dcc_management::application::new_digital_rolling_stock::NewDigitalRollingStockInput;
    use uuid::Uuid;

    #[test]
    fn it_should_convert_new_digital_rolling_stock_args() {
        let args = NewDigitalRollingStockArgs {
            owned_rolling_stock_id: format!("trn:owned-rolling-stock:{}", Uuid::new_v4()),
            dcc_address: 123,
            decoder_id: Some("trn:decoder:acme:d-100".to_string()),
        };

        let _input =
            NewDigitalRollingStockInput::try_from(args).expect("conversion should succeed");
    }

    #[test]
    fn it_should_convert_update_digital_rolling_stock_args() {
        let args = |dcc_address| UpdateDigitalRollingStockArgs {
            id: format!("trn:owned-rolling-stock:{}", Uuid::new_v4()),
            decoder_id: Some("trn:decoder:acme:d-100".to_string()),
            dcc_address,
        };

        assert!(UpdateDigitalRollingStockInput::try_from(args(Some(500))).is_ok());
        assert!(UpdateDigitalRollingStockInput::try_from(args(None)).is_ok());
        assert!(matches!(
            UpdateDigitalRollingStockInput::try_from(args(Some(0))),
            Err(DomainError::ValidationError { .. })
        ));
    }
}
