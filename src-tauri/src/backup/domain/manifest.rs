use super::RecordCounts;
use crate::core::domain::{Language, LocalizedText};
use crate::publications::domain::{Ownership, PublicationPeriod, PublicationStatus};
use serde::{Deserialize, Serialize};
use specta::Type;

/// The version of the archives that this version of the app writes and reads.
pub const MANIFEST_VERSION: &str = "2.0";

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ManifestDto {
    #[serde(rename = "$schema", default, skip_serializing_if = "Option::is_none")]
    pub schema: Option<String>,
    pub version: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exported_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    pub data: DataContainerDto,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type, Default)]
#[serde(rename_all = "camelCase")]
pub struct DataContainerDto {
    #[serde(default)]
    pub manufacturers: Vec<ManufacturerRecord>,
    #[serde(rename = "railwayCompanies", default)]
    pub railway_companies: Vec<RailwayCompanyRecord>,
    #[serde(rename = "railwayModels", default)]
    pub railway_models: Vec<RailwayModelRecord>,
    #[serde(rename = "collectionItems", default)]
    pub collection_items: Vec<CollectionItemRecord>,
    #[serde(rename = "ownedRollingStocks", default)]
    pub owned_rolling_stocks: Vec<OwnedRollingStockRecord>,
    #[serde(default)]
    pub sellers: Vec<SellerRecord>,
    #[serde(rename = "maintenanceCards", default)]
    pub maintenance_cards: Vec<MaintenanceCardRecord>,
    #[serde(rename = "trackProducts", default)]
    pub track_products: Vec<TrackProductRecord>,
    #[serde(rename = "trackInventories", default)]
    pub track_inventories: Vec<TrackInventoryRecord>,
    #[serde(rename = "sceneryProducts", default)]
    pub scenery_products: Vec<SceneryProductRecord>,
    #[serde(rename = "sceneryInventories", default)]
    pub scenery_inventories: Vec<SceneryInventoryRecord>,
    #[serde(rename = "spareProducts", default)]
    pub spare_products: Vec<SpareProductRecord>,
    #[serde(rename = "magazineSeries", default)]
    pub magazine_series: Vec<MagazineSeriesRecord>,
    #[serde(default)]
    pub publications: Vec<PublicationRecord>,
    #[serde(default)]
    pub prototypes: Vec<PrototypeRecord>,
    #[serde(default)]
    pub liveries: Vec<LiveryRecord>,
    #[serde(rename = "formationCategories", default)]
    pub formation_categories: Vec<FormationCategoryRecord>,
    #[serde(rename = "trainFormations", default)]
    pub train_formations: Vec<TrainFormationRecord>,
    #[serde(default)]
    pub wishlists: Vec<WishlistRecord>,
    #[serde(default)]
    pub decoders: Vec<DecoderRecord>,
    #[serde(rename = "decoderPurchases", default)]
    pub decoder_purchases: Vec<DecoderPurchaseRecord>,
    #[serde(rename = "digitalRollingStocks", default)]
    pub digital_rolling_stocks: Vec<DigitalRollingStockRecord>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub budget: Option<BudgetRecord>,
    #[serde(default)]
    pub extra_budgets: Vec<ExtraBudgetRecord>,
}

impl DataContainerDto {
    /// How many records of each type there are.
    pub fn record_counts(&self) -> RecordCounts {
        RecordCounts {
            manufacturers: self.manufacturers.len() as u32,
            railway_companies: self.railway_companies.len() as u32,
            railway_models: self.railway_models.len() as u32,
            collection_items: self.collection_items.len() as u32,
            owned_rolling_stocks: self.owned_rolling_stocks.len() as u32,
            sellers: self.sellers.len() as u32,
            maintenance_cards: self.maintenance_cards.len() as u32,
            track_products: self.track_products.len() as u32,
            track_inventories: self.track_inventories.len() as u32,
            scenery_products: self.scenery_products.len() as u32,
            scenery_inventories: self.scenery_inventories.len() as u32,
            inventory_items: (self
                .track_inventories
                .iter()
                .map(|inventory| inventory.items.len())
                .sum::<usize>()
                + self
                    .scenery_inventories
                    .iter()
                    .map(|inventory| inventory.stocked_items().count())
                    .sum::<usize>()) as u32,
            inventory_purchases: (self
                .track_inventories
                .iter()
                .map(|inventory| inventory.purchases.len())
                .sum::<usize>()
                + self
                    .scenery_inventories
                    .iter()
                    .map(|inventory| inventory.purchases.len())
                    .sum::<usize>()) as u32,
            spare_products: self.spare_products.len() as u32,
            publications: self.publications.len() as u32,
            prototypes: self.prototypes.len() as u32,
            liveries: self.liveries.len() as u32,
            formation_categories: self.formation_categories.len() as u32,
            train_formations: self.train_formations.len() as u32,
            wishlists: self.wishlists.len() as u32,
            wishlist_items: self.wishlists.iter().map(|w| w.items.len() as u32).sum(),
            decoders: self.decoders.len() as u32,
            decoder_purchases: self.decoder_purchases.len() as u32,
            digital_rolling_stocks: self.digital_rolling_stocks.len() as u32,
            budget: self.budget.iter().count() as u32,
            extra_budgets: self.extra_budgets.len() as u32,
        }
    }
}

