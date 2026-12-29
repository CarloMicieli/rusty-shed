use crate::core::domain::Language;
use crate::core::domain::currency::Currency;
use crate::core::domain::domain_error::DomainError;
use crate::core::infrastructure::WithDomainContext;
use crate::core::infrastructure::unit_of_work::SqliteUnitOfWork;
use crate::wishlists::domain::repository::{WishlistRepository, WishlistUowExt};
use crate::wishlists::domain::tracked_price::TrackedPrice;
use crate::wishlists::domain::tracked_price_id::TrackedPriceId;
use crate::wishlists::domain::wishlist::Wishlist;
use crate::wishlists::domain::wishlist_event::WishlistEvent;
use crate::wishlists::domain::wishlist_id::WishlistId;
use crate::wishlists::domain::wishlist_item::WishlistItem;
use crate::wishlists::domain::wishlist_item_id::WishlistItemId;
use crate::wishlists::domain::wishlist_preview::WishlistPreview;
use crate::wishlists::domain::wishlist_priority::WishlistPriority;
use crate::wishlists::domain::wishlist_railway_model::WishlistRailwayModel;
use crate::wishlists::domain::wishlist_status::WishlistStatus;
use crate::wishlists::infrastructure::database;
use crate::wishlists::infrastructure::entities::{
    WishlistItemRow, WishlistPreviewAggregateRow, WishlistRow,
};
use anyhow::Error as AnyhowError;
use std::collections::HashMap;
use std::convert::TryFrom;

pub struct SqliteWishlistRepository<'conn> {
    /// A mutable reference to the database connection/executor.
    executor: &'conn mut sqlx::SqliteConnection,
}

impl<'conn> SqliteWishlistRepository<'conn> {
    /// Creates a new repository instance using the provided executor.
    pub fn new(executor: &'conn mut sqlx::SqliteConnection) -> Self {
        Self { executor }
    }

