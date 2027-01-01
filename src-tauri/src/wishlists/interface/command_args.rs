use crate::catalog::domain::railway_model::RailwayModelId;
use crate::catalog::interface::SimplifiedRailwayModelArgs;
use crate::core::domain::currency::{validate_currency_code, validate_opt_currency_code};
use crate::core::domain::domain_error::DomainError;
use crate::core::domain::validation::{validate_not_future_date, validate_opt_not_future_date};
use crate::core::domain::{Currency, MonetaryAmount};
use crate::sellers::domain::seller_id::{SellerId, validate_seller_trn};
use crate::wishlists::application::TrackedPriceView;
use crate::wishlists::application::inputs::{
    AddToWishlistInput, CreateWishlistInput, DeleteWishlistInput, MoveWishlistItemInput,
    RemoveWishlistItemInput, RemoveWishlistPriceInput, RenameWishlistInput,
    SetDefaultWishlistInput, TrackWishlistPriceInput, UpdateWishlistItemInput,
};
use crate::wishlists::domain::tracked_price_id::{TrackedPriceId, validate_tracked_price_id};
use crate::wishlists::domain::wishlist_id::{WishlistId, validate_wishlist_id};
use crate::wishlists::domain::wishlist_item_id::{WishlistItemId, validate_wishlist_item_id};
use crate::wishlists::domain::wishlist_priority::WishlistPriority;
use crate::wishlists::domain::wishlist_status::WishlistStatus;
use chrono::NaiveDate;
use garde::Validate;
use serde::{Deserialize, Serialize};

/// Monetary amount exposed through wishlist command contracts.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct WishlistMonetaryAmountDto {
    pub amount: i64,
    pub currency: Currency,
}

/// Wishlist item contract for transport responses.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct WishlistItem {
    pub id: WishlistItemId,
    pub railway_model_id: RailwayModelId,
    pub priority: WishlistPriority,
    pub status: WishlistStatus,
    pub added_date: NaiveDate,
    pub removed_date: Option<NaiveDate>,
    pub notes: Option<String>,
    pub desired_price: Option<WishlistMonetaryAmountDto>,
    pub purchased_price: Option<WishlistMonetaryAmountDto>,
    /// Prices asked by sellers, the most recent first.
    pub tracked_prices: Vec<TrackedPriceView>,
}

impl From<crate::wishlists::domain::wishlist_item::WishlistItem> for WishlistItem {
    fn from(value: crate::wishlists::domain::wishlist_item::WishlistItem) -> Self {
        Self {
            id: value.id,
            railway_model_id: value.railway_model_id,
            priority: value.priority,
            status: value.status,
            added_date: value.added_date,
            removed_date: value.removed_date,
            notes: value.notes,
            desired_price: value.desired_price.map(|price| WishlistMonetaryAmountDto {
                amount: price.amount,
                currency: price.currency,
            }),
            purchased_price: value
                .purchased_price
                .map(|price| WishlistMonetaryAmountDto {
                    amount: price.amount,
                    currency: price.currency,
                }),
            tracked_prices: value.tracked_prices.into_iter().map(Into::into).collect(),
        }
    }
}

/// Arguments structure for adding an item to a wishlist.
#[derive(Debug, Clone, Deserialize, specta::Type, Validate)]
#[garde(allow_unvalidated)]
#[serde(rename_all = "camelCase")]
pub struct AddToWishlistArgs {
    /// The ID of the wishlist to which the item will be added.
    #[garde(length(min = 1), custom(validate_wishlist_id))]
    pub wishlist_id: String,
    /// The railway model ID of the item to add.
    #[garde(
        length(min = 1),
        custom(crate::catalog::domain::railway_model::validate_railway_model_id)
    )]
    pub railway_model_id: String,
    /// The priority of the wishlist item (optional).
    pub priority: Option<WishlistPriority>,
    /// The status of the wishlist item (optional).
    pub status: Option<WishlistStatus>,
    /// The desired price amount in the smallest currency unit (e.g., cents). Must be >= 0.
    #[garde(range(min = 0))]
    pub desired_price_amount: Option<i64>,
    /// The desired price currency code (e.g., "USD"). Must be 3 characters (ISO 4217).
    #[garde(length(min = 3, max = 3), ascii, custom(validate_opt_currency_code))]
    pub desired_price_currency: Option<String>,
    /// Additional notes about the wishlist item (optional).
    #[garde(length(max = 2000))]
    pub notes: Option<String>,
    /// The date the item was added to the wishlist (optional).
    #[garde(custom(validate_opt_not_future_date))]
    pub added_date: Option<NaiveDate>,
}

