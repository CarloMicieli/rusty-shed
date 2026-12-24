use super::pricing::PurchaseQuote;
use crate::core::domain::domain_error::DomainError;
use crate::purchases::domain::{PurchaseKind, PurchaseValuesUowExt};

/// Values a purchase in the currency of the user.
///
/// Run it after every use case that adds or changes a purchase, in the same unit of work: the
/// value of a purchase paid in the currency of the user is its price, and an older conversion is
/// removed.
pub struct ValuePurchase;

impl ValuePurchase {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        kind: PurchaseKind,
        id: &str,
        quote: &PurchaseQuote,
    ) -> Result<(), DomainError>
    where
        U: PurchaseValuesUowExt,
    {
        let mut repo = unit_of_work.purchase_values_repo();
        let purchase = repo
            .find(kind, id)
            .await?
            .ok_or_else(|| DomainError::not_found("Purchase", id))?;
        let conversion = match &purchase.paid {
            Some(paid) => quote.conversion_of(paid)?,
            None => None,
        };
        repo.set_conversion(kind, id, conversion.as_ref()).await?;
        if kind == PurchaseKind::RailwayModel {
            repo.refresh_collection_total(quote.preferred()).await?;
        }
        Ok(())
    }
}
