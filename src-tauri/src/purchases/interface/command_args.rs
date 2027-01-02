use crate::accessories::application::InventoryChoice;
use crate::accessories::domain::railway_tracks::{TrackId, TrackInventoryId};
use crate::accessories::domain::scenery_kits::{SceneryId, SceneryInventoryId};
use crate::catalog::interface::SimplifiedRailwayModelArgs;
use crate::collecting::application::{AcquisitionDetails, AcquisitionItemInput, PreorderTerms};
use crate::collecting::domain::box_condition::validate_opt_box_condition;
use crate::collecting::domain::model_condition::validate_opt_model_condition;
use crate::collecting::domain::purchase_condition::validate_opt_purchase_condition;
use crate::core::domain::currency::validate_currency_code;
use crate::core::domain::validation::{MAX_COUNT, validate_not_future_date};
use crate::core::domain::{Currency, MonetaryAmount};
use crate::core::infrastructure::error::CommandError;
use crate::dcc_management::domain::DecoderId;
use crate::maintenance::domain::SpareProductId;
use crate::publications::domain::PublicationId;
use crate::purchases::application::{PurchaseItem, RecordPurchaseInput};
use crate::sellers::domain::seller_id::{SellerId, validate_opt_seller_trn};
use chrono::NaiveDate;
use garde::Validate;
use serde::Deserialize;
use std::str::FromStr;

/// Command argument with products of different kinds bought together.
#[derive(Debug, Clone, Deserialize, specta::Type, Validate)]
#[serde(rename_all = "camelCase")]
pub struct RecordPurchaseArgs {
    /// Required when there are decoders or spare parts.
    #[garde(custom(validate_opt_seller_trn))]
    pub seller_id: Option<String>,
    #[garde(custom(validate_not_future_date))]
    pub purchase_date: NaiveDate,
    #[garde(length(min = 1), dive)]
    pub items: Vec<PurchaseItemArgs>,
}

/// One product of a purchase; the seller and the date are those of the purchase.
#[derive(Debug, Clone, Deserialize, specta::Type, Validate)]
#[serde(tag = "type", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PurchaseItemArgs {
    RailwayModel(#[garde(dive)] Box<RailwayModelPurchaseArgs>),
    Decoder(#[garde(dive)] DecoderItemArgs),
    Publication(#[garde(dive)] PublicationItemArgs),
    Track(#[garde(dive)] TrackItemArgs),
    Scenery(#[garde(dive)] SceneryItemArgs),
    SparePart(#[garde(dive)] SparePartItemArgs),
}

/// A railway model, added to the catalogue when it is not there yet.
#[derive(Debug, Clone, Deserialize, specta::Type, Validate)]
#[serde(rename_all = "camelCase")]
pub struct RailwayModelPurchaseArgs {
    #[garde(dive)]
    pub railway_model: SimplifiedRailwayModelArgs,
    /// Price in cents, the total one for a pre-order; 0 means no price recorded. Must be >= 0.
    #[garde(range(min = 0))]
    pub price_amount: i64,
    /// ISO 4217 currency code (3 characters).
    #[garde(length(min = 3, max = 3), ascii, custom(validate_currency_code))]
    pub price_currency: String,
    /// Valid values: NEW, PRE_OWNED.
    #[garde(custom(validate_opt_purchase_condition))]
    pub purchase_condition: Option<String>,
    /// Valid values: MINT, NEAR_MINT, EXCELLENT, etc.
    #[garde(custom(validate_opt_model_condition))]
    pub model_condition: Option<String>,
    /// Valid values: ORIGINAL_MINT, ORIGINAL_GOOD, etc.
    #[garde(custom(validate_opt_box_condition))]
    pub box_condition: Option<String>,
    #[garde(length(max = 2000))]
    pub notes: Option<String>,
    /// Set when the model has not arrived yet.
    #[garde(dive)]
    pub preorder: Option<PreorderTermsArgs>,
}

/// The terms of a pre-order, in the currency of its price.
#[derive(Debug, Clone, Deserialize, specta::Type, Validate)]
#[serde(rename_all = "camelCase")]
pub struct PreorderTermsArgs {
    /// Amount paid already, in cents. Must be >= 0.
    #[garde(range(min = 0))]
    pub deposit_amount: i64,
    #[garde(skip)]
    pub expected_date: Option<NaiveDate>,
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
    /// The only one there is when missing.
    #[garde(skip)]
    pub inventory_id: Option<TrackInventoryId>,
    /// Name for the inventory to create when there is none yet; needed without an inventory.
    #[garde(skip)]
    pub new_inventory_name: Option<String>,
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
    /// The only one there is when missing.
    #[garde(skip)]
    pub inventory_id: Option<SceneryInventoryId>,
    /// Name for the inventory to create when there is none yet; needed without an inventory.
    #[garde(skip)]
    pub new_inventory_name: Option<String>,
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
            PurchaseItemArgs::RailwayModel(item) => {
                Self::RailwayModel(Box::new((*item).try_into()?))
            }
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
                inventory: InventoryChoice::new(item.inventory_id, item.new_inventory_name)?,
                track_id: item.track_id,
                quantity: item.quantity.into(),
                price: item.price,
            },
            PurchaseItemArgs::Scenery(item) => Self::Scenery {
                inventory: InventoryChoice::new(item.inventory_id, item.new_inventory_name)?,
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
        let currency = Currency::from_code(&item.price_currency)
            .map_err(|_| CommandError::validation_field("price_currency", "invalid"))?;
        Ok(Self {
            railway_model: item.railway_model.try_into()?,
            price: MonetaryAmount::new(item.price_amount, currency),
            details: AcquisitionDetails {
                purchase_condition: parse_optional("purchase_condition", item.purchase_condition)?,
                model_condition: parse_optional("model_condition", item.model_condition)?,
                box_condition: parse_optional("box_condition", item.box_condition)?,
                notes: item.notes.filter(|notes| !notes.trim().is_empty()),
                preorder: item.preorder.map(|terms| PreorderTerms {
                    deposit: MonetaryAmount::new(terms.deposit_amount, currency),
                    expected_date: terms.expected_date,
                }),
            },
        })
    }
}

fn parse_optional<T: FromStr>(
    field: &str,
    value: Option<String>,
) -> Result<Option<T>, CommandError> {
    value
        .map(|value| value.parse())
        .transpose()
        .map_err(|_| CommandError::validation_field(field, "invalid"))
}
