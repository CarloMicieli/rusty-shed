//! Prototypes domain: how the real vehicles are classified.
mod category;
mod service_level;

pub use category::{
    ElectricMultipleUnitType, FreightCarType, LocomotiveType, PassengerCarType, RailcarType,
    RollingStockCategory, RollingStockType, parse_type,
};
pub use service_level::ServiceLevel;
