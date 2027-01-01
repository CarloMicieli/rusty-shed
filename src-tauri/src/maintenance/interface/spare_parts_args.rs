use crate::catalog::domain::manufacturer::ManufacturerId;
use crate::collecting::domain::OwnedRollingStockId;
use crate::core::domain::monetary_amount::MonetaryAmount;
use crate::core::domain::validation::{MAX_COUNT, validate_not_future_date};
use crate::maintenance::application::add_maintenance_event::ServiceInput;
use crate::maintenance::application::log_maintenance::{LogMaintenanceInput, UsedSparePartInput};
use crate::maintenance::domain::{
    MaintenanceType, SparePartType, SpareProductDetails, SpareProductId, SparePurchaseDetails,
    SparePurchaseId,
};
use crate::sellers::domain::seller_id::SellerId;
use chrono::NaiveDate;
use garde::Validate;
use serde::Deserialize;

/// Command argument with the attributes of a spare product.
#[derive(Debug, Clone, Deserialize, specta::Type, Validate)]
#[serde(rename_all = "camelCase")]
pub struct SpareProductArgs {
    #[garde(length(chars, min = 1, max = 200))]
    pub name: String,
    #[garde(skip)]
    pub manufacturer_id: ManufacturerId,
    /// The code that the manufacturer sells it with.
    #[garde(length(chars, max = 20))]
    pub product_code: Option<String>,
    #[garde(length(max = 2000))]
    pub description: Option<String>,
    #[garde(skip)]
    pub part_type: SparePartType,
    /// Pieces in one package.
    #[garde(range(min = 1, max = MAX_COUNT))]
    pub package_size: u32,
}

/// Command argument to change a spare product.
#[derive(Debug, Clone, Deserialize, specta::Type, Validate)]
#[serde(rename_all = "camelCase")]
pub struct UpdateSpareProductArgs {
    #[garde(skip)]
    pub id: SpareProductId,
    #[garde(dive)]
    pub product: SpareProductArgs,
}

/// Command argument with the content of a purchase.
#[derive(Debug, Clone, Deserialize, specta::Type, Validate)]
#[serde(rename_all = "camelCase")]
pub struct SparePurchaseArgs {
    #[garde(skip)]
    pub seller_id: Option<SellerId>,
    /// Number of packages.
    #[garde(range(min = 1, max = MAX_COUNT))]
    pub quantity: u32,
    /// Price of one package.
    #[garde(dive)]
    pub unit_price: MonetaryAmount,
    #[garde(custom(validate_not_future_date))]
    pub purchase_date: NaiveDate,
}

/// Command argument to register a purchase.
#[derive(Debug, Clone, Deserialize, specta::Type, Validate)]
#[serde(rename_all = "camelCase")]
pub struct NewSparePurchaseArgs {
    #[garde(skip)]
    pub spare_product_id: SpareProductId,
    #[garde(dive)]
    pub purchase: SparePurchaseArgs,
}

/// Command argument to correct a purchase.
#[derive(Debug, Clone, Deserialize, specta::Type, Validate)]
#[serde(rename_all = "camelCase")]
pub struct UpdateSparePurchaseArgs {
    #[garde(skip)]
    pub spare_product_id: SpareProductId,
    #[garde(skip)]
    pub purchase_id: SparePurchaseId,
    #[garde(dive)]
    pub purchase: SparePurchaseArgs,
}

/// Command argument to delete a purchase.
#[derive(Debug, Clone, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct DeleteSparePurchaseArgs {
    pub spare_product_id: SpareProductId,
    pub purchase_id: SparePurchaseId,
}

/// Command argument with the spare parts used by a service.
#[derive(Debug, Clone, Deserialize, specta::Type, Validate)]
#[serde(rename_all = "camelCase")]
pub struct UsedSparePartArgs {
    #[garde(skip)]
    pub spare_product_id: SpareProductId,
    /// Number of pieces.
    #[garde(range(min = 1, max = MAX_COUNT))]
    pub quantity: u32,
}

/// Command argument to log a service of a vehicle.
#[derive(Debug, Clone, Deserialize, specta::Type, Validate)]
#[serde(rename_all = "camelCase")]
pub struct LogMaintenanceArgs {
    #[garde(skip)]
    pub owned_rolling_stock_id: OwnedRollingStockId,
    #[garde(custom(validate_not_future_date))]
    pub date_performed: NaiveDate,
    #[garde(skip)]
    pub maintenance_type: Option<MaintenanceType>,
    #[garde(length(max = 2000))]
    pub notes: Option<String>,
    /// When the next service is due.
    #[garde(skip)]
    pub next_maintenance_date: Option<NaiveDate>,
    #[garde(dive)]
    pub spare_part: Option<UsedSparePartArgs>,
}

impl From<SpareProductArgs> for SpareProductDetails {
    fn from(args: SpareProductArgs) -> Self {
        Self {
            name: args.name,
            manufacturer_id: args.manufacturer_id,
            product_code: args.product_code,
            description: args.description,
            part_type: args.part_type,
            package_size: args.package_size,
        }
    }
}

impl From<SparePurchaseArgs> for SparePurchaseDetails {
    fn from(args: SparePurchaseArgs) -> Self {
        Self {
            seller_id: args.seller_id,
            quantity: args.quantity,
            unit_price: args.unit_price,
            purchase_date: args.purchase_date,
        }
    }
}

impl From<LogMaintenanceArgs> for LogMaintenanceInput {
    fn from(args: LogMaintenanceArgs) -> Self {
        Self {
            owned_rolling_stock_id: args.owned_rolling_stock_id,
            service: ServiceInput {
                date_performed: args.date_performed,
                maintenance_type: args.maintenance_type,
                notes: args.notes,
                next_maintenance_date: args.next_maintenance_date,
            },
            spare_part: args.spare_part.map(|used| UsedSparePartInput {
                spare_product_id: used.spare_product_id,
                quantity: used.quantity,
            }),
        }
    }
}
