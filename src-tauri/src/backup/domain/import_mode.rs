use serde::{Deserialize, Serialize};
use specta::Type;

/// What an import does with the data that is already there.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum ImportMode {
    /// Adds the records of the archive that are missing
    Merge,
    /// Deletes everything first, so that only the archive and the records of the app remain
    Replace,
}
