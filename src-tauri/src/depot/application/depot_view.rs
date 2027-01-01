use crate::catalog::domain::railway_model::{Control, Epoch, ProductCode, RailwayModelId};
use crate::catalog::domain::scale::Scale;
use crate::collecting::domain::{CollectionItemId, OwnedRollingStockId};
use crate::prototypes::domain::classification::RollingStockCategory;
use serde::Serialize;

/// A read-only representation of the depot contents: every vehicle the user has
/// at home. Sold models and preorders that have not arrived are left out.
///
/// This view is intended for use by the interface layer (API/IPC/UI) and
/// serializes the minimal information required to display the depot and its
/// rolling stock entries.
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct DepotView {
    /// A list of rolling stock entries currently associated with the depot.
    pub rolling_stocks: Vec<DepotRollingStockView>,
}

/// Compact information about a single owned rolling stock instance.
///
/// The struct is intentionally small and focused on presentation needs:
/// identity, human-friendly labels, classification and a few display hints
/// (like livery and depot location) used by the frontend.
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct DepotRollingStockView {
    /// Unique identifier for the owned rolling stock instance.
    pub id: OwnedRollingStockId,

    /// The collection item the vehicle belongs to.
    pub collection_item_id: CollectionItemId,

    /// The railway model identifier, used for image lookup.
    pub railway_model_id: RailwayModelId,

    /// Description of the railway model the vehicle belongs to.
    pub description: String,

    /// Series or class code for the rolling stock (e.g. "Class 37", "E.645").
    pub series_code: Option<String>,

    /// Prototype series name (e.g. "E.645 express freight locomotive").
    pub series: Option<String>,

    /// Optional road number used to disambiguate items in the same series.
    pub road_number: Option<String>,

    /// Optional depot/location name where the item is stored.
    pub depot: Option<String>,

    /// The rolling stock category (locomotive, coach, freight, etc.).
    pub category: RollingStockCategory,

    /// Manufacturer display name (e.g. "Hornby").
    pub manufacturer_name: String,

    /// Product code identifying the specific model variant.
    pub product_code: ProductCode,

    /// Optional control type (analogue/DCC/etc.) where known.
    pub control: Option<Control>,

    /// Optional livery or paint scheme string for display purposes.
    pub livery: Option<String>,

    /// Optional railway company name for display purposes.
    pub railway_company_name: Option<String>,

    /// Epoch/era (e.g., "IV", "III/IV", "Vm") for display purposes.
    pub epoch: Option<Epoch>,

    /// The scale of the railway model.
    pub scale: Scale,

    /// The DCC address assigned to the digital rolling stock, if any.
    pub dcc_address: Option<u16>,
}
