use crate::catalog::domain::manufacturer::ManufacturerId;
use crate::catalog::domain::railway_company::RailwayCompanyId;
use crate::catalog::domain::railway_model::{
    AvailabilityStatus, Category, Control, DccInterface, DeliveryDate, Epoch, LengthOverBuffers,
    PowerMethod, ProductCode, RailwayModelId, RollingStockId, TechnicalSpecifications, TotalLength,
};
use crate::catalog::domain::scale::Scale;
use crate::core::domain::{Language, metadata::Metadata};
use crate::prototypes::domain::classification::{
    RollingStockCategory, RollingStockType, ServiceLevel,
};
use crate::prototypes::domain::livery::LiveryId;
use crate::prototypes::domain::prototype::PrototypeId;
use serde::Serialize;

/// A UI-focused view of a railway model used by the frontend.
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct RailwayModelView {
    /// Unique identifier for the railway model.
    pub id: RailwayModelId,

    /// Manufacturer metadata (id and display name).
    pub manufacturer: RailwayModelManufacturer,

    /// Manufacturer-assigned product code.
    pub product_code: ProductCode,

    /// Human-readable description of the model (resolved text).
    pub description: String,

    /// The actual language code of the resolved description.
    /// May differ from the requested language when fallback to English applies.
    pub description_lang: Language,

    /// Optional longer details or notes about the model (resolved text).
    pub details: Option<String>,

    /// The actual language code of the resolved details, if details are present.
    pub details_lang: Option<Language>,

    /// Power method used by the model (e.g. DC, AC).
    pub power_method: PowerMethod,

    /// Scale of the model (e.g. H0, N).
    pub scale: Scale,

    /// Historical epoch the model represents.
    pub epoch: Epoch,

    /// Classification category for the model (locomotive, freight car, etc.).
    pub category: Category,

    /// Optional delivery or release date information.
    pub delivery_date: Option<DeliveryDate>,

    /// Optional availability status for the model.
    pub availability_status: Option<AvailabilityStatus>,

    /// The length of the whole set as stated by the maker, when it was recorded.
    pub total_length: Option<TotalLength>,

    /// Metadata for the resource (versioning and timestamps).
    pub metadata: Metadata,

    /// Rolling stock instances (UI views) associated with this model.
    pub rolling_stock: Vec<RollingStockView>,
}

impl PartialEq for RailwayModelView {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Eq for RailwayModelView {}

/// Lightweight manufacturer information used by the UI view layer.
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct RailwayModelManufacturer {
    /// The unique identifier of the manufacturer.
    pub manufacturer_id: ManufacturerId,

    /// The manufacturer display name (e.g. Bachmann, Märklin).
    pub display: String,
}

/// Lightweight railway/company info for `RollingStockView` UI shapes.
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct RollingStockRailway {
    /// The railway company's unique identifier.
    pub railway_company_id: RailwayCompanyId,

    /// The railway display name used in UIs.
    pub display: String,

    /// Optional ISO 3166-1 alpha-2 country code for the railway company.
    pub country_code: Option<String>,
}

/// A UI-focused view of a rolling stock, together with its prototype and livery.
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct RollingStockView {
    pub id: RollingStockId,
    pub category: RollingStockCategory,

    /// The company of the prototype (id + display).
    pub railway: RollingStockRailway,
    pub prototype_id: PrototypeId,

    /// The class of the prototype, e.g. `E.646`.
    pub series_code: String,
    /// The sub-series of the prototype, e.g. "First series".
    pub series: Option<String>,

    pub livery_id: Option<LiveryId>,
    /// The name of the livery.
    pub livery: Option<String>,

    /// The type, its own or that of the prototype.
    pub rolling_stock_type: Option<RollingStockType>,
    /// The service level, its own or that of the prototype.
    pub service_level: Option<ServiceLevel>,
    /// The nickname, its own or that of the prototype.
    pub friendly_name: Option<String>,
    /// The values above that do not come from the prototype.
    pub own_values: OwnValues,

    pub road_number: Option<String>,
    pub depot: Option<String>,
    pub length_over_buffer: Option<LengthOverBuffers>,
    pub technical_specifications: Option<TechnicalSpecifications>,
    pub dcc_interface: Option<DccInterface>,
    pub control: Option<Control>,
    pub is_dummy: bool,
}

/// The values of a rolling stock that differ from those of its prototype.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct OwnValues {
    pub rolling_stock_type: Option<RollingStockType>,
    pub service_level: Option<ServiceLevel>,
    pub friendly_name: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::domain::manufacturer::ManufacturerId;
    use crate::catalog::domain::railway_model::Category;
    use crate::catalog::domain::railway_model::Epoch;
    use crate::catalog::domain::railway_model::PowerMethod;
    use crate::catalog::domain::railway_model::ProductCode;
    use crate::catalog::domain::railway_model::RailwayModelId;
    use crate::catalog::domain::scale::Scale;
    use pretty_assertions::{assert_eq, assert_ne};

    fn sample_rm_id(s: &str) -> RailwayModelId {
        RailwayModelId::try_from(s).unwrap()
    }

    fn sample_manufacturer() -> RailwayModelManufacturer {
        RailwayModelManufacturer {
            manufacturer_id: ManufacturerId::try_from("trn:manufacturer:bachmann").unwrap(),
            display: "Bachmann".to_string(),
        }
    }

    #[test]
    fn it_should_treat_views_with_the_same_id_as_equal() {
        let id = sample_rm_id("trn:railway-model:mn-1:ACME-100");
        let a = RailwayModelView {
            id: id.clone(),
            manufacturer: sample_manufacturer(),
            product_code: ProductCode::try_from("PC-1").unwrap(),
            description: "desc".into(),
            description_lang: Language::English,
            details: None,
            details_lang: None,
            power_method: PowerMethod::DC,
            scale: Scale::H0,
            epoch: Epoch::from("IV"),
            category: Category::Locomotives,
            delivery_date: None,
            availability_status: None,
            total_length: None,
            metadata: Metadata::default(),
            rolling_stock: vec![],
        };
        let b = RailwayModelView {
            id: id.clone(),
            ..a.clone()
        };
        assert_eq!(a, b);
    }

    #[test]
    fn it_should_treat_views_with_different_ids_as_unequal() {
        let a = RailwayModelView {
            id: sample_rm_id("trn:railway-model:mn-1:ACME-101"),
            manufacturer: sample_manufacturer(),
            product_code: ProductCode::try_from("PC-1").unwrap(),
            description: "desc".into(),
            description_lang: Language::English,
            details: None,
            details_lang: None,
            power_method: PowerMethod::DC,
            scale: Scale::H0,
            epoch: Epoch::from("IV"),
            category: Category::Locomotives,
            delivery_date: None,
            availability_status: None,
            total_length: None,
            metadata: Metadata::default(),
            rolling_stock: vec![],
        };
        let mut b = a.clone();
        b.id = sample_rm_id("trn:railway-model:mn-2:ACME-102");
        assert_ne!(a, b);
    }
}
