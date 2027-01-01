use crate::catalog::domain::railway_model::{Category, Epoch, RailwayModelId};
use crate::catalog::domain::scale::Scale;
use crate::collecting::domain::{CollectionItemId, OwnedRollingStockId};

/// A vehicle of the depot, joined with its model, prototype and livery.
///
/// The fields that come from the rolling stock of the catalogue are empty when
/// it was deleted.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct DepotRollingStockRow {
    pub id: OwnedRollingStockId,
    pub collection_item_id: CollectionItemId,
    pub railway_model_id: RailwayModelId,
    pub description: String,
    pub model_category: Category,
    pub manufacturer_name: String,
    pub product_code: String,
    pub epoch: Epoch,
    pub scale: Scale,
    pub category: Option<String>,
    pub series_code: Option<String>,
    pub series: Option<String>,
    pub road_number: Option<String>,
    pub depot: Option<String>,
    pub livery: Option<String>,
    pub railway_company_name: Option<String>,
    pub control: Option<String>,
    /// Only present when a decoder is installed.
    pub dcc_address: Option<u16>,
}
