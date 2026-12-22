use serde::{Deserialize, Serialize};
use strum_macros::{Display, EnumString};

/// What a spare product is for.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type, Display, EnumString,
)]
#[strum(serialize_all = "SCREAMING_SNAKE_CASE")]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SparePartType {
    Couplers,
}
