use crate::catalog::domain::railway_company::RailwayCompanyId;
use crate::catalog::domain::railway_model::{
    Control, DccInterface, LengthOverBuffers, RollingStock, TechnicalSpecifications,
};
use crate::core::domain::Language;
#[cfg(test)]
use crate::core::domain::identifiers::Identifier;
use crate::prototypes::domain::classification::{RollingStockCategory, ServiceLevel};
use crate::prototypes::domain::livery::LiveryId;
use crate::prototypes::domain::prototype::{PrototypeId, comparable};
use serde::{Deserialize, Serialize};

/// The data of a new rolling stock, the same wherever it is created from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct RollingStockInput {
    pub prototype: PrototypeSelection,
    pub livery: Option<LiverySelection>,
    /// The type, such as `ELECTRIC_LOCOMOTIVE`, when it differs from the prototype.
    pub rolling_stock_type: Option<String>,
    /// The service level, when it differs from the prototype.
    pub service_level: Option<ServiceLevel>,
    /// The nickname of this very vehicle, when it has one.
    pub friendly_name: Option<String>,
    pub road_number: Option<String>,
    pub depot: Option<String>,
    #[serde(default)]
    pub is_dummy: bool,
    pub control: Option<Control>,
    pub dcc_interface: Option<DccInterface>,
    pub length_over_buffers: Option<LengthOverBuffers>,
    pub technical_specifications: Option<TechnicalSpecifications>,
}

/// The prototype of a new rolling stock.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum PrototypeSelection {
    Existing {
        id: PrototypeId,
    },
    /// Known by its description only: the matching prototype is linked, or else created.
    Described(PrototypeDescription),
}

/// What is known of a prototype that was not picked from the existing ones.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct PrototypeDescription {
    pub railway_company_id: RailwayCompanyId,
    pub category: RollingStockCategory,
    pub series_code: String,
    /// The sub-series, such as "1a serie".
    pub series: Option<String>,
    pub language: Language,
}

/// The livery of a new rolling stock.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum LiverySelection {
    Existing {
        id: LiveryId,
    },
    /// Known by name only: the livery with that name is linked, or else created.
    Described {
        name: String,
        language: Language,
    },
}

impl PrototypeDescription {
    /// Whether the prototype of the rolling stock has the described company and class.
    pub fn describes(&self, rolling_stock: &RollingStock) -> bool {
        rolling_stock.prototype.railway_company_id == self.railway_company_id
            && comparable(&rolling_stock.prototype.series_code) == comparable(&self.series_code)
    }
}

#[cfg(test)]
impl RollingStockInput {
    /// A rolling stock of the FS known by its description only.
    pub fn for_test(category: RollingStockCategory, series_code: &str) -> Self {
        Self {
            prototype: PrototypeSelection::Described(PrototypeDescription {
                railway_company_id: RailwayCompanyId::from_string_unchecked(
                    "trn:railway-company:fs".to_string(),
                ),
                category,
                series_code: series_code.to_string(),
                series: None,
                language: Language::English,
            }),
            livery: None,
            rolling_stock_type: None,
            service_level: None,
            friendly_name: None,
            road_number: None,
            depot: None,
            is_dummy: false,
            control: None,
            dcc_interface: None,
            length_over_buffers: None,
            technical_specifications: None,
        }
    }
}
