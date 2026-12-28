//! Where the real train ran.

use garde::Validate;
use serde::{Deserialize, Serialize};

/// The ends of the run of a real train, and its number. All of it is optional.
#[derive(
    Debug,
    Clone,
    Default,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    sqlx::FromRow,
    specta::Type,
    Validate,
)]
pub struct TrainRoute {
    #[garde(inner(length(chars, max = 100)))]
    pub origin: Option<String>,
    #[garde(inner(length(chars, max = 100)))]
    pub destination: Option<String>,
    /// With its prefix, if it has one, as in `TEE 57`.
    #[garde(inner(length(chars, max = 50)))]
    pub train_number: Option<String>,
}

impl TrainRoute {
    /// The same route, without the texts that have only spaces.
    pub fn trimmed(self) -> Self {
        let trim = |text: Option<String>| {
            text.map(|text| text.trim().to_string())
                .filter(|text| !text.is_empty())
        };
        Self {
            origin: trim(self.origin),
            destination: trim(self.destination),
            train_number: trim(self.train_number),
        }
    }
}
