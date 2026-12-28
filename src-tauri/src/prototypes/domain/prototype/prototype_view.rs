use crate::catalog::domain::railway_company::RailwayCompanyId;
use crate::core::domain::Language;
use crate::prototypes::domain::classification::{
    RollingStockCategory, RollingStockType, ServiceLevel,
};
use crate::prototypes::domain::prototype::{Prototype, PrototypeId, PrototypeTexts};
use serde::Serialize;

/// A prototype as shown in the pickers and in the management page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct PrototypeView {
    pub id: PrototypeId,
    pub railway_company_id: RailwayCompanyId,
    pub railway_company_name: String,
    pub category: RollingStockCategory,
    pub series_code: String,
    pub variant_code: Option<String>,
    /// The name of the family, the same for all of its series.
    pub family_code: Option<String>,
    /// The name of the sub-series in the language asked for, or else its code.
    pub series_label: Option<String>,
    /// The nickname in the language asked for.
    pub friendly_name: Option<String>,
    pub rolling_stock_type: Option<RollingStockType>,
    pub service_level: Option<ServiceLevel>,
    pub elements_count: Option<i64>,
    pub is_permanently_coupled: Option<bool>,
    pub is_motorized: bool,
    pub default_is_dummy: bool,
    pub is_custom: bool,
    /// The texts in every language, to edit them.
    pub texts: PrototypeTexts,
    /// Number of rolling stocks and formation elements that refer to it.
    pub usage_count: i64,
}

impl PrototypeView {
    pub fn new(
        prototype: Prototype,
        railway_company_name: String,
        usage_count: i64,
        language: Language,
    ) -> Self {
        let text = |text: Option<&str>| text.map(str::to_string);
        Self {
            series_label: text(prototype.texts.series_label.resolve(language))
                .or_else(|| prototype.variant_code.clone()),
            friendly_name: text(prototype.texts.friendly_name.resolve(language)),
            id: prototype.id,
            railway_company_id: prototype.railway_company_id,
            railway_company_name,
            category: prototype.category,
            series_code: prototype.series_code,
            variant_code: prototype.variant_code,
            family_code: prototype.family_code,
            rolling_stock_type: prototype.rolling_stock_type,
            service_level: prototype.service_level,
            elements_count: prototype.elements_count,
            is_permanently_coupled: prototype.is_permanently_coupled,
            is_motorized: prototype.is_motorized,
            default_is_dummy: prototype.default_is_dummy,
            is_custom: prototype.is_custom,
            texts: prototype.texts,
            usage_count,
        }
    }
}
