use crate::core::domain::IdProvider;
use crate::core::domain::domain_error::{DomainError, RefusalReason};
use crate::maintenance::domain::spare_parts_views::{SpareProductHistoryView, SpareProductView};
use crate::maintenance::domain::{
    SparePartsRepository, SparePartsUowExt, SpareProduct, SpareProductDetails, SpareProductId,
    SparePurchaseDetails, SparePurchaseId,
};

pub(super) async fn load(
    repo: &mut dyn SparePartsRepository,
    id: &SpareProductId,
) -> Result<SpareProduct, DomainError> {
    repo.find_by_id(id).await?.ok_or_else(|| not_found(id))
}

fn not_found(id: &SpareProductId) -> DomainError {
    DomainError::not_found("Spare product", id.to_string())
}

/// Use case to add a product to the catalogue of spare parts.
pub struct CreateSpareProduct;

impl CreateSpareProduct {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U, P>(
        unit_of_work: &mut U,
        id_provider: P,
        details: SpareProductDetails,
    ) -> Result<SpareProductId, DomainError>
    where
        U: SparePartsUowExt,
        P: IdProvider<SpareProductId>,
    {
        let mut repo = unit_of_work.spare_parts_repo();
        let mut product = SpareProduct::new(id_provider.next_id(), details)?;
        repo.save(&mut product).await?;
        Ok(product.id)
    }
}

/// Use case to change a spare product.
pub struct UpdateSpareProduct;

impl UpdateSpareProduct {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        id: &SpareProductId,
        details: SpareProductDetails,
    ) -> Result<(), DomainError>
    where
        U: SparePartsUowExt,
    {
        let mut repo = unit_of_work.spare_parts_repo();
        let mut product = load(repo.as_mut(), id).await?;
        product.change_details(details)?;
        repo.save(&mut product).await
    }
}

/// Use case to delete a spare product that was never bought nor used.
pub struct DeleteSpareProduct;

impl DeleteSpareProduct {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(unit_of_work: &mut U, id: &SpareProductId) -> Result<(), DomainError>
    where
        U: SparePartsUowExt,
    {
        let mut repo = unit_of_work.spare_parts_repo();
        if repo.has_movements(id).await? {
            return Err(DomainError::conflict(
                RefusalReason::InUse,
                "The spare product has purchases or used pieces",
            ));
        }
        match repo.delete(id).await? {
            true => Ok(()),
            false => Err(not_found(id)),
        }
    }
}

/// Use case to register a purchase and add its pieces to the stock.
pub struct AddSparePurchase;

impl AddSparePurchase {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U, P>(
        unit_of_work: &mut U,
        id_provider: P,
        id: &SpareProductId,
        details: SparePurchaseDetails,
    ) -> Result<SparePurchaseId, DomainError>
    where
        U: SparePartsUowExt,
        P: IdProvider<SparePurchaseId>,
    {
        let mut repo = unit_of_work.spare_parts_repo();
        let mut product = load(repo.as_mut(), id).await?;
        let purchase_id = id_provider.next_id();
        product.add_purchase(purchase_id.clone(), details)?;
        repo.save(&mut product).await?;
        Ok(purchase_id)
    }
}

/// Use case to correct a purchase and the stock with it.
pub struct UpdateSparePurchase;

impl UpdateSparePurchase {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        id: &SpareProductId,
        purchase_id: &SparePurchaseId,
        details: SparePurchaseDetails,
    ) -> Result<(), DomainError>
    where
        U: SparePartsUowExt,
    {
        let mut repo = unit_of_work.spare_parts_repo();
        let mut product = load(repo.as_mut(), id).await?;
        product.update_purchase(purchase_id, details)?;
        repo.save(&mut product).await
    }
}

/// Use case to delete a purchase and take its pieces out of the stock.
pub struct DeleteSparePurchase;

impl DeleteSparePurchase {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        id: &SpareProductId,
        purchase_id: &SparePurchaseId,
    ) -> Result<(), DomainError>
    where
        U: SparePartsUowExt,
    {
        let mut repo = unit_of_work.spare_parts_repo();
        let mut product = load(repo.as_mut(), id).await?;
        product.remove_purchase(purchase_id)?;
        repo.save(&mut product).await
    }
}

/// Query for every spare product with its stock.
pub struct GetSpareProducts;

impl GetSpareProducts {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(unit_of_work: &mut U) -> Result<Vec<SpareProductView>, DomainError>
    where
        U: SparePartsUowExt,
    {
        let mut repo = unit_of_work.spare_parts_repo();
        repo.find_all_views().await
    }
}

/// Query for a spare product with its purchases and stock movements.
pub struct GetSpareProductHistory;

impl GetSpareProductHistory {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        id: &SpareProductId,
    ) -> Result<SpareProductHistoryView, DomainError>
    where
        U: SparePartsUowExt,
    {
        let mut repo = unit_of_work.spare_parts_repo();
        repo.find_history(id).await?.ok_or_else(|| not_found(id))
    }
}