/// Arguments structure for moving an item between wishlists.
#[derive(Debug, Clone, Deserialize, specta::Type, Validate)]
#[serde(rename_all = "camelCase")]
pub struct MoveWishlistItemArgs {
    /// The ID of the wishlist item to move.
    #[garde(length(min = 1), custom(validate_wishlist_item_id))]
    pub item_id: String,
    /// The ID of the destination wishlist.
    #[garde(length(min = 1), custom(validate_wishlist_id))]
    pub destination_wishlist_id: String,
    /// The ID of the source wishlist the item currently belongs to.
    #[garde(length(min = 1), custom(validate_wishlist_id))]
    pub wishlist_id: String,
}

/// Arguments structure for creating a new wishlist.
#[derive(Debug, Clone, Deserialize, specta::Type, Validate)]
#[garde(allow_unvalidated)]
#[serde(rename_all = "camelCase")]
pub struct CreateWishlistArgs {
    /// The name of the new wishlist (1–200 characters).
    #[garde(length(min = 1, max = 200))]
    pub name: String,
    /// Optional notes about the new wishlist.
    #[garde(length(max = 2000))]
    pub notes: Option<String>,
    /// Whether the new wishlist should be set as the default.
    pub is_default: Option<bool>,
}

/// Arguments structure for renaming an existing wishlist.
#[derive(Debug, Clone, Deserialize, specta::Type, Validate)]
#[garde(allow_unvalidated)]
#[serde(rename_all = "camelCase")]
pub struct RenameWishlistArgs {
    /// The ID of the wishlist to rename.
    #[garde(length(min = 1), custom(validate_wishlist_id))]
    pub wishlist_id: String,
    /// The new name for the wishlist (1–200 characters).
    #[garde(length(min = 1, max = 200))]
    pub name: String,
}

/// Arguments for purchasing a wishlist item and moving it to the collection.
#[derive(Debug, Clone, Deserialize, specta::Type, Validate)]
#[garde(allow_unvalidated)]
#[serde(rename_all = "camelCase")]
pub struct PurchaseWishlistArgs {
    /// The ID of the wishlist containing the item.
    #[garde(length(min = 1), custom(validate_wishlist_id))]
    pub wishlist_id: String,
    /// The ID of the wishlist item being purchased.
    #[garde(length(min = 1), custom(validate_wishlist_item_id))]
    pub wishlist_item_id: String,
    /// Purchase price amount in the smallest currency unit (e.g., cents); 0 means not known. Must be >= 0.
    #[garde(range(min = 0))]
    pub price_amount: i64,
    /// Purchase price currency code (e.g., "EUR", "USD", "GBP", "JPY"). Must be 3 characters.
    #[garde(length(min = 3, max = 3), ascii, custom(validate_currency_code))]
    pub price_currency: String,
    /// The date the purchase occurred (ISO 8601: YYYY-MM-DD).
    #[garde(custom(validate_not_future_date))]
    pub purchase_date: NaiveDate,
    /// Optional seller id string.
    #[garde(custom(crate::sellers::domain::seller_id::validate_opt_seller_trn))]
    pub seller_id: Option<String>,
    /// Purchase condition. Valid values: NEW | PRE_OWNED.
    #[garde(custom(
        crate::collecting::domain::purchase_condition::validate_opt_purchase_condition
    ))]
    pub purchase_condition: Option<String>,
    /// Model condition grade. Valid values: MINT | NEAR_MINT | EXCELLENT | VERY_GOOD | GOOD | FAIR | POOR | FOR_PARTS.
    #[garde(custom(crate::collecting::domain::model_condition::validate_opt_model_condition))]
    pub model_condition: Option<String>,
    /// Box/packaging condition. Valid values: ORIGINAL_MINT | ORIGINAL_GOOD | ORIGINAL_WORN | REPLACEMENT_BOX | NO_BOX.
    #[garde(custom(crate::collecting::domain::box_condition::validate_opt_box_condition))]
    pub box_condition: Option<String>,
    /// Notes for the collection. Those of the wishlist item are kept when missing.
    #[garde(length(max = 2000))]
    pub notes: Option<String>,
}

impl TryFrom<CreateWishlistArgs> for CreateWishlistInput {
    type Error = DomainError;

    fn try_from(input: CreateWishlistArgs) -> Result<Self, Self::Error> {
        Ok(CreateWishlistInput {
            name: input.name,
            notes: input.notes,
            is_default: input.is_default.unwrap_or(false),
        })
    }
}

impl TryFrom<RenameWishlistArgs> for RenameWishlistInput {
    type Error = DomainError;

    fn try_from(input: RenameWishlistArgs) -> Result<Self, Self::Error> {
        let id = WishlistId::try_from(input.wishlist_id.as_str())
            .map_err(|e| DomainError::validation(e.to_string()))?;
        Ok(RenameWishlistInput {
            id,
            name: input.name,
        })
    }
}

impl TryFrom<String> for DeleteWishlistInput {
    type Error = DomainError;

