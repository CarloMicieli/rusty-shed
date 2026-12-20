pub mod formation;
pub mod formation_category;
pub mod repository;
pub mod views;

pub use repository::{CreatePrototypeInput, TrainsRepository, TrainsUowExt};
pub use views::{
    AssignedVehicleView, FormationCategoryView, FormationElementView, PrototypeGroupView,
    PrototypeView, TrainFormationDetail, TrainFormationSummary, TrainFormationView,
};
