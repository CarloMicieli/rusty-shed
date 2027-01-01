use crate::collecting::domain::OwnedRollingStockId;
use crate::dcc_management::domain::{DccAddress, DecoderId};

/// Events emitted by the `DigitalRollingStock` aggregate.
///
/// Each variant carries all data necessary for the corresponding SQL operation,
/// so the repository's `handle_event` never reads fields from the aggregate directly.
#[derive(Debug, Clone)]
pub enum DigitalRollingStockEvent {
    /// A new digital rolling stock record was created.
    Created {
        owned_rolling_stock_id: OwnedRollingStockId,
        dcc_address: DccAddress,
        /// `None` for a decoder that came with the vehicle and is not known.
        decoder_id: Option<DecoderId>,
        /// Whether the decoder was taken from the stock.
        from_stock: bool,
    },
    /// The installed decoder was replaced.
    DecoderChanged {
        /// `None` for a decoder that came with the vehicle and is not known.
        decoder_id: Option<DecoderId>,
        /// Whether the new decoder was taken from the stock.
        from_stock: bool,
    },
    /// The DCC address was reassigned, or cleared with `None`.
    DccAddressChanged { dcc_address: Option<DccAddress> },
    /// The decoder was taken out, which frees the DCC address as well.
    DecoderRemoved,
}