    fn try_from(id: String) -> Result<Self, Self::Error> {
        let wid = WishlistId::try_from(id.as_str())
            .map_err(|e| DomainError::validation(e.to_string()))?;
        Ok(DeleteWishlistInput { id: wid })
    }
}

impl TryFrom<String> for SetDefaultWishlistInput {
    type Error = DomainError;

    fn try_from(id: String) -> Result<Self, Self::Error> {
        let wid = WishlistId::try_from(id.as_str())
            .map_err(|e| DomainError::validation(e.to_string()))?;
        Ok(SetDefaultWishlistInput { id: wid })
    }
}

impl TryFrom<AddToWishlistArgs> for AddToWishlistInput {
    type Error = DomainError;

    fn try_from(input: AddToWishlistArgs) -> Result<Self, Self::Error> {
        let wishlist_id = WishlistId::try_from(input.wishlist_id.as_str())
            .map_err(|e| DomainError::validation(e.to_string()))?;
        let railway_model_id = RailwayModelId::try_from(input.railway_model_id.as_str())
            .map_err(|e| DomainError::validation(e.to_string()))?;

        let desired_price = match (input.desired_price_amount, input.desired_price_currency) {
            (Some(amount), Some(code)) => {
                let currency = Currency::from_code(&code)
                    .map_err(|e| DomainError::validation(e.to_string()))?;
                Some(MonetaryAmount::new(amount, currency))
            }
            _ => None,
        };

        Ok(AddToWishlistInput {
            wishlist_id,
            railway_model_id,
            priority: input.priority.unwrap_or_default(),
            status: input.status.unwrap_or_default(),
            desired_price,
            notes: input.notes,
            added_date: input
                .added_date
                .unwrap_or(chrono::Local::now().date_naive()),
        })
    }
}

impl TryFrom<String> for RemoveWishlistItemInput {
    type Error = DomainError;

    fn try_from(id: String) -> Result<Self, Self::Error> {
        let iid = WishlistItemId::try_from(id.as_str())
            .map_err(|e| DomainError::validation(e.to_string()))?;
        Ok(RemoveWishlistItemInput { item_id: iid })
    }
}

impl TryFrom<MoveWishlistItemArgs> for MoveWishlistItemInput {
    type Error = DomainError;

    fn try_from(input: MoveWishlistItemArgs) -> Result<Self, Self::Error> {
        let item_id = WishlistItemId::try_from(input.item_id.as_str())
            .map_err(|e| DomainError::validation(e.to_string()))?;
        let dest = WishlistId::try_from(input.destination_wishlist_id.as_str())
            .map_err(|e| DomainError::validation(e.to_string()))?;
        let wid = WishlistId::try_from(input.wishlist_id.as_str())
            .map_err(|e| DomainError::validation(e.to_string()))?;
        Ok(MoveWishlistItemInput {
            item_id,
            destination_wishlist_id: dest,
            wishlist_id: wid,
        })
    }
}

impl TryFrom<PurchaseWishlistArgs>
    for crate::wishlists::application::purchase_wishlist_item::PurchaseWishlistItemCommand
{
    type Error = DomainError;

    fn try_from(input: PurchaseWishlistArgs) -> Result<Self, Self::Error> {
        use crate::collecting::domain::BoxCondition;
        use crate::collecting::domain::ModelCondition;
        use crate::collecting::domain::PurchaseCondition;
        use crate::sellers::domain::seller_id::SellerId;
        use crate::wishlists::application::purchase_wishlist_item::PurchaseWishlistItemCommand;

        let wishlist_id = WishlistId::try_from(input.wishlist_id.as_str())
            .map_err(|e| DomainError::validation(e.to_string()))?;

        let wishlist_item_id = WishlistItemId::try_from(input.wishlist_item_id.as_str())
            .map_err(|e| DomainError::validation(e.to_string()))?;

        let currency = Currency::from_code(&input.price_currency)
            .map_err(|e| DomainError::validation(e.to_string()))?;

        let price = MonetaryAmount::new(input.price_amount, currency);

        let seller = match input.seller_id {
            Some(s) => Some(
                SellerId::try_from(s.as_str())
                    .map_err(|e| DomainError::validation(e.to_string()))?,
            ),
            None => None,
        };

        let purchase_condition = input
            .purchase_condition
            .as_deref()
            .map(|s| {
                s.parse::<PurchaseCondition>().map_err(|_| {
                    DomainError::validation(format!("Unknown purchase_condition: {s}"))
                })
            })
            .transpose()?;

        let model_condition = input
            .model_condition
            .as_deref()
            .map(|s| {
                s.parse::<ModelCondition>()
                    .map_err(|_| DomainError::validation(format!("Unknown model_condition: {s}")))
            })
            .transpose()?;

        let box_condition = input
            .box_condition
            .as_deref()
            .map(|s| {
                s.parse::<BoxCondition>()
                    .map_err(|_| DomainError::validation(format!("Unknown box_condition: {s}")))
            })
            .transpose()?;

        Ok(PurchaseWishlistItemCommand {
            wishlist_id,
            wishlist_item_id,
            purchase_price: price,
            purchase_date: input.purchase_date,
            seller_id: seller,
            purchase_condition,
            model_condition,
            box_condition,
            notes: input.notes,
        })
    }
}

