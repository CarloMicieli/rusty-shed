mod dcc_address;
mod decoder;
mod decoder_id;
mod decoder_purchase;
mod decoder_purchase_id;
mod decoder_stock;
mod decoder_type;
mod digital_protocol;
mod digital_rolling_stock;
mod digital_rolling_stock_events;
mod digital_rolling_stock_id;
mod repositories;
mod views;

pub use dcc_address::DccAddress;
pub use decoder::{Decoder, DecoderDetails};
pub use decoder_id::DecoderId;
pub use decoder_purchase::DecoderPurchase;
pub use decoder_purchase_id::DecoderPurchaseId;
pub use decoder_stock::{DecoderSlot, DecoderStock};
pub use decoder_type::DecoderType;
pub use digital_protocol::DigitalProtocol;
pub use digital_rolling_stock::DigitalRollingStock;
pub use digital_rolling_stock_events::DigitalRollingStockEvent;
pub use digital_rolling_stock_id::DigitalRollingStockId;
pub use repositories::{
    DccManagementUowExt, DecoderStockRepository, DigitalRollingStockRepository,
};
pub use views::{
    CheckDuplicateAddressResult, DecoderPurchaseView, DecoderStockView, DecoderView,
    DigitalRollingStockView, DigitalSummary, InstallableRollingStockView,
};

#[cfg(test)]
pub use repositories::{MockDecoderStockRepository, MockDigitalRollingStockRepository};
