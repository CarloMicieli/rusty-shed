use crate::core::domain::domain_error::{DomainError, RefusalReason};
use crate::prototypes::domain::classification::{
    RollingStockCategory, RollingStockType, ServiceLevel,
};
use crate::prototypes::domain::livery::LiveryId;
use crate::prototypes::domain::prototype::PrototypeView;
use crate::train_formations::domain::formation::formation_source::FormationSource;
use crate::train_formations::domain::formation::matching::{MatchRule, VehicleMatch};
use crate::train_formations::domain::formation::place_details::Evidence;
use crate::train_formations::domain::formation::train_route::TrainRoute;
use crate::train_formations::domain::formation::wagon_load::{LoadsTooLong, WagonLoad};

/// Post-write response for `create_train_formation` and `update_train_formation`.
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
pub struct TrainFormationView {
    pub id: String,
    pub name: String,
    pub category: Option<FormationCategoryView>,
    pub start_year: Option<i32>,
    pub end_year: Option<i32>,
    pub epoch: Option<String>,
    pub notes: Option<String>,
    pub route: TrainRoute,
    pub element_count: i64,
    pub has_traction: bool,
}

/// Summary card for the formation list page.
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
pub struct TrainFormationSummary {
    pub id: String,
    pub name: String,
    pub category: Option<FormationCategoryView>,
    pub start_year: Option<i32>,
    pub end_year: Option<i32>,
    pub epoch: Option<String>,
    pub route: TrainRoute,
    pub element_count: i64,
    /// Whether the formation has at least one effective traction slot.
    pub has_traction: bool,
    /// Elements assigned to a vehicle the user has at home.
    pub owned_count: i64,
    /// The other elements.
    pub planned_count: i64,
}

/// Full detail for the formation builder screen.
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
pub struct TrainFormationDetail {
    pub id: String,
    pub name: String,
    pub category: Option<FormationCategoryView>,
    pub start_year: Option<i32>,
    pub end_year: Option<i32>,
    pub epoch: Option<String>,
    pub notes: Option<String>,
    pub route: TrainRoute,
    /// Where the user knows the train from.
    pub sources: Vec<FormationSource>,
    /// Ordered composition slots.
    pub elements: Vec<FormationElementView>,
    /// Whether the formation has at least one effective traction slot.
    pub has_traction: bool,
}

/// An individual element slot in a formation.
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
pub struct FormationElementView {
    pub id: String,
    pub position_order: i32,
    pub prototype: PrototypeView,
    pub owned_rolling_stock_id: Option<String>,
    /// Snapshotted series code retained even after owned model deletion.
    pub snapshot_series_code: Option<String>,
    /// Snapshotted company name retained even after owned model deletion.
    pub snapshot_company_name: Option<String>,
    /// The article that the assigned vehicle belongs to, also once the user no longer has it.
    pub assigned_model: Option<AssignedModelView>,
    /// The assigned vehicle, as long as the user still has it at home.
    pub assigned_vehicle: Option<AssignedVehicleView>,
    /// `true` when a vehicle was assigned but the user no longer has it.
    pub stock_not_found: bool,
    pub traction_override: i32,
    /// Which vehicles are the right ones for this slot.
    pub match_rule: MatchRule,
    /// What else is known of the vehicle of the real train.
    pub details: PlaceDetailsView,
    /// The containers on the wagon.
    pub loads: Vec<WagonLoad>,
    /// Set when the loads are longer than the assigned wagon, as far as its length is known.
    pub loads_too_long: Option<LoadsTooLong>,
    /// Derived: whether this slot counts as a traction source.
    pub is_traction_slot: bool,
}

/// What the real train had at a slot, besides the prototype.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, specta::Type)]
pub struct PlaceDetailsView {
    /// The class, when it isn't the one of the prototype.
    pub service_level: Option<ServiceLevel>,
    pub livery_id: Option<LiveryId>,
    /// The name of the livery.
    pub livery: Option<String>,
    pub road_number: Option<String>,
    pub note: Option<String>,
    pub evidence: Option<Evidence>,
}

/// The article to look for on the shelf, or that was there.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, specta::Type)]
pub struct AssignedModelView {
    pub manufacturer: String,
    pub product_code: String,
}

/// The owned vehicle that takes a slot of a formation.
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
pub struct AssignedVehicleView {
    /// The collection item the vehicle belongs to.
    pub collection_item_id: String,
    /// The railway model identifier, used for image lookup.
    pub railway_model_id: String,
    pub series_code: Option<String>,
    pub road_number: Option<String>,
    pub livery_id: Option<LiveryId>,
    /// The name of the livery.
    pub livery: Option<String>,
    /// The epoch of the article.
    pub epoch: Option<String>,
    pub facts: VehicleFactsView,
    /// How well it fits the slot.
    pub comparison: VehicleMatch,
}

/// What a vehicle is, to tell how it differs from the one that a slot asks for.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, specta::Type)]
pub struct VehicleFactsView {
    pub category: RollingStockCategory,
    pub railway_company_name: String,
    pub series_code: String,
    pub series_label: Option<String>,
    pub rolling_stock_type: Option<RollingStockType>,
    pub service_level: Option<ServiceLevel>,
    pub livery: Option<String>,
    pub road_number: Option<String>,
}

/// An owned vehicle that a slot could have.
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
pub struct FormationCandidateView {
    pub owned_rolling_stock_id: String,
    pub facts: VehicleFactsView,
    pub comparison: VehicleMatch,
}

/// One use of an owned vehicle: a vehicle has a row for each formation it is in.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, specta::Type)]
pub struct FormationUsageView {
    pub owned_rolling_stock_id: String,
    pub formation_id: String,
    pub formation_name: String,
}

/// A formation category (seeded or custom).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
pub struct FormationCategoryView {
    pub id: String,
    pub name: String,
    pub is_custom: bool,
}

impl FormationCategoryView {
    /// Refuses to change a category that comes with the application.
    pub fn ensure_custom(&self) -> Result<(), DomainError> {
        if self.is_custom {
            return Ok(());
        }
        Err(DomainError::business_rule(
            RefusalReason::Protected,
            "The category comes with the application",
        ))
    }
}
