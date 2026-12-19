mod dcc_address;
mod decoder;
mod decoder_id;
mod decoder_type;
mod digital_protocol;
mod digital_rolling_stock;
mod digital_rolling_stock_events;
mod digital_rolling_stock_id;
mod repositories;
mod views;

pub use dcc_address::DccAddress;
pub use decoder::Decoder;
pub use decoder_id::DecoderId;
pub use decoder_type::DecoderType;
pub use digital_protocol::DigitalProtocol;
pub use digital_rolling_stock::DigitalRollingStock;
pub use digital_rolling_stock_events::DigitalRollingStockEvent;
pub use digital_rolling_stock_id::DigitalRollingStockId;
pub use repositories::{DccInventoryUowExt, DigitalRollingStockRepository};
pub use views::{
    CheckDuplicateAddressResult, DecoderView, DigitalRollingStockView, DigitalSummary,
    InstallableRollingStockView,
};

#[cfg(test)]
pub use repositories::MockDigitalRollingStockRepository;
