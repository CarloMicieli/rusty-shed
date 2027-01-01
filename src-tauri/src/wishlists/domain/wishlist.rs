use crate::core::domain::MonetaryAmount;
use crate::core::domain::domain_error::{DomainError, RefusalReason};
use crate::core::domain::metadata::Metadata;
use crate::wishlists::domain::tracked_price::TrackedPrice;
use crate::wishlists::domain::tracked_price_id::TrackedPriceId;
use crate::wishlists::domain::wishlist_event::WishlistEvent;
use crate::wishlists::domain::wishlist_id::WishlistId;
use crate::wishlists::domain::wishlist_item::WishlistItem;
use crate::wishlists::domain::wishlist_item_id::WishlistItemId;
use crate::wishlists::domain::wishlist_priority::WishlistPriority;
use crate::wishlists::domain::wishlist_status::WishlistStatus;
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

/// Domain model representing a user's wishlist.
///
/// A `Wishlist` is a named collection of `WishlistItem`s. It carries
/// optional notes, a flag indicating whether it is the default list, and
/// a stable identifier used across the application. Business logic should
/// operate on this aggregate root when mutating the contained items.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Wishlist {
    /// Unique identifier for the wishlist.
    pub id: WishlistId,
    /// Human-readable name for the wishlist.
    pub name: String,
    /// Optional free-form notes attached to the wishlist.
    pub notes: Option<String>,
    /// Whether this wishlist is the default for the user.
    pub is_default: bool,
    /// Items contained in this wishlist.
    pub items: Vec<WishlistItem>,
    /// Events produced by operations on the aggregate that have not yet been
    /// persisted/handled by a repository or unit of work.
    #[serde(skip)]
    pub pending_events: Vec<WishlistEvent>,
    /// Metadata about the wishlist (creation date, last modified, etc.).
    #[serde(skip)]
    pub metadata: Metadata,
}

impl Wishlist {
    /// Emit an `ItemAdded` event and apply it to the in-memory state.
    pub fn add_item(&mut self, item: WishlistItem) {
        let ev = WishlistEvent::ItemAdded { item: item.clone() };
        self.pending_events.push(ev.clone());
        self.apply_event(&ev);
    }

    /// Validate and transition a wishlist item to the `Purchased` status.
    ///
    /// Returns `DomainError::BusinessRule` if the item is not found or is already
    /// in a terminal status (`Purchased` or `Ignored`).
    pub fn purchase_item(
        &mut self,
        item_id: &WishlistItemId,
        purchased_price: MonetaryAmount,
    ) -> Result<(), DomainError> {
        let item = self
            .items
            .iter()
            .find(|i| i.id == *item_id)
            .ok_or_else(|| DomainError::NotFound {
                id: crate::core::domain::ErrorId::generate(),
                resource: "WishlistItem".to_string(),
                identifier: item_id.to_string(),
            })?;

        if item.status != WishlistStatus::Wanted && item.status != WishlistStatus::OnOrder {
            return Err(DomainError::business_rule(
                RefusalReason::ItemNotWanted,
                "Item is not available for purchase".to_string(),
            ));
        }

        let ev = WishlistEvent::ItemPurchased {
            item_id: item_id.clone(),
            purchased_price,
        };
        self.pending_events.push(ev.clone());
        self.apply_event(&ev);
        Ok(())
    }

    /// Update one or more editable fields on a wishlist item.
    ///
    /// Returns `DomainError::Validation` if all patch fields are `None` (no-op).
    /// Returns `DomainError::Validation` if `added_date` is in the future.
    /// Returns `DomainError::NotFound` if the item does not exist in this wishlist.
    pub fn update_item(
        &mut self,
        item_id: &WishlistItemId,
        priority: Option<WishlistPriority>,
        status: Option<WishlistStatus>,
        desired_price: Option<Option<MonetaryAmount>>,
        added_date: Option<NaiveDate>,
        notes: Option<Option<String>>,
    ) -> Result<(), DomainError> {
        // At least one field must be provided.
        if priority.is_none()
            && status.is_none()
            && desired_price.is_none()
            && added_date.is_none()
            && notes.is_none()
        {
            return Err(DomainError::validation(
                "At least one field must be provided to update".to_string(),
            ));
        }

        // Reject future dates.
        if let Some(date) = added_date {
            let today = chrono::Local::now().date_naive();
            if date > today {
                return Err(DomainError::validation(
                    "Added date must not be in the future".to_string(),
                ));
            }
        }

        // Verify item exists.
        self.items
            .iter()
            .find(|i| i.id == *item_id)
            .ok_or_else(|| DomainError::NotFound {
                id: crate::core::domain::ErrorId::generate(),
                resource: "WishlistItem".to_string(),
                identifier: item_id.to_string(),
            })?;

        let ev = WishlistEvent::ItemUpdated {
            item_id: item_id.clone(),
            priority,
            status,
            desired_price,
            added_date,
            notes,
        };
        self.pending_events.push(ev.clone());
        self.apply_event(&ev);
        Ok(())
    }

