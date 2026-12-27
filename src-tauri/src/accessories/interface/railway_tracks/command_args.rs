use crate::accessories::application::railway_tracks::{
    AddTrackPurchaseInput, CreateTrackProductInput, DeleteTrackProductInput,
    DeleteTrackProductTranslationInput, NewTrackInventoryInput, RenameTrackInventoryInput,
    SetTrackItemQuantitiesInput, UpdateTrackProductInput, UpdateTrackPurchaseInput,
    UpsertTrackProductTranslationInput,
};
use crate::accessories::domain::railway_tracks::{
    TrackCode, TrackId, TrackInventoryId, TrackPurchaseId, TrackType,
};
use crate::catalog::domain::manufacturer::ManufacturerId;
use crate::core::domain::Language;
use crate::core::domain::length::Length;
use crate::core::domain::monetary_amount::MonetaryAmount;
use crate::core::domain::validation::validate_not_future_date;
use crate::core::infrastructure::error::CommandError;
use crate::sellers::domain::seller_id::SellerId;
use chrono::NaiveDate;
use garde::Validate;
use serde::Deserialize;

/// Command argument to create a new track inventory
#[derive(Debug, Deserialize, specta::Type, Validate)]
#[serde(rename_all = "camelCase")]
#[garde(allow_unvalidated)]
pub struct NewTrackInventoryArgs {
    /// Name of the track inventory
    pub name: String,
    /// Description of the track inventory
    pub description: Option<String>,
}

/// Command argument to add a track purchase to an inventory
#[derive(Debug, Deserialize, specta::Type, Validate)]
#[serde(rename_all = "camelCase")]
#[garde(allow_unvalidated)]
pub struct AddTrackPurchaseArgs {
    /// Inventory ID to which the purchase is added
    pub id: TrackInventoryId,
    /// Track ID of the purchased track
    pub track_id: TrackId,
    /// Quantity of tracks purchased
    pub quantity: i64,
    /// Price of one piece; the total is computed from it
    pub unit_price: MonetaryAmount,
    /// Optional seller ID from whom the track was purchased
    pub seller_id: Option<SellerId>,
    /// Date of the purchase
    #[garde(custom(validate_not_future_date))]
    pub purchase_date: NaiveDate,
}

/// Command argument to change a purchase of an inventory
#[derive(Debug, Deserialize, specta::Type, Validate)]
#[serde(rename_all = "camelCase")]
#[garde(allow_unvalidated)]
pub struct UpdateTrackPurchaseArgs {
    /// Inventory ID the purchase belongs to
    pub inventory_id: TrackInventoryId,
    /// Purchase to change
    pub purchase_id: TrackPurchaseId,
    /// Track ID of the purchased track
    pub track_id: TrackId,
    /// Quantity of tracks purchased
    pub quantity: i64,
    /// Total price paid for the purchase
    pub price: MonetaryAmount,
    /// Optional seller ID from whom the track was purchased
    pub seller_id: Option<SellerId>,
    /// Date of the purchase
    #[garde(custom(validate_not_future_date))]
    pub purchase_date: NaiveDate,
}

/// Command argument to delete a purchase of an inventory
#[derive(Debug, Deserialize, specta::Type, Validate)]
#[serde(rename_all = "camelCase")]
#[garde(allow_unvalidated)]
pub struct DeleteTrackPurchaseArgs {
    /// Inventory ID the purchase belongs to
    pub inventory_id: TrackInventoryId,
    /// Purchase to delete
    pub purchase_id: TrackPurchaseId,
}

/// Command argument to rename a track inventory
#[derive(Debug, Deserialize, specta::Type, Validate)]
#[serde(rename_all = "camelCase")]
#[garde(allow_unvalidated)]
pub struct RenameTrackInventoryArgs {
    /// Inventory ID to be renamed
    pub id: TrackInventoryId,
    /// New name for the track inventory
    pub new_name: String,
}

/// Command argument to set the quantities of a track item in an inventory.
/// What is left out doesn't change.
#[derive(Debug, Deserialize, specta::Type, Validate)]
#[serde(rename_all = "camelCase")]
#[garde(allow_unvalidated)]
pub struct SetTrackItemQuantitiesArgs {
    /// Inventory ID containing the track item
    pub inventory_id: TrackInventoryId,
    /// Track ID of the item
    pub track_id: TrackId,
    /// How many pieces there are; 0 takes the track out of the inventory
    pub quantity: Option<i64>,
    /// How many pieces are needed
    pub required: Option<i64>,
}