    fn priority_to_db(priority: &WishlistPriority) -> &'static str {
        match priority {
            WishlistPriority::Low => "LOW",
            WishlistPriority::Normal => "NORMAL",
            WishlistPriority::High => "HIGH",
        }
    }

    fn status_to_db(status: &WishlistStatus) -> &'static str {
        match status {
            WishlistStatus::Wanted => "WANTED",
            WishlistStatus::OnOrder => "ON_ORDER",
            WishlistStatus::Purchased => "PURCHASED",
            WishlistStatus::Ignored => "IGNORED",
        }
    }

    fn ensure_affected(
        affected: u64,
        resource: &str,
        identifier: String,
    ) -> Result<(), DomainError> {
        if affected == 0 {
            return Err(DomainError::NotFound {
                id: crate::core::domain::ErrorId::generate(),
                resource: resource.to_string(),
                identifier,
            });
        }
        Ok(())
    }

    fn map_price_update(
        desired_price: &Option<Option<crate::core::domain::MonetaryAmount>>,
    ) -> database::PriceUpdate {
        match desired_price {
            None => database::PriceUpdate {
                mode: 0,
                amount: None,
                currency: None,
            },
            Some(None) => database::PriceUpdate {
                mode: 1,
                amount: None,
                currency: None,
            },
            Some(Some(ma)) => database::PriceUpdate {
                mode: 2,
                amount: Some(ma.amount),
                currency: Some(ma.currency.to_code().to_string()),
            },
        }
    }

    fn parse_totals_by_currency(
        totals_by_currency: Option<&str>,
    ) -> Result<HashMap<Currency, i64>, DomainError> {
        let mut totals = HashMap::with_capacity(2);

        let Some(raw) = totals_by_currency else {
            return Ok(totals);
        };

        if raw.trim().is_empty() {
            return Err(DomainError::validation(
                "Serialized wishlist totals must not be empty".to_string(),
            ));
        }

        for pair in raw.split('|') {
            let mut parts = pair.split(':');
            let currency_code = parts.next().unwrap_or_default().trim();
            let amount_str = parts.next().unwrap_or_default().trim();
            if parts.next().is_some() || currency_code.is_empty() || amount_str.is_empty() {
                return Err(DomainError::validation(
                    "Malformed serialized wishlist total".to_string(),
                ));
            }

            let amount = amount_str
                .parse::<i64>()
                .map_err(|e| DomainError::validation(e.to_string()))?;
            if amount < 0 {
                return Err(DomainError::validation(
                    "Wishlist totals must not be negative".to_string(),
                ));
            }

            let currency = Currency::from_code(currency_code)
                .map_err(|e| DomainError::validation(e.to_string()))?;

            if totals.insert(currency, amount).is_some() {
                return Err(DomainError::validation(
                    "Duplicate currency in serialized wishlist totals".to_string(),
                ));
            }
        }

        Ok(totals)
    }

    /// Handle a single `WishlistEvent` by performing the corresponding
    /// repository/database operation. This uses an exhaustive match to
    /// guarantee every event variant is handled.
    pub async fn handle_event(
        &mut self,
        wishlist_id: &WishlistId,
        event: &WishlistEvent,
    ) -> Result<(), DomainError> {
        match event {
            WishlistEvent::Created {
                name,
                notes,
                is_default,
            } => {
                self.apply_created_event(wishlist_id, name, notes.as_deref(), *is_default)
                    .await
            }
            WishlistEvent::Renamed { name } => self.apply_renamed_event(wishlist_id, name).await,
            WishlistEvent::ItemAdded { item } => self.add_item(wishlist_id, item).await,
            WishlistEvent::ItemRemoved { item_id } => self.remove_item(item_id).await,
            WishlistEvent::ItemMoved {
                item_id,
                destination,
            } => self.move_item(item_id, destination).await,
            WishlistEvent::ItemPurchased {
                item_id,
                purchased_price,
            } => {
                self.apply_item_purchased_event(item_id, purchased_price)
                    .await
            }
            WishlistEvent::MarkedDefault { is_default } => {
                self.apply_marked_default_event(wishlist_id, *is_default)
                    .await
            }
            WishlistEvent::ItemUpdated {
                item_id,
                priority,
                status,
                desired_price,
                added_date,
                notes,
            } => {
                self.apply_item_updated_event(
                    item_id,
                    priority,
                    status,
                    desired_price,
                    *added_date,
                    notes,
                )
                .await
            }
            WishlistEvent::PriceTracked {
                item_id,
                tracked_price,
            } => self.apply_price_tracked_event(item_id, tracked_price).await,
            WishlistEvent::TrackedPriceRemoved { item_id, price_id } => {
                self.apply_tracked_price_removed_event(item_id, price_id)
                    .await
            }
        }
    }

    async fn apply_created_event(
        &mut self,
        wishlist_id: &WishlistId,
        name: &str,
        notes: Option<&str>,
        is_default: bool,
    ) -> Result<(), DomainError> {
        let affected =
            database::update_wishlist_details(&mut *self.executor, wishlist_id, name, notes)
                .await
                .with_domain_context("Error applying wishlist creation event")?;

        if affected == 0 {
            return Err(DomainError::NotFound {
                id: crate::core::domain::ErrorId::generate(),
                resource: "Wishlist".to_string(),
                identifier: wishlist_id.to_string(),
            });
        }

        self.apply_default_toggle(wishlist_id, is_default, "creation event")
            .await
    }

    async fn apply_renamed_event(
        &mut self,
        wishlist_id: &WishlistId,
        name: &str,
    ) -> Result<(), DomainError> {
        let affected = database::update_wishlist_name(&mut *self.executor, wishlist_id, name)
            .await
            .with_domain_context("Error renaming wishlist from event")?;
        if affected == 0 {
            return Err(DomainError::NotFound {
                id: crate::core::domain::ErrorId::generate(),
                resource: "Wishlist".to_string(),
                identifier: wishlist_id.to_string(),
            });
        }
        Ok(())
    }

    async fn apply_item_purchased_event(
        &mut self,
        item_id: &WishlistItemId,
        purchased_price: &crate::core::domain::MonetaryAmount,
    ) -> Result<(), DomainError> {
        let affected = database::mark_item_purchased(&mut *self.executor, item_id, purchased_price)
            .await
            .with_domain_context("Error marking wishlist item as purchased")?;
        Self::ensure_affected(affected, "WishlistItem", item_id.to_string())?;
        database::touch_wishlist_updated_at_for_item(&mut *self.executor, item_id)
            .await
            .with_domain_context("Error updating wishlist timestamp after item purchase")?;
        Ok(())
    }

    async fn apply_marked_default_event(
        &mut self,
        wishlist_id: &WishlistId,
        is_default: bool,
    ) -> Result<(), DomainError> {
        self.apply_default_toggle(wishlist_id, is_default, "event")
            .await
    }

    async fn apply_item_updated_event(
        &mut self,
        item_id: &WishlistItemId,
        priority: &Option<WishlistPriority>,
        status: &Option<WishlistStatus>,
        desired_price: &Option<Option<crate::core::domain::MonetaryAmount>>,
        added_date: Option<chrono::NaiveDate>,
        notes: &Option<Option<String>>,
    ) -> Result<(), DomainError> {
        let priority_str = priority
            .as_ref()
            .map(|p| Self::priority_to_db(p).to_string());
        let status_str = status.as_ref().map(|s| Self::status_to_db(s).to_string());
        let price = Self::map_price_update(desired_price);

        let affected = database::update_wishlist_item_fields(
            &mut *self.executor,
            item_id,
            priority_str,
            status_str,
            price,
            added_date,
            notes.clone(),
        )
        .await
        .with_domain_context("Error updating wishlist item fields")?;

        Self::ensure_affected(affected, "WishlistItem", item_id.to_string())?;
        database::touch_wishlist_updated_at_for_item(&mut *self.executor, item_id)
            .await
            .with_domain_context("Error updating wishlist timestamp after item update")?;

        Ok(())
    }

    async fn apply_price_tracked_event(
        &mut self,
        item_id: &WishlistItemId,
        tracked_price: &TrackedPrice,
    ) -> Result<(), DomainError> {
        database::insert_tracked_price(&mut *self.executor, item_id, tracked_price)
            .await
            .with_domain_context("Error inserting tracked price")?;
        database::touch_wishlist_updated_at_for_item(&mut *self.executor, item_id)
            .await
            .with_domain_context("Error updating wishlist timestamp after tracking a price")
    }

    async fn apply_tracked_price_removed_event(
        &mut self,
        item_id: &WishlistItemId,
        price_id: &TrackedPriceId,
    ) -> Result<(), DomainError> {
        let affected = database::delete_tracked_price(&mut *self.executor, item_id, price_id)
            .await
            .with_domain_context("Error deleting tracked price")?;
        Self::ensure_affected(affected, "TrackedPrice", price_id.to_string())?;
        database::touch_wishlist_updated_at_for_item(&mut *self.executor, item_id)
            .await
            .with_domain_context("Error updating wishlist timestamp after deleting a price")
    }

    async fn apply_default_toggle(
        &mut self,
        wishlist_id: &WishlistId,
        is_default: bool,
        context: &str,
    ) -> Result<(), DomainError> {
        if is_default {
            let affected = database::set_default_wishlist(&mut *self.executor, wishlist_id)
                .await
                .with_domain_context(format!("Error setting default wishlist from {context}"))?;
            Self::ensure_affected(affected, "Wishlist", wishlist_id.to_string())?;
        } else {
            let affected = database::unset_default_wishlist(&mut *self.executor, wishlist_id)
                .await
                .with_domain_context(format!("Error unsetting default wishlist from {context}"))?;
            Self::ensure_affected(affected, "Wishlist", wishlist_id.to_string())?;
        }

        Ok(())
    }
}

