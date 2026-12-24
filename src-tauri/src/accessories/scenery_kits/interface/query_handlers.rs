use crate::accessories::scenery_kits::application::{
    GetSceneryInventoriesQuery, GetSceneryInventoryQuery, GetSceneryProductQuery,
    GetSceneryProductsQuery, SearchSceneryProductsQuery,
};
use crate::accessories::scenery_kits::domain::views::{
    SceneryInventoryListItem, SceneryInventoryView, SceneryProductView,
};
use crate::accessories::scenery_kits::domain::{SceneryId, SceneryInventoryId, SceneryProduct};
use crate::core::domain::Language;
use crate::core::infrastructure::error::CommandError;
use crate::state::AppState;
use tracing::info;

pub async fn get_scenery_kit_inventories_inner(
    state: &AppState,
) -> Result<Vec<SceneryInventoryListItem>, CommandError> {
    info!("get_scenery_kit_inventories");
    let mut session = state.read_session().await?;
    Ok(GetSceneryInventoriesQuery::execute(&mut session).await?)
}

/// Return all scenery inventories with their totals.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_scenery_kit_inventories(
    state: tauri::State<'_, AppState>,
) -> Result<Vec<SceneryInventoryListItem>, CommandError> {
    get_scenery_kit_inventories_inner(&state).await
}

pub async fn get_scenery_kit_inventory_inner(
    state: &AppState,
    id: SceneryInventoryId,
    lang: Language,
) -> Result<SceneryInventoryView, CommandError> {
    info!("get_scenery_kit_inventory");
    let mut session = state.read_session().await?;
    Ok(GetSceneryInventoryQuery::execute(&mut session, &id, lang).await?)
}

/// Return a scenery inventory with its stock and purchases, with texts in `lang`.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_scenery_kit_inventory(
    state: tauri::State<'_, AppState>,
    id: SceneryInventoryId,
    lang: Language,
) -> Result<SceneryInventoryView, CommandError> {
    get_scenery_kit_inventory_inner(&state, id, lang).await
}

pub async fn get_scenery_kit_products_inner(
    state: &AppState,
    lang: Language,
) -> Result<Vec<SceneryProductView>, CommandError> {
    info!("get_scenery_kit_products");
    let mut session = state.read_session().await?;
    Ok(GetSceneryProductsQuery::execute(&mut session, lang).await?)
}

/// Return all scenery products, with texts in `lang`.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_scenery_kit_products(
    state: tauri::State<'_, AppState>,
    lang: Language,
) -> Result<Vec<SceneryProductView>, CommandError> {
    get_scenery_kit_products_inner(&state, lang).await
}

pub async fn get_scenery_kit_product_inner(
    state: &AppState,
    id: SceneryId,
) -> Result<SceneryProduct, CommandError> {
    info!("get_scenery_kit_product");
    let mut session = state.read_session().await?;
    Ok(GetSceneryProductQuery::execute(&mut session, &id).await?)
}

/// Return a scenery product with all its translations.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_scenery_kit_product(
    state: tauri::State<'_, AppState>,
    id: SceneryId,
) -> Result<SceneryProduct, CommandError> {
    get_scenery_kit_product_inner(&state, id).await
}

pub async fn search_scenery_kit_products_inner(
    state: &AppState,
    query: String,
    lang: Language,
) -> Result<Vec<SceneryId>, CommandError> {
    info!("search_scenery_kit_products");
    let mut session = state.read_session().await?;
    Ok(SearchSceneryProductsQuery::execute(&mut session, &query, lang).await?)
}

/// Find the scenery products holding every word of `query` in the texts shown for
/// `lang`, the manufacturer name or the product code.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn search_scenery_kit_products(
    state: tauri::State<'_, AppState>,
    query: String,
    lang: Language,
) -> Result<Vec<SceneryId>, CommandError> {
    search_scenery_kit_products_inner(&state, query, lang).await
}
