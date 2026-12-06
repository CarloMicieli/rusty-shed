use crate::core::domain::domain_error::DomainError;
use crate::sellers::application::ports::SellerDeletionPort;
use crate::sellers::domain::seller_id::SellerId;

/// Guard use case that validates whether a seller can be safely deleted.
///
/// This use case is generic over a `SellerDeletionPort` implementation,
/// allowing it to remain decoupled from infrastructure concerns.
/// The port handles all database operations and constraint validation.
pub struct DeleteSellerWithLock<P: SellerDeletionPort> {
    port: P,
}

impl<P: SellerDeletionPort> DeleteSellerWithLock<P> {
    /// Constructs a new instance with the given deletion port.
    pub fn new(port: P) -> Self {
        Self { port }
    }

    /// Ensures that the seller exists, is not protected, and is not referenced by other
    /// entities.
    ///
    /// # Arguments
    ///
    /// * `id` - The identifier of the seller to validate
    ///
    /// # Errors
    ///
    /// Returns `DomainError` if validation fails (seller not found, protected, or in use).
    pub async fn ensure_deletable(&mut self, id: &SellerId) -> Result<(), DomainError> {
        self.port.ensure_seller_deletable(id).await
    }
}
