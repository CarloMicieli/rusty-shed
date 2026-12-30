use crate::core::domain::IdProvider;
use crate::core::domain::domain_error::DomainError;
use crate::core::domain::monetary_amount::MonetaryAmount;
use crate::dcc_management::domain::{
    DccManagementUowExt, DecoderId, DecoderPurchase, DecoderPurchaseId, DecoderPurchaseView,
    DecoderStock, DecoderStockRepository, DecoderStockView,
};
use crate::sellers::domain::seller_id::SellerId;
use chrono::NaiveDate;

/// The content of a purchase.
#[derive(Debug, Clone)]
pub struct DecoderPurchaseInput {
    pub decoder_id: DecoderId,
    pub quantity: i64,
    /// Amount paid for each unit.
    pub unit_price: MonetaryAmount,
    pub seller_id: Option<SellerId>,
    pub purchase_date: NaiveDate,
}

impl DecoderPurchaseInput {
    fn into_purchase(self, id: DecoderPurchaseId) -> Result<DecoderPurchase, DomainError> {
        let purchase = DecoderPurchase {
            id,
            decoder_id: self.decoder_id,
            quantity: self.quantity,
            unit_price: self.unit_price,
            seller_id: self.seller_id,
            purchase_date: self.purchase_date,
        };
        purchase.validate()?;
        Ok(purchase)
    }
}

async fn load_purchase(
    repo: &mut dyn DecoderStockRepository,
    id: &DecoderPurchaseId,
) -> Result<DecoderPurchase, DomainError> {
    repo.find_purchase(id)
        .await?
        .ok_or_else(|| DomainError::not_found("Decoder purchase", id.to_string()))
}

pub(super) async fn load_stock(
    repo: &mut dyn DecoderStockRepository,
    id: &DecoderId,
) -> Result<DecoderStock, DomainError> {
    repo.find_stock(id)
        .await?
        .ok_or_else(|| DomainError::not_found("Decoder", id.to_string()))
}

/// Use case to record a purchase, which adds its units to the stock.
pub struct AddDecoderPurchaseUseCase;

impl AddDecoderPurchaseUseCase {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U, P>(
        unit_of_work: &mut U,
        id_provider: P,
        input: DecoderPurchaseInput,
    ) -> Result<DecoderPurchaseId, DomainError>
    where
        U: DccManagementUowExt,
        P: IdProvider<DecoderPurchaseId>,
    {
        let purchase = input.into_purchase(id_provider.next_id())?;
        let mut repo = unit_of_work.decoder_stock_repository();
        load_stock(repo.as_mut(), &purchase.decoder_id).await?;
        repo.insert_purchase(&purchase).await?;
        Ok(purchase.id)
    }
}

/// Use case to correct a purchase, as long as it still covers the decoders installed.
pub struct UpdateDecoderPurchaseUseCase;

impl UpdateDecoderPurchaseUseCase {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        id: DecoderPurchaseId,
        input: DecoderPurchaseInput,
    ) -> Result<(), DomainError>
    where
        U: DccManagementUowExt,
    {
        let changed = input.into_purchase(id)?;
        let mut repo = unit_of_work.decoder_stock_repository();
        let current = load_purchase(repo.as_mut(), &changed.id).await?;
        let kept = if changed.decoder_id == current.decoder_id {
            changed.quantity
        } else {
            load_stock(repo.as_mut(), &changed.decoder_id).await?;
            0
        };
        load_stock(repo.as_mut(), &current.decoder_id)
            .await?
            .ensure_can_change_by(kept - current.quantity)?;
        repo.update_purchase(&changed).await
    }
}

/// Use case to delete a purchase, unless its decoders are installed.
pub struct DeleteDecoderPurchaseUseCase;

impl DeleteDecoderPurchaseUseCase {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(unit_of_work: &mut U, id: &DecoderPurchaseId) -> Result<(), DomainError>
    where
        U: DccManagementUowExt,
    {
        let mut repo = unit_of_work.decoder_stock_repository();
        let purchase = load_purchase(repo.as_mut(), id).await?;
        load_stock(repo.as_mut(), &purchase.decoder_id)
            .await?
            .ensure_can_change_by(-purchase.quantity)?;
        repo.delete_purchase(id).await
    }
}

/// Query for the stock of the decoders that were bought.
pub struct GetDecoderInventoryQuery;

impl GetDecoderInventoryQuery {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(unit_of_work: &mut U) -> Result<Vec<DecoderStockView>, DomainError>
    where
        U: DccManagementUowExt,
    {
        unit_of_work
            .decoder_stock_repository()
            .find_all_stock()
            .await
    }
}

/// Query for all the purchases, most recent first.
pub struct GetDecoderPurchasesQuery;

impl GetDecoderPurchasesQuery {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(unit_of_work: &mut U) -> Result<Vec<DecoderPurchaseView>, DomainError>
    where
        U: DccManagementUowExt,
    {
        unit_of_work
            .decoder_stock_repository()
            .find_all_purchases()
            .await
    }
}
