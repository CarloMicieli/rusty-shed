use crate::core::domain::Language;
use crate::core::infrastructure::error::CommandError;
use crate::scenery_inventory::application::{
    GetSceneryInventoriesQuery, GetSceneryInventoryQuery, GetSceneryProductQuery,
    GetSceneryProductsQuery, SearchSceneryProductsQuery,
};
use crate::scenery_inventory::domain::views::{
    SceneryInventoryListItem, SceneryInventoryView, SceneryProductView,
};
use crate::scenery_inventory::domain::{SceneryId, SceneryInventoryId, SceneryProduct};
use crate::state::AppState;
use tracing::info;

pub async fn get_scenery_inventories_inner(
    state: &AppState,
) -> Result<Vec<SceneryInventoryListItem>, CommandError> {
    info!("get_scenery_inventories");
    let mut unit_of_work = state.unit_of_work().await?;
    Ok(GetSceneryInventoriesQuery::execute(&mut unit_of_work).await?)
}

/// Return all scenery inventories with their totals.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_scenery_inventories(
    state: tauri::State<'_, AppState>,
) -> Result<Vec<SceneryInventoryListItem>, CommandError> {
    get_scenery_inventories_inner(&state).await
}

pub async fn get_scenery_inventory_inner(
    state: &AppState,
    id: SceneryInventoryId,
    lang: Language,
) -> Result<SceneryInventoryView, CommandError> {
    info!("get_scenery_inventory");
    let mut unit_of_work = state.unit_of_work().await?;
    Ok(GetSceneryInventoryQuery::execute(&mut unit_of_work, &id, lang).await?)
}

/// Return a scenery inventory with its stock and purchases, with texts in `lang`.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_scenery_inventory(
    state: tauri::State<'_, AppState>,
    id: SceneryInventoryId,
    lang: Language,
) -> Result<SceneryInventoryView, CommandError> {
    get_scenery_inventory_inner(&state, id, lang).await
}

pub async fn get_scenery_products_inner(
    state: &AppState,
    lang: Language,
) -> Result<Vec<SceneryProductView>, CommandError> {
    info!("get_scenery_products");
    let mut unit_of_work = state.unit_of_work().await?;
    Ok(GetSceneryProductsQuery::execute(&mut unit_of_work, lang).await?)
}

/// Return all scenery products, with texts in `lang`.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_scenery_products(
    state: tauri::State<'_, AppState>,
    lang: Language,
) -> Result<Vec<SceneryProductView>, CommandError> {
    get_scenery_products_inner(&state, lang).await
}

pub async fn get_scenery_product_inner(
    state: &AppState,
    id: SceneryId,
) -> Result<SceneryProduct, CommandError> {
    info!("get_scenery_product");
    let mut unit_of_work = state.unit_of_work().await?;
    Ok(GetSceneryProductQuery::execute(&mut unit_of_work, &id).await?)
}

/// Return a scenery product with all its translations.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_scenery_product(
    state: tauri::State<'_, AppState>,
    id: SceneryId,
) -> Result<SceneryProduct, CommandError> {
    get_scenery_product_inner(&state, id).await
}

pub async fn search_scenery_products_inner(
    state: &AppState,
    query: String,
    lang: Language,
) -> Result<Vec<SceneryId>, CommandError> {
    info!("search_scenery_products");
    let mut unit_of_work = state.unit_of_work().await?;
    Ok(SearchSceneryProductsQuery::execute(&mut unit_of_work, &query, lang).await?)
}

/// Find the scenery products holding every word of `query` in the texts shown for
/// `lang`, the manufacturer name or the product code.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn search_scenery_products(
    state: tauri::State<'_, AppState>,
    query: String,
    lang: Language,
) -> Result<Vec<SceneryId>, CommandError> {
    search_scenery_products_inner(&state, query, lang).await
}
