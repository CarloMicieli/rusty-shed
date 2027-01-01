use super::scenery_id::SceneryId;
use super::scenery_inventory_id::SceneryInventoryId;
use super::scenery_purchase::SceneryPurchase;
use super::scenery_purchase_id::SceneryPurchaseId;
use crate::core::domain::domain_error::DomainError;
use crate::core::domain::validation::{ensure_max_count, ensure_positive_count};

/// Changes to a [`SceneryInventory`] still to be stored (ADR 0007).
#[derive(Debug, Clone, PartialEq)]
pub enum SceneryInventoryEvent {
    Created,
    Renamed,
    /// The stock of a product was set; zero takes the product out.
    ItemQuantitySet {
        scenery_id: SceneryId,
        quantity: i64,
    },
    /// Units were added to the stock without a purchase.
    ItemAdded {
        scenery_id: SceneryId,
        quantity: i64,
    },
    PurchaseAdded {
        purchase: SceneryPurchase,
    },
    /// `previous` is the record `purchase` replaces.
    PurchaseUpdated {
        previous: SceneryPurchase,
        purchase: SceneryPurchase,
    },
    PurchaseRemoved {
        purchase: SceneryPurchase,
    },
}

/// Aggregate for a collection of scenery products and their purchases.
///
/// The stock itself is changed by the repository when it stores the events, so
/// it always moves in the same transaction as the purchases.
#[derive(Debug, Clone)]
pub struct SceneryInventory {
    pub id: SceneryInventoryId,
    pub name: String,
    pub description: Option<String>,
    pub purchases: Vec<SceneryPurchase>,
    pending_events: Vec<SceneryInventoryEvent>,
}

impl SceneryInventory {
    /// Creates a new inventory, to be stored on the next save.
    pub fn new(
        id: SceneryInventoryId,
        name: &str,
        description: Option<String>,
    ) -> Result<Self, DomainError> {
        let name = Self::valid_name(name)?;
        let description = description
            .map(|text| text.trim().to_string())
            .filter(|text| !text.is_empty());
        let mut inventory = Self::restore(id, name, description, Vec::new());
        inventory
            .pending_events
            .push(SceneryInventoryEvent::Created);
        Ok(inventory)
    }

    /// Rebuilds an inventory from storage.
    pub fn restore(
        id: SceneryInventoryId,
        name: String,
        description: Option<String>,
        purchases: Vec<SceneryPurchase>,
    ) -> Self {
        Self {
            id,
            name,
            description,
            purchases,
            pending_events: Vec::new(),
        }
    }

    pub fn pending_events(&self) -> &[SceneryInventoryEvent] {
        &self.pending_events
    }

    /// Clears the pending events once they are stored.
    pub fn clear_events(&mut self) {
        self.pending_events.clear();
    }

    pub fn rename(&mut self, name: &str) -> Result<(), DomainError> {
        self.name = Self::valid_name(name)?;
        self.pending_events.push(SceneryInventoryEvent::Renamed);
        Ok(())
    }

    /// Sets the stock of a product, regardless of its purchases.
    pub fn set_item_quantity(
        &mut self,
        scenery_id: SceneryId,
        quantity: i64,
    ) -> Result<(), DomainError> {
        if quantity < 0 {
            return Err(DomainError::validation_general(
                "Quantity cannot be negative",
            ));
        }
        ensure_max_count(quantity)?;
        self.pending_events
            .push(SceneryInventoryEvent::ItemQuantitySet {
                scenery_id,
                quantity,
            });
        Ok(())
    }

    /// Adds units to those already in stock, without a purchase.
    pub fn add_item(&mut self, scenery_id: SceneryId, quantity: i64) -> Result<(), DomainError> {
        ensure_positive_count(quantity)?;
        self.pending_events.push(SceneryInventoryEvent::ItemAdded {
            scenery_id,
            quantity,
        });
        Ok(())
    }

    pub fn add_purchase(&mut self, purchase: SceneryPurchase) -> Result<(), DomainError> {
        purchase.validate()?;
        self.purchases.push(purchase.clone());
        self.pending_events
            .push(SceneryInventoryEvent::PurchaseAdded { purchase });
        Ok(())
    }

    /// Replaces the purchase with the same id.
    pub fn update_purchase(&mut self, purchase: SceneryPurchase) -> Result<(), DomainError> {
        purchase.validate()?;
        let index = self.purchase_index(&purchase.id)?;
        let previous = std::mem::replace(&mut self.purchases[index], purchase.clone());
        self.pending_events
            .push(SceneryInventoryEvent::PurchaseUpdated { previous, purchase });
        Ok(())
    }

