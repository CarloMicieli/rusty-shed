pub mod maintenance_card_event;
pub mod read_models;
pub use maintenance_card_event as events;
mod maintenance_card;
mod maintenance_card_id;
mod maintenance_event;
mod maintenance_event_id;
mod maintenance_status;
mod maintenance_type;
mod repository;
mod spare_movement_id;
mod spare_part_type;
mod spare_parts_repository;
pub mod spare_parts_views;
mod spare_product;
mod spare_product_id;
mod spare_purchase;
mod spare_purchase_id;

pub use maintenance_card::MaintenanceCard;
pub use maintenance_card_id::MaintenanceCardId;
pub use maintenance_card_id::validate_maintenance_card_id;
pub use maintenance_event::MaintenanceEvent;
pub use maintenance_event_id::MaintenanceEventId;
pub use maintenance_status::MaintenanceStatus;
pub use maintenance_type::MaintenanceType;
pub use read_models::{
    MaintenanceCardEventView, MaintenanceCardView, RollingStockDisplayInfo, UsedSparePartView,
};
pub use repository::MaintenanceRepository;
pub use repository::MaintenanceUowExt;
#[cfg(test)]
pub use repository::MockMaintenanceRepository;
pub use spare_movement_id::SpareMovementId;
pub use spare_part_type::SparePartType;
#[cfg(test)]
pub use spare_parts_repository::MockSparePartsRepository;
pub use spare_parts_repository::{SparePartsRepository, SparePartsUowExt};
pub use spare_product::{SpareProduct, SpareProductDetails, SpareProductEvent};
pub use spare_product_id::SpareProductId;
pub use spare_purchase::{SparePurchase, SparePurchaseDetails};
pub use spare_purchase_id::SparePurchaseId;
