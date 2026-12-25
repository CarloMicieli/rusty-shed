use crate::catalog::domain::manufacturer::ManufacturerId;
use crate::catalog::domain::railway_model::DccInterface;
use crate::collecting::domain::OwnedRollingStockId;
use crate::core::domain::domain_error::DomainError;
use crate::core::domain::monetary_amount::MonetaryAmount;
use crate::core::domain::validation::{ValidationContext, validate_not_future_date};
use crate::dcc_management::application::DecoderPurchaseInput;
use crate::dcc_management::application::change_dcc_address::ChangeDccAddressInput;
use crate::dcc_management::application::change_decoder::ChangeDecoderInput;
use crate::dcc_management::application::new_digital_rolling_stock::NewDigitalRollingStockInput;
use crate::dcc_management::application::remove_decoder::RemoveDecoderInput;
use crate::dcc_management::domain::{
    DccAddress, DecoderId, DecoderType, DigitalProtocol, DigitalRollingStockId,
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
    /// The decoder id.
    pub decoder_id: String,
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

/// Arguments for changing a DCC address.
#[derive(Debug, Clone, Deserialize, specta::Type, Validate)]
#[garde(allow_unvalidated)]
#[serde(rename_all = "camelCase")]
pub struct ChangeDccAddressArgs {
    /// The digital rolling stock id.
    pub id: String,
    /// The new DCC address.
    pub new_dcc_address: u16,
}

/// Arguments for changing a decoder.
#[derive(Debug, Clone, Deserialize, specta::Type, Validate)]
#[garde(allow_unvalidated)]
#[serde(rename_all = "camelCase")]
pub struct ChangeDecoderArgs {
    pub id: String,
    pub decoder_id: String,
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
    pub seller_id: SellerId,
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

/// Arguments for checking DCC address duplicates.
#[derive(Debug, Clone, Deserialize, specta::Type, Validate)]
#[garde(allow_unvalidated)]
#[serde(rename_all = "camelCase")]
pub struct CheckDccAddressDuplicateArgs {
    /// The DCC address to check (1-9999).
    pub dcc_address: u16,
    /// Optional: exclude this ID from the check (for edit mode).
    pub exclude_id: Option<String>,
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

        let decoder_id = ctx.validate_try_from::<DecoderId>("decoder_id", input.decoder_id);

        ctx.finish()?;

        let (Some(owned_rolling_stock_id), Some(dcc_address), Some(decoder_id)) =
            (owned_rolling_stock_id, dcc_address, decoder_id)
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

impl TryFrom<ChangeDccAddressArgs> for ChangeDccAddressInput {
    type Error = DomainError;

    fn try_from(input: ChangeDccAddressArgs) -> Result<Self, Self::Error> {
        let mut ctx = ValidationContext::default();

        let id = ctx.validate_try_from::<DigitalRollingStockId>("id", input.id);
        let new_dcc_address =
            ctx.collect("new_dcc_address", DccAddress::new(input.new_dcc_address));

        ctx.finish()?;

        let (Some(id), Some(new_dcc_address)) = (id, new_dcc_address) else {
            return Err(DomainError::validation(
                "DCC address input is incomplete after validation",
            ));
        };

        Ok(ChangeDccAddressInput {
            id,
            new_dcc_address,
        })
    }
}

impl TryFrom<ChangeDecoderArgs> for ChangeDecoderInput {
    type Error = DomainError;

    fn try_from(input: ChangeDecoderArgs) -> Result<Self, Self::Error> {
        let mut ctx = ValidationContext::default();

        let id = ctx.validate_try_from::<DigitalRollingStockId>("id", input.id);
        let decoder_id = ctx.validate_try_from::<DecoderId>("decoder_id", input.decoder_id);

        ctx.finish()?;

        let (Some(id), Some(decoder_id)) = (id, decoder_id) else {
            return Err(DomainError::validation(
                "decoder input is incomplete after validation",
            ));
        };

        Ok(ChangeDecoderInput { id, decoder_id })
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
            decoder_id: "trn:decoder:acme:d-100".to_string(),
        };

        let _input =
            NewDigitalRollingStockInput::try_from(args).expect("conversion should succeed");
    }

    #[test]
    fn it_should_convert_change_dcc_address_args() {
        let args = ChangeDccAddressArgs {
            id: format!("trn:owned-rolling-stock:{}", Uuid::new_v4()),
            new_dcc_address: 500,
        };

        let _input = ChangeDccAddressInput::try_from(args).expect("conversion should succeed");
    }

    #[test]
    fn it_should_convert_change_decoder_args() {
        let args = ChangeDecoderArgs {
            id: format!("trn:owned-rolling-stock:{}", Uuid::new_v4()),
            decoder_id: "trn:decoder:acme:d-100".to_string(),
        };

        let _input = ChangeDecoderInput::try_from(args).expect("conversion should succeed");
    }
}