#[async_trait::async_trait]
impl<'conn> WishlistRepository for SqliteWishlistRepository<'conn> {
    /// Executes the SQLite-specific logic to fetch a wishlist by its ID.
    async fn find_by_id(&mut self, id: &WishlistId) -> Result<Option<Wishlist>, DomainError> {
        let wishlist_row = database::find_wishlist_by_id(&mut *self.executor, id)
            .await
            .with_domain_context("Error finding wishlist by id")?;

        let wishlist_row = match wishlist_row {
            Some(row) => row,
            None => return Ok(None),
        };

        let wishlist_item_rows = database::find_wishlist_items_by_id(&mut *self.executor, id)
            .await
            .with_domain_context("Error finding wishlist items by wishlist id")?;

        let mut tracked_prices: HashMap<String, Vec<TrackedPrice>> = HashMap::new();
        for row in database::find_tracked_prices_by_wishlist_id(&mut *self.executor, id)
            .await
            .with_domain_context("Error finding tracked prices by wishlist id")?
        {
            let item_id = row.wishlist_item_id.clone();
            let tracked_price = TrackedPrice::try_from(row)
                .map_err(|e: AnyhowError| DomainError::validation(e.to_string()))?;
            tracked_prices
                .entry(item_id)
                .or_default()
                .push(tracked_price);
        }

        let mut wishlist = Wishlist::try_from(wishlist_row)
            .map_err(|e: AnyhowError| DomainError::validation(e.to_string()))?;

        for item_row in wishlist_item_rows {
            let mut item = WishlistItem::try_from(item_row)
                .map_err(|e: AnyhowError| DomainError::validation(e.to_string()))?;
            item.tracked_prices = tracked_prices.remove(item.id.as_ref()).unwrap_or_default();
            wishlist.add_item(item);
        }

        // Hydration via add_item generates ItemAdded events; discard them so
        // that save_wishlist only processes real domain events emitted after load.
        wishlist.drain_events();

        Ok(Some(wishlist))
    }

    async fn find_railway_models(
        &mut self,
        id: &WishlistId,
        lang: Language,
    ) -> Result<Vec<WishlistRailwayModel>, DomainError> {
        database::find_railway_models_by_wishlist_id(&mut *self.executor, id, lang)
            .await
            .with_domain_context("Error finding the models of a wishlist")
    }

    async fn find_wishlists(&mut self) -> Result<Vec<WishlistPreview>, DomainError> {
        let rows: Vec<WishlistPreviewAggregateRow> =
            database::find_wishlist_previews(&mut *self.executor)
                .await
                .with_domain_context("Error fetching wishlist previews")?;

        let mut previews = Vec::with_capacity(rows.len());

        for row in rows {
            let wishlist_id = WishlistId::try_from(row.wishlist_id.as_str())
                .map_err(|e| DomainError::validation(e.to_string()))?;

            previews.push(WishlistPreview {
                id: wishlist_id,
                name: row.name,
                notes: row.notes,
                is_default: row.is_default != 0,
                count: row.item_count,
                open_count: row.open_item_count,
                updated_at: row.updated_at,
                total_value: Self::parse_totals_by_currency(row.totals_by_currency.as_deref())?,
            });
        }

        Ok(previews)
    }

    async fn create_wishlist(&mut self, wishlist: &Wishlist) -> Result<(), DomainError> {
        // Use wishlist.metadata values for deterministic timestamps and version
        let row = WishlistRow {
            id: wishlist.id.to_string(),
            name: wishlist.name.clone(),
            notes: wishlist.notes.clone(),
            is_default: if wishlist.is_default { 1 } else { 0 },
            version: i64::from(wishlist.metadata.version),
            created_at: wishlist.metadata.created_at.naive_utc(),
            updated_at: wishlist.metadata.updated_at.naive_utc(),
        };

        database::insert_wishlist(&mut *self.executor, row)
            .await
            .with_domain_context("Error inserting wishlist")?;

        if wishlist.is_default {
            self.handle_event(
                &wishlist.id,
                &WishlistEvent::MarkedDefault { is_default: true },
            )
            .await?;
        }

        // Apply any pending domain events emitted by the aggregate.
        for ev in &wishlist.pending_events {
            self.handle_event(&wishlist.id, ev).await?;
        }
        Ok(())
    }

    async fn save_wishlist(&mut self, wishlist: &mut Wishlist) -> Result<(), DomainError> {
        let exists = database::wishlist_exists(&mut *self.executor, &wishlist.id)
            .await
            .with_domain_context("Error checking wishlist existence")?;

        if !exists {
            return Err(DomainError::NotFound {
                id: crate::core::domain::ErrorId::generate(),
                resource: "Wishlist".to_string(),
                identifier: wishlist.id.to_string(),
            });
        }

        let pending_events = wishlist.pending_events.clone();
        for ev in &pending_events {
            self.handle_event(&wishlist.id, ev).await?;
        }
        wishlist.drain_events();

        Ok(())
    }