/// Arguments for creating a simplified railway model and adding it to a wishlist.
#[derive(Debug, Clone, Deserialize, specta::Type, Validate)]
#[garde(allow_unvalidated)]
#[serde(rename_all = "camelCase")]
pub struct AddRailwayModelToWishListArgs {
    /// The simplified railway model data.
    #[garde(dive)]
    pub railway_model: SimplifiedRailwayModelArgs,
    /// Target wishlist id. The item will be added to this wishlist.
    #[garde(length(min = 1), custom(validate_wishlist_id))]
    pub wishlist_id: String,
    /// The priority of the wishlist item (optional).
    pub priority: Option<WishlistPriority>,
    /// The status of the wishlist item (optional).
    pub status: Option<WishlistStatus>,
    /// The desired price amount in the smallest currency unit (e.g., cents). Must be >= 0.
    #[garde(range(min = 0))]
    pub desired_price_amount: Option<i64>,
    /// The desired price currency code (e.g., "USD"). Must be 3 characters (ISO 4217).
    #[garde(length(min = 3, max = 3), ascii, custom(validate_opt_currency_code))]
    pub desired_price_currency: Option<String>,
    /// Additional notes about the wishlist item (optional).
    #[garde(length(max = 2000))]
    pub notes: Option<String>,
    /// The date the item was added to the wishlist (optional).
    #[garde(custom(validate_opt_not_future_date))]
    pub added_date: Option<NaiveDate>,
}

/// Serde helper: distinguishes an **absent** JSON key (`None` = "do not touch")
/// from an **explicit `null`** (`Some(None)` = "clear the value").
///
/// Used for `desired_price_amount` in `UpdateWishlistItemArgs`.
fn deserialize_double_option<'de, T, D>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    T: serde::Deserialize<'de>,
    D: serde::Deserializer<'de>,
{
    Ok(Some(Option::deserialize(deserializer)?))
}

/// Garde validator for the double-option price amount: rejects negative inner values.
fn validate_opt_price_amount(value: &Option<Option<i64>>, _: &()) -> garde::Result {
    if matches!(value, Some(Some(n)) if *n < 0) {
        return Err(garde::Error::new("error_invalid_desired_price_amount"));
    }
    Ok(())
}

/// Garde validator for the double-option notes: same limit as when the item is added.
fn validate_opt_notes(value: &Option<Option<String>>, _: &()) -> garde::Result {
    if matches!(value, Some(Some(notes)) if notes.chars().count() > 2000) {
        return Err(garde::Error::new("error_notes_too_long"));
    }
    Ok(())
}

/// Arguments for updating editable fields on a specific wishlist item.
///
/// Only provided (non-`null`) fields are changed; omitted fields are left untouched.
/// For `desired_price_amount` and `notes`: absent = unchanged, `null` = clear, value = set.
#[derive(Debug, Clone, Deserialize, specta::Type, Validate)]
#[garde(allow_unvalidated)]
#[serde(rename_all = "camelCase")]
pub struct UpdateWishlistItemArgs {
    /// UUID of the parent wishlist.
    #[garde(length(min = 1), custom(validate_wishlist_id))]
    pub wishlist_id: String,
    /// UUID of the wishlist item to update.
    #[garde(length(min = 1), custom(validate_wishlist_item_id))]
    pub item_id: String,
    /// New priority; omit or `null` to leave unchanged.
    pub priority: Option<WishlistPriority>,
    /// New status; omit or `null` to leave unchanged.
    pub status: Option<WishlistStatus>,
    /// `null` clears the price; a number sets it (in smallest unit, must be >= 0); absent = unchanged.
    #[serde(default, deserialize_with = "deserialize_double_option")]
    #[specta(type = Option<i64>)]
    #[garde(custom(validate_opt_price_amount))]
    pub desired_price_amount: Option<Option<i64>>,
    /// ISO 4217 currency code (3 characters); required when `desired_price_amount` is a number.
    #[garde(length(min = 3, max = 3), ascii, custom(validate_opt_currency_code))]
    pub desired_price_currency: Option<String>,
    /// New added date (ISO 8601 YYYY-MM-DD); must be ≤ today. Omit to leave unchanged.
    #[garde(custom(validate_opt_not_future_date))]
    pub added_date: Option<NaiveDate>,
    /// `null` or blank text clears the notes; other text sets them; absent = unchanged.
    #[serde(default, deserialize_with = "deserialize_double_option")]
    #[specta(type = Option<String>)]
    #[garde(custom(validate_opt_notes))]
    pub notes: Option<Option<String>>,
}