    /// Record the price a seller asks for an item, and return the item with it.
    ///
    /// The estimated price and the prices already tracked are left as they are.
    ///
    /// Returns `DomainError::Validation` if the price is not positive or the date is in the future.
    /// Returns `DomainError::NotFound` if the item does not exist in this wishlist.
    pub fn track_price(
        &mut self,
        item_id: &WishlistItemId,
        tracked_price: TrackedPrice,
    ) -> Result<WishlistItem, DomainError> {
        if tracked_price.price.amount <= 0 {
            return Err(DomainError::validation(
                "Tracked price must be greater than zero".to_string(),
            ));
        }
        if tracked_price.observed_on > chrono::Local::now().date_naive() {
            return Err(DomainError::validation(
                "Tracked price date must not be in the future".to_string(),
            ));
        }
        self.find_item(item_id)?;

        let ev = WishlistEvent::PriceTracked {
            item_id: item_id.clone(),
            tracked_price,
        };
        self.apply_event(&ev);
        self.pending_events.push(ev);
        self.find_item(item_id).cloned()
    }

    /// Delete a tracked price from an item, and return the item without it.
    ///
    /// Returns `DomainError::NotFound` if the item or the tracked price does not exist.
    pub fn remove_tracked_price(
        &mut self,
        item_id: &WishlistItemId,
        price_id: &TrackedPriceId,
    ) -> Result<WishlistItem, DomainError> {
        let item = self.find_item(item_id)?;
        if !item.tracked_prices.iter().any(|p| p.id == *price_id) {
            return Err(DomainError::NotFound {
                id: crate::core::domain::ErrorId::generate(),
                resource: "TrackedPrice".to_string(),
                identifier: price_id.to_string(),
            });
        }

        let ev = WishlistEvent::TrackedPriceRemoved {
            item_id: item_id.clone(),
            price_id: price_id.clone(),
        };
        self.apply_event(&ev);
        self.pending_events.push(ev);
        self.find_item(item_id).cloned()
    }

    fn find_item(&self, item_id: &WishlistItemId) -> Result<&WishlistItem, DomainError> {
        self.items
            .iter()
            .find(|i| i.id == *item_id)
            .ok_or_else(|| DomainError::NotFound {
                id: crate::core::domain::ErrorId::generate(),
                resource: "WishlistItem".to_string(),
                identifier: item_id.to_string(),
            })
    }

    /// Emit a `Renamed` event and apply it to the aggregate state.
    pub fn rename(&mut self, name: &str) {
        let ev = WishlistEvent::Renamed {
            name: name.to_string(),
        };
        self.pending_events.push(ev.clone());
        self.apply_event(&ev);
    }

    /// Apply an event to the aggregate's in-memory state.
    fn apply_event(&mut self, event: &WishlistEvent) {
        match event {
            WishlistEvent::Created {
                name,
                notes,
                is_default,
            } => {
                self.name = name.clone();
                self.notes = notes.clone();
                self.is_default = *is_default;
            }
            WishlistEvent::Renamed { name } => self.name = name.clone(),
            WishlistEvent::ItemAdded { item } => self.items.push(item.clone()),
            WishlistEvent::ItemRemoved { item_id } => {
                self.items.retain(|i| i.id != *item_id);
            }
            WishlistEvent::ItemMoved {
                item_id,
                destination: _,
            } => {
                // Movement between wishlists is primarily a repository concern
                // (it involves two aggregates/rows). At the aggregate level we
                // remove the item when moved out.
                self.items.retain(|i| i.id != *item_id);
            }
            WishlistEvent::MarkedDefault { is_default } => self.is_default = *is_default,
            WishlistEvent::ItemPurchased {
                item_id,
                purchased_price,
            } => self.apply_item_purchased(item_id, purchased_price),
            WishlistEvent::ItemUpdated {
                item_id,
                priority,
                status,
                desired_price,
                added_date,
                notes,
            } => {
                self.apply_item_updated(item_id, priority, status, desired_price, added_date, notes)
            }
            WishlistEvent::PriceTracked {
                item_id,
                tracked_price,
            } => self.apply_price_tracked(item_id, tracked_price),
            WishlistEvent::TrackedPriceRemoved { item_id, price_id } => {
                if let Some(item) = self.items.iter_mut().find(|i| i.id == *item_id) {
                    item.tracked_prices.retain(|p| p.id != *price_id);
                }
            }
        }
    }

