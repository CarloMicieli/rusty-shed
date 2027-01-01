use super::track_id::TrackId;
use super::track_inventory_event::TrackInventoryEvent;
use super::track_inventory_id::TrackInventoryId;
use super::track_purchase::TrackPurchase;
use super::track_purchase_id::TrackPurchaseId;
use super::track_quantity::TrackQuantity;
use crate::core::domain::domain_error::DomainError;
use crate::core::domain::metadata::Metadata;
use crate::core::domain::validation::{ensure_max_count, ensure_positive_count};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::mem;

/// Aggregate representing a collection of track products owned or managed by
/// the application/user.
///
/// The `TrackInventory` holds the current quantities of track items (`inventory`),
/// a chronological `purchase_history` of acquisitions, a stable identifier
/// (`id`) and auxiliary `metadata` (for example timestamps or ownership info).
/// Use domain repositories and use-cases to construct and persist instances
/// rather than manipulating the struct directly.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct TrackInventory {
    /// Stable unique identifier for this inventory.
    pub id: TrackInventoryId,

    /// Human-readable name for this inventory.
    pub name: String,

    /// Optional detailed description for this inventory.
    pub description: Option<String>,

    /// Current quantities indexed by `TrackId`.
    ///
    /// The map holds the canonical `TrackId` key and the corresponding
    /// `TrackQuantity` value which contains the available amount for that
    /// track product.
    pub inventory: HashMap<TrackId, TrackQuantity>,

    /// Chronological list of purchases that contributed to this inventory.
    ///
    /// Use this to display acquisition history or to compute provenance and
    /// cost statistics.
    pub purchase_history: Vec<TrackPurchase>,

    /// Pending domain events emitted by this aggregate which infrastructure
    /// can consume to persist changes in an event-driven manner.
    ///
    /// Not serialized for persistence of the snapshot/state itself.
    #[serde(skip)]
    pub(crate) pending_events: Vec<TrackInventoryEvent>,

    /// Additional auxiliary metadata associated with the inventory record
    /// (for example timestamps, owner id or audit information).
    pub metadata: Metadata,
}

impl TrackInventory {
    /// Pulls all pending events from the aggregate and clears the local queue.
    /// Use by repositories or dispatchers to consume and persist emitted events.
    pub fn pull_events(&mut self) -> Vec<TrackInventoryEvent> {
        // Move the events out without cloning.
        mem::take(&mut self.pending_events)
    }

    /// Returns the pending events without consuming them.
    pub fn pending_events(&self) -> &[TrackInventoryEvent] {
        &self.pending_events
    }

    /// Clears all pending events after persistence succeeds.
    pub fn clear_events(&mut self) {
        self.pending_events.clear();
    }

    /// Append a domain event to the aggregate's pending queue.
    fn push_event(&mut self, ev: TrackInventoryEvent) {
        self.pending_events.push(ev);
    }

    /// Add a purchase to the aggregate's history and emit the corresponding
    /// domain event. The provided `purchase` is pushed into the
    /// `purchase_history` and a `PurchaseAdded` event is enqueued.
    pub fn add_purchase(&mut self, purchase: TrackPurchase) -> Result<(), DomainError> {
        purchase.validate()?;
        // Clone once so we can both store the purchase in history and move
        // the owned purchase into the event payload.
        self.purchase_history.push(purchase.clone());
        self.push_event(TrackInventoryEvent::PurchaseAdded { purchase });
        Ok(())
    }

    /// Replace the purchase having the same id as `purchase` and emit a
    /// `PurchaseUpdated` event.
    pub fn update_purchase(&mut self, purchase: TrackPurchase) -> Result<(), DomainError> {
        purchase.validate()?;
        let index = self.purchase_index(&purchase.track_purchase_id)?;
        let previous = mem::replace(&mut self.purchase_history[index], purchase.clone());
        self.push_event(TrackInventoryEvent::PurchaseUpdated { previous, purchase });
        Ok(())
    }

    /// Remove a purchase from the history and emit a `PurchaseRemoved` event.
    pub fn remove_purchase(&mut self, id: &TrackPurchaseId) -> Result<(), DomainError> {
        let index = self.purchase_index(id)?;
        let purchase = self.purchase_history.remove(index);
        self.push_event(TrackInventoryEvent::PurchaseRemoved { purchase });
        Ok(())
    }

    fn purchase_index(&self, id: &TrackPurchaseId) -> Result<usize, DomainError> {
        self.purchase_history
            .iter()
            .position(|p| &p.track_purchase_id == id)
            .ok_or_else(|| DomainError::not_found("Track purchase", id.to_string()))
    }

    /// Rename the inventory: update the `name` field and emit a `Renamed` event.
    pub fn rename(&mut self, new_name: String) {
        self.name = new_name.clone();
        self.push_event(TrackInventoryEvent::Renamed { name: new_name });
    }

