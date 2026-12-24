use crate::catalog::domain::railway_model::{
    Control, DccInterface, LengthOverBuffers, TechnicalSpecifications,
};
use crate::prototypes::domain::classification::ServiceLevel;
use serde::{Deserialize, Serialize};

/// The characteristics of a rolling stock, as the online catalogue describes them.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase", default)]
pub struct RollingStockDetails {
    pub friendly_name: Option<String>,
    pub livery: Option<String>,
    pub series: Option<String>,
    pub depot: Option<String>,
    pub service_level: Option<ServiceLevel>,
    pub is_dummy: bool,
    pub length_over_buffers: Option<LengthOverBuffers>,
    pub control: Option<Control>,
    pub dcc_interface: Option<DccInterface>,
    pub technical_specifications: Option<TechnicalSpecifications>,
}