    async fn rename_wishlist(&mut self, id: &WishlistId, name: &str) -> Result<(), DomainError> {
        let affected = database::update_wishlist_name(&mut *self.executor, id, name)
            .await
            .with_domain_context("Error renaming wishlist")?;
        if affected == 0 {
            return Err(DomainError::NotFound {
                id: crate::core::domain::ErrorId::generate(),
                resource: "Wishlist".to_string(),
                identifier: id.to_string(),
            });
        }
        Ok(())
    }

    async fn delete_wishlist(&mut self, id: &WishlistId) -> Result<(), DomainError> {
        let affected = database::delete_wishlist(&mut *self.executor, id)
            .await
            .with_domain_context("Error deleting wishlist")?;
        if affected == 0 {
            return Err(DomainError::NotFound {
                id: crate::core::domain::ErrorId::generate(),
                resource: "Wishlist".to_string(),
                identifier: id.to_string(),
            });
        }
        Ok(())
    }

    async fn set_default_wishlist(&mut self, id: &WishlistId) -> Result<(), DomainError> {
        let affected = database::set_default_wishlist(&mut *self.executor, id)
            .await
            .with_domain_context("Error setting default wishlist")?;
        Self::ensure_affected(affected, "Wishlist", id.to_string())?;
        Ok(())
    }

    async fn add_item(
        &mut self,
        wishlist_id: &WishlistId,
        item: &WishlistItem,
    ) -> Result<(), DomainError> {
        let (desired_amount, desired_currency) = item
            .desired_price
            .as_ref()
            .map(|p| (Some(p.amount), Some(p.currency.to_code().to_string())))
            .unwrap_or((None, None));

        let (purchased_amount, purchased_currency) = item
            .purchased_price
            .as_ref()
            .map(|p| (Some(p.amount), Some(p.currency.to_code().to_string())))
            .unwrap_or((None, None));

        let priority_str = Self::priority_to_db(&item.priority).to_string();
        let status_str = Self::status_to_db(&item.status).to_string();

        let row = WishlistItemRow {
            id: item.id.to_string(),
            wishlist_id: wishlist_id.to_string(),
            railway_model_id: item.railway_model_id.to_string(),
            priority: priority_str,
            status: status_str,
            desired_price_amount: desired_amount,
            desired_price_currency: desired_currency,
            added_date: item.added_date,
            removed_date: item.removed_date,
            notes: item.notes.clone(),
            purchased_at: None,
            purchased_price_amount: purchased_amount,
            purchased_price_currency: purchased_currency,
        };

        database::insert_wishlist_item(&mut *self.executor, row)
            .await
            .with_domain_context("Error inserting wishlist item")?;
        database::touch_wishlist_updated_at(&mut *self.executor, wishlist_id)
            .await
            .with_domain_context("Error updating wishlist timestamp after item insert")?;
        Ok(())
    }

    async fn remove_item(&mut self, item_id: &WishlistItemId) -> Result<(), DomainError> {
        // Touch the parent wishlist timestamp before deleting (after deletion the
        // item row is gone and the parent id can no longer be looked up).
        database::touch_wishlist_updated_at_for_item(&mut *self.executor, item_id)
            .await
            .with_domain_context("Error updating wishlist timestamp before item delete")?;
        let affected = database::delete_wishlist_item(&mut *self.executor, item_id)
            .await
            .with_domain_context("Error deleting wishlist item")?;
        if affected == 0 {
            return Err(DomainError::NotFound {
                id: crate::core::domain::ErrorId::generate(),
                resource: "WishlistItem".to_string(),
                identifier: item_id.to_string(),
            });
        }
        Ok(())
    }

    async fn move_item(
        &mut self,
        item_id: &WishlistItemId,
        destination_wishlist: &WishlistId,
    ) -> Result<(), DomainError> {
        let source_wishlist_id = database::move_wishlist_item_with_source(
            &mut *self.executor,
            item_id,
            destination_wishlist,
        )
        .await
        .with_domain_context("Error moving wishlist item")?;

        let Some(source_wishlist_id) = source_wishlist_id else {
            return Err(DomainError::NotFound {
                id: crate::core::domain::ErrorId::generate(),
                resource: "WishlistItem".to_string(),
                identifier: item_id.to_string(),
            });
        };

        let source_wishlist = WishlistId::try_from(source_wishlist_id.as_str())
            .map_err(|e| DomainError::validation(e.to_string()))?;

        database::touch_wishlist_updated_at(&mut *self.executor, &source_wishlist)
            .await
            .with_domain_context("Error updating source wishlist timestamp after item move")?;

        if source_wishlist != *destination_wishlist {
            database::touch_wishlist_updated_at(&mut *self.executor, destination_wishlist)
                .await
                .with_domain_context(
                    "Error updating destination wishlist timestamp after item move",
                )?;
        }

        Ok(())
    }
}