    /// Set the quantity for a given `track_id`. If `quantity` is less than
    /// or equal to zero the entry is removed. The method updates the
    /// in-memory `inventory` map and emits an `ItemQuantitySet` event.
    pub fn set_item_quantity(
        &mut self,
        track_id: TrackId,
        quantity: i64,
    ) -> Result<(), DomainError> {
        ensure_max_count(quantity)?;
        if quantity <= 0 {
            self.inventory.remove(&track_id);
        } else {
            self.inventory.insert(
                track_id.clone(),
                TrackQuantity {
                    track_id: track_id.clone(),
                    quantity,
                },
            );
        }

        self.push_event(TrackInventoryEvent::ItemQuantitySet { track_id, quantity });
        Ok(())
    }

    /// Adds pieces to those already in stock, without a purchase.
    pub fn add_item(&mut self, track_id: TrackId, quantity: i64) -> Result<(), DomainError> {
        ensure_positive_count(quantity)?;
        let current = self.inventory.get(&track_id).map_or(0, |it| it.quantity);
        self.set_item_quantity(track_id, current + quantity)
    }

    /// Sets the required quantity for an inventory item.
    pub fn set_item_required(
        &mut self,
        track_id: TrackId,
        required: i64,
    ) -> Result<(), DomainError> {
        if required < 0 {
            return Err(DomainError::validation_general(
                "Required quantity cannot be negative",
            ));
        }
        ensure_max_count(required)?;

        self.push_event(TrackInventoryEvent::ItemRequiredSet { track_id, required });
        Ok(())
    }

