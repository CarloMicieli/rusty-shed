use crate::accessories::domain::scenery_kits::views::{
    SceneryInventoryItemView, SceneryProductView, SceneryPurchaseView,
};
use crate::accessories::domain::scenery_kits::{
    SceneryCategory, SceneryId, SceneryProduct, SceneryPurchase, SceneryPurchaseId, SceneryScale,
    SceneryTranslation,
};
use crate::catalog::domain::manufacturer::ManufacturerId;
use crate::catalog::domain::railway_model::DeliveryDate;
use crate::core::domain::Currency;
use crate::core::domain::domain_error::DomainError;
use crate::core::domain::monetary_amount::MonetaryAmount;
use crate::sellers::domain::seller_id::SellerId;
use chrono::NaiveDate;
use sqlx::FromRow;

/// SQL giving the language to show the text `$field` of product `$id` in.
///
/// Prefers the language bound to `?1`, then English, then any other with a text.
macro_rules! shown_language {
    ($id:literal, $field:literal) => {
        concat!(
            "(SELECT x.language_code FROM scenery_product_translations x WHERE x.scenery_id = ",
            $id,
            " AND COALESCE(x.",
            $field,
            ", '') <> '' ORDER BY x.language_code = ?1 DESC, x.language_code = 'en' DESC, \
             x.language_code LIMIT 1)"
        )
    };
}

/// SQL columns of a [`ProductViewRow`], from `scenery_products sp` and
/// `manufacturers m`, with the texts in the language bound to `?1`.
macro_rules! product_view_columns {
    () => {
        concat!(
            "sp.id AS scenery_id, sp.manufacturer_id, m.name AS manufacturer_name, \
             sp.product_code, sp.category, sp.scale, sp.length_mm, sp.width_mm, sp.height_mm, sp.delivery_date, \
             (SELECT t.description FROM scenery_product_translations t \
              WHERE t.scenery_id = sp.id AND t.language_code = ",
            shown_language!("sp.id", "description"),
            ") AS description, \
             (SELECT t.details FROM scenery_product_translations t \
              WHERE t.scenery_id = sp.id AND t.language_code = ",
            shown_language!("sp.id", "details"),
            ") AS details"
        )
    };
}

pub(super) use {product_view_columns, shown_language};

#[derive(Debug, FromRow)]
pub struct ProductRow {
    pub id: SceneryId,
    pub manufacturer_id: String,
    pub product_code: String,
    pub category: Option<String>,
    pub scale: String,
    pub length_mm: Option<u32>,
    pub width_mm: Option<u32>,
    pub height_mm: Option<u32>,
    pub delivery_date: Option<String>,
}

impl ProductRow {
    pub fn into_product(
        self,
        translations: Vec<TranslationRow>,
    ) -> Result<SceneryProduct, DomainError> {
        Ok(SceneryProduct {
            id: self.id,
            manufacturer_id: parse_manufacturer(self.manufacturer_id)?,
            product_code: self.product_code,
            category: parse_category(self.category)?,
            scale: parse_scale(&self.scale)?,
            length_mm: self.length_mm,
            width_mm: self.width_mm,
            height_mm: self.height_mm,
            delivery_date: parse_delivery_date(self.delivery_date)?,
            translations: translations
                .into_iter()
                .map(SceneryTranslation::try_from)
                .collect::<Result<_, _>>()?,
        })
    }
}

#[derive(Debug, FromRow)]
pub struct TranslationRow {
    pub language_code: String,
    pub description: Option<String>,
    pub details: Option<String>,
}

impl TryFrom<TranslationRow> for SceneryTranslation {
    type Error = DomainError;

    fn try_from(row: TranslationRow) -> Result<Self, Self::Error> {
        Ok(Self {
            lang: row
                .language_code
                .as_str()
                .try_into()
                .map_err(DomainError::validation)?,
            description: row.description.unwrap_or_default(),
            details: row.details,
        })
    }
}