/// The spending limit, without the amounts added to it.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct BudgetRecord {
    /// `YEARLY` or `MONTHLY`
    pub mode: String,
    pub base_amount: MoneyRecord,
    /// When the annual reset was last performed
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_reset_year: Option<i32>,
    /// The budgets the years had. Archives of older versions don't have them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub years: Vec<BudgetYearRecord>,
}

/// The spending limit from one year on, until the next one.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct BudgetYearRecord {
    pub first_year: i32,
    /// `YEARLY` or `MONTHLY`
    pub mode: String,
    pub base_amount: MoneyRecord,
}

/// An amount added to the budget of a month.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ExtraBudgetRecord {
    pub id: String,
    pub year: i32,
    pub month: u32,
    pub amount: MoneyRecord,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type, Default)]
#[serde(rename_all = "camelCase")]
pub struct ManufacturerRecord {
    pub id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub registered_company_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub website_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub street_address: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extended_address: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state_region: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub postal_code: Option<String>,
    /// Only there when it is true
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_favourite: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RailwayCompanyRecord {
    pub id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub operating_since: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub operating_until: Option<String>,
    /// Only there when it is true
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_favourite: Option<bool>,
    /// Only there when it is true
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_custom: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type, Default)]
#[serde(rename_all = "camelCase")]
pub struct RailwayModelRecord {
    pub id: String,
    pub manufacturer_id: String,
    pub product_code: String,
    /// Only in the languages it was written in, possibly none
    #[serde(default)]
    pub description: LocalizedTextRecord,
    pub scale: String,
    pub epoch: String,
    pub category: String,
    pub power_method: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub details: Option<LocalizedTextRecord>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delivery_date: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub availability_status: Option<String>,
    /// Length of the whole set, for models with several rolling stocks
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_length_millimeters: Option<f64>,
    /// The name of a file in `images/`: the one the user chose to stand for the model.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    /// The names of all its files in `images/`, in order
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub images: Vec<String>,
    #[serde(default)]
    pub rolling_stocks: Vec<RollingStockRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type, Default)]
#[serde(rename_all = "camelCase")]
pub struct LocalizedTextRecord {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub en: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub it: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub de: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fr: Option<String>,
}

impl From<LocalizedText> for LocalizedTextRecord {
    fn from(LocalizedText { en, it, de, fr }: LocalizedText) -> Self {
        Self { en, it, de, fr }
    }
}

impl LocalizedTextRecord {
    /// The languages an archive can hold texts in.
    pub const LANGUAGES: [Language; 4] = [
        Language::English,
        Language::Italian,
        Language::German,
        Language::French,
    ];

    /// Returns the text in the given language, unless it is blank.
    pub fn get(&self, language: Language) -> Option<&str> {
        let text = match language {
            Language::English => self.en.as_deref(),
            Language::Italian => self.it.as_deref(),
            Language::German => self.de.as_deref(),
            Language::French => self.fr.as_deref(),
        };
        text.filter(|text| !text.trim().is_empty())
    }

    /// The first text there is, for when the language does not matter.
    pub fn any(&self) -> Option<&str> {
        Self::LANGUAGES
            .into_iter()
            .find_map(|language| self.get(language))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Type, Default)]