    pub fn remove_purchase(&mut self, id: &SceneryPurchaseId) -> Result<(), DomainError> {
        let index = self.purchase_index(id)?;
        let purchase = self.purchases.remove(index);
        self.pending_events
            .push(SceneryInventoryEvent::PurchaseRemoved { purchase });
        Ok(())
    }

    fn purchase_index(&self, id: &SceneryPurchaseId) -> Result<usize, DomainError> {
        self.purchases
            .iter()
            .position(|purchase| &purchase.id == id)
            .ok_or_else(|| DomainError::not_found("Scenery purchase", id.to_string()))
    }

    fn valid_name(name: &str) -> Result<String, DomainError> {
        match name.trim() {
            "" => Err(DomainError::validation_general("Name is required")),
            name => Ok(name.to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::domain::currency::Currency;
    use crate::core::domain::monetary_amount::MonetaryAmount;
    use chrono::NaiveDate;
    use pretty_assertions::assert_eq;

    fn purchase(quantity: i64, amount: i64) -> SceneryPurchase {
        SceneryPurchase {
            id: SceneryPurchaseId::default(),
            scenery_id: SceneryId::try_from("trn:scenery:faller:110100").unwrap(),
            quantity,
            price: MonetaryAmount::new(amount, Currency::EUR),
            seller_id: None,
            purchase_date: NaiveDate::from_ymd_opt(2024, 1, 2).unwrap(),
        }
    }

    fn inventory(purchases: Vec<SceneryPurchase>) -> SceneryInventory {
        SceneryInventory::restore(
            SceneryInventoryId::default(),
            "Village".to_string(),
            None,
            purchases,
        )
    }

    #[test]
    fn it_should_require_a_name() {
        let id = SceneryInventoryId::default();
        assert!(SceneryInventory::new(id.clone(), " ", None).is_err());
        let created = SceneryInventory::new(id, " Village ", Some(" ".to_string())).unwrap();
        assert_eq!(created.name, "Village");
        assert_eq!(created.description, None);
        assert_eq!(created.pending_events(), [SceneryInventoryEvent::Created]);
        assert!(inventory(vec![]).rename("").is_err());
    }

    #[test]
    fn it_should_keep_every_purchase_of_the_same_product() {
        let mut inventory = inventory(vec![]);
        for quantity in [1, 2, 1] {
            inventory.add_purchase(purchase(quantity, 100)).unwrap();
        }
        assert_eq!(inventory.purchases.len(), 3);
        assert_eq!(inventory.pending_events().len(), 3);
    }

    #[test]
    fn it_should_remember_the_replaced_purchase() {
        let original = purchase(3, 100);
        let changed = SceneryPurchase {
            quantity: 5,
            ..original.clone()
        };
        let mut inventory = inventory(vec![original.clone()]);
        inventory.update_purchase(changed.clone()).unwrap();
        assert_eq!(
            inventory.pending_events(),
            [SceneryInventoryEvent::PurchaseUpdated {
                previous: original,
                purchase: changed
            }]
        );
    }

    #[test]
    fn it_should_correct_a_purchase_stored_above_the_limit() {
        let original = purchase(99_999_999_999, 100);
        let corrected = SceneryPurchase {
            quantity: 1_000_000,
            ..original.clone()
        };
        let mut inventory = inventory(vec![original]);
        inventory.update_purchase(corrected.clone()).unwrap();
        assert_eq!(inventory.purchases, [corrected]);
    }

    #[test]
    fn it_should_reject_invalid_changes() {
        let original = purchase(3, 100);
        let mut inventory = inventory(vec![original.clone()]);
        assert!(inventory.add_purchase(purchase(0, 100)).is_err());
        assert!(inventory.add_purchase(purchase(1, 0)).is_err());
        assert!(inventory.add_purchase(purchase(1_000_001, 100)).is_err());
        assert!(inventory.update_purchase(purchase(1, 100)).is_err());
        assert!(
            inventory
                .remove_purchase(&SceneryPurchaseId::default())
                .is_err()
        );
        assert!(
            inventory
                .set_item_quantity(original.scenery_id.clone(), -1)
                .is_err()
        );
        assert!(
            inventory
                .set_item_quantity(original.scenery_id, 1_000_001)
                .is_err()
        );
        assert!(inventory.pending_events().is_empty());
    }
}