#[derive(Debug, FromRow)]
pub struct ProductViewRow {
    pub scenery_id: SceneryId,
    pub manufacturer_id: String,
    pub manufacturer_name: String,
    pub product_code: String,
    pub category: Option<String>,
    pub scale: String,
    pub length_mm: Option<u32>,
    pub width_mm: Option<u32>,
    pub height_mm: Option<u32>,
    pub delivery_date: Option<String>,
    pub description: Option<String>,
    pub details: Option<String>,
}

impl TryFrom<ProductViewRow> for SceneryProductView {
    type Error = DomainError;

    fn try_from(row: ProductViewRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.scenery_id,
            manufacturer_id: parse_manufacturer(row.manufacturer_id)?,
            manufacturer_name: row.manufacturer_name,
            product_code: row.product_code,
            description: row.description.unwrap_or_default(),
            details: row.details,
            category: parse_category(row.category)?,
            scale: parse_scale(&row.scale)?,
            length_mm: row.length_mm,
            width_mm: row.width_mm,
            height_mm: row.height_mm,
            delivery_date: parse_delivery_date(row.delivery_date)?,
        })
    }
}

#[derive(Debug, FromRow)]
pub struct ItemViewRow {
    #[sqlx(flatten)]
    pub product: ProductViewRow,
    pub quantity: i64,
}

impl TryFrom<ItemViewRow> for SceneryInventoryItemView {
    type Error = DomainError;

    fn try_from(row: ItemViewRow) -> Result<Self, Self::Error> {
        Ok(Self {
            product: row.product.try_into()?,
            quantity: row.quantity,
        })
    }
}

#[derive(Debug, FromRow)]
pub struct PurchaseRow {
    pub id: SceneryPurchaseId,
    pub scenery_id: SceneryId,
    pub quantity: i64,
    pub price_amount: i64,
    pub price_currency: String,
    pub seller_id: Option<SellerId>,
    pub purchase_date: NaiveDate,
}

impl TryFrom<PurchaseRow> for SceneryPurchase {
    type Error = DomainError;

    fn try_from(row: PurchaseRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            scenery_id: row.scenery_id,
            quantity: row.quantity,
            price: parse_price(row.price_amount, &row.price_currency)?,
            seller_id: row.seller_id,
            purchase_date: row.purchase_date,
        })
    }
}

#[derive(Debug, FromRow)]
pub struct PurchaseViewRow {
    pub id: SceneryPurchaseId,
    #[sqlx(flatten)]
    pub product: ProductViewRow,
    pub quantity: i64,
    pub price_amount: i64,
    pub price_currency: String,
    pub seller_id: Option<SellerId>,
    pub seller_name: Option<String>,
    pub purchase_date: NaiveDate,
}

impl TryFrom<PurchaseViewRow> for SceneryPurchaseView {
    type Error = DomainError;

    fn try_from(row: PurchaseViewRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            product: row.product.try_into()?,
            quantity: row.quantity,
            price: parse_price(row.price_amount, &row.price_currency)?,
            seller_id: row.seller_id,
            seller_name: row.seller_name,
            purchase_date: row.purchase_date,
        })
    }
}

fn parse_manufacturer(id: String) -> Result<ManufacturerId, DomainError> {
    ManufacturerId::try_from(id).map_err(DomainError::invalid_identifier)
}

fn parse_category(code: Option<String>) -> Result<Option<SceneryCategory>, DomainError> {
    code.map(|code| {
        SceneryCategory::try_from(code.as_str())
            .map_err(|_| DomainError::validation(format!("unknown scenery category: {code}")))
    })
    .transpose()
}

fn parse_scale(code: &str) -> Result<SceneryScale, DomainError> {
    SceneryScale::try_from(code).map_err(DomainError::validation)
}

fn parse_delivery_date(text: Option<String>) -> Result<Option<DeliveryDate>, DomainError> {
    text.map(|text| DeliveryDate::parse(&text))
        .transpose()
        .map_err(DomainError::validation)
}

fn parse_price(amount: i64, currency: &str) -> Result<MonetaryAmount, DomainError> {
    let currency = Currency::from_code(currency)
        .map_err(|_| DomainError::validation(format!("unknown currency: {currency}")))?;
    Ok(MonetaryAmount::new(amount, currency))
}
