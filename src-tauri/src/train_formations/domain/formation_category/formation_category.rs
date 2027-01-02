use crate::core::domain::domain_error::DomainError;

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
