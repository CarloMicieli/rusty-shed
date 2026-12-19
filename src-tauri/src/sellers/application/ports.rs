use crate::core::domain::domain_error::DomainError;
use crate::sellers::domain::seller_id::SellerId;

/// Port trait for seller deletion validation.
///
/// This trait abstracts away the infrastructure concerns of checking whether
/// a seller can be safely deleted. Implementations handle database queries and
/// transactional concerns.
///
/// # Errors
///
/// Returns `DomainError` if:
/// - The seller does not exist
/// - The seller is protected (system-seeded)
/// - The seller is still referenced by other entities
#[async_trait::async_trait]
pub trait SellerDeletionPort: Send + Sync {
    /// Verifies that a seller can be deleted.
    ///
    /// Checks that the seller exists, is not protected, and has no active references.
    async fn ensure_seller_deletable(&mut self, id: &SellerId) -> Result<(), DomainError>;
}

/// Port trait for seller merging operations.
///
/// This trait abstracts away the infrastructure concerns of merging two sellers.
/// Implementations handle database transactions, constraint checking, and
/// reference relinkin logic.
///
/// # Errors
///
/// Returns `DomainError` if:
/// - Either seller does not exist
/// - Source and target IDs are identical
/// - Either seller is protected (system-seeded)
/// - Database operations fail
#[async_trait::async_trait]
pub trait SellerMergePort: Send + Sync {
    /// Merges one seller into another canonical seller.
    ///
    /// This operation:
    /// 1. Validates both sellers exist and are not protected
    /// 2. Relinks all references from source to target seller
    /// 3. Deletes the source seller
    ///
    /// # Arguments
    ///
    /// * `source_id` - The seller to merge from (will be deleted)
    /// * `target_id` - The canonical seller to merge into (will remain)
    ///
    /// # Returns
    ///
    /// The total count of reference records that were relinked across
    /// seller and buyer fields.
    async fn merge_sellers(
        &mut self,
        source_id: &SellerId,
        target_id: &SellerId,
    ) -> Result<i64, DomainError>;
}
