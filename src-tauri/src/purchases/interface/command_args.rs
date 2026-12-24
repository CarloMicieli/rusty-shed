use crate::accessories::domain::railway_tracks::{TrackId, TrackInventoryId};
use crate::accessories::domain::scenery_kits::{SceneryId, SceneryInventoryId};
use crate::catalog::domain::manufacturer::ManufacturerId;
use crate::catalog::domain::railway_model::{Category, Epoch, PowerMethod};
use crate::catalog::domain::scale::Scale;
use crate::collecting::application::AcquisitionItemInput;
use crate::core::domain::currency::validate_currency_code;
use crate::core::domain::validation::validate_not_future_date;
use crate::core::domain::{Currency, Language, MonetaryAmount};
use crate::core::infrastructure::error::CommandError;
use crate::dcc_management::domain::DecoderId;
use crate::maintenance::domain::SpareProductId;
use crate::publications::domain::PublicationId;
use crate::purchases::application::{PurchaseItem, RecordPurchaseInput};
use crate::sellers::domain::seller_id::{SellerId, validate_opt_seller_trn};
use chrono::NaiveDate;
use garde::Validate;
use serde::Deserialize;

/// Large enough for any purchase, small enough for the stock to stay exact.
const MAX_COUNT: u32 = 1_000_000;

/// Command argument with products of different kinds bought together.
#[derive(Debug, Clone, Deserialize, specta::Type, Validate)]
#[serde(rename_all = "camelCase")]
pub struct RecordPurchaseArgs {
    /// Required when there are decoders or spare parts.
    #[garde(custom(validate_opt_seller_trn))]
    pub seller_id: Option<String>,
    #[garde(custom(validate_not_future_date))]
    pub purchase_date: NaiveDate,
    /// The language the descriptions of new railway models are written in.
    #[garde(skip)]
    pub lang: Language,
    #[garde(length(min = 1), dive)]
    pub items: Vec<PurchaseItemArgs>,
}

/// One product of a purchase; the seller and the date are those of the purchase.
#[derive(Debug, Clone, Deserialize, specta::Type, Validate)]
#[serde(tag = "type", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PurchaseItemArgs {
    RailwayModel(#[garde(dive)] RailwayModelPurchaseArgs),
    Decoder(#[garde(dive)] DecoderItemArgs),
    Publication(#[garde(dive)] PublicationItemArgs),
    Track(#[garde(dive)] TrackItemArgs),
    Scenery(#[garde(dive)] SceneryItemArgs),
    SparePart(#[garde(dive)] SparePartItemArgs),
}

/// A railway model, added to the catalogue when it is not there yet.
#[derive(Debug, Clone, Deserialize, specta::Type, Validate)]
#[garde(allow_unvalidated)]
#[serde(rename_all = "camelCase")]
pub struct RailwayModelPurchaseArgs {
    #[garde(
        length(min = 1),
        custom(crate::catalog::domain::manufacturer::validate_manufacturer_id)
    )]
    pub manufacturer_id: String,
    #[garde(length(min = 1, max = 20))]
    pub product_code: String,
    #[garde(length(min = 1, max = 500))]
    pub description: String,
    #[garde(
        length(min = 1),
        custom(crate::catalog::domain::railway_model::category::validate_category)
    )]
    pub category: String,
    #[garde(
        length(min = 1),
        custom(crate::catalog::domain::scale::scale::validate_scale)
    )]
    pub scale: String,
    #[garde(
        length(min = 1, max = 10),
        custom(crate::catalog::domain::railway_model::epoch::validate_epoch)
    )]
    pub epoch: String,
    #[garde(
        length(min = 1),
        custom(crate::catalog::domain::railway_model::power_method::validate_power_method)
    )]
    pub power_method: String,
    /// Price in cents; 0 means no price recorded. Must be >= 0.
    #[garde(range(min = 0))]
    pub price_amount: i64,
    /// ISO 4217 currency code (3 characters).
    #[garde(length(min = 3, max = 3), ascii, custom(validate_currency_code))]
    pub price_currency: String,
}

#[derive(Debug, Clone, Deserialize, specta::Type, Validate)]
#[serde(rename_all = "camelCase")]
pub struct DecoderItemArgs {
    #[garde(skip)]
    pub decoder_id: DecoderId,
    #[garde(range(min = 1, max = MAX_COUNT))]
    pub quantity: u32,
    /// Amount paid for each unit.
    #[garde(dive)]
    pub unit_price: MonetaryAmount,
}

