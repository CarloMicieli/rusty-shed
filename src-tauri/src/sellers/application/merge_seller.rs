use crate::core::domain::domain_error::DomainError;
use crate::sellers::application::ports::SellerMergePort;
use crate::sellers::domain::seller_id::SellerId;

/// Use case that merges one seller into another canonical seller entity.
///
/// This use case is generic over a `SellerMergePort` implementation,
/// allowing it to remain decoupled from infrastructure concerns.
/// The port handles all database operations and reference relinkin logic.
pub struct MergeSeller<P: SellerMergePort> {
    port: P,
}

impl<P: SellerMergePort> MergeSeller<P> {
    /// Constructs a new instance with the given merge port.
    pub fn new(port: P) -> Self {
        Self { port }
    }

    /// Relinks references from `source_id` to `target_id`, then deletes the source seller.
    ///
    /// # Arguments
    ///
    /// * `source_id` - The seller to merge from (will be deleted)
    /// * `target_id` - The canonical seller to merge into (will remain)
    ///
    /// # Returns
    ///
    /// The number of relinked references across seller and buyer usage fields.
    ///
    /// # Errors
    ///
    /// Returns `DomainError` if either seller doesn't exist, if they have the same ID,
    /// if either is protected, or if database operations fail.
    #[tracing::instrument(
        level = "debug",
        skip_all,
        fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty)
    )]
    pub async fn execute(
        &mut self,
        source_id: &SellerId,
        target_id: &SellerId,
    ) -> Result<i64, DomainError> {
        self.port.merge_sellers(source_id, target_id).await
    }
}
