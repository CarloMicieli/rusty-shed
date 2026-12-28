use serde::{Deserialize, Serialize};
use specta::Type;

/// The kind of record an import issue is about.
///
/// The first ones have the names of the [`RecordCounts`](super::RecordCounts) fields; the
/// others are parts of those records.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum ImportRecordType {
    Manufacturers,
    RailwayCompanies,
    RailwayModels,
    CollectionItems,
    OwnedRollingStocks,
    Sellers,
    MaintenanceCards,
    TrackProducts,
    TrackInventories,
    SceneryProducts,
    SceneryInventories,
    SpareProducts,
    Publications,
    Prototypes,
    Liveries,
    FormationCategories,
    TrainFormations,
    Wishlists,
    Decoders,
    DecoderPurchases,
    DigitalRollingStocks,
    Budget,
    ExtraBudgets,
    Descriptions,
    RollingStocks,
    Purchases,
    InventoryItems,
    InventoryPurchases,
    MaintenanceEvents,
    UsedSpareParts,
    FormationElements,
    FormationSources,
    WishlistItems,
    WishlistPrices,
}

/// Why a record, or a part of it, was not imported.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum ImportIssueReason {
    /// It refers to a record that is neither here nor among the imported ones
    MissingReference,
    /// The record was imported, but without a link to something that is not here
    LinkRemoved,
    /// The place in a formation was imported, but without its vehicle, which has another place in
    /// the same formation
    RepeatedVehicle,
    /// The place in a formation was imported, but without its vehicle, which has no counterpart
    /// in the item that is already here
    PlaceWithoutVehicle,
    /// It belongs to an item that is already here, without a vehicle that matches this one
    UnmatchedVehicle,
    /// The vehicle is already here, and keeps the data it has
    VehicleKept,
    /// Another record here has the same identifier
    AlreadyExists,
    /// One of its values is not allowed
    InvalidValue,
    /// A required value is missing
    MissingValue,
    /// The database refused it for another reason
    Rejected,
}

/// A record of the archive that could not be imported as it is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ImportIssue {
    pub record_type: ImportRecordType,
    /// What the user can recognise the record by
    pub record: String,
    pub reason: ImportIssueReason,
    /// The value, field or record at fault
    pub detail: Option<String>,
}
