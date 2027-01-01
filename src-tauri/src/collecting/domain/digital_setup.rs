use crate::catalog::domain::railway_model::DccInterface;
use crate::dcc_management::domain::DecoderId;
use serde::{Deserialize, Serialize};

/// The decoder of a vehicle (owned rolling stock) and the DCC address that it answers to.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct DigitalSetup {
    /// The interface of the decoder (socket/plug type), when the decoder is known.
    pub interface: Option<DccInterface>,

    /// The DCC address assigned to the decoder, or `None` when it has none.
    pub dcc_address: Option<u16>,

    /// The installed decoder id (URN) referencing the `decoders` master table. `None` when the
    /// vehicle came with a decoder and nobody knows which one.
    pub installed_decoder_id: Option<DecoderId>,
}
