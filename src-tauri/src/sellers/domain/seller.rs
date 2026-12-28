use crate::core::domain::address::Address;
use crate::core::domain::identifiers::Identifier;
use crate::core::domain::metadata::Metadata;
use crate::sellers::domain::favourite::{FavouriteStatus, SellerPurchaseCounts};
use crate::sellers::domain::seller_event::SellerEvent;
use crate::sellers::domain::seller_id::SellerId;
use crate::sellers::domain::seller_type::SellerType;
use serde::{Deserialize, Serialize};

/// Represents a seller (a shop, private seller or distributor) in the system.
///
/// This domain-level struct is used by application use-cases and persisted via
/// the sellers repository.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Seller {
    /// Strongly-typed seller identifier (format: `trn:seller:{slug}`).
    ///
    /// It comes from the first name of the seller and never changes, not even after a rename.
    pub id: SellerId,

    /// Human-readable seller name.
    pub name: String,

    /// The category/type of the seller (Shop, Private, Marketplace, ...).
    pub seller_type: SellerType,

    /// Optional contact email.
    pub email: Option<String>,

    /// Optional contact phone number.
    pub phone: Option<String>,

    /// Optional website URL (if available).
    pub website_url: Option<String>,

    /// Optional postal address structured as an `Address` domain value.
    ///
    /// When present this contains street, (extended) house number, city, region,
    /// postal code and country as a single value object.
    pub address: Option<Address>,

    /// Metadata about the seller (creation date, last modified, version, etc.).
    pub metadata: Metadata,

    /// Whether this seller is system-seeded (protected from deletion/rename).
    pub is_system_seeded: bool,

    /// Whether this seller is a favourite, and who may still change that.
    pub favourite: FavouriteStatus,

    /// Events produced by operations on the aggregate that have not yet been
    /// persisted/handled by a repository or unit of work.
    pub pending_events: Vec<SellerEvent>,
}

impl Seller {
    /// Pull and clear pending events for persistence.
    pub fn pull_events(&mut self) -> Vec<SellerEvent> {
        std::mem::take(&mut self.pending_events)
    }

    /// Adds the seller to the favourites, or removes it, because the user asked for it.
    pub fn set_favourite(&mut self, is_favourite: bool) {
        self.change_favourite(FavouriteStatus::from_flag(Some(is_favourite)));
    }

    /// Makes a seller the user buys from often a favourite, unless the user removed it before.
    pub fn favour_if_frequent(&mut self, counts: SellerPurchaseCounts) {
        if self.favourite == FavouriteStatus::Undecided && counts.is_frequent() {
            self.change_favourite(FavouriteStatus::Favourite);
        }
    }

    fn change_favourite(&mut self, status: FavouriteStatus) {
        if self.favourite == status {
            return;
        }
        self.favourite = status;
        self.pending_events.push(SellerEvent::FavouriteChanged {
            aggregate_id: self.id.clone(),
            status,
        });
    }

    /// Whether `name` differs from the name of this seller at most in case, spaces and
    /// punctuation, as `My Shop` and `my-shop` do.
    pub fn has_similar_name(&self, name: &str) -> bool {
        SellerId::new_from_parts(&[&self.name]) == SellerId::new_from_parts(&[name])
    }
}