impl TryFrom<UpdateWishlistItemArgs> for UpdateWishlistItemInput {
    type Error = DomainError;

    fn try_from(input: UpdateWishlistItemArgs) -> Result<Self, Self::Error> {
        let wishlist_id = WishlistId::try_from(input.wishlist_id.as_str())
            .map_err(|e| DomainError::validation(e.to_string()))?;
        let item_id = WishlistItemId::try_from(input.item_id.as_str())
            .map_err(|e| DomainError::validation(e.to_string()))?;

        // Map double-option price amount + currency into a double-option MonetaryAmount.
        let desired_price: Option<Option<MonetaryAmount>> = match input.desired_price_amount {
            None => None,             // absent — do not touch
            Some(None) => Some(None), // explicit null — clear the price
            Some(Some(amount)) => {
                if amount < 0 {
                    return Err(DomainError::validation(
                        "error_invalid_desired_price_amount".to_string(),
                    ));
                }
                let code = input.desired_price_currency.as_deref().ok_or_else(|| {
                    DomainError::validation(
                        "desired_price_currency is required when desired_price_amount is set"
                            .to_string(),
                    )
                })?;
                let currency = Currency::from_code(code)
                    .map_err(|e| DomainError::validation(e.to_string()))?;
                Some(Some(MonetaryAmount::new(amount, currency)))
            }
        };

        Ok(UpdateWishlistItemInput {
            wishlist_id,
            item_id,
            priority: input.priority,
            status: input.status,
            desired_price,
            added_date: input.added_date,
            notes: input.notes.map(|notes| {
                notes
                    .map(|text| text.trim().to_string())
                    .filter(|text| !text.is_empty())
            }),
        })
    }
}

/// Arguments for recording the price a seller asks for a wishlist item.
#[derive(Debug, Clone, Deserialize, specta::Type, Validate)]
#[serde(rename_all = "camelCase")]
pub struct TrackWishlistPriceArgs {
    /// TRN of the parent wishlist.
    #[garde(custom(validate_wishlist_id))]
    pub wishlist_id: String,
    /// TRN of the wishlist item.
    #[garde(custom(validate_wishlist_item_id))]
    pub item_id: String,
    /// TRN of the seller that asks the price.
    #[garde(custom(validate_seller_trn))]
    pub seller_id: String,
    /// Price in the smallest currency unit; must be > 0.
    #[garde(range(min = 1))]
    pub price_amount: i64,
    /// ISO 4217 currency code (3 characters).
    #[garde(custom(validate_currency_code))]
    pub price_currency: String,
    /// The day the price was seen (ISO 8601 YYYY-MM-DD); must be ≤ today.
    #[garde(custom(validate_not_future_date))]
    pub observed_on: NaiveDate,
}

impl TryFrom<TrackWishlistPriceArgs> for TrackWishlistPriceInput {
    type Error = DomainError;

    fn try_from(args: TrackWishlistPriceArgs) -> Result<Self, Self::Error> {
        let currency = Currency::from_code(&args.price_currency)
            .map_err(|e| DomainError::validation(e.to_string()))?;
        Ok(Self {
            wishlist_id: WishlistId::try_from(args.wishlist_id.as_str())
                .map_err(|e| DomainError::validation(e.to_string()))?,
            item_id: WishlistItemId::try_from(args.item_id.as_str())
                .map_err(|e| DomainError::validation(e.to_string()))?,
            seller_id: SellerId::try_from(args.seller_id.as_str())
                .map_err(|e| DomainError::validation(e.to_string()))?,
            price: MonetaryAmount::new(args.price_amount, currency),
            observed_on: args.observed_on,
        })
    }
}

/// Arguments for deleting a tracked price from a wishlist item.
#[derive(Debug, Clone, Deserialize, specta::Type, Validate)]
#[serde(rename_all = "camelCase")]
pub struct RemoveWishlistPriceArgs {
    /// TRN of the parent wishlist.
    #[garde(custom(validate_wishlist_id))]
    pub wishlist_id: String,
    /// TRN of the wishlist item.
    #[garde(custom(validate_wishlist_item_id))]
    pub item_id: String,
    /// TRN of the tracked price to delete.
    #[garde(custom(validate_tracked_price_id))]
    pub price_id: String,
}

impl TryFrom<RemoveWishlistPriceArgs> for RemoveWishlistPriceInput {
    type Error = DomainError;

    fn try_from(args: RemoveWishlistPriceArgs) -> Result<Self, Self::Error> {
        Ok(Self {
            wishlist_id: WishlistId::try_from(args.wishlist_id.as_str())
                .map_err(|e| DomainError::validation(e.to_string()))?,
            item_id: WishlistItemId::try_from(args.item_id.as_str())
                .map_err(|e| DomainError::validation(e.to_string()))?,
            price_id: TrackedPriceId::try_from(args.price_id.as_str())
                .map_err(|e| DomainError::validation(e.to_string()))?,
        })
    }
}

