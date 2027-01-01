use crate::collecting::domain::{CollectionUowExt, OtherItemCounts};
use crate::core::domain::domain_error::DomainError;

/// Query to count the publications, track and scenery kits of the user.
#[derive(Debug)]
pub struct GetOtherItemCounts;

impl GetOtherItemCounts {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(unit_of_work: &mut U) -> Result<OtherItemCounts, DomainError>
    where
        U: CollectionUowExt + Send,
    {
        unit_of_work
            .collections_repository()
            .count_other_items()
            .await
    }
}
