//! Points the wishlists of an archive, and their items, at the ones that are already here.
//!
//! A list with the same name has another id here when it was made on two devices, and so have the
//! items that both lists have.

use crate::backup::domain::WishlistRecord;
use sqlx::SqliteConnection;
use std::collections::HashSet;

/// Gives the lists and items that are here under another id the one they have here.
///
/// A list is recognised by its id or by exactly the same name, and an item by its id or by its
/// model in that list. A list can have several items of a model, so an item here stands for one
/// item of the archive only. The models must already have their local ids.
pub async fn use_local_wishlists(
    conn: &mut SqliteConnection,
    wishlists: &mut [WishlistRecord],
) -> Result<(), sqlx::Error> {
    // An item here with the id of one of the archive stands for that one, whatever its list
    let mut taken: HashSet<String> = wishlists
        .iter()
        .flat_map(|wishlist| &wishlist.items)
        .map(|item| item.id.clone())
        .collect();

    for wishlist in wishlists {
        let local_id: Option<String> = sqlx::query_scalar(
            "SELECT id FROM wishlists WHERE id = ?1 OR name = ?2 \
             ORDER BY id = ?1 DESC, rowid LIMIT 1",
        )
        .bind(&wishlist.id)
        .bind(&wishlist.name)
        .fetch_optional(&mut *conn)
        .await?;
        let Some(local_id) = local_id else {
            continue;
        };
        wishlist.id = local_id;

        for item in &mut wishlist.items {
            let is_here: bool =
                sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM wishlist_items WHERE id = ?)")
                    .bind(&item.id)
                    .fetch_one(&mut *conn)
                    .await?;
            if is_here {
                continue;
            }
            let same_model: Vec<String> = sqlx::query_scalar(
                "SELECT id FROM wishlist_items \
                 WHERE wishlist_id = ? AND railway_model_id = ? ORDER BY rowid",
            )
            .bind(&wishlist.id)
            .bind(&item.railway_model_id)
            .fetch_all(&mut *conn)
            .await?;
            if let Some(id) = same_model.into_iter().find(|id| !taken.contains(id)) {
                taken.insert(id.clone());
                item.id = id;
            }
        }
    }
    Ok(())
}
