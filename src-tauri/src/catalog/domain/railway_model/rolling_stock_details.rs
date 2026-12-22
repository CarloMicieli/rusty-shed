use crate::catalog::domain::railway_model::{
    Control, DccInterface, LengthOverBuffers, ServiceLevel, TechnicalSpecifications,
};
use serde::{Deserialize, Serialize};

/// Characteristics of a rolling stock beyond the ones needed to identify it.
///
/// They are all optional. The ones that make no sense for the category of the
/// rolling stock, such as the service level of a locomotive, are ignored when
/// it is saved.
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
