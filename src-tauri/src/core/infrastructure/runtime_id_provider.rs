use crate::core::domain::IdProvider;
use crate::core::domain::identifiers::Identifier;

/// A runtime provider that uses `T::default()` as the source of new ids.
///
/// It only provides [`Identifier`] types, whose `Default` generates a fresh
/// value. Plain types are refused on purpose: the default `String` is empty,
/// so every "new" id would be the same.
#[derive(Clone)]
pub struct RuntimeIdProvider;

impl RuntimeIdProvider {
    /// Construct a new runtime provider.
    pub fn new() -> Self {
        Self
    }
}

impl Default for RuntimeIdProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Identifier + Default> IdProvider<T> for RuntimeIdProvider {
    fn next_id(&self) -> T {
        T::default()
    }
}