    /// Keeps the most recent price first; on the same day, the last one entered.
    fn apply_price_tracked(&mut self, item_id: &WishlistItemId, tracked_price: &TrackedPrice) {
        if let Some(item) = self.items.iter_mut().find(|i| i.id == *item_id) {
            let position = item
                .tracked_prices
                .partition_point(|p| p.observed_on > tracked_price.observed_on);
            item.tracked_prices.insert(position, tracked_price.clone());
        }
    }

    fn apply_item_purchased(&mut self, item_id: &WishlistItemId, purchased_price: &MonetaryAmount) {
        if let Some(item) = self.items.iter_mut().find(|i| i.id == *item_id) {
            item.status = WishlistStatus::Purchased;
            // Zero means that the price is not known
            item.purchased_price = Some(purchased_price.clone()).filter(|price| price.amount != 0);
        }
    }

    fn apply_item_updated(
        &mut self,
        item_id: &WishlistItemId,
        priority: &Option<WishlistPriority>,
        status: &Option<WishlistStatus>,
        desired_price: &Option<Option<MonetaryAmount>>,
        added_date: &Option<NaiveDate>,
        notes: &Option<Option<String>>,
    ) {
        if let Some(item) = self.items.iter_mut().find(|i| i.id == *item_id) {
            if let Some(p) = priority {
                item.priority = p.clone();
            }
            if let Some(s) = status {
                item.status = s.clone();
            }
            match desired_price {
                Some(Some(price)) => item.desired_price = Some(price.clone()),
                Some(None) => item.desired_price = None,
                None => {}
            }
            if let Some(d) = added_date {
                item.added_date = *d;
            }
            if let Some(n) = notes {
                item.notes = n.clone();
            }
        }
    }

