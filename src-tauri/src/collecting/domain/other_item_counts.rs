use serde::{Deserialize, Serialize};

/// How much the user has besides the railway models.
///
/// Spare parts and decoders are components, not collectible items, and are not counted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct OtherItemCounts {
    pub owned_publications: u32,
    /// The publications on the want list
    pub wanted_publications: u32,
    /// The pieces in stock, over all the track inventories
    pub track_pieces: u32,
    /// The kits in stock, over all the scenery inventories
    pub scenery_kits: u32,
}
