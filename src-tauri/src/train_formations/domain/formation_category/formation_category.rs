use crate::core::domain::domain_error::DomainError;
use serde::{Deserialize, Serialize};

/// A named classification for a type of train formation
/// (e.g. `"EuroCity"`, `"TEE"`, `"Regional"`).
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct FormationCategory {
    /// Unique identifier.  Format: `trn:formation-category:<slug>`
    pub id: String,

    /// Display name (globally unique).
    pub name: String,

    /// `true` for user-created custom categories.
    pub is_custom: bool,
}

/// Reads the name of a category, without the spaces around it.
///
/// # Errors
/// Returns [`DomainError::Validation`] when nothing else is left.
pub fn category_name(name: &str) -> Result<String, DomainError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(DomainError::validation("name must not be empty"));
    }
    Ok(name.to_string())
}
