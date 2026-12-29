use crate::core::domain::domain_error::DomainError;
use crate::core::domain::{Currency, ErrorId};
use crate::wishlists::application::WishlistItemView;
use crate::wishlists::domain::wishlist::Wishlist;
use crate::wishlists::domain::wishlist_id::WishlistId;
use crate::wishlists::domain::wishlist_preview::WishlistPreview;
use crate::wishlists::domain::wishlist_railway_model::WishlistRailwayModel;
use chrono::{DateTime, Utc};
use serde::Serialize;
use std::collections::HashMap;

/// View model representing a wishlist used by queries.
///
/// `WishlistView` is returned by the query handlers. It contains the preview
/// fields (matching `WishlistPreview`) and an optional `items` collection. For
/// list queries each view will have `items == None` to keep payloads small;
/// for the single-wishlist query the `items` field will be `Some(vec![...])`.
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct WishlistView {
    /// Unique identifier for the wishlist (TRN format).
    pub id: WishlistId,
    /// Human-readable name for the wishlist.
    pub name: String,
    /// Optional free-form notes attached to the wishlist.
    pub notes: Option<String>,
    /// Whether this wishlist is the default for the user.
    pub is_default: bool,
    /// Number of items contained in the wishlist (derived from `items` when present).
    pub count: i32,
    /// How many of them are still to buy or on order.
    pub open_count: i32,
    /// Timestamp of the last update for the wishlist.
    pub updated_at: DateTime<Utc>,
    /// Summed monetary totals per currency for the wishlist items.
    pub total_value: HashMap<Currency, i32>,
    /// Optional detailed items for the wishlist. This is `None` for list views and
    /// `Some(vec!)` for single-wishlist views returned by the `get_wishlist_by_id` query.
    pub items: Option<Vec<WishlistItemView>>,
}

/// Convert a `WishlistPreview` (domain preview) into a `WishlistView`.
///
/// Converts `updated_at` from a `NaiveDateTime` (preview) into `DateTime<Utc>`
/// by assuming UTC. The resulting view will have `items == None`.
impl From<WishlistPreview> for WishlistView {
    fn from(p: WishlistPreview) -> Self {
        let updated_at = DateTime::from_naive_utc_and_offset(p.updated_at, Utc);
        let count = p.count.clamp(0, i32::MAX as i64) as i32;
        let open_count = p.open_count.clamp(0, i32::MAX as i64) as i32;
        let total_value = p
            .total_value
            .into_iter()
            .map(|(currency, amount)| {
                (
                    currency,
                    amount.clamp(i32::MIN as i64, i32::MAX as i64) as i32,
                )
            })
            .collect();
        WishlistView {
            id: p.id,
            name: p.name,
            notes: p.notes,
            is_default: p.is_default,
            count,
            open_count,
            updated_at,
            total_value,
            items: None,
        }
    }
}

impl WishlistView {
    /// Convert a full domain `Wishlist` aggregate into a view that has its items.
    ///
    /// # Arguments
    /// * `w` - The wishlist.
    /// * `models` - The models of its items, each one at least once.
    ///
    /// # Errors
    /// Returns `DomainError::NotFound` when the model of an item is not among them.
    pub fn with_items(w: Wishlist, models: Vec<WishlistRailwayModel>) -> Result<Self, DomainError> {
        let models: HashMap<_, _> = models
            .into_iter()
            .map(|model| (model.railway_model_id.clone(), model))
            .collect();

        let items = w
            .items
            .into_iter()
            .map(|i| {
                // Two items can stand for the same model
                let railway_model = models.get(&i.railway_model_id).cloned().ok_or_else(|| {
                    DomainError::NotFound {
                        id: ErrorId::generate(),
                        resource: "RailwayModel".to_string(),
                        identifier: i.railway_model_id.to_string(),
                    }
                })?;
                Ok(WishlistItemView {
                    id: i.id,
                    railway_model_id: i.railway_model_id,
                    railway_model,
                    priority: i.priority,
                    status: i.status,
                    added_date: i.added_date,
                    removed_date: i.removed_date,
                    notes: i.notes,
                    desired_price: i.desired_price,
                    purchased_price: i.purchased_price,
                    tracked_prices: i.tracked_prices.into_iter().map(Into::into).collect(),
                })
            })
            .collect::<Result<Vec<_>, DomainError>>()?;
        let open_count = items.iter().filter(|item| item.status.is_open()).count();

        Ok(WishlistView {
            id: w.id,
            name: w.name,
            notes: w.notes,
            is_default: w.is_default,
            count: i32::try_from(items.len()).unwrap_or(i32::MAX),
            open_count: i32::try_from(open_count).unwrap_or(i32::MAX),
            updated_at: w.metadata.updated_at,
            total_value: HashMap::new(),
            items: Some(items),
        })
    }
}