#[serde(rename_all = "camelCase")]
pub struct RollingStockRecord {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    pub prototype_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub livery_id: Option<String>,
    /// The type, only when it differs from the prototype
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub type_override: Option<String>,
    /// The service level, only when it differs from the prototype
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub service_level_override: Option<String>,
    /// The nickname of this very vehicle
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub friendly_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub road_number: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub depot: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_dummy: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub length_inches: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub length_millimeters: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub technical_minimum_radius_mm: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub technical_coupling_socket: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub technical_coupling_close_couplers: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub technical_coupling_digital_shunting: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub technical_flywheel_fitted: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub technical_body_shell: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub technical_chassis: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub technical_interior_lights: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub technical_lights: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub technical_sprung_buffers: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dcc_interface: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub control: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct CollectionItemRecord {
    pub id: String,
    pub railway_model_id: String,
    pub added_date: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub removed_date: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub purchase_condition: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model_condition: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub box_condition: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub purchase: Option<PurchaseRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PurchaseRecord {
    pub r#type: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub purchase_date: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price: Option<MoneyRecord>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seller_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sale_date: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sale_price: Option<MoneyRecord>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deposit_amount: Option<MoneyRecord>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_delivery: Option<String>,
    /// The total price agreed for a pre-order
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preorder_total: Option<MoneyRecord>,
    /// Who bought the item, among the sellers
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub buyer_id: Option<String>,
    /// Its value in the currency of the user, when it was paid in another one
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub conversion: Option<PurchaseConversionRecord>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct MoneyRecord {
    pub amount: u64,
    pub currency: String,
}

/// What a whole purchase is worth in the currency of the user.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PurchaseConversionRecord {
    pub value: MoneyRecord,
    /// What one unit of the currency paid was worth, as a decimal number
    pub rate: String,
    /// The day of the rate, which can come before the purchase
    pub rate_date: String,
    pub provider: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SellerRecord {
    pub id: String,
    pub name: String,
    pub seller_type: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub website_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<AddressRecord>,
    /// False when the user removed it from the favourites, missing when nobody decided yet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_favourite: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AddressRecord {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub street: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub postal_code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
}

/// A bridge record linking a physical collection item to a catalogue rolling stock,
/// with optional digital/coupler customisation fields.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct OwnedRollingStockRecord {
    pub id: String,
    pub collection_item_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rolling_stock_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dcc_address: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub installed_decoder_id: Option<String>,
    /// Whether the decoder was taken from the stock
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub decoder_from_stock: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current_coupler_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct MaintenanceCardRecord {
    pub id: String,
    pub collection_item_id: String,
    /// The `owned_rolling_stock_id` exported from the source DB.
    /// Present in archives produced by this version; absent in older archives.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owned_rolling_stock_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_maintenance_date: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_maintenance_date: Option<String>,
    #[serde(default)]
    pub events: Vec<MaintenanceEventRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct MaintenanceEventRecord {
    pub id: String,
    pub date: String,
    pub r#type: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost: Option<MoneyRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct TrackProductRecord {
    pub track_id: String,
    pub manufacturer_id: String,
    pub product_code: String,
    /// Only in the languages it was written in, possibly none
    #[serde(default)]
    pub description: LocalizedTextRecord,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub details: Option<LocalizedTextRecord>,
    /// Missing for pieces the app has no type for, such as crossings.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub track_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub track_code: Option<String>,
    pub with_roadbed: bool,
    /// In millimeters, like the radius
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub length: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub radius: Option<f64>,
    /// The code of a scale, such as `H0`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scale: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub power_method: Option<String>,
    /// The name of a file in `images/`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct TrackInventoryRecord {
    pub id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default)]
    pub items: Vec<TrackInventoryItemRecord>,
    #[serde(default)]
    pub purchases: Vec<TrackPurchaseRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct TrackInventoryItemRecord {
    pub track_id: String,
    pub quantity: i64,
    #[serde(default)]
    pub required: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct TrackPurchaseRecord {
    pub id: String,
    pub track_id: String,
    pub quantity: i64,
    pub price: MoneyRecord,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seller_id: Option<String>,
    pub purchase_date: String,
    /// Its value in the currency of the user, when it was paid in another one
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub conversion: Option<PurchaseConversionRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SceneryProductRecord {
    pub id: String,
    pub manufacturer_id: String,
    pub product_code: String,
    /// Only in the languages it was written in, possibly none
    #[serde(default)]
    pub description: LocalizedTextRecord,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub details: Option<LocalizedTextRecord>,
    /// The code of a category.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    /// The code of a scale, or `NEUTRAL`.
    pub scale: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub length_mm: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width_mm: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height_mm: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delivery_date: Option<String>,
    /// The name of a file in `images/`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SceneryInventoryRecord {
    pub id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default)]
    pub items: Vec<SceneryInventoryItemRecord>,
    #[serde(default)]
    pub purchases: Vec<SceneryPurchaseRecord>,
}

impl SceneryInventoryRecord {
    /// The items to import: here a product without stock is not in the inventory.
    pub fn stocked_items(&self) -> impl Iterator<Item = &SceneryInventoryItemRecord> {
        self.items.iter().filter(|item| item.quantity > 0)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SceneryInventoryItemRecord {
    pub scenery_id: String,
    pub quantity: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SceneryPurchaseRecord {
    pub id: String,
    pub scenery_id: String,
    pub quantity: i64,
    pub price: MoneyRecord,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seller_id: Option<String>,
    pub purchase_date: String,
    /// Its value in the currency of the user, when it was paid in another one
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub conversion: Option<PurchaseConversionRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SpareProductRecord {
    pub id: String,
    pub name: String,
    pub manufacturer_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub product_code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub part_type: String,
    /// Pieces in one package
    pub package_size: i64,
    #[serde(default)]
    pub purchases: Vec<SparePurchaseRecord>,
    #[serde(default)]
    pub consumptions: Vec<SpareConsumptionRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SparePurchaseRecord {
    pub id: String,
    /// Number of packages
    pub quantity: i64,
    /// Pieces in one package when it was bought
    pub package_size: i64,
    /// Price of one package
    pub unit_price: MoneyRecord,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seller_id: Option<String>,
    pub purchase_date: String,
    /// Its value in the currency of the user, when it was paid in another one
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub conversion: Option<PurchaseConversionRecord>,
}

/// Pieces used by a service.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SpareConsumptionRecord {
    pub id: String,
    /// Number of pieces
    pub quantity: i64,
    pub date: String,
    /// Missing when the service is no longer there
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub maintenance_event_id: Option<String>,
}

/// A magazine; its issues are among the publications.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct MagazineSeriesRecord {
    pub id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub publisher: Option<String>,
}

/// Either a book or a magazine issue.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PublicationRecord {
    pub id: String,
    /// ISO 639-1 code.
    pub language: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pages: Option<u32>,
    /// The list price printed on it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cover_price: Option<MoneyRecord>,
    /// Missing when there is no description in any language.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<LocalizedTextRecord>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub book: Option<BookRecord>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub issue: Option<MagazineIssueRecord>,
    /// Missing when the publication is neither owned nor wanted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ownership: Option<OwnershipRecord>,
    /// Only for owned publications.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub purchase: Option<PublicationPurchaseRecord>,
    /// The name of a file in `images/`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PublicationPurchaseRecord {
    pub price: MoneyRecord,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seller_id: Option<String>,
    pub purchase_date: chrono::NaiveDate,
    /// Its value in the currency of the user, when it was paid in another one
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub conversion: Option<PurchaseConversionRecord>,
}

/// Like [`Ownership`], but without the empty fields, which the schema refuses.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct OwnershipRecord {
    pub status: PublicationStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub acquired_at: Option<chrono::NaiveDate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
}

impl From<Ownership> for OwnershipRecord {
    fn from(ownership: Ownership) -> Self {
        Self {
            status: ownership.status,
            acquired_at: ownership.acquired_at,
            notes: ownership.notes,
        }
    }
}

impl From<OwnershipRecord> for Ownership {
    fn from(record: OwnershipRecord) -> Self {
        Self {
            status: record.status,
            acquired_at: record.acquired_at,
            notes: record.notes,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct BookRecord {
    pub title: String,
    pub authors: Vec<String>,
    pub publisher: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub isbn: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edition: Option<String>,
    /// The year it came out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub publication_year: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct MagazineIssueRecord {
    pub series_id: String,
    pub number: String,
    pub period: PublicationPeriod,
}

/// The livery of a railway company.
#[derive(Debug, Clone, Serialize, Deserialize, Type, Default)]
#[serde(rename_all = "camelCase")]
pub struct LiveryRecord {
    pub id: String,
    pub railway_company_id: String,
    /// What tells the liveries of a company apart, whatever the language
    pub code: String,
    pub name: LocalizedTextRecord,
    pub is_custom: bool,
}

/// A real vehicle, or class of vehicles, that the rolling stocks are models of.
#[derive(Debug, Clone, Serialize, Deserialize, Type, Default)]
#[serde(rename_all = "camelCase")]
pub struct PrototypeRecord {
    pub id: String,
    pub railway_company_id: String,
    pub series_code: String,
    /// The sub-series, whatever the language
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variant_code: Option<String>,
    /// The family, the same for all of its series
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub family_code: Option<String>,
    /// The name of the sub-series
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub series_label: Option<LocalizedTextRecord>,
    /// The nickname
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub friendly_name: Option<LocalizedTextRecord>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<LocalizedTextRecord>,
    /// Specification discriminator: `LOCOMOTIVE` | `PASSENGER_CAR` | `FREIGHT_CAR` |
    /// `RAILCAR` | `ELECTRIC_MULTIPLE_UNIT`
    pub specification_type: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub locomotive_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub service_level: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub passenger_car_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub freight_car_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub railcar_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub electric_multiple_unit_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub elements_count: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_permanently_coupled: Option<bool>,
    pub is_motorized: bool,
    #[serde(default)]
    pub default_is_dummy: bool,
    pub is_custom: bool,
}

/// A user-defined or built-in train formation category.
#[derive(Debug, Clone, Serialize, Deserialize, Type, Default)]
#[serde(rename_all = "camelCase")]
pub struct FormationCategoryRecord {
    pub id: String,
    pub name: String,
    pub is_custom: bool,
}

/// A named train formation with an ordered list of elements.
#[derive(Debug, Clone, Serialize, Deserialize, Type, Default)]
#[serde(rename_all = "camelCase")]
pub struct TrainFormationRecord {
    pub id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_year: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_year: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub epoch: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    /// Where the real train ran, and under which number
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub destination: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub train_number: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sources: Vec<FormationSourceRecord>,
    #[serde(default)]
    pub elements: Vec<FormationElementRecord>,
}

/// Where the user knows a train from.
#[derive(Debug, Clone, Serialize, Deserialize, Type, Default)]
#[serde(rename_all = "camelCase")]
pub struct FormationSourceRecord {
    pub id: String,
    pub title: String,
    /// The address of a page on the web
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// A single slot in a train formation's composition.
///
/// `owned_rolling_stock_id` refers to `owned_rolling_stocks.id` and is restored during import.
/// It is missing when none of the user's own models is assigned to the slot.
#[derive(Debug, Clone, Serialize, Deserialize, Type, Default)]
#[serde(rename_all = "camelCase")]
pub struct FormationElementRecord {
    pub id: String,
    pub prototype_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owned_rolling_stock_id: Option<String>,
    /// Kept after the assigned model is deleted, to tell the slot from one never assigned
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub snapshot_series_code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub snapshot_company_name: Option<String>,
    pub position_order: i64,
    /// 1 = traction required, -1 = traction excluded, 0 = default
    pub traction_override: i64,
    /// `FAMILY` when any vehicle of the family is right; only the prototype is when missing
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub match_rule: Option<String>,
    /// The class of the real vehicle, when it isn't the one of the prototype
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub service_level: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub livery_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub road_number: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// `DOCUMENTED` or `ASSUMED`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evidence: Option<String>,
    /// The containers on the wagon
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub loads: Vec<WagonLoadRecord>,
}

/// Containers of the same kind on a wagon of a train formation.
#[derive(Debug, Clone, Serialize, Deserialize, Type, Default)]
#[serde(rename_all = "camelCase")]
pub struct WagonLoadRecord {
    /// `FEET20`, `FEET30`, `FEET40` or `FEET45`
    pub size: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub livery: Option<String>,
    pub quantity: i64,
}

/// A user wishlist with its items.
#[derive(Debug, Clone, Serialize, Deserialize, Type, Default)]
#[serde(rename_all = "camelCase")]
pub struct WishlistRecord {
    pub id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    pub is_default: bool,
    #[serde(default)]
    pub items: Vec<WishlistItemRecord>,
}

/// A decoder master record (hardware DCC decoder or similar).
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct DecoderRecord {
    pub id: String,
    pub manufacturer_id: String,
    pub product_code: String,
    pub decoder_type: String,
    pub protocol: String,
    pub decoder_interface: String,
}

/// A purchase of one or more decoders of the same type.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct DecoderPurchaseRecord {
    pub id: String,
    pub decoder_id: String,
    pub quantity: i64,
    /// Amount paid for each unit
    pub unit_price: MoneyRecord,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seller_id: Option<String>,
    pub purchase_date: String,
    /// Its value in the currency of the user, when it was paid in another one
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub conversion: Option<PurchaseConversionRecord>,
}

/// A digital roster entry linking a collection item to its DCC address and decoder.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct DigitalRollingStockRecord {
    pub id: String,
    /// References an owned rolling stock in the source database.
    /// This relation is validated and restored on import.
    pub owned_rolling_stock_id: String,
    pub dcc_address: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decoder_id: Option<String>,
    /// Whether the decoder was taken from the stock
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub decoder_from_stock: bool,
}

/// A price a seller asked for the model of a wishlist item.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct TrackedPriceRecord {
    pub id: String,
    pub seller_id: String,
    pub price: MoneyRecord,
    pub observed_on: String,
}

/// A single item in a wishlist.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct WishlistItemRecord {
    pub id: String,
    pub railway_model_id: String,
    pub priority: String,
    pub status: String,
    pub added_date: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub removed_date: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub desired_price: Option<MoneyRecord>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub purchased_price: Option<MoneyRecord>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tracked_prices: Vec<TrackedPriceRecord>,
}
