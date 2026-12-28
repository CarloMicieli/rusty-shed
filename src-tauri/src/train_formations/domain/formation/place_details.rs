//! What the user knows about a vehicle of the real train.

use crate::prototypes::domain::classification::ServiceLevel;
use crate::prototypes::domain::livery::LiveryId;
use serde::{Deserialize, Serialize};

/// How sure the user is of a place in a train.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type, specta::Type)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[sqlx(type_name = "TEXT", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Evidence {
    /// A source, such as a photo or a timetable, tells it.
    Documented,
    /// It is a guess.
    Assumed,
}

/// What the real train had at a place, besides the prototype. All of it is optional.
#[derive(
    Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, sqlx::FromRow, specta::Type,
)]
pub struct PlaceDetails {
    /// The class, when it isn't the one of the prototype.
    pub service_level: Option<ServiceLevel>,
    pub livery_id: Option<LiveryId>,
    pub road_number: Option<String>,
    pub note: Option<String>,
    pub evidence: Option<Evidence>,
}

impl PlaceDetails {
    /// The same details, without the texts that have only spaces.
    pub fn trimmed(self) -> Self {
        let trim = |text: Option<String>| {
            text.map(|text| text.trim().to_string())
                .filter(|text| !text.is_empty())
        };
        Self {
            road_number: trim(self.road_number),
            note: trim(self.note),
            ..self
        }
    }
}