// Tests for conversions
#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::domain::railway_model::{Category, Epoch, PowerMethod, RailwayModelId};
    use crate::catalog::domain::scale::Scale;
    use crate::core::domain::metadata::Metadata;
    use crate::wishlists::domain::wishlist::Wishlist;
    use crate::wishlists::domain::wishlist_id::WishlistId;
    use crate::wishlists::domain::wishlist_item::WishlistItem;
    use crate::wishlists::domain::wishlist_item_id::WishlistItemId;
    use crate::wishlists::domain::wishlist_preview::WishlistPreview;
    use crate::wishlists::domain::wishlist_priority::WishlistPriority;
    use crate::wishlists::domain::wishlist_status::WishlistStatus;
    use chrono::NaiveDate;
    use pretty_assertions::assert_eq;

    #[test]
    fn it_should_preview_converts_to_view_with_no_items() {
        let preview = WishlistPreview {
            id: WishlistId::default(),
            name: "Preview".to_string(),
            notes: None,
            is_default: false,
            count: 3,
            open_count: 2,
            updated_at: NaiveDate::from_ymd_opt(2020, 1, 1)
                .unwrap()
                .and_hms_opt(0, 0, 0)
                .unwrap(),
            total_value: HashMap::new(),
        };

        let view: WishlistView = preview.into();
        assert!(view.items.is_none());
        assert_eq!((view.count, view.open_count), (3, 2));
    }

    fn wishlist_of(railway_model_id: &RailwayModelId) -> Wishlist {
        let item = WishlistItem {
            id: WishlistItemId::default(),
            railway_model_id: railway_model_id.clone(),
            priority: WishlistPriority::Normal,
            status: WishlistStatus::Wanted,
            added_date: NaiveDate::from_ymd_opt(2020, 1, 1).unwrap(),
            removed_date: None,
            notes: None,
            desired_price: None,
            purchased_price: None,
            tracked_prices: vec![],
        };

        Wishlist {
            id: WishlistId::default(),
            name: "List".to_string(),
            notes: None,
            is_default: false,
            items: vec![item],
            pending_events: Vec::new(),
            metadata: Metadata::default(),
        }
    }

    #[test]
    fn it_should_count_the_open_items_of_a_view_apart() {
        let id = RailwayModelId::try_from("trn:railway-model:acme:1").unwrap();
        let model = WishlistRailwayModel {
            railway_model_id: id.clone(),
            manufacturer: "ACME".to_string(),
            product_code: "1".to_string(),
            description: "Tartaruga".to_string(),
            scale: Scale::H0,
            epoch: Epoch::from("IV"),
            category: Category::Locomotives,
            power_method: PowerMethod::DC,
        };
        let mut wishlist = wishlist_of(&id);
        let item = wishlist.items[0].clone();
        wishlist.items = [
            WishlistStatus::Wanted,
            WishlistStatus::OnOrder,
            WishlistStatus::Purchased,
            WishlistStatus::Ignored,
        ]
        .map(|status| WishlistItem {
            status,
            ..item.clone()
        })
        .to_vec();

        let view = WishlistView::with_items(wishlist, vec![model]).unwrap();

        assert_eq!((view.count, view.open_count), (4, 2));
    }

    #[test]
    fn it_should_wishlist_converts_to_view_with_items() {
        let id = RailwayModelId::try_from("trn:railway-model:acme:1").unwrap();
        let model = WishlistRailwayModel {
            railway_model_id: id.clone(),
            manufacturer: "ACME".to_string(),
            product_code: "1".to_string(),
            description: "Tartaruga".to_string(),
            scale: Scale::H0,
            epoch: Epoch::from("IV"),
            category: Category::Locomotives,
            power_method: PowerMethod::DC,
        };

        let view = WishlistView::with_items(wishlist_of(&id), vec![model.clone()]).unwrap();

        assert_eq!(view.count, 1);
        assert_eq!(view.items.unwrap()[0].railway_model, model);
    }

    #[test]
    fn it_should_refuse_an_item_whose_model_is_unknown() {
        let id = RailwayModelId::try_from("trn:railway-model:acme:1").unwrap();

        let result = WishlistView::with_items(wishlist_of(&id), vec![]);

        assert!(matches!(result, Err(DomainError::NotFound { .. })));
    }
}
