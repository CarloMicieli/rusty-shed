use crate::accessories::application::InventoryChoice;
use crate::accessories::application::scenery_kits::{
    AddSceneryItemUseCase, AddSceneryPurchaseUseCase, ChooseSceneryInventoryUseCase,
    CreateSceneryInventoryUseCase, CreateSceneryProductUseCase, DeleteSceneryInventoryUseCase,
    DeleteSceneryPurchaseUseCase, RenameSceneryInventoryUseCase, SetSceneryItemQuantityUseCase,
    UpdateSceneryProductUseCase, UpdateSceneryPurchaseUseCase,
};
use crate::accessories::domain::scenery_kits::{SceneryId, SceneryInventoryId, SceneryPurchaseId};
use crate::accessories::interface::scenery_kits::command_args::{
    AddSceneryItemArgs, DeleteSceneryPurchaseArgs, NewSceneryInventoryArgs,
    RenameSceneryInventoryArgs, SceneryProductArgs, SceneryPurchaseArgs,
    SetSceneryItemQuantityArgs,
};
use crate::core::infrastructure::error::CommandError;
use crate::core::infrastructure::runtime_id_provider::RuntimeIdProvider;
use crate::purchases::application::ValuePurchase;
use crate::purchases::domain::{PurchaseKind, PurchaseValuesUowExt};
use crate::sellers::application::favourite_frequent_seller::FavouriteFrequentSeller;
use crate::state::AppState;
use garde::Validate;
use tracing::info;

pub async fn create_scenery_kit_inventory_inner(
    state: &AppState,
    input: NewSceneryInventoryArgs,
) -> Result<SceneryInventoryId, CommandError> {
    info!("create_scenery_kit_inventory");
    let mut unit_of_work = state.unit_of_work().await?;
    let result = CreateSceneryInventoryUseCase::execute(
        &mut unit_of_work,
        RuntimeIdProvider::new(),
        input.into(),
    )
    .await?;
    unit_of_work.commit().await?;
    Ok(result)
}

/// Create an empty scenery inventory and return its id.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn create_scenery_kit_inventory(
    state: tauri::State<'_, AppState>,
    input: NewSceneryInventoryArgs,
) -> Result<SceneryInventoryId, CommandError> {
    create_scenery_kit_inventory_inner(&state, input).await
}

pub async fn rename_scenery_kit_inventory_inner(
    state: &AppState,
    input: RenameSceneryInventoryArgs,
) -> Result<(), CommandError> {
    info!("rename_scenery_kit_inventory");
    let mut unit_of_work = state.unit_of_work().await?;
    RenameSceneryInventoryUseCase::execute(&mut unit_of_work, &input.id, &input.new_name).await?;
    unit_of_work.commit().await?;
    Ok(())
}

/// Rename a scenery inventory.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn rename_scenery_kit_inventory(
    state: tauri::State<'_, AppState>,
    input: RenameSceneryInventoryArgs,
) -> Result<(), CommandError> {
    rename_scenery_kit_inventory_inner(&state, input).await
}

pub async fn delete_scenery_kit_inventory_inner(
    state: &AppState,
    id: SceneryInventoryId,
) -> Result<(), CommandError> {
    info!("delete_scenery_kit_inventory");
    let mut unit_of_work = state.unit_of_work().await?;
    DeleteSceneryInventoryUseCase::execute(&mut unit_of_work, &id).await?;
    unit_of_work.commit().await?;
    Ok(())
}

/// Delete a scenery inventory with its stock and purchases.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn delete_scenery_kit_inventory(
    state: tauri::State<'_, AppState>,
    id: SceneryInventoryId,
) -> Result<(), CommandError> {
    delete_scenery_kit_inventory_inner(&state, id).await
}

pub async fn set_scenery_kit_item_quantity_inner(
    state: &AppState,
    input: SetSceneryItemQuantityArgs,
) -> Result<(), CommandError> {
    info!("set_scenery_kit_item_quantity");
    let mut unit_of_work = state.unit_of_work().await?;
    SetSceneryItemQuantityUseCase::execute(
        &mut unit_of_work,
        &input.inventory_id,
        input.scenery_id,
        input.quantity,
    )
    .await?;
    unit_of_work.commit().await?;
    Ok(())
}

/// Set the stock of a scenery product; zero takes it out of the inventory.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn set_scenery_kit_item_quantity(
    state: tauri::State<'_, AppState>,
    input: SetSceneryItemQuantityArgs,
) -> Result<(), CommandError> {
    set_scenery_kit_item_quantity_inner(&state, input).await
}

pub async fn add_scenery_kit_item_inner(
    state: &AppState,
    input: AddSceneryItemArgs,
) -> Result<(), CommandError> {
    info!("add_scenery_kit_item");
    let inventory = InventoryChoice::new(input.inventory_id, input.new_inventory_name)?;
    let mut unit_of_work = state.unit_of_work().await?;
    let inventory_id = ChooseSceneryInventoryUseCase::execute(
        &mut unit_of_work,
        RuntimeIdProvider::new(),
        inventory,
    )
    .await?;
    AddSceneryItemUseCase::execute(
        &mut unit_of_work,
        &inventory_id,
        input.scenery_id,
        input.quantity,
    )
    .await?;
    unit_of_work.commit().await?;
    Ok(())
}

/// Add units of a scenery product to the stock, without a purchase.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn add_scenery_kit_item(
    state: tauri::State<'_, AppState>,
    input: AddSceneryItemArgs,
) -> Result<(), CommandError> {
    add_scenery_kit_item_inner(&state, input).await
}

