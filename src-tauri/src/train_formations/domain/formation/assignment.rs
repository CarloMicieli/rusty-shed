use crate::prototypes::domain::classification::RollingStockCategory;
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
    pub fn accepts(&self, vehicle: &OwnedVehicle) -> bool {
        fn kind(category: RollingStockCategory) -> RollingStockCategory {
            match category {
                RollingStockCategory::ElectricMultipleUnit => RollingStockCategory::Railcar,
                other => other,
            }
        }
        kind(self.category) == kind(vehicle.category)
    }
}

/// A vehicle the user has at home, and so can run in a train.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnedVehicle {
    pub id: String,
    pub category: RollingStockCategory,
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
