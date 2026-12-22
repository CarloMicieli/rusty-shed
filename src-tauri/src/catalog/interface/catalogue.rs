use crate::catalog::application::{LookupCatalogueModel, LookupCatalogueModelInput};
use crate::catalog::domain::catalogue::{
    CatalogueLookupError, CatalogueModel, CatalogueRollingStock,
};
use crate::catalog::domain::manufacturer::ManufacturerId;
use crate::catalog::domain::railway_company::RailwayCompanyId;
use crate::catalog::domain::railway_model::{
    AvailabilityStatus, Category, PowerMethod, RollingStockCategory, RollingStockDetails,
};
use crate::catalog::domain::scale::Scale;
use crate::catalog::infrastructure::catalogue::HttpCatalogueSource;
use crate::core::domain::Language;
use crate::settings::application::get_settings::get_settings;
use crate::settings::infrastructure::TauriSettingsAdapter;
use crate::state::AppState;
use serde::{Deserialize, Serialize};
use tracing::{info, warn};

/// Arguments to look up a model in the online catalogue.
#[derive(Debug, Clone, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct LookupCatalogueModelArgs {
    pub manufacturer_id: String,
    pub product_code: String,
}

/// A model of the online catalogue, ready to fill in the form of a new model.
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct CatalogueModelView {
    pub manufacturer_id: ManufacturerId,
    pub product_code: String,
    /// In the language of the application, when the catalogue has it.
    pub description: String,
    pub details: Option<String>,
    pub scale: Scale,
    pub epoch: String,
    pub category: Category,
    pub power_method: PowerMethod,
    pub delivery_date: Option<String>,
    pub availability_status: Option<AvailabilityStatus>,
    pub rolling_stocks: Vec<CatalogueRollingStockView>,
}

/// A rolling stock of a [`CatalogueModelView`].
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct CatalogueRollingStockView {
    pub railway_company_id: RailwayCompanyId,
    pub series_code: String,
    pub road_number: Option<String>,
    /// `null` when the catalogue does not tell, and the user has to choose.
    pub category: Option<RollingStockCategory>,
    pub subcategory: Option<String>,
    pub details: RollingStockDetails,
}

impl CatalogueModelView {
    fn new(model: CatalogueModel, language: Language) -> Self {
        Self {
            manufacturer_id: model.manufacturer_id,
            product_code: model.product_code.to_string(),
            description: model.description.in_language(language).to_string(),
            details: model
                .details
                .map(|details| details.in_language(language).to_string()),
            scale: model.scale,
            epoch: model.epoch.0,
            category: model.category,
            power_method: model.power_method,
            delivery_date: model.delivery_date.map(|date| date.to_string()),
            availability_status: model.availability_status,
            rolling_stocks: model.rolling_stocks.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<CatalogueRollingStock> for CatalogueRollingStockView {
    fn from(value: CatalogueRollingStock) -> Self {
        Self {
            railway_company_id: value.railway_company_id,
            series_code: value.series_code,
            road_number: value.road_number,
            category: value.category,
            subcategory: value.subcategory,
            details: value.details,
        }
    }
}

pub async fn lookup_catalogue_model_inner(
    state: &AppState,
    base_url: &str,
    language: Language,
    args: LookupCatalogueModelArgs,
) -> Result<CatalogueModelView, CatalogueLookupError> {
    info!(
        "Looking up {} {} in the online catalogue",
        args.manufacturer_id, args.product_code
    );
    let source = HttpCatalogueSource::new(base_url)?;
    let input = LookupCatalogueModelInput {
        manufacturer_id: args.manufacturer_id,
        product_code: args.product_code,
    };
    let model = LookupCatalogueModel::fetch(&source, input).await?;

    let mut uow = state
        .unit_of_work()
        .await
        .map_err(|e| CatalogueLookupError::internal(e.to_string()))?;
    LookupCatalogueModel::check_railway_companies(&mut uow, &model).await?;

    Ok(CatalogueModelView::new(model, language))
}

/// Retrieves a model from the online catalogue set by the user, without saving it.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn lookup_catalogue_model(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppState>,
    args: LookupCatalogueModelArgs,
) -> Result<CatalogueModelView, CatalogueLookupError> {
    let settings = get_settings(TauriSettingsAdapter::create_port(&app))
        .await
        .map_err(CatalogueLookupError::internal)?;

    lookup_catalogue_model_inner(
        &state,
        &settings.catalogue_base_url,
        settings.language,
        args,
    )
    .await
    .inspect_err(|error| warn!("{error}"))
}