pub async fn add_scenery_kit_purchase_inner(
    state: &AppState,
    mut input: SceneryPurchaseArgs,
) -> Result<SceneryPurchaseId, CommandError> {
    info!("add_scenery_kit_purchase");
    input.validate()?;
    let inventory =
        InventoryChoice::new(input.inventory_id.take(), input.new_inventory_name.take())?;
    let quote = state
        .pricing()
        .quote([input.price.currency], input.purchase_date)
        .await?;
    let seller_id = input.seller_id.clone();
    let mut unit_of_work = state.unit_of_work().await?;
    let inventory_id = ChooseSceneryInventoryUseCase::execute(
        &mut unit_of_work,
        RuntimeIdProvider::new(),
        inventory,
    )
    .await?;
    let result = AddSceneryPurchaseUseCase::execute(
        &mut unit_of_work,
        RuntimeIdProvider::new(),
        &inventory_id,
        input.into(),
    )
    .await?;
    ValuePurchase::execute(
        &mut unit_of_work,
        PurchaseKind::Scenery,
        result.as_ref(),
        &quote,
    )
    .await?;
    FavouriteFrequentSeller::execute(&mut unit_of_work, seller_id.as_ref()).await?;
    unit_of_work.commit().await?;
    Ok(result)
}

/// Register a purchase, adding its units to the stock, and return its id.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn add_scenery_kit_purchase(
    state: tauri::State<'_, AppState>,
    input: SceneryPurchaseArgs,
) -> Result<SceneryPurchaseId, CommandError> {
    add_scenery_kit_purchase_inner(&state, input).await
}

pub async fn update_scenery_kit_purchase_inner(
    state: &AppState,
    purchase_id: SceneryPurchaseId,
    mut input: SceneryPurchaseArgs,
) -> Result<(), CommandError> {
    info!("update_scenery_kit_purchase");
    input.validate()?;
    let inventory_id = input
        .inventory_id
        .take()
        .ok_or_else(|| CommandError::validation_field("inventory_id", "required"))?;
    let current = state
        .read_session()
        .await?
        .purchase_values_repo()
        .find(PurchaseKind::Scenery, purchase_id.as_ref())
        .await?;
    let quote = state
        .pricing()
        .quote_change(current.as_ref(), input.price.currency, input.purchase_date)
        .await?;
    let seller_id = input.seller_id.clone();
    let mut unit_of_work = state.unit_of_work().await?;
    UpdateSceneryPurchaseUseCase::execute(
        &mut unit_of_work,
        &inventory_id,
        purchase_id.clone(),
        input.into(),
    )
    .await?;
    ValuePurchase::execute(
        &mut unit_of_work,
        PurchaseKind::Scenery,
        purchase_id.as_ref(),
        &quote,
    )
    .await?;
    FavouriteFrequentSeller::execute(&mut unit_of_work, seller_id.as_ref()).await?;
    unit_of_work.commit().await?;
    Ok(())
}

/// Change a purchase and correct the stock accordingly.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn update_scenery_kit_purchase(
    state: tauri::State<'_, AppState>,
    purchase_id: SceneryPurchaseId,
    input: SceneryPurchaseArgs,
) -> Result<(), CommandError> {
    update_scenery_kit_purchase_inner(&state, purchase_id, input).await
}

pub async fn delete_scenery_kit_purchase_inner(
    state: &AppState,
    input: DeleteSceneryPurchaseArgs,
) -> Result<(), CommandError> {
    info!("delete_scenery_kit_purchase");
    let mut unit_of_work = state.unit_of_work().await?;
    DeleteSceneryPurchaseUseCase::execute(
        &mut unit_of_work,
        &input.inventory_id,
        &input.purchase_id,
    )
    .await?;
    unit_of_work.commit().await?;
    Ok(())
}

/// Delete a purchase and take its units out of the stock.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn delete_scenery_kit_purchase(
    state: tauri::State<'_, AppState>,
    input: DeleteSceneryPurchaseArgs,
) -> Result<(), CommandError> {
    delete_scenery_kit_purchase_inner(&state, input).await
}

pub async fn create_scenery_kit_product_inner(
    state: &AppState,
    input: SceneryProductArgs,
) -> Result<SceneryId, CommandError> {
    info!("create_scenery_kit_product");
    let mut unit_of_work = state.unit_of_work().await?;
    let result = CreateSceneryProductUseCase::execute(&mut unit_of_work, input.into()).await?;
    unit_of_work.commit().await?;
    Ok(result)
}

/// Create a scenery product with its translations and return its id.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn create_scenery_kit_product(
    state: tauri::State<'_, AppState>,
    input: SceneryProductArgs,
) -> Result<SceneryId, CommandError> {
    create_scenery_kit_product_inner(&state, input).await
}

pub async fn update_scenery_kit_product_inner(
    state: &AppState,
    id: SceneryId,
    input: SceneryProductArgs,
) -> Result<(), CommandError> {
    info!("update_scenery_kit_product");
    let mut unit_of_work = state.unit_of_work().await?;
    UpdateSceneryProductUseCase::execute(&mut unit_of_work, id, input.into()).await?;
    unit_of_work.commit().await?;
    Ok(())
}

/// Change a scenery product, replacing all its translations.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn update_scenery_kit_product(
    state: tauri::State<'_, AppState>,
    id: SceneryId,
    input: SceneryProductArgs,
) -> Result<(), CommandError> {
    update_scenery_kit_product_inner(&state, id, input).await
}
