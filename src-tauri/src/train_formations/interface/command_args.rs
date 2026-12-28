use crate::core::domain::calendar::Year;
use crate::prototypes::domain::classification::ServiceLevel;
use crate::prototypes::domain::livery::LiveryId;
use crate::train_formations::domain::formation::matching::MatchRule;
use crate::train_formations::domain::formation::place_details::{Evidence, PlaceDetails};
use crate::train_formations::domain::formation::train_route::TrainRoute;
use crate::train_formations::domain::formation::wagon_load::{ContainerSize, WagonLoad};
use garde::Validate;

/// Arguments for `create_train_formation`.
#[derive(Debug, Clone, serde::Deserialize, specta::Type, Validate)]
pub struct CreateTrainFormationArgs {
    /// Formation name — required, 1–100 characters.
    #[garde(length(min = 1, max = 100))]
    pub name: String,

    #[garde(skip)]
    pub category_id: Option<String>,

    #[garde(dive)]
    pub start_year: Option<Year>,

    #[garde(dive)]
    pub end_year: Option<Year>,

    #[garde(skip)]
    pub epoch: Option<String>,

    #[garde(skip)]
    pub notes: Option<String>,

    #[garde(dive)]
    pub route: TrainRoute,
}

/// Arguments for `update_train_formation`.
#[derive(Debug, Clone, serde::Deserialize, specta::Type, Validate)]
pub struct UpdateTrainFormationArgs {
    /// New name for the formation. `None` = keep existing name.
    #[garde(inner(length(min = 1, max = 100)))]
    pub name: Option<String>,

    #[garde(skip)]
    pub category_id: Option<String>,

    #[garde(dive)]
    pub start_year: Option<Year>,

    #[garde(dive)]
    pub end_year: Option<Year>,

    #[garde(skip)]
    pub epoch: Option<String>,

    #[garde(skip)]
    pub notes: Option<String>,

    #[garde(dive)]
    pub route: TrainRoute,
}

/// Arguments for `add_formation_element`.
#[derive(Debug, Clone, serde::Deserialize, specta::Type, Validate)]
pub struct AddFormationElementArgs {
    #[garde(skip)]
    pub prototype_id: String,

    #[garde(skip)]
    pub owned_rolling_stock_id: Option<String>,

    /// Which vehicles are the right ones; only the prototype when missing.
    #[garde(skip)]
    pub match_rule: Option<MatchRule>,

    /// How many places to add, one when missing. Only the first gets the vehicle.
    #[garde(inner(range(min = 1, max = 50)))]
    pub count: Option<u32>,

    /// How many vehicles stay in front of the new ones; at the end of the train when missing.
    #[garde(skip)]
    pub position: Option<u32>,
}

/// Arguments for `duplicate_train_formation`.
#[derive(Debug, Clone, serde::Deserialize, specta::Type, Validate)]
pub struct DuplicateTrainFormationArgs {
    /// Whether the models have a place in the copy too, or its places are empty.
    #[garde(skip)]
    pub with_models: bool,
}

/// Arguments for `reorder_formation_elements`.
#[derive(Debug, Clone, serde::Deserialize, specta::Type, Validate)]
pub struct ReorderFormationElementsArgs {
    /// Complete ordered list of all element IDs.
    #[garde(length(min = 1))]
    pub element_ids: Vec<String>,
}

/// Arguments for `assign_rolling_stock_to_element`.
#[derive(Debug, Clone, serde::Deserialize, specta::Type, Validate)]
pub struct AssignRollingStockToElementArgs {
    /// `None` = unassign.
    #[garde(skip)]
    pub owned_rolling_stock_id: Option<String>,
}

/// Arguments for `move_rolling_stock_to_element`.
#[derive(Debug, Clone, serde::Deserialize, specta::Type, Validate)]
pub struct MoveRollingStockToElementArgs {
    #[garde(length(min = 1))]
    pub owned_rolling_stock_id: String,
}

/// Arguments for `set_traction_override`.
#[derive(Debug, Clone, serde::Deserialize, specta::Type, Validate)]
pub struct SetTractionOverrideArgs {
    /// 0 = use prototype default, 1 = force count, -1 = force exclude.
    #[garde(range(min = -1, max = 1))]
    pub traction_override: i32,
}

/// Arguments for `set_match_rule`.
#[derive(Debug, Clone, serde::Deserialize, specta::Type, Validate)]
pub struct SetMatchRuleArgs {
    #[garde(skip)]
    pub match_rule: MatchRule,
}

/// Arguments for `set_place_details`; what is missing is cleared.
#[derive(Debug, Clone, serde::Deserialize, specta::Type, Validate)]
pub struct SetPlaceDetailsArgs {
    #[garde(skip)]
    pub service_level: Option<ServiceLevel>,

    #[garde(skip)]
    pub livery_id: Option<LiveryId>,

    #[garde(inner(length(chars, max = 50)))]
    pub road_number: Option<String>,

    #[garde(inner(length(chars, max = 500)))]
    pub note: Option<String>,

    #[garde(skip)]
    pub evidence: Option<Evidence>,
}

impl From<SetPlaceDetailsArgs> for PlaceDetails {
    fn from(args: SetPlaceDetailsArgs) -> Self {
        Self {
            service_level: args.service_level,
            livery_id: args.livery_id,
            road_number: args.road_number,
            note: args.note,
            evidence: args.evidence,
        }
    }
}

/// Arguments for `set_wagon_loads`: all the loads that the wagon has from now on.
#[derive(Debug, Clone, serde::Deserialize, specta::Type, Validate)]
pub struct SetWagonLoadsArgs {
    #[garde(length(max = 20), dive)]
    pub loads: Vec<WagonLoadArgs>,
}

/// Containers of the same kind on a wagon.
#[derive(Debug, Clone, serde::Deserialize, specta::Type, Validate)]
pub struct WagonLoadArgs {
    #[garde(skip)]
    pub size: ContainerSize,

    #[garde(inner(length(chars, max = 100)))]
    pub livery: Option<String>,

    #[garde(range(min = 1, max = WagonLoad::MAX_QUANTITY))]
    pub quantity: i32,
}

impl From<WagonLoadArgs> for WagonLoad {
    fn from(args: WagonLoadArgs) -> Self {
        Self {
            size: args.size,
            livery: args.livery,
            quantity: args.quantity,
        }
    }
}

/// Arguments for `create_formation_category`.
#[derive(Debug, Clone, serde::Deserialize, specta::Type, Validate)]
pub struct CreateFormationCategoryArgs {
    #[garde(length(chars, min = 1, max = 80))]
    pub name: String,
}

/// Arguments for `rename_formation_category`.
#[derive(Debug, Clone, serde::Deserialize, specta::Type, Validate)]
pub struct RenameFormationCategoryArgs {
    #[garde(length(chars, min = 1, max = 80))]
    pub name: String,
}