    /// Retrieve and clear pending events for persistence.
    pub fn drain_events(&mut self) -> Vec<WishlistEvent> {
        std::mem::take(&mut self.pending_events)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::domain::Currency;
    use crate::wishlists::domain::wishlist_priority::WishlistPriority;
    use chrono::NaiveDate;
    use pretty_assertions::assert_eq;

    fn make_item(id: &str) -> WishlistItem {
        WishlistItem {
            id: WishlistItemId::try_from(id).unwrap(),
            railway_model_id: crate::catalog::domain::railway_model::RailwayModelId::try_from(
                "trn:railway-model:acme:test",
            )
            .unwrap(),
            priority: WishlistPriority::Normal,
            status: WishlistStatus::Wanted,
            added_date: NaiveDate::from_ymd_opt(2025, 1, 1).unwrap(),
            removed_date: None,
            notes: None,
            desired_price: None,
            purchased_price: None,
            tracked_prices: vec![],
        }
    }

    fn make_wishlist(item: WishlistItem) -> Wishlist {
        Wishlist {
            id: WishlistId::try_from("trn:wishlist:11111111-1111-1111-1111-111111111111").unwrap(),
            name: "Test".to_string(),
            notes: None,
            is_default: false,
            items: vec![item],
            pending_events: vec![],
            metadata: crate::core::domain::metadata::Metadata::default(),
        }
    }

    #[test]
    fn it_should_change_the_priority_of_an_item() {
        let item_id_str = "trn:wishlist-item:22222222-2222-2222-2222-222222222222";
        let item = make_item(item_id_str);
        let item_id = item.id.clone();
        let mut wishlist = make_wishlist(item);

        wishlist
            .update_item(
                &item_id,
                Some(WishlistPriority::High),
                None,
                None,
                None,
                None,
            )
            .expect("update should succeed");

        let updated = wishlist.items.iter().find(|i| i.id == item_id).unwrap();
        assert_eq!(updated.priority, WishlistPriority::High);
        assert_eq!(wishlist.pending_events.len(), 1);
    }

    #[test]
    fn it_should_return_a_validation_error_when_nothing_is_updated() {
        let item_id_str = "trn:wishlist-item:22222222-2222-2222-2222-222222222222";
        let item = make_item(item_id_str);
        let item_id = item.id.clone();
        let mut wishlist = make_wishlist(item);

        let result = wishlist.update_item(&item_id, None, None, None, None, None);
        assert!(matches!(result, Err(DomainError::Validation { .. })));
    }

    #[test]
    fn it_should_reject_a_future_date() {
        let item_id_str = "trn:wishlist-item:22222222-2222-2222-2222-222222222222";
        let item = make_item(item_id_str);
        let item_id = item.id.clone();
        let mut wishlist = make_wishlist(item);

        // Use a date far in the future
        let future_date = NaiveDate::from_ymd_opt(2099, 12, 31).unwrap();
        let result = wishlist.update_item(&item_id, None, None, None, Some(future_date), None);
        assert!(matches!(result, Err(DomainError::Validation { .. })));
    }

    #[test]
    fn it_should_clear_the_desired_price() {
        let item_id_str = "trn:wishlist-item:22222222-2222-2222-2222-222222222222";
        let mut item = make_item(item_id_str);
        item.desired_price = Some(MonetaryAmount::new(
            1000,
            Currency::from_code("EUR").unwrap(),
        ));
        let item_id = item.id.clone();
        let mut wishlist = make_wishlist(item);

        wishlist
            .update_item(&item_id, None, None, Some(None), None, None)
            .expect("clearing price should succeed");

        let updated = wishlist.items.iter().find(|i| i.id == item_id).unwrap();
        assert!(updated.desired_price.is_none());
    }

    #[test]
    fn it_should_set_and_then_clear_notes() {
        let item = make_item("trn:wishlist-item:22222222-2222-2222-2222-222222222222");
        let item_id = item.id.clone();
        let mut wishlist = make_wishlist(item);

        let notes = Some("With sound".to_string());
        wishlist
            .update_item(&item_id, None, None, None, None, Some(notes.clone()))
            .expect("setting notes should succeed");
        assert_eq!(wishlist.items[0].notes, notes);

        wishlist
            .update_item(&item_id, None, None, None, None, Some(None))
            .expect("clearing notes should succeed");
        assert_eq!(wishlist.items[0].notes, None);
    }

    fn tracked(id: u8, amount: i64, day: u32) -> TrackedPrice {
        TrackedPrice {
            id: TrackedPriceId::try_from(
                format!("trn:tracked-price:00000000-0000-0000-0000-0000000000{id:02}").as_str(),
            )
            .unwrap(),
            seller_id: crate::sellers::domain::seller_id::SellerId::try_from("trn:seller:shop")
                .unwrap(),
            price: MonetaryAmount::new(amount, Currency::EUR),
            observed_on: NaiveDate::from_ymd_opt(2025, 3, day).unwrap(),
        }
    }

    #[test]
    fn it_should_keep_the_price_history_and_the_estimate() {
        let mut item = make_item("trn:wishlist-item:22222222-2222-2222-2222-222222222222");
        item.desired_price = Some(MonetaryAmount::new(25000, Currency::EUR));
        let item_id = item.id.clone();
        let mut wishlist = make_wishlist(item);

        for entry in [
            tracked(1, 23500, 10),
            tracked(2, 22000, 5),
            tracked(3, 25000, 10),
        ] {
            wishlist.track_price(&item_id, entry).expect("tracked");
        }

        let item = &wishlist.items[0];
        let amounts: Vec<i64> = item.tracked_prices.iter().map(|p| p.price.amount).collect();
        assert_eq!(amounts, [25000, 23500, 22000]);
        assert_eq!(
            item.desired_price,
            Some(MonetaryAmount::new(25000, Currency::EUR))
        );
        assert_eq!(wishlist.pending_events.len(), 3);
    }

    #[test]
    fn it_should_reject_invalid_price_entries() {
        let item = make_item("trn:wishlist-item:22222222-2222-2222-2222-222222222222");
        let item_id = item.id.clone();
        let mut wishlist = make_wishlist(item);

        let mut future = tracked(1, 100, 1);
        future.observed_on = NaiveDate::from_ymd_opt(2099, 12, 31).unwrap();
        for entry in [tracked(1, 0, 1), tracked(1, -5, 1), future] {
            let result = wishlist.track_price(&item_id, entry);
            assert!(matches!(result, Err(DomainError::Validation { .. })));
        }

        let result = wishlist.track_price(&WishlistItemId::default(), tracked(1, 100, 1));
        assert!(matches!(result, Err(DomainError::NotFound { .. })));
        assert!(wishlist.pending_events.is_empty());
    }

    #[test]
    fn it_should_remove_only_that_tracked_price() {
        let mut item = make_item("trn:wishlist-item:22222222-2222-2222-2222-222222222222");
        item.tracked_prices = vec![tracked(1, 23500, 10), tracked(2, 22000, 5)];
        let item_id = item.id.clone();
        let mut wishlist = make_wishlist(item);

        let first = tracked(1, 23500, 10).id;
        let item = wishlist
            .remove_tracked_price(&item_id, &first)
            .expect("removed");
        assert_eq!(item.tracked_prices, [tracked(2, 22000, 5)]);

        let again = wishlist.remove_tracked_price(&item_id, &first);
        assert!(matches!(again, Err(DomainError::NotFound { .. })));
        assert_eq!(wishlist.pending_events.len(), 1);
    }
}