#[cfg(test)]
mod garde_tests {
    use super::*;
    use chrono::NaiveDate;
    use garde::Validate;
    use pretty_assertions::assert_eq;

    // ── CreateWishlistArgs ───────────────────────────────────────────────────

    #[test]
    fn it_should_accept_a_valid_wishlist() {
        let args = CreateWishlistArgs {
            name: "My list".to_string(),
            notes: None,
            is_default: None,
        };
        assert!(args.validate().is_ok());
    }

    #[test]
    fn it_should_reject_an_empty_wishlist_name() {
        let args = CreateWishlistArgs {
            name: String::new(),
            notes: None,
            is_default: None,
        };
        let report = args.validate().unwrap_err();
        let errors: Vec<_> = report.into_inner();
        assert!(
            errors.iter().any(|(p, _)| p.to_string() == "name"),
            "{errors:?}"
        );
    }

    #[test]
    fn it_should_reject_a_too_long_wishlist_name() {
        let args = CreateWishlistArgs {
            name: "x".repeat(201),
            notes: None,
            is_default: None,
        };
        let report = args.validate().unwrap_err();
        let errors: Vec<_> = report.into_inner();
        assert!(
            errors.iter().any(|(p, _)| p.to_string() == "name"),
            "{errors:?}"
        );
    }

    // ── RenameWishlistArgs ───────────────────────────────────────────────────

    #[test]
    fn it_should_reject_renaming_to_an_empty_name() {
        let args = RenameWishlistArgs {
            wishlist_id: "trn:wishlist:some-id".to_string(),
            name: String::new(),
        };
        let report = args.validate().unwrap_err();
        let errors: Vec<_> = report.into_inner();
        assert!(
            errors.iter().any(|(p, _)| p.to_string() == "name"),
            "{errors:?}"
        );
    }

    // ── AddToWishlistArgs ────────────────────────────────────────────────────

    #[test]
    fn it_should_accept_a_valid_item() {
        let args = AddToWishlistArgs {
            wishlist_id: "trn:wishlist:550e8400-e29b-41d4-a716-446655440000".to_string(),
            railway_model_id: "trn:railway-model:acme:60100".to_string(),
            priority: None,
            status: None,
            desired_price_amount: Some(500),
            desired_price_currency: Some("EUR".to_string()),
            notes: None,
            added_date: None,
        };
        assert!(args.validate().is_ok());
    }

    #[test]
    fn it_should_reject_a_negative_price() {
        let args = AddToWishlistArgs {
            wishlist_id: "wl-1".to_string(),
            railway_model_id: "trn:railway-model:acme:60100".to_string(),
            priority: None,
            status: None,
            desired_price_amount: Some(-1),
            desired_price_currency: Some("EUR".to_string()),
            notes: None,
            added_date: None,
        };
        let report = args.validate().unwrap_err();
        let errors: Vec<_> = report.into_inner();
        assert!(
            errors
                .iter()
                .any(|(p, _)| p.to_string() == "desired_price_amount"),
            "{errors:?}"
        );
    }

    #[test]
    fn it_should_reject_a_bad_currency() {
        let args = AddToWishlistArgs {
            wishlist_id: "wl-1".to_string(),
            railway_model_id: "trn:railway-model:acme:60100".to_string(),
            priority: None,
            status: None,
            desired_price_amount: None,
            desired_price_currency: Some("EU".to_string()),
            notes: None,
            added_date: None,
        };
        let report = args.validate().unwrap_err();
        let errors: Vec<_> = report.into_inner();
        assert!(
            errors
                .iter()
                .any(|(p, _)| p.to_string() == "desired_price_currency"),
            "{errors:?}"
        );
    }

    // ── PurchaseWishlistArgs ─────────────────────────────────────────────────

    fn valid_purchase() -> PurchaseWishlistArgs {
        PurchaseWishlistArgs {
            wishlist_id: "trn:wishlist:550e8400-e29b-41d4-a716-446655440000".to_string(),
            wishlist_item_id: "trn:wishlist-item:550e8400-e29b-41d4-a716-446655440001".to_string(),
            price_amount: 2000,
            price_currency: "EUR".to_string(),
            purchase_date: NaiveDate::from_ymd_opt(2025, 6, 1).unwrap(),
            seller_id: None,
            purchase_condition: None,
            model_condition: None,
            box_condition: None,
            notes: None,
        }
    }

    #[test]
    fn it_should_accept_a_valid_purchase() {
        assert!(valid_purchase().validate().is_ok());
    }

