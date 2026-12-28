use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// The metadata information for the current resource
#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct Metadata {
    /// How many times the resource was saved. A long-lived resource goes well over 255.
    pub version: u32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Default for Metadata {
    fn default() -> Self {
        let now: DateTime<Utc> = Utc::now();
        Metadata {
            version: 0,
            created_at: now,
            updated_at: now,
        }
    }
}