/// Command argument to create a new track product
#[derive(Debug, Deserialize, specta::Type, Validate)]
#[serde(rename_all = "camelCase")]
#[garde(allow_unvalidated)]
pub struct CreateTrackProductArgs {
    /// Language code for the initial translation.
    pub lang: Language,
    /// Manufacturer that produces this track product
    pub manufacturer_id: ManufacturerId,
    /// Manufacturer's product code or name
    pub product_code: String,
    /// Human-readable description of the track piece
    pub description: Option<String>,
    /// Optional details text for the track piece.
    pub details: Option<String>,
    /// Geometric type of the track piece
    pub track_type: TrackType,
    /// Rail profile code describing the rail height
    pub track_code: TrackCode,
    /// Whether this track piece includes an integrated roadbed
    pub with_roadbed: bool,
    /// Length for straight track pieces, when applicable
    pub length: Option<Length>,
    /// Radius for curved track elements, when applicable
    pub radius: Option<Length>,
}

/// Command argument to update an existing track product
#[derive(Debug, Deserialize, specta::Type, Validate)]
#[serde(rename_all = "camelCase")]
#[garde(allow_unvalidated)]
pub struct UpdateTrackProductArgs {
    /// Track product id to update.
    pub track_id: TrackId,
    /// Manufacturer that produces this track product
    pub manufacturer_id: ManufacturerId,
    /// Manufacturer's product code or name
    pub product_code: String,
    /// Geometric type of the track piece
    pub track_type: TrackType,
    /// Rail profile code describing the rail height
    pub track_code: TrackCode,
    /// Whether this track piece includes an integrated roadbed
    pub with_roadbed: bool,
    /// Length for straight track pieces, when applicable
    pub length: Option<Length>,
    /// Radius for curved track elements, when applicable
    pub radius: Option<Length>,
}

/// Command argument to delete an existing track product.
#[derive(Debug, Deserialize, specta::Type, Validate)]
#[serde(rename_all = "camelCase")]
#[garde(allow_unvalidated)]
pub struct DeleteTrackProductArgs {
    /// Track product id to delete.
    pub track_id: TrackId,
}

/// Command argument to upsert one track product translation.
#[derive(Debug, Deserialize, specta::Type, Validate)]
#[serde(rename_all = "camelCase")]
#[garde(allow_unvalidated)]
pub struct UpsertTrackProductTranslationArgs {
    /// Track product id to update.
    pub track_id: TrackId,
    /// Language code.
    pub lang: Language,
    /// Human-readable description.
    pub description: Option<String>,
    /// Optional details.
    pub details: Option<String>,
}

/// Command argument to delete one track product translation.
#[derive(Debug, Deserialize, specta::Type, Validate)]
#[serde(rename_all = "camelCase")]
#[garde(allow_unvalidated)]
pub struct DeleteTrackProductTranslationArgs {
    /// Track product id to update.
    pub track_id: TrackId,
    /// Language code to delete.
    pub lang: Language,
}

impl TryFrom<NewTrackInventoryArgs> for NewTrackInventoryInput {
    type Error = CommandError;

    fn try_from(value: NewTrackInventoryArgs) -> Result<Self, Self::Error> {
        Ok(NewTrackInventoryInput {
            name: value.name,
            description: value.description,
        })
    }
}

impl TryFrom<AddTrackPurchaseArgs> for AddTrackPurchaseInput {
    type Error = CommandError;

    fn try_from(value: AddTrackPurchaseArgs) -> Result<Self, Self::Error> {
        Ok(AddTrackPurchaseInput {
            id: value.id,
            track_id: value.track_id,
            quantity: value.quantity,
            price: value
                .unit_price
                .times(value.quantity)
                .map_err(|e| CommandError::validation_field("unit_price", e.to_string()))?,
            seller_id: value.seller_id,
            purchase_date: value.purchase_date,
        })
    }
}

impl TryFrom<UpdateTrackPurchaseArgs> for UpdateTrackPurchaseInput {
    type Error = CommandError;

    fn try_from(value: UpdateTrackPurchaseArgs) -> Result<Self, Self::Error> {
        Ok(UpdateTrackPurchaseInput {
            inventory_id: value.inventory_id,
            purchase_id: value.purchase_id,
            track_id: value.track_id,
            quantity: value.quantity,
            price: value.price,
            seller_id: value.seller_id,
            purchase_date: value.purchase_date,
        })
    }
}

impl TryFrom<CreateTrackProductArgs> for CreateTrackProductInput {
    type Error = CommandError;

