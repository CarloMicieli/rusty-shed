use serde::{Deserialize, Serialize};
use specta::Type;

/// Counts of records by entity type.
#[derive(Debug, Clone, Default, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RecordCounts {
    pub manufacturers: u32,
    pub railway_companies: u32,
    pub railway_models: u32,
    pub collection_items: u32,
    pub owned_rolling_stocks: u32,
    pub sellers: u32,
    pub maintenance_cards: u32,
    pub track_products: u32,
    pub track_inventories: u32,
    pub scenery_products: u32,
    pub scenery_inventories: u32,
    /// The products in the track and scenery inventories.
    pub inventory_items: u32,
    /// The purchases of the track and scenery inventories.
    pub inventory_purchases: u32,
    pub spare_products: u32,
    pub publications: u32,
    pub prototypes: u32,
    pub liveries: u32,
    pub formation_categories: u32,
    pub train_formations: u32,
    pub wishlists: u32,
    pub wishlist_items: u32,
    pub decoders: u32,
    pub decoder_purchases: u32,
    pub digital_rolling_stocks: u32,
    pub budget: u32,
    pub extra_budgets: u32,
}

impl RecordCounts {
    /// Create a new empty `RecordCounts`.
    pub fn new() -> Self {
        Self::default()
    }

    /// Get the total count of all records.
    pub fn total(&self) -> u32 {
        self.manufacturers
            + self.railway_companies
            + self.railway_models
            + self.collection_items
            + self.owned_rolling_stocks
            + self.sellers
            + self.maintenance_cards
            + self.track_products
            + self.track_inventories
            + self.scenery_products
            + self.scenery_inventories
            + self.inventory_items
            + self.inventory_purchases
            + self.spare_products
            + self.publications
            + self.prototypes
            + self.liveries
            + self.formation_categories
            + self.train_formations
            + self.wishlists
            + self.wishlist_items
            + self.decoders
            + self.decoder_purchases
            + self.digital_rolling_stocks
            + self.budget
            + self.extra_budgets
    }

    /// Add counts from another `RecordCounts` instance.
    pub fn add(&mut self, other: &RecordCounts) {
        self.manufacturers += other.manufacturers;
        self.railway_companies += other.railway_companies;
        self.railway_models += other.railway_models;
        self.collection_items += other.collection_items;
        self.owned_rolling_stocks += other.owned_rolling_stocks;
        self.sellers += other.sellers;
        self.maintenance_cards += other.maintenance_cards;
        self.track_products += other.track_products;
        self.track_inventories += other.track_inventories;
        self.scenery_products += other.scenery_products;
        self.scenery_inventories += other.scenery_inventories;
        self.inventory_items += other.inventory_items;
        self.inventory_purchases += other.inventory_purchases;
        self.spare_products += other.spare_products;
        self.publications += other.publications;
        self.prototypes += other.prototypes;
        self.liveries += other.liveries;
        self.formation_categories += other.formation_categories;
        self.train_formations += other.train_formations;
        self.wishlists += other.wishlists;
        self.wishlist_items += other.wishlist_items;
        self.decoders += other.decoders;
        self.decoder_purchases += other.decoder_purchases;
        self.digital_rolling_stocks += other.digital_rolling_stocks;
        self.budget += other.budget;
        self.extra_budgets += other.extra_budgets;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn it_should_total_the_record_counts() {
        let counts = RecordCounts {
            manufacturers: 1,
            railway_companies: 2,
            railway_models: 3,
            collection_items: 4,
            owned_rolling_stocks: 0,
            sellers: 5,
            maintenance_cards: 6,
            track_products: 7,
            track_inventories: 8,
            scenery_products: 9,
            scenery_inventories: 10,
            inventory_items: 0,
            inventory_purchases: 0,
            spare_products: 11,
            publications: 0,
            prototypes: 0,
            liveries: 0,
            formation_categories: 0,
            train_formations: 0,
            wishlists: 0,
            wishlist_items: 0,
            decoders: 0,
            decoder_purchases: 0,
            digital_rolling_stocks: 0,
            budget: 0,
            extra_budgets: 0,
        };
        assert_eq!(counts.total(), 66);
    }

    #[test]
    fn it_should_add_record_counts() {
        let mut counts1 = RecordCounts {
            manufacturers: 1,
            ..Default::default()
        };
        let counts2 = RecordCounts {
            manufacturers: 2,
            railway_companies: 3,
            ..Default::default()
        };
        counts1.add(&counts2);
        assert_eq!(counts1.manufacturers, 3);
        assert_eq!(counts1.railway_companies, 3);
    }
}