    /// Construct a new `TrackInventory` aggregate with the provided identity,
    /// name and optional description. The returned aggregate will have a
    /// `Created` domain event enqueued in `pending_events` so repositories
    /// can apply an event-driven persistence strategy for new aggregates.
    pub fn new(id: TrackInventoryId, name: String, description: Option<String>) -> Self {
        let mut inventory = TrackInventory {
            id,
            name,
            description,
            inventory: HashMap::new(),
            purchase_history: Vec::new(),
            metadata: Metadata::default(),
            pending_events: Vec::new(),
        };

        inventory.push_event(TrackInventoryEvent::Created);

        inventory
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::accessories::domain::railway_tracks::track_id::TrackId;
    use crate::accessories::domain::railway_tracks::track_purchase::TrackPurchase;
    use crate::core::domain::currency::Currency;
    use crate::core::domain::monetary_amount::MonetaryAmount;
    use crate::sellers::domain::seller_id::SellerId;
    use chrono::NaiveDate;
    use pretty_assertions::assert_eq;

    #[test]
    fn it_should_new_emits_created_and_clears_on_pull() {
        let id = TrackInventoryId::default();
        let mut inv = TrackInventory::new(id, "Initial".to_string(), None);

        let events = inv.pull_events();
        assert_eq!(events.len(), 1);
        match &events[0] {
            TrackInventoryEvent::Created => {}
            other => panic!("expected Created event, got: {:?}", other),
        }

        // subsequent pulls return empty
        let again = inv.pull_events();
        assert!(again.is_empty());
    }

    #[test]
    fn it_should_rename_updates_name_and_emits_event() {
        let id = TrackInventoryId::default();
        let mut inv = TrackInventory::new(id, "Old".to_string(), None);

        inv.pull_events(); // consume Created

        inv.rename("New Name".to_string());
        assert_eq!(inv.name, "New Name");

        let events = inv.pull_events();
        assert_eq!(events.len(), 1);
        match &events[0] {
            TrackInventoryEvent::Renamed { name } => assert_eq!(name, "New Name"),
            other => panic!("expected Renamed event, got: {:?}", other),
        }
    }

    #[test]
    fn it_should_add_purchase_appends_and_emits() {
        let id = TrackInventoryId::default();
        let mut inv = TrackInventory::new(id, "Inv".to_string(), None);
        inv.pull_events();

        let purchase = TrackPurchase {
            track_purchase_id: TrackPurchaseId::default(),
            track_id: TrackId::try_from("trn:track:acme:60100").unwrap(),
            quantity: 3,
            price: MonetaryAmount::new(1000, Currency::EUR),
            seller_id: Some(SellerId::try_from("trn:seller:model-train-shop").unwrap()),
            purchase_date: NaiveDate::from_ymd_opt(2024, 1, 2).unwrap(),
        };

        inv.add_purchase(purchase.clone())
            .expect("purchase should be valid");

        assert!(
            inv.purchase_history
                .iter()
                .any(|p| p.track_id.to_string() == "trn:track:acme:60100" && p.quantity == 3)
        );

        let events = inv.pull_events();
        assert_eq!(events.len(), 1);
        match &events[0] {
            TrackInventoryEvent::PurchaseAdded { purchase: p } => assert_eq!(p.quantity, 3),
            other => panic!("expected PurchaseAdded event, got: {:?}", other),
        }
    }

    #[test]
    fn it_should_keep_required_quantity_events_in_the_pending_queue() {
        let id = TrackInventoryId::default();
        let mut inv = TrackInventory::new(id, "Inv".to_string(), None);
        inv.pull_events();

        inv.set_item_required(TrackId::try_from("trn:track:acme:60100").unwrap(), 3)
            .expect("required quantity should be valid");

        assert_eq!(inv.pending_events().len(), 1);
        inv.clear_events();
        assert!(inv.pending_events().is_empty());
    }

    #[test]
    fn it_should_reject_negative_required_quantity() {
        let id = TrackInventoryId::default();
        let mut inv = TrackInventory::new(id, "Inv".to_string(), None);
        inv.pull_events();

        let result = inv.set_item_required(TrackId::try_from("trn:track:acme:60100").unwrap(), -1);

        assert!(matches!(result, Err(DomainError::ValidationError { .. })));
        assert!(inv.pending_events().is_empty());
    }

    #[test]
    fn it_should_limit_the_quantities_of_an_item() {
        let mut inv = TrackInventory::new(TrackInventoryId::default(), "Inv".to_string(), None);
        inv.pull_events();
        let track_id = TrackId::try_from("trn:track:acme:60100").unwrap();

        let quantity = inv.set_item_quantity(track_id.clone(), 1_000_001);
        let required = inv.set_item_required(track_id.clone(), 1_000_001);

        assert!(matches!(quantity, Err(DomainError::ValidationError { .. })));
        assert!(matches!(required, Err(DomainError::ValidationError { .. })));
        assert!(inv.inventory.is_empty());
        assert!(inv.pending_events().is_empty());
        assert!(inv.set_item_quantity(track_id.clone(), 1_000_000).is_ok());
        assert!(inv.set_item_required(track_id.clone(), 1_000_000).is_ok());
        assert!(inv.set_item_required(track_id.clone(), 0).is_ok());
        assert!(inv.set_item_quantity(track_id, 0).is_ok());
    }

    fn purchase(quantity: i64, amount: i64) -> TrackPurchase {
        TrackPurchase {
            track_purchase_id: TrackPurchaseId::default(),
            track_id: TrackId::try_from("trn:track:acme:60100").unwrap(),
            quantity,
            price: MonetaryAmount::new(amount, Currency::EUR),
            seller_id: None,
            purchase_date: NaiveDate::from_ymd_opt(2024, 1, 2).unwrap(),
        }
    }

    fn inventory_with(purchase: &TrackPurchase) -> TrackInventory {
        let mut inv = TrackInventory::new(TrackInventoryId::default(), "Inv".to_string(), None);
        inv.add_purchase(purchase.clone())
            .expect("purchase should be valid");
        inv.pull_events();
        inv
    }

    #[test]
    fn it_should_update_purchase_and_keep_the_previous_one_in_the_event() {
        let original = purchase(3, 1000);
        let mut inv = inventory_with(&original);
        let changed = TrackPurchase {
            quantity: 5,
            ..original.clone()
        };

        inv.update_purchase(changed).expect("update should succeed");

        assert_eq!(inv.purchase_history[0].quantity, 5);
        assert!(matches!(
            inv.pending_events(),
            [TrackInventoryEvent::PurchaseUpdated { previous, purchase }]
                if previous.quantity == 3 && purchase.quantity == 5
        ));
    }

    #[test]
    fn it_should_remove_purchase_and_emit_event() {
        let original = purchase(3, 1000);
        let mut inv = inventory_with(&original);

        inv.remove_purchase(&original.track_purchase_id)
            .expect("remove should succeed");

        assert!(inv.purchase_history.is_empty());
        assert!(matches!(
            inv.pending_events(),
            [TrackInventoryEvent::PurchaseRemoved { .. }]
        ));
    }

    #[test]
    fn it_should_reject_changes_to_an_unknown_purchase() {
        let mut inv = inventory_with(&purchase(3, 1000));
        let unknown = purchase(1, 100);

        let removed = inv.remove_purchase(&unknown.track_purchase_id);
        let updated = inv.update_purchase(unknown);

        assert!(matches!(removed, Err(DomainError::NotFound { .. })));
        assert!(matches!(updated, Err(DomainError::NotFound { .. })));
        assert!(inv.pending_events().is_empty());
    }

    #[test]
    fn it_should_reject_invalid_quantity_and_price() {
        let original = purchase(3, 1000);
        let mut inv = inventory_with(&original);

        for (quantity, amount) in [(0, 1000), (1, 0), (1_000_001, 1000)] {
            let changed = TrackPurchase {
                quantity,
                price: MonetaryAmount::new(amount, Currency::EUR),
                ..original.clone()
            };
            let result = inv.update_purchase(changed);
            assert!(matches!(result, Err(DomainError::ValidationError { .. })));
            let result = inv.add_purchase(purchase(quantity, amount));
            assert!(matches!(result, Err(DomainError::ValidationError { .. })));
        }
        assert!(inv.pending_events().is_empty());
    }
}