    fn try_from(value: CreateTrackProductArgs) -> Result<Self, Self::Error> {
        Ok(CreateTrackProductInput {
            lang: value.lang,
            manufacturer_id: value.manufacturer_id,
            product_code: value.product_code,
            description: value.description,
            details: value.details,
            track_type: value.track_type,
            track_code: value.track_code,
            with_roadbed: value.with_roadbed,
            length: value.length,
            radius: value.radius,
        })
    }
}

impl TryFrom<UpdateTrackProductArgs> for UpdateTrackProductInput {
    type Error = CommandError;

    fn try_from(value: UpdateTrackProductArgs) -> Result<Self, Self::Error> {
        Ok(UpdateTrackProductInput {
            track_id: value.track_id,
            manufacturer_id: value.manufacturer_id,
            product_code: value.product_code,
            track_type: value.track_type,
            track_code: value.track_code,
            with_roadbed: value.with_roadbed,
            length: value.length,
            radius: value.radius,
        })
    }
}

impl From<DeleteTrackProductArgs> for DeleteTrackProductInput {
    fn from(value: DeleteTrackProductArgs) -> Self {
        Self {
            track_id: value.track_id,
        }
    }
}

impl From<UpsertTrackProductTranslationArgs> for UpsertTrackProductTranslationInput {
    fn from(value: UpsertTrackProductTranslationArgs) -> Self {
        Self {
            track_id: value.track_id,
            lang: value.lang,
            description: value.description,
            details: value.details,
        }
    }
}

impl From<DeleteTrackProductTranslationArgs> for DeleteTrackProductTranslationInput {
    fn from(value: DeleteTrackProductTranslationArgs) -> Self {
        Self {
            track_id: value.track_id,
            lang: value.lang,
        }
    }
}

impl TryFrom<RenameTrackInventoryArgs> for RenameTrackInventoryInput {
    type Error = CommandError;

    fn try_from(value: RenameTrackInventoryArgs) -> Result<Self, Self::Error> {
        Ok(RenameTrackInventoryInput {
            id: value.id,
            new_name: value.new_name,
        })
    }
}

impl TryFrom<SetTrackItemQuantitiesArgs> for SetTrackItemQuantitiesInput {
    type Error = CommandError;

    fn try_from(value: SetTrackItemQuantitiesArgs) -> Result<Self, Self::Error> {
        Ok(SetTrackItemQuantitiesInput {
            inventory_id: value.inventory_id,
            track_id: value.track_id,
            quantity: value.quantity,
            required: value.required,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::accessories::domain::railway_tracks::{TrackId, TrackInventoryId};
    use crate::core::domain::currency::Currency;
    use crate::core::domain::monetary_amount::MonetaryAmount;
    use crate::sellers::domain::seller_id::SellerId;
    use chrono::NaiveDate;
    use pretty_assertions::assert_eq;

    #[test]
    fn it_should_convert_new_track_inventory_args_to_input() {
        let args = NewTrackInventoryArgs {
            name: "My Inventory".to_string(),
            description: Some("desc".to_string()),
        };

        let input: NewTrackInventoryInput = args.try_into().expect("conversion");

        assert_eq!(input.name, "My Inventory");
        assert_eq!(input.description.unwrap(), "desc");
    }

    #[test]
    fn it_should_convert_add_purchase_args_to_input() {
        let args = AddTrackPurchaseArgs {
            id: TrackInventoryId::default(),
            track_id: TrackId::try_from("trn:track:acme:p-100").unwrap(),
            quantity: 3,
            unit_price: MonetaryAmount::new(100, Currency::EUR),
            seller_id: Some(SellerId::try_from("trn:seller:seller-1").unwrap()),
            purchase_date: NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
        };

        let input: AddTrackPurchaseInput = args.try_into().expect("conversion");

        assert_eq!(input.quantity, 3);
        assert_eq!(input.price, MonetaryAmount::new(300, Currency::EUR));
    }

    #[test]
    fn it_should_convert_rename_args_to_input() {
        let args = RenameTrackInventoryArgs {
            id: TrackInventoryId::default(),
            new_name: "New name".to_string(),
        };

        let input: RenameTrackInventoryInput = args.try_into().expect("conversion");

        assert_eq!(input.new_name, "New name");
    }

    #[test]
    fn it_should_convert_set_quantities_args_to_input() {
        let args = SetTrackItemQuantitiesArgs {
            inventory_id: TrackInventoryId::default(),
            track_id: TrackId::try_from("trn:track:acme:p-300").unwrap(),
            quantity: Some(7),
            required: None,
        };

        let input: SetTrackItemQuantitiesInput = args.try_into().expect("conversion");

        assert_eq!((input.quantity, input.required), (Some(7), None));
    }
}