    #[test]
    fn it_should_reject_a_future_purchase_date() {
        let args = PurchaseWishlistArgs {
            purchase_date: NaiveDate::from_ymd_opt(2099, 12, 31).unwrap(),
            ..valid_purchase()
        };
        let errors = args.validate().unwrap_err().into_inner();
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0].0.to_string(), "purchase_date");
    }

    #[test]
    fn it_should_reject_a_purchase_with_a_bad_currency() {
        let args = PurchaseWishlistArgs {
            price_currency: "EU".to_string(),
            ..valid_purchase()
        };
        let report = args.validate().unwrap_err();
        let errors: Vec<_> = report.into_inner();
        assert!(
            errors
                .iter()
                .any(|(p, _)| p.to_string() == "price_currency"),
            "{errors:?}"
        );
    }

    #[test]
    fn it_should_reject_an_invalid_purchase_condition() {
        let args = PurchaseWishlistArgs {
            purchase_condition: Some("REFURBISHED".to_string()),
            ..valid_purchase()
        };
        let report = args.validate().unwrap_err();
        let errors: Vec<_> = report.into_inner();
        assert!(
            errors
                .iter()
                .any(|(p, _)| p.to_string() == "purchase_condition"),
            "{errors:?}"
        );
    }

    #[test]
    fn it_should_reject_an_invalid_model_condition() {
        let args = PurchaseWishlistArgs {
            model_condition: Some("LIKE_NEW".to_string()),
            ..valid_purchase()
        };
        let report = args.validate().unwrap_err();
        let errors: Vec<_> = report.into_inner();
        assert!(
            errors
                .iter()
                .any(|(p, _)| p.to_string() == "model_condition"),
            "{errors:?}"
        );
    }

    #[test]
    fn it_should_reject_an_invalid_box_condition() {
        let args = PurchaseWishlistArgs {
            box_condition: Some("DAMAGED".to_string()),
            ..valid_purchase()
        };
        let report = args.validate().unwrap_err();
        let errors: Vec<_> = report.into_inner();
        assert!(
            errors.iter().any(|(p, _)| p.to_string() == "box_condition"),
            "{errors:?}"
        );
    }

    // ── UpdateWishlistItemArgs ───────────────────────────────────────────────

    #[test]
    fn it_should_reject_updating_to_a_negative_price() {
        let args = UpdateWishlistItemArgs {
            wishlist_id: "wl-1".to_string(),
            item_id: "item-1".to_string(),
            priority: None,
            status: None,
            desired_price_amount: Some(Some(-5)),
            desired_price_currency: Some("EUR".to_string()),
            added_date: None,
            notes: None,
        };
        let report = args.validate().unwrap_err();
        let errors: Vec<_> = report.into_inner();
        assert!(
            errors
                .iter()
                .any(|(p, _)| p.to_string() == "desired_price_amount"),
            "{errors:?}"
        );
    }

    #[test]
    fn it_should_reject_updating_to_a_bad_currency() {
        let args = UpdateWishlistItemArgs {
            wishlist_id: "wl-1".to_string(),
            item_id: "item-1".to_string(),
            priority: None,
            status: None,
            desired_price_amount: None,
            desired_price_currency: Some("E".to_string()),
            added_date: None,
            notes: None,
        };
        let report = args.validate().unwrap_err();
        let errors: Vec<_> = report.into_inner();
        assert!(
            errors
                .iter()
                .any(|(p, _)| p.to_string() == "desired_price_currency"),
            "{errors:?}"
        );
    }

    #[test]
    fn it_should_accept_updating_to_a_null_price() {
        // Some(None) means "clear the price" — should be valid
        let args = UpdateWishlistItemArgs {
            wishlist_id: "trn:wishlist:550e8400-e29b-41d4-a716-446655440000".to_string(),
            item_id: "trn:wishlist-item:550e8400-e29b-41d4-a716-446655440001".to_string(),
            priority: None,
            status: None,
            desired_price_amount: Some(None),
            desired_price_currency: None,
            added_date: None,
            notes: None,
        };
        assert!(args.validate().is_ok());
    }

    fn notes_args(notes: serde_json::Value) -> UpdateWishlistItemArgs {
        let mut json = serde_json::json!({
            "wishlistId": "trn:wishlist:550e8400-e29b-41d4-a716-446655440000",
            "itemId": "trn:wishlist-item:550e8400-e29b-41d4-a716-446655440001",
        });
        if notes != serde_json::json!("<absent>") {
            json["notes"] = notes;
        }
        serde_json::from_value(json).expect("valid args")
    }

    #[test]
    fn it_should_tell_absent_notes_from_cleared_ones() {
        for (notes, expected) in [
            (serde_json::json!("<absent>"), None),
            (serde_json::Value::Null, Some(None)),
            (serde_json::json!("   "), Some(None)),
            (
                serde_json::json!(" With sound "),
                Some(Some("With sound".to_string())),
            ),
        ] {
            let input = UpdateWishlistItemInput::try_from(notes_args(notes)).expect("valid input");
            assert_eq!(input.notes, expected);
        }
    }

    #[test]
    fn it_should_reject_too_long_notes() {
        assert!(notes_args("à".repeat(2000).into()).validate().is_ok());
        assert!(notes_args("à".repeat(2001).into()).validate().is_err());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wishlists::interface::CreateWishlistArgs;
    use pretty_assertions::assert_eq;

    fn valid_purchase_args() -> PurchaseWishlistArgs {
        PurchaseWishlistArgs {
            wishlist_id: "trn:wishlist:58fb6f1d-d838-44b5-b65c-21e5388ca4c9".to_string(),
            wishlist_item_id: "trn:wishlist-item:2af7578c-8857-4894-8c93-0be4b579ff25".to_string(),
            price_amount: 12990,
            price_currency: "EUR".to_string(),
            purchase_date: chrono::NaiveDate::from_ymd_opt(2025, 1, 15).expect("valid date"),
            seller_id: Some("trn:seller:model-train-shop".to_string()),
            purchase_condition: Some("NEW".to_string()),
            model_condition: Some("MINT".to_string()),
            box_condition: Some("ORIGINAL_MINT".to_string()),
            notes: None,
        }
    }

    #[test]
    fn it_should_create_wishlist_try_from_sets_defaults() {
        let input = CreateWishlistArgs {
            name: "My list".to_string(),
            notes: Some("notes".to_string()),
            is_default: None,
        };

        let cmd = CreateWishlistInput::try_from(input).expect("conversion should succeed");

        assert_eq!(cmd.name, "My list");
        assert_eq!(cmd.notes, Some("notes".to_string()));
        assert!(!cmd.is_default);
    }

    #[test]
    fn it_should_create_wishlist_try_from_with_true() {
        let input = CreateWishlistArgs {
            name: "List2".to_string(),
            notes: None,
            is_default: Some(true),
        };

        let cmd = CreateWishlistInput::try_from(input).expect("conversion should succeed");

        assert_eq!(cmd.name, "List2");
        assert!(cmd.is_default);
    }

    #[test]
    fn it_should_convert_valid_table_inputs_to_a_purchase() {
        let mut base = valid_purchase_args();
        base.seller_id = None;
        base.purchase_condition = None;
        base.model_condition = None;
        base.box_condition = None;

        let mut with_optional_fields = valid_purchase_args();
        with_optional_fields.price_currency = "USD".to_string();

        let cases = vec![base, with_optional_fields];

        for input in cases {
            let result = crate::wishlists::application::purchase_wishlist_item::PurchaseWishlistItemCommand::try_from(input);
            assert!(result.is_ok(), "expected valid conversion");
        }
    }

    #[test]
    fn it_should_fail_to_convert_invalid_table_inputs_to_a_purchase() {
        let cases: Vec<(&str, PurchaseWishlistArgs, &str)> = vec![
            (
                "invalid wishlist id",
                PurchaseWishlistArgs {
                    wishlist_id: "bad-wishlist-id".to_string(),
                    ..valid_purchase_args()
                },
                "wishlist",
            ),
            (
                "invalid wishlist item id",
                PurchaseWishlistArgs {
                    wishlist_item_id: "bad-item-id".to_string(),
                    ..valid_purchase_args()
                },
                "wishlist-item",
            ),
            (
                "invalid currency",
                PurchaseWishlistArgs {
                    price_currency: "ZZZ".to_string(),
                    ..valid_purchase_args()
                },
                "currency",
            ),
            (
                "invalid seller id",
                PurchaseWishlistArgs {
                    seller_id: Some("bad-seller".to_string()),
                    ..valid_purchase_args()
                },
                "seller",
            ),
            (
                "unknown purchase condition",
                PurchaseWishlistArgs {
                    purchase_condition: Some("NOT_A_CONDITION".to_string()),
                    ..valid_purchase_args()
                },
                "purchase_condition",
            ),
            (
                "unknown model condition",
                PurchaseWishlistArgs {
                    model_condition: Some("NOT_A_CONDITION".to_string()),
                    ..valid_purchase_args()
                },
                "model_condition",
            ),
            (
                "unknown box condition",
                PurchaseWishlistArgs {
                    box_condition: Some("NOT_A_CONDITION".to_string()),
                    ..valid_purchase_args()
                },
                "box_condition",
            ),
        ];

        for (label, input, expected_hint) in cases {
            let result = crate::wishlists::application::purchase_wishlist_item::PurchaseWishlistItemCommand::try_from(input);
            let err = result.expect_err(label);

            let DomainError::Validation { message, .. } = err else {
                panic!("{label}: expected validation error");
            };

            assert!(
                message
                    .to_lowercase()
                    .contains(&expected_hint.to_lowercase()),
                "{label}: expected message to contain '{expected_hint}', got '{message}'"
            );
        }
    }
}