impl WishlistUowExt for SqliteUnitOfWork {
    /// Links the SQLite-specific repository to the Unit of Work.
    ///
    /// It re-borrows the internal transaction (`&mut *self.tx`) to provide
    /// the repository with a mutable executor without transferring ownership.
    fn wishlist_repository(&mut self) -> Box<dyn WishlistRepository + '_> {
        Box::new(SqliteWishlistRepository::new(&mut self.tx))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::domain::Currency;
    use crate::core::domain::MonetaryAmount;
    use crate::wishlists::domain::wishlist_event::WishlistEvent;
    use crate::wishlists::domain::wishlist_id::WishlistId;
    use crate::wishlists::domain::wishlist_item_id::WishlistItemId;
    use crate::wishlists::domain::wishlist_priority::WishlistPriority;
    use crate::wishlists::domain::wishlist_status::WishlistStatus;
    use anyhow::Result;
    use pretty_assertions::assert_eq;
    use sqlx::SqlitePool;

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_no_wishlist(conn: SqlitePool) -> Result<()> {
        let mut unit_of_work = SqliteUnitOfWork::new(&conn).await?;
        let mut repo = unit_of_work.wishlist_repository();

        let id = WishlistId::default();
        let result = repo.find_by_id(&id).await?;
        assert!(result.is_none());

        Ok(())
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_wishlist.sql")
    )]
    async fn it_should_return_the_wishlist(conn: SqlitePool) -> Result<()> {
        let mut unit_of_work = SqliteUnitOfWork::new(&conn).await?;
        let mut repo = unit_of_work.wishlist_repository();

        let id = WishlistId::try_from("trn:wishlist:58fb6f1d-d838-44b5-b65c-21e5388ca4c9")?;
        let result = repo.find_by_id(&id).await?;

        assert!(result.is_some());
        let wishlist = result.unwrap();
        assert_eq!(
            wishlist.id.to_string(),
            "trn:wishlist:58fb6f1d-d838-44b5-b65c-21e5388ca4c9"
        );
        assert_eq!(wishlist.items.len(), 1);

        let item = &wishlist.items[0];
        assert_eq!(
            item.id.to_string(),
            "trn:wishlist-item:2af7578c-8857-4894-8c93-0be4b579ff25"
        );
        assert_eq!(
            item.railway_model_id.to_string(),
            "trn:railway-model:acme:60100".to_string()
        );
        assert_eq!(
            item.desired_price.as_ref().map(|p| p.amount),
            Some(12345i64)
        );
        assert_eq!(
            item.desired_price.as_ref().map(|p| p.currency),
            Some(Currency::EUR)
        );
        assert_eq!(item.priority, WishlistPriority::Normal);
        assert_eq!(item.status, WishlistStatus::Wanted);
        assert_eq!(item.notes, Some("Fixture item notes".to_string()));
        assert_eq!(
            item.added_date,
            chrono::NaiveDate::from_ymd_opt(2025, 12, 26).unwrap()
        );

        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_no_wishlist_previews(conn: SqlitePool) -> Result<()> {
        let mut unit_of_work = SqliteUnitOfWork::new(&conn).await?;
        let mut repo = unit_of_work.wishlist_repository();

        let previews = repo.find_wishlists().await?;
        assert_eq!(previews.len(), 0);

        Ok(())
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_wishlists.sql")
    )]
    async fn it_should_count_the_open_items_of_a_wishlist_apart(conn: SqlitePool) -> Result<()> {
        let list = "trn:wishlist:58fb6f1d-d838-44b5-b65c-21e5388ca4c9";
        let item = "trn:wishlist-item:2af7578c-8857-4894-8c93-0be4b579ff25";
        for (status, open_count) in [
            ("WANTED", 2),
            ("ON_ORDER", 2),
            ("PURCHASED", 1),
            ("IGNORED", 1),
        ] {
            sqlx::query("UPDATE wishlist_items SET status = ? WHERE id = ?")
                .bind(status)
                .bind(item)
                .execute(&conn)
                .await?;
            let mut unit_of_work = SqliteUnitOfWork::new(&conn).await?;
            let previews = unit_of_work.wishlist_repository().find_wishlists().await?;
            let preview = previews
                .iter()
                .find(|preview| preview.id.to_string() == list)
                .expect("the wishlist of the fixture");
            assert_eq!(
                (preview.count, preview.open_count),
                (2, open_count),
                "{status}"
            );
        }
        Ok(())
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_wishlists.sql")
    )]
    async fn it_should_return_a_wishlist_preview(conn: SqlitePool) -> Result<()> {
        let mut unit_of_work = SqliteUnitOfWork::new(&conn).await?;
        let mut repo = unit_of_work.wishlist_repository();

        let previews = repo.find_wishlists().await?;
        assert!(!previews.is_empty());

        // Find the preview for our fixture wishlist id/name
        let maybe = previews.iter().find(|p| {
            p.name == "Test Wishlist"
                || p.id.to_string() == "trn:wishlist:58fb6f1d-d838-44b5-b65c-21e5388ca4c9"
                || p.id.to_string() == "trn:wishlist:11111111-1111-1111-1111-111111111111"
        });
        assert!(
            maybe.is_some(),
            "expected at least one preview matching fixture"
        );
        let preview = maybe.unwrap();

        assert_eq!(preview.count, 2);
        let eur_total = preview
            .total_value
            .get(&crate::core::domain::currency::Currency::EUR)
            .cloned()
            .unwrap_or(0);
        assert_eq!(eur_total, 17500 + 15000);

        let first_wishlist = &previews[0];
        assert_eq!(first_wishlist.name, "Test Wishlist 1");
        assert_eq!(
            first_wishlist.id.to_string(),
            "trn:wishlist:58fb6f1d-d838-44b5-b65c-21e5388ca4c9"
        );
        assert_eq!(first_wishlist.count, 2);
        assert_eq!(first_wishlist.notes, Some("Notes".to_string()));
        assert_eq!(first_wishlist.is_default, false);
        assert_eq!(first_wishlist.total_value.get(&Currency::EUR), Some(&32500));

        let second_wishlist = &previews[1];
        assert_eq!(second_wishlist.name, "Test Wishlist 2");
        assert_eq!(
            second_wishlist.id.to_string(),
            "trn:wishlist:c9950910-96e1-47ae-8097-cd0ebbaa83f5"
        );
        assert_eq!(second_wishlist.count, 2);
        assert_eq!(second_wishlist.notes, Some("Notes".to_string()));
        assert_eq!(second_wishlist.is_default, true);
        assert_eq!(
            second_wishlist.total_value.get(&Currency::EUR),
            Some(&15000)
        );
        assert_eq!(
            second_wishlist.total_value.get(&Currency::USD),
            Some(&17500)
        );

        Ok(())
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_wishlist.sql")
    )]
    async fn it_should_persist_the_changed_columns_on_item_update(conn: SqlitePool) -> Result<()> {
        use crate::wishlists::domain::wishlist_event::WishlistEvent;

        let wishlist_id =
            WishlistId::try_from("trn:wishlist:58fb6f1d-d838-44b5-b65c-21e5388ca4c9")?;
        let item_id =
            WishlistItemId::try_from("trn:wishlist-item:2af7578c-8857-4894-8c93-0be4b579ff25")?;

        let mut unit_of_work = SqliteUnitOfWork::new(&conn).await?;
        let mut repo = unit_of_work.wishlist_repository();

        // Load the wishlist; drain the ItemAdded events generated during load so
        // that save_wishlist only processes our ItemUpdated event.
        let mut wishlist = repo
            .find_by_id(&wishlist_id)
            .await?
            .expect("wishlist exists");
        let _ = wishlist.drain_events(); // clear load-time ItemAdded events

        let event = WishlistEvent::ItemUpdated {
            item_id: item_id.clone(),
            priority: Some(WishlistPriority::High),
            status: None,              // unchanged
            desired_price: Some(None), // clear
            added_date: Some(chrono::NaiveDate::from_ymd_opt(2024, 6, 1).unwrap()),
            notes: None,
        };
        wishlist.pending_events.push(event);

        repo.save_wishlist(&mut wishlist).await?;

        // Re-read and verify changed columns
        let updated = repo
            .find_by_id(&wishlist_id)
            .await?
            .expect("wishlist still exists");
        let item = updated
            .items
            .iter()
            .find(|i| i.id == item_id)
            .expect("item still exists");

        assert_eq!(item.priority, WishlistPriority::High); // changed
        assert_eq!(item.status, WishlistStatus::Wanted); // unchanged
        assert!(item.desired_price.is_none()); // cleared
        assert_eq!(
            item.added_date,
            chrono::NaiveDate::from_ymd_opt(2024, 6, 1).unwrap()
        ); // changed

        Ok(())
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_wishlist.sql")
    )]
    async fn it_should_leave_unchanged_columns_intact_on_item_update(
        conn: SqlitePool,
    ) -> Result<()> {
        use crate::wishlists::domain::wishlist_event::WishlistEvent;

        let wishlist_id =
            WishlistId::try_from("trn:wishlist:58fb6f1d-d838-44b5-b65c-21e5388ca4c9")?;
        let item_id =
            WishlistItemId::try_from("trn:wishlist-item:2af7578c-8857-4894-8c93-0be4b579ff25")?;

        let mut unit_of_work = SqliteUnitOfWork::new(&conn).await?;
        let mut repo = unit_of_work.wishlist_repository();

        // Load and drain load-time events
        let mut wishlist = repo
            .find_by_id(&wishlist_id)
            .await?
            .expect("wishlist exists");
        let _ = wishlist.drain_events();

        // Only update status; all other fields should remain intact
        let event = WishlistEvent::ItemUpdated {
            item_id: item_id.clone(),
            priority: None,
            status: Some(WishlistStatus::OnOrder),
            desired_price: None, // unchanged — price stays 12345 EUR
            added_date: None,
            notes: None,
        };
        wishlist.pending_events.push(event);

        repo.save_wishlist(&mut wishlist).await?;

        let updated = repo
            .find_by_id(&wishlist_id)
            .await?
            .expect("wishlist still exists");
        let item = updated
            .items
            .iter()
            .find(|i| i.id == item_id)
            .expect("item still exists");

        assert_eq!(item.priority, WishlistPriority::Normal); // unchanged
        assert_eq!(item.status, WishlistStatus::OnOrder); // changed
        assert_eq!(
            item.desired_price.as_ref().map(|p| p.amount),
            Some(12345i64)
        ); // unchanged
        assert_eq!(
            item.desired_price.as_ref().map(|p| p.currency),
            Some(Currency::EUR)
        ); // unchanged

        Ok(())
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_wishlists.sql")
    )]
    async fn it_should_replay_only_root_events_on_save(conn: SqlitePool) -> Result<()> {
        use crate::wishlists::domain::wishlist_event::WishlistEvent;

        let first_id = WishlistId::try_from("trn:wishlist:58fb6f1d-d838-44b5-b65c-21e5388ca4c9")?;
        let second_id = WishlistId::try_from("trn:wishlist:c9950910-96e1-47ae-8097-cd0ebbaa83f5")?;

        let mut unit_of_work = SqliteUnitOfWork::new(&conn).await?;
        let mut repo = unit_of_work.wishlist_repository();

        let mut wishlist = repo.find_by_id(&first_id).await?.expect("wishlist exists");
        let _ = wishlist.drain_events();

        wishlist.pending_events.push(WishlistEvent::Renamed {
            name: "Renamed Through Event".to_string(),
        });
        wishlist
            .pending_events
            .push(WishlistEvent::MarkedDefault { is_default: true });

        repo.save_wishlist(&mut wishlist).await?;

        let updated_first = repo
            .find_by_id(&first_id)
            .await?
            .expect("first wishlist exists");
        let updated_second = repo
            .find_by_id(&second_id)
            .await?
            .expect("second wishlist exists");

        assert_eq!(updated_first.name, "Renamed Through Event");
        assert!(updated_first.is_default);
        assert!(!updated_second.is_default);

        Ok(())
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_wishlists.sql")
    )]
    async fn it_should_not_touch_timestamps_when_the_moved_item_is_not_found(
        conn: SqlitePool,
    ) -> Result<()> {
        let destination =
            WishlistId::try_from("trn:wishlist:c9950910-96e1-47ae-8097-cd0ebbaa83f5")?;
        let missing_item =
            WishlistItemId::try_from("trn:wishlist-item:aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa")?;

        let mut unit_of_work = SqliteUnitOfWork::new(&conn).await?;
        let mut repo = unit_of_work.wishlist_repository();

        let before = repo.find_wishlists().await?;
        let before_by_id: std::collections::HashMap<String, chrono::NaiveDateTime> = before
            .iter()
            .map(|preview| (preview.id.to_string(), preview.updated_at))
            .collect();

        let err = repo
            .move_item(&missing_item, &destination)
            .await
            .expect_err("missing item should fail");

        match err {
            DomainError::NotFound { resource, .. } => {
                assert_eq!(resource, "WishlistItem");
            }
            other => panic!("unexpected error: {other:?}"),
        }

        let after = repo.find_wishlists().await?;
        for preview in after {
            let before_ts = before_by_id
                .get(&preview.id.to_string())
                .expect("wishlist should exist before and after");
            assert_eq!(*before_ts, preview.updated_at);
        }

        Ok(())
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_wishlists.sql")
    )]
    async fn it_should_unset_only_the_target_on_a_non_default_created_event(
        conn: SqlitePool,
    ) -> Result<()> {
        let first_id = WishlistId::try_from("trn:wishlist:58fb6f1d-d838-44b5-b65c-21e5388ca4c9")?;
        let second_id = WishlistId::try_from("trn:wishlist:c9950910-96e1-47ae-8097-cd0ebbaa83f5")?;

        let mut connection = conn.acquire().await?;
        let mut repo = SqliteWishlistRepository::new(&mut connection);

        repo.handle_event(
            &second_id,
            &WishlistEvent::Created {
                name: "Test Wishlist 2".to_string(),
                notes: Some("Notes".to_string()),
                is_default: false,
            },
        )
        .await?;

        let first = repo.find_by_id(&first_id).await?.expect("first exists");
        let second = repo.find_by_id(&second_id).await?.expect("second exists");
        assert!(!first.is_default);
        assert!(!second.is_default);

        Ok(())
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_wishlist.sql")
    )]
    async fn it_should_return_not_found_when_renaming_a_missing_wishlist(
        conn: SqlitePool,
    ) -> Result<()> {
        let missing = WishlistId::try_from("trn:wishlist:aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa")?;

        let mut connection = conn.acquire().await?;
        let mut repo = SqliteWishlistRepository::new(&mut connection);

        let error = repo
            .handle_event(
                &missing,
                &WishlistEvent::Renamed {
                    name: "Renamed".to_string(),
                },
            )
            .await
            .expect_err("missing wishlist should fail");

        match error {
            DomainError::NotFound { resource, .. } => assert_eq!(resource, "Wishlist"),
            other => panic!("expected NotFound, got {other:?}"),
        }

        Ok(())
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_wishlist.sql")
    )]
    async fn it_should_update_status_and_price_on_item_purchase(conn: SqlitePool) -> Result<()> {
        let wishlist_id =
            WishlistId::try_from("trn:wishlist:58fb6f1d-d838-44b5-b65c-21e5388ca4c9")?;
        let item_id =
            WishlistItemId::try_from("trn:wishlist-item:2af7578c-8857-4894-8c93-0be4b579ff25")?;

        let mut connection = conn.acquire().await?;
        let mut repo = SqliteWishlistRepository::new(&mut connection);

        repo.handle_event(
            &wishlist_id,
            &WishlistEvent::ItemPurchased {
                item_id: item_id.clone(),
                purchased_price: MonetaryAmount::new(20000, Currency::EUR),
            },
        )
        .await?;

        let updated = repo
            .find_by_id(&wishlist_id)
            .await?
            .expect("wishlist exists");
        let item = updated
            .items
            .iter()
            .find(|i| i.id == item_id)
            .expect("item exists");
        assert_eq!(item.status, WishlistStatus::Purchased);
        assert_eq!(
            item.purchased_price.as_ref().map(|price| price.amount),
            Some(20000)
        );
        assert_eq!(
            item.purchased_price.as_ref().map(|price| price.currency),
            Some(Currency::EUR)
        );

        Ok(())
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_wishlist.sql")
    )]
    async fn it_should_return_not_found_when_purchasing_a_missing_item(
        conn: SqlitePool,
    ) -> Result<()> {
        let wishlist_id =
            WishlistId::try_from("trn:wishlist:58fb6f1d-d838-44b5-b65c-21e5388ca4c9")?;
        let missing_item =
            WishlistItemId::try_from("trn:wishlist-item:aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa")?;

        let mut connection = conn.acquire().await?;
        let mut repo = SqliteWishlistRepository::new(&mut connection);

        let error = repo
            .handle_event(
                &wishlist_id,
                &WishlistEvent::ItemPurchased {
                    item_id: missing_item,
                    purchased_price: MonetaryAmount::new(20000, Currency::EUR),
                },
            )
            .await
            .expect_err("missing item should fail");

        match error {
            DomainError::NotFound { resource, .. } => assert_eq!(resource, "WishlistItem"),
            other => panic!("expected NotFound, got {other:?}"),
        }

        Ok(())
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_wishlist.sql")
    )]
    async fn it_should_clear_the_default_flag(conn: SqlitePool) -> Result<()> {
        let wishlist_id =
            WishlistId::try_from("trn:wishlist:58fb6f1d-d838-44b5-b65c-21e5388ca4c9")?;

        let mut connection = conn.acquire().await?;
        let mut repo = SqliteWishlistRepository::new(&mut connection);

        repo.handle_event(
            &wishlist_id,
            &WishlistEvent::MarkedDefault { is_default: false },
        )
        .await?;

        let updated = repo
            .find_by_id(&wishlist_id)
            .await?
            .expect("wishlist exists");
        assert!(!updated.is_default);

        Ok(())
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_wishlist.sql")
    )]
    async fn it_should_update_multiple_item_fields_and_set_the_price(
        conn: SqlitePool,
    ) -> Result<()> {
        let wishlist_id =
            WishlistId::try_from("trn:wishlist:58fb6f1d-d838-44b5-b65c-21e5388ca4c9")?;
        let item_id =
            WishlistItemId::try_from("trn:wishlist-item:2af7578c-8857-4894-8c93-0be4b579ff25")?;

        let mut connection = conn.acquire().await?;
        let mut repo = SqliteWishlistRepository::new(&mut connection);

        repo.handle_event(
            &wishlist_id,
            &WishlistEvent::ItemUpdated {
                item_id: item_id.clone(),
                priority: Some(WishlistPriority::High),
                status: Some(WishlistStatus::OnOrder),
                desired_price: Some(Some(MonetaryAmount::new(30000, Currency::USD))),
                added_date: Some(chrono::NaiveDate::from_ymd_opt(2024, 1, 1).expect("valid date")),
                notes: None,
            },
        )
        .await?;

        let updated = repo
            .find_by_id(&wishlist_id)
            .await?
            .expect("wishlist exists");
        let item = updated
            .items
            .iter()
            .find(|i| i.id == item_id)
            .expect("item exists");
        assert_eq!(item.priority, WishlistPriority::High);
        assert_eq!(item.status, WishlistStatus::OnOrder);
        assert_eq!(item.desired_price.as_ref().map(|v| v.amount), Some(30000));
        assert_eq!(
            item.desired_price.as_ref().map(|v| v.currency),
            Some(Currency::USD)
        );

        Ok(())
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_wishlist.sql")
    )]
    async fn it_should_not_replay_events_on_a_second_save(conn: SqlitePool) -> Result<()> {
        let wishlist_id =
            WishlistId::try_from("trn:wishlist:58fb6f1d-d838-44b5-b65c-21e5388ca4c9")?;

        let mut unit_of_work = SqliteUnitOfWork::new(&conn).await?;
        let mut repo = unit_of_work.wishlist_repository();
        let mut wishlist = repo
            .find_by_id(&wishlist_id)
            .await?
            .expect("wishlist exists");
        wishlist.drain_events();

        let mut added_item = wishlist.items.first().cloned().expect("fixture item");
        added_item.id =
            WishlistItemId::try_from("trn:wishlist-item:aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa")?;
        wishlist
            .pending_events
            .push(WishlistEvent::ItemAdded { item: added_item });

        repo.save_wishlist(&mut wishlist).await?;
        assert!(wishlist.pending_events.is_empty());
        repo.save_wishlist(&mut wishlist).await?;
        assert!(wishlist.pending_events.is_empty());

        drop(repo);
        unit_of_work.commit().await?;

        let mut connection = conn.acquire().await?;
        let mut repo = SqliteWishlistRepository::new(&mut connection);
        let reloaded = repo
            .find_by_id(&wishlist_id)
            .await?
            .expect("wishlist exists");
        assert_eq!(reloaded.items.len(), 2);

        Ok(())
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_wishlist.sql")
    )]
    async fn it_should_preserve_pending_events_when_a_save_fails(conn: SqlitePool) -> Result<()> {
        let wishlist_id =
            WishlistId::try_from("trn:wishlist:58fb6f1d-d838-44b5-b65c-21e5388ca4c9")?;
        let missing_item =
            WishlistItemId::try_from("trn:wishlist-item:aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa")?;

        let mut unit_of_work = SqliteUnitOfWork::new(&conn).await?;
        let mut repo = unit_of_work.wishlist_repository();
        let mut wishlist = repo
            .find_by_id(&wishlist_id)
            .await?
            .expect("wishlist exists");
        wishlist.drain_events();
        wishlist.pending_events.push(WishlistEvent::ItemUpdated {
            item_id: missing_item,
            priority: Some(WishlistPriority::High),
            status: None,
            desired_price: None,
            added_date: None,
            notes: None,
        });

        let result = repo.save_wishlist(&mut wishlist).await;
        assert!(matches!(result, Err(DomainError::NotFound { .. })));
        assert_eq!(wishlist.pending_events.len(), 1);

        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_not_found_for_a_missing_default_target(
        conn: SqlitePool,
    ) -> Result<()> {
        let missing = WishlistId::try_from("trn:wishlist:aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa")?;
        let mut unit_of_work = SqliteUnitOfWork::new(&conn).await?;
        let mut repo = unit_of_work.wishlist_repository();

        let error = repo
            .set_default_wishlist(&missing)
            .await
            .expect_err("missing wishlist should fail");
        assert!(matches!(error, DomainError::NotFound { .. }));

        Ok(())
    }

    #[test]
    fn it_should_reject_malformed_totals_entries() {
        for raw in [
            Some(""),
            Some("EUR"),
            Some(":100"),
            Some("EUR:"),
            Some("EUR:100:extra"),
            Some("ZZZ:100"),
            Some("EUR:not-a-number"),
            Some("EUR:-1"),
            Some("EUR:100|EUR:200"),
        ] {
            let result = SqliteWishlistRepository::parse_totals_by_currency(raw);
            assert!(
                matches!(result, Err(DomainError::Validation { .. })),
                "{raw:?}"
            );
        }
    }
}
