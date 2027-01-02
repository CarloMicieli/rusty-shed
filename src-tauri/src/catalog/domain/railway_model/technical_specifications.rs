use serde::{Deserialize, Serialize};

pub use crate::catalog::domain::railway_model::body_shell_type::BodyShellType;
pub use crate::catalog::domain::railway_model::chassis_type::ChassisType;
pub use crate::catalog::domain::railway_model::coupling::Coupling;
pub use crate::catalog::domain::railway_model::feature_flag::FeatureFlag;
pub use crate::catalog::domain::railway_model::radius::Radius;

/// The technical specification data for a rolling stock model
#[derive(Debug, Eq, PartialEq, Clone, Default, Serialize, Deserialize, specta::Type)]
pub struct TechnicalSpecifications {
    /// the minimum drivable radius
    pub minimum_radius: Option<Radius>,
    /// the coupling
    pub coupling: Option<Coupling>,
    /// has a flywheel fitted
    pub flywheel_fitted: Option<FeatureFlag>,
    /// body shell type
    pub body_shell: Option<BodyShellType>,
    /// chassis type
    pub chassis: Option<ChassisType>,
    /// has interior lighting
    pub interior_lights: Option<FeatureFlag>,
    /// has lights
    pub lights: Option<FeatureFlag>,
    /// has sprung buffers
    pub sprung_buffers: Option<FeatureFlag>,
}