#[derive(Debug, Clone, Deserialize, specta::Type, Validate)]
#[serde(rename_all = "camelCase")]
pub struct PublicationItemArgs {
    #[garde(skip)]
    pub publication_id: PublicationId,
    #[garde(dive)]
    pub price: MonetaryAmount,
}

#[derive(Debug, Clone, Deserialize, specta::Type, Validate)]
#[serde(rename_all = "camelCase")]
pub struct TrackItemArgs {
    #[garde(skip)]
    pub inventory_id: TrackInventoryId,
    #[garde(skip)]
    pub track_id: TrackId,
    #[garde(range(min = 1, max = MAX_COUNT))]
    pub quantity: u32,
    /// Total amount paid.
    #[garde(dive)]
    pub price: MonetaryAmount,
}

#[derive(Debug, Clone, Deserialize, specta::Type, Validate)]
#[serde(rename_all = "camelCase")]
pub struct SceneryItemArgs {
    #[garde(skip)]
    pub inventory_id: SceneryInventoryId,
    #[garde(skip)]
    pub scenery_id: SceneryId,
    #[garde(range(min = 1, max = MAX_COUNT))]
    pub quantity: u32,
    /// Total amount paid.
    #[garde(dive)]
    pub price: MonetaryAmount,
}

#[derive(Debug, Clone, Deserialize, specta::Type, Validate)]
#[serde(rename_all = "camelCase")]
pub struct SparePartItemArgs {
    #[garde(skip)]
    pub spare_product_id: SpareProductId,
    /// Number of packages.
    #[garde(range(min = 1, max = MAX_COUNT))]
    pub quantity: u32,
    /// Price of one package.
    #[garde(dive)]
    pub unit_price: MonetaryAmount,
}

impl TryFrom<RecordPurchaseArgs> for RecordPurchaseInput {
    type Error = CommandError;

    fn try_from(args: RecordPurchaseArgs) -> Result<Self, Self::Error> {
        Ok(Self {
            seller_id: args
                .seller_id
                .map(|id| SellerId::try_from(id.as_str()))
                .transpose()
                .map_err(|_| CommandError::validation_field("seller_id", "invalid"))?,
            purchase_date: args.purchase_date,
            lang: args.lang,
            items: args
                .items
                .into_iter()
                .map(PurchaseItem::try_from)
                .collect::<Result<_, _>>()?,
        })
    }
}

impl TryFrom<PurchaseItemArgs> for PurchaseItem {
    type Error = CommandError;

    fn try_from(args: PurchaseItemArgs) -> Result<Self, Self::Error> {
        Ok(match args {
            PurchaseItemArgs::RailwayModel(item) => Self::RailwayModel(item.try_into()?),
            PurchaseItemArgs::Decoder(item) => Self::Decoder {
                decoder_id: item.decoder_id,
                quantity: item.quantity.into(),
                unit_price: item.unit_price,
            },
            PurchaseItemArgs::Publication(item) => Self::Publication {
                publication_id: item.publication_id,
                price: item.price,
            },
            PurchaseItemArgs::Track(item) => Self::Track {
                inventory_id: item.inventory_id,
                track_id: item.track_id,
                quantity: item.quantity.into(),
                price: item.price,
            },
            PurchaseItemArgs::Scenery(item) => Self::Scenery {
                inventory_id: item.inventory_id,
                scenery_id: item.scenery_id,
                quantity: item.quantity.into(),
                price: item.price,
            },
            PurchaseItemArgs::SparePart(item) => Self::SparePart {
                spare_product_id: item.spare_product_id,
                quantity: item.quantity,
                unit_price: item.unit_price,
            },
        })
    }
}

impl TryFrom<RailwayModelPurchaseArgs> for AcquisitionItemInput {
    type Error = CommandError;

    fn try_from(item: RailwayModelPurchaseArgs) -> Result<Self, Self::Error> {
        let invalid = |field: &str| CommandError::validation_field(field, "invalid");
        Ok(Self {
            manufacturer_id: ManufacturerId::try_from(item.manufacturer_id.as_str())
                .map_err(|_| invalid("manufacturer_id"))?,
            category: item
                .category
                .parse::<Category>()
                .map_err(|_| invalid("category"))?,
            scale: Scale::try_from(item.scale.as_str()).map_err(|_| invalid("scale"))?,
            power_method: item
                .power_method
                .parse::<PowerMethod>()
                .map_err(|_| invalid("power_method"))?,
            price: MonetaryAmount::new(
                item.price_amount,
                Currency::from_code(&item.price_currency).map_err(|_| invalid("price_currency"))?,
            ),
            product_code: item.product_code,
            description: item.description,
            epoch: Epoch(item.epoch),
        })
    }
}
