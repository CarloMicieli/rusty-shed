use super::spare_parts_args::{
    DeleteSparePurchaseArgs, NewSparePurchaseArgs, SpareProductArgs, UpdateSpareProductArgs,
    UpdateSparePurchaseArgs,
};
use crate::core::infrastructure::error::CommandError;
use crate::core::infrastructure::runtime_id_provider::RuntimeIdProvider;
use crate::maintenance::application::spare_parts::{
    AddSparePurchase, CreateSpareProduct, DeleteSpareProduct, DeleteSparePurchase,
    GetSpareProductHistory, GetSpareProducts, UpdateSpareProduct, UpdateSparePurchase,
};
use crate::maintenance::domain::spare_parts_views::{SpareProductHistoryView, SpareProductView};
use crate::maintenance::domain::{SpareProductId, SparePurchaseId};
use crate::purchases::application::ValuePurchase;
use crate::purchases::domain::{PurchaseKind, PurchaseValuesUowExt};
use crate::sellers::application::favourite_frequent_seller::FavouriteFrequentSeller;
use crate::state::AppState;
use garde::Validate;

pub async fn create_spare_product_inner(
    state: &AppState,
    input: SpareProductArgs,
) -> Result<SpareProductId, CommandError> {
    let mut unit_of_work = state.unit_of_work().await?;
    input.validate()?;
    let result =
        CreateSpareProduct::execute(&mut unit_of_work, RuntimeIdProvider::new(), input.into())
            .await?;
    unit_of_work.commit().await?;
    Ok(result)
}

/// Create a spare product and return its id.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn create_spare_product(
    state: tauri::State<'_, AppState>,
    input: SpareProductArgs,
) -> Result<SpareProductId, CommandError> {
    create_spare_product_inner(&state, input).await
}

pub async fn update_spare_product_inner(
    state: &AppState,
    input: UpdateSpareProductArgs,
) -> Result<(), CommandError> {
    let mut unit_of_work = state.unit_of_work().await?;
    input.validate()?;
    UpdateSpareProduct::execute(&mut unit_of_work, &input.id, input.product.into()).await?;
    unit_of_work.commit().await?;
    Ok(())
}

/// Change a spare product. Past purchases keep their package size.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn update_spare_product(
    state: tauri::State<'_, AppState>,
    input: UpdateSpareProductArgs,
) -> Result<(), CommandError> {
    update_spare_product_inner(&state, input).await
}

pub async fn delete_spare_product_inner(
    state: &AppState,
    id: SpareProductId,
) -> Result<(), CommandError> {
    let mut unit_of_work = state.unit_of_work().await?;
    DeleteSpareProduct::execute(&mut unit_of_work, &id).await?;
    unit_of_work.commit().await?;
    Ok(())
}

/// Delete a spare product that was never bought nor used.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn delete_spare_product(
    state: tauri::State<'_, AppState>,
    id: SpareProductId,
) -> Result<(), CommandError> {
    delete_spare_product_inner(&state, id).await
}

pub async fn add_spare_purchase_inner(
    state: &AppState,
    input: NewSparePurchaseArgs,
) -> Result<SparePurchaseId, CommandError> {
    input.validate()?;
    let quote = state
        .pricing()
        .quote(
            [input.purchase.unit_price.currency],
            input.purchase.purchase_date,
        )
        .await?;
    let seller_id = Some(input.purchase.seller_id.clone());
    let mut unit_of_work = state.unit_of_work().await?;
    let result = AddSparePurchase::execute(
        &mut unit_of_work,
        RuntimeIdProvider::new(),
        &input.spare_product_id,
        input.purchase.into(),
    )
    .await?;
    ValuePurchase::execute(
        &mut unit_of_work,
        PurchaseKind::SparePart,
        result.as_ref(),
        &quote,
    )
    .await?;
    FavouriteFrequentSeller::execute(&mut unit_of_work, seller_id.as_ref()).await?;
    unit_of_work.commit().await?;
    Ok(result)
}

/// Register a purchase, adding its pieces to the stock, and return its id.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn add_spare_purchase(
    state: tauri::State<'_, AppState>,
    input: NewSparePurchaseArgs,
) -> Result<SparePurchaseId, CommandError> {
    add_spare_purchase_inner(&state, input).await
}

pub async fn update_spare_purchase_inner(
    state: &AppState,
    input: UpdateSparePurchaseArgs,
) -> Result<(), CommandError> {
    input.validate()?;
    let current = state
        .read_session()
        .await?
        .purchase_values_repo()
        .find(PurchaseKind::SparePart, input.purchase_id.as_ref())
        .await?;
    let quote = state
        .pricing()
        .quote_change(
            current.as_ref(),
            input.purchase.unit_price.currency,
            input.purchase.purchase_date,
        )
        .await?;
    let seller_id = Some(input.purchase.seller_id.clone());
    let mut unit_of_work = state.unit_of_work().await?;
    UpdateSparePurchase::execute(
        &mut unit_of_work,
        &input.spare_product_id,
        &input.purchase_id,
        input.purchase.into(),
    )
    .await?;
    ValuePurchase::execute(
        &mut unit_of_work,
        PurchaseKind::SparePart,
        input.purchase_id.as_ref(),
        &quote,
    )
    .await?;
    FavouriteFrequentSeller::execute(&mut unit_of_work, seller_id.as_ref()).await?;
    unit_of_work.commit().await?;
    Ok(())
}

/// Correct a purchase and the stock with it.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn update_spare_purchase(
    state: tauri::State<'_, AppState>,
    input: UpdateSparePurchaseArgs,
) -> Result<(), CommandError> {
    update_spare_purchase_inner(&state, input).await
}

pub async fn delete_spare_purchase_inner(
    state: &AppState,
    input: DeleteSparePurchaseArgs,
) -> Result<(), CommandError> {
    let mut unit_of_work = state.unit_of_work().await?;
    DeleteSparePurchase::execute(
        &mut unit_of_work,
        &input.spare_product_id,
        &input.purchase_id,
    )
    .await?;
    unit_of_work.commit().await?;
    Ok(())
}

/// Delete a purchase and take its pieces out of the stock.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn delete_spare_purchase(
    state: tauri::State<'_, AppState>,
    input: DeleteSparePurchaseArgs,
) -> Result<(), CommandError> {
    delete_spare_purchase_inner(&state, input).await
}

pub async fn get_spare_products_inner(
    state: &AppState,
) -> Result<Vec<SpareProductView>, CommandError> {
    let mut unit_of_work = state.unit_of_work().await?;
    let result = GetSpareProducts::execute(&mut unit_of_work).await?;
    unit_of_work.commit().await?;
    Ok(result)
}

/// Get every spare product with its stock.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_spare_products(
    state: tauri::State<'_, AppState>,
) -> Result<Vec<SpareProductView>, CommandError> {
    get_spare_products_inner(&state).await
}

pub async fn get_spare_product_history_inner(
    state: &AppState,
    id: SpareProductId,
) -> Result<SpareProductHistoryView, CommandError> {
    let mut unit_of_work = state.unit_of_work().await?;
    let result = GetSpareProductHistory::execute(&mut unit_of_work, &id).await?;
    unit_of_work.commit().await?;
    Ok(result)
}

/// Get a spare product with its purchases and stock movements.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_spare_product_history(
    state: tauri::State<'_, AppState>,
    id: SpareProductId,
) -> Result<SpareProductHistoryView, CommandError> {
    get_spare_product_history_inner(&state, id).await
}
