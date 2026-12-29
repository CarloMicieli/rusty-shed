use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::core::domain::currency::Currency;
use crate::core::domain::domain_error::{DomainError, RefusalReason};
use crate::wishlists::domain::wishlist_id::WishlistId;
use crate::wishlists::domain::wishlist_name::is_same_name;

/// Lightweight preview information for a wishlist.
///
/// Primarily used for list views where a full wishlist and its items are
/// not required. `total_value` maps a `Currency` to the summed amount
/// (stored in the DB as integer amounts, typically the smallest unit, e.g.
/// cents) for the wishlist items in that currency.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct WishlistPreview {
    pub id: WishlistId,
    pub name: String,
    pub notes: Option<String>,
    pub is_default: bool,
    /// Every item of the list, bought and ignored ones included.
    pub count: i64,
    /// The items still to buy or on order.
    pub open_count: i64,
    pub updated_at: NaiveDateTime,
    pub total_value: HashMap<Currency, i64>,
}

impl WishlistPreview {
    /// Checks that no other wishlist has a name, ignoring its case and the spaces around it.
    ///
    /// # Arguments
    /// - `wishlists`: every wishlist, which may include the one being named.
    /// - `id`: the wishlist being named.
    /// - `name`: the name to check.
    ///
    /// # Returns
    /// * `DomainError::Conflict` when another wishlist has the name.
    pub fn ensure_unique_name(
        wishlists: &[WishlistPreview],
        id: &WishlistId,
        name: &str,
    ) -> Result<(), DomainError> {
        let is_taken = wishlists
            .iter()
            .any(|other| other.id != *id && is_same_name(&other.name, name));

        if is_taken {
            return Err(DomainError::conflict(
                RefusalReason::DuplicateName,
                "A wishlist with this name already exists",
            ));
        }
        Ok(())
    }
}
