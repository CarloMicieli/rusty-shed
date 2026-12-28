use crate::core::domain::domain_error::DomainError;
use crate::sellers::domain::seller_id::SellerId;
use crate::sellers::domain::{FavouriteStatus, SellersUowExt};

/// Makes a seller a favourite once the user buys from it often.
///
/// Run it after every use case that records a purchase or changes its seller, in the same unit
/// of work. A seller that is a favourite already, or that the user removed, stays as it is.
pub struct FavouriteFrequentSeller;

impl FavouriteFrequentSeller {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        seller_id: Option<&SellerId>,
    ) -> Result<(), DomainError>
    where
        U: SellersUowExt + Send,
    {
        let Some(id) = seller_id else {
            return Ok(());
        };
        let mut repo = unit_of_work.sellers_repository();
        let Some(mut seller) = repo.get(id).await? else {
            return Ok(());
        };
        if seller.favourite != FavouriteStatus::Undecided {
            return Ok(());
        }
        let counts = repo.purchase_counts(id).await?;
        seller.favour_if_frequent(counts);
        repo.save(&mut seller).await
    }
}
