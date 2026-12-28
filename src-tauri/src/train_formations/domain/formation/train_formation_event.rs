use crate::train_formations::domain::formation::assignment::AssignmentSnapshot;
use crate::train_formations::domain::formation::formation_element::FormationElement;
use crate::train_formations::domain::formation::matching::MatchRule;
use crate::train_formations::domain::formation::place_details::PlaceDetails;
use crate::train_formations::domain::formation::train_route::TrainRoute;
use crate::train_formations::domain::formation::wagon_load::WagonLoad;
use serde::{Deserialize, Serialize};

/// Discrete events emitted by the `TrainFormation` aggregate.
///
/// The enum uses a `tag`/`content` externally-tagged serde representation
/// so that the TypeScript bindings produced by `tauri-specta` can
/// discriminate variants at runtime.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(tag = "type", content = "payload", rename_all = "camelCase")]
pub enum TrainFormationEvent {
    /// A new formation was created with the given `id` and initial `name`.
    Created { id: String, name: String },

    /// The formation was renamed.
    Renamed { name: String },

    /// Optional metadata fields were updated.
    MetadataUpdated {
        category_id: Option<String>,
        start_year: Option<i32>,
        end_year: Option<i32>,
        epoch: Option<String>,
        notes: Option<String>,
    },

    /// Where the train ran, or its number, was changed.
    RouteSet { route: TrainRoute },

    /// A new element was appended to the formation.
    ElementAdded { element: FormationElement },

    /// An element was removed from the formation.
    ElementRemoved { element_id: String },

    /// All element positions were reordered.
    ElementsReordered { ordered_element_ids: Vec<String> },

    /// An owned rolling-stock model was assigned to a slot.
    RollingStockAssigned {
        element_id: String,
        owned_rolling_stock_id: String,
        snapshot: AssignmentSnapshot,
    },

    /// The rolling-stock assignment was cleared from a slot.
    RollingStockUnassigned { element_id: String },

    /// The per-slot traction override value was changed.
    TractionOverrideSet {
        element_id: String,
        traction_override: i32,
    },

    /// The vehicles that a slot accepts as the right ones were changed.
    MatchRuleSet {
        element_id: String,
        match_rule: MatchRule,
    },

    /// What is known of the vehicle of a slot was changed.
    DetailsSet {
        element_id: String,
        details: PlaceDetails,
    },

    /// The containers on the wagon of a slot were changed.
    LoadsSet {
        element_id: String,
        loads: Vec<WagonLoad>,
    },

    /// The formation was deleted.
    Deleted { id: String },
}
