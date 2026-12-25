use serde::Serialize;

/// A detail of a railway model that can be missing, and be filled in later.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum RailwayModelDetail {
    Description,
    Details,
    DeliveryDate,
    AvailabilityStatus,
    RollingStocks,
}
