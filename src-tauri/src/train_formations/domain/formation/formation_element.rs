use crate::train_formations::domain::formation::assignment::AssignmentSnapshot;
use crate::train_formations::domain::formation::matching::MatchRule;
use crate::train_formations::domain::formation::place_details::PlaceDetails;
use crate::train_formations::domain::formation::wagon_load::WagonLoad;
use serde::{Deserialize, Serialize};

/// An ordered slot in a `TrainFormation`'s composition.
///
/// Each element anchors on a mandatory `Prototype` (the real-world rolling
/// stock class) and optionally assigns a specific owned physical model via
/// `owned_rolling_stock_id`.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct FormationElement {
    /// Unique identifier for this element.
    /// Format: `trn:element:<uuid>`
    pub id: String,

    /// The `Prototype` this slot is based on.
    pub prototype_id: String,

    /// Optional reference to a specific owned physical model.
    pub owned_rolling_stock_id: Option<String>,

    /// What was noted when a model was assigned.
    pub snapshot: Option<AssignmentSnapshot>,

    /// 0-based sequential position within the formation.
    pub position_order: i32,

    /// Per-slot traction override.
    /// - `0` = use `Prototype.is_motorized` / `default_is_dummy` defaults
    /// - `1` = count as traction regardless of prototype classification
    /// - `-1` = exclude from traction count regardless of prototype
    pub traction_override: i32,

    /// Which vehicles are the right ones for this slot.
    pub match_rule: MatchRule,

    /// What else is known of the vehicle of the real train.
    pub details: PlaceDetails,

    /// The containers on the wagon.
    pub loads: Vec<WagonLoad>,
}

impl FormationElement {
    /// A copy of this place, for another formation.
    ///
    /// Everything the user noted about the place goes along. Its model does only on request.
    pub fn copy(&self, id: String, position_order: i32, with_model: bool) -> Self {
        let mut copy = self.clone();
        copy.id = id;
        copy.position_order = position_order;
        if !with_model {
            copy.owned_rolling_stock_id = None;
            copy.snapshot = None;
        }
        copy
    }
}

/// A place that was taken out of a formation, with all it takes to put it back.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct RemovedElement {
    pub formation_id: String,
    pub element: FormationElement,
}
