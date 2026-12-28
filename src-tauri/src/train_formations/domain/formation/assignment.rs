use crate::prototypes::domain::classification::{
    PassengerCarType, RollingStockCategory, RollingStockType,
};
use serde::{Deserialize, Serialize};

/// What a slot asks for, from its prototype.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SlotRequirement {
    pub category: RollingStockCategory,
    pub series_code: String,
    pub company_name: String,
    pub family_code: Option<String>,
}

impl SlotRequirement {
    /// Any vehicle of the same kind fits. Railcars and multiple units count as one kind: which
    /// of the two a vehicle is depends on who catalogued it.
    ///
    /// The place of a coach also takes any wagon, because mail and luggage vans are often
    /// catalogued as wagons and no type of wagon tells them. The place of a wagon takes only the
    /// coaches that carry mail or luggage. The comparison marks them all as substitutes.
    pub fn accepts(&self, vehicle: &OwnedVehicle) -> bool {
        fn kind(category: RollingStockCategory) -> RollingStockCategory {
            match category {
                RollingStockCategory::ElectricMultipleUnit => RollingStockCategory::Railcar,
                other => other,
            }
        }
        match (self.category, vehicle.category) {
            (RollingStockCategory::PassengerCar, RollingStockCategory::FreightCar) => true,
            (RollingStockCategory::FreightCar, RollingStockCategory::PassengerCar) => {
                vehicle.is_van()
            }
            (wanted, actual) => kind(wanted) == kind(actual),
        }
    }
}

/// A vehicle the user has at home, and so can run in a train.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnedVehicle {
    pub id: String,
    pub category: RollingStockCategory,
    pub rolling_stock_type: Option<RollingStockType>,
}

impl OwnedVehicle {
    /// Whether it carries mail or luggage. Only coaches have types that tell it.
    fn is_van(&self) -> bool {
        matches!(
            self.rolling_stock_type,
            Some(RollingStockType::PassengerCar(
                PassengerCarType::BaggageCar
                    | PassengerCarType::CombineCar
                    | PassengerCarType::RailwayPostOffice
            ))
        )
    }
}

/// What the slot asked for when a vehicle was assigned to it.
///
/// It stays after the vehicle is deleted, to tell the slot from one never assigned.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct AssignmentSnapshot {
    pub series_code: String,
    pub company_name: String,
}

impl From<&SlotRequirement> for AssignmentSnapshot {
    fn from(slot: &SlotRequirement) -> Self {
        Self {
            series_code: slot.series_code.clone(),
            company_name: slot.company_name.clone(),
        }
    }
}
