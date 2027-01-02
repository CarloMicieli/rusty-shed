use crate::accessories::domain::railway_tracks::views::{
    TrackInventoryListItem, TrackInventoryView, TrackProductView,
};
use crate::accessories::domain::railway_tracks::{
    TrackId, TrackInventory, TrackInventoryEvent, TrackInventoryId, TrackInventoryRepository,
    TrackProduct, TrackProductRepository, TrackProductUowExt, TracksInventoryUowExt,
};
use crate::accessories::infrastructure::railway_tracks::{database, mappers};
use crate::catalog::domain::manufacturer::ManufacturerId;
use crate::catalog::domain::scale::Scale;
use crate::core::domain::Language;
use crate::core::domain::domain_error::DomainError;
use crate::core::domain::length::Length;
use crate::core::domain::measure_units::MeasureUnit;
use crate::core::infrastructure::unit_of_work::SqliteUnitOfWork;
use rust_decimal::prelude::ToPrimitive;
use sqlx::SqliteConnection;

/// SQLite-backed repository for [`TrackInventory`] aggregates.
///
/// Reads are performed with three coordinated queries (header, items,
/// purchases); writes are performed event-by-event using the domain event
/// log emitted by the aggregate.
pub struct SqliteTrackInventoryRepository<'conn> {
    /// Mutable reference to the active database connection/transaction.
    executor: &'conn mut SqliteConnection,
}

impl<'conn> SqliteTrackInventoryRepository<'conn> {
    /// Creates a new repository bound to the given executor.
    pub fn new(executor: &'conn mut SqliteConnection) -> Self {
        Self { executor }
    }
}

#[async_trait::async_trait]
impl<'conn> TrackInventoryRepository for SqliteTrackInventoryRepository<'conn> {
    /// Loads a [`TrackInventory`] aggregate by its ID, including all inventory
    /// items and purchase history.
    ///
    /// Returns `Ok(None)` when no inventory with the given `id` exists.
    async fn find_by_id(
        &mut self,
        id: &TrackInventoryId,
    ) -> Result<Option<TrackInventory>, DomainError> {
        let header = database::find_track_inventory_by_id(&mut *self.executor, id)
            .await
            .map_err(DomainError::from)?;

        let header = match header {
            Some(h) => h,
            None => return Ok(None),
        };

        let item_rows = database::find_track_inventory_items(&mut *self.executor, id)
            .await
            .map_err(DomainError::from)?;

        let purchase_rows = database::find_track_purchases(&mut *self.executor, id)
            .await
            .map_err(DomainError::from)?;

        let inventory = mappers::assemble_track_inventory(header, item_rows, purchase_rows)?;
        Ok(Some(inventory))
    }

    /// Applies the pending domain events on the given [`TrackInventory`] to
    /// the database.
    ///
    /// Each event variant maps to one or more targeted SQL operations.
    /// When there are no pending events the method is a no-op.
    async fn save(&mut self, inventory: &mut TrackInventory) -> Result<(), DomainError> {
        let events = inventory.pending_events().to_vec();

        if events.is_empty() {
            return Ok(());
        }

        let mut needs_timestamp_touch = false;

        for ev in events {
            match ev {
                TrackInventoryEvent::Created => {
                    database::insert_track_inventory(
                        &mut *self.executor,
                        &inventory.id,
                        &inventory.name,
                        inventory.description.as_deref(),
                    )
                    .await
                    .map_err(DomainError::from)?;
                }

                TrackInventoryEvent::Renamed { name } => {
                    database::rename_track_inventory(&mut *self.executor, &inventory.id, &name)
                        .await
                        .map_err(DomainError::from)?;
                }

                TrackInventoryEvent::DescriptionUpdated { description } => {
                    database::update_track_inventory_description(
                        &mut *self.executor,
                        &inventory.id,
                        description.as_deref(),
                    )
                    .await
                    .map_err(DomainError::from)?;
                }

                TrackInventoryEvent::ItemQuantitySet { track_id, quantity } => {
                    needs_timestamp_touch = true;
                    if quantity <= 0 {
                        database::delete_track_inventory_item(
                            &mut *self.executor,
                            &inventory.id,
                            &track_id,
                        )
                        .await
                        .map_err(DomainError::from)?;
                    } else {
                        database::upsert_track_inventory_item(
                            &mut *self.executor,
                            &inventory.id,
                            &track_id,
                            quantity,
                        )
                        .await
                        .map_err(DomainError::from)?;
                    }
                }

                TrackInventoryEvent::PurchaseAdded { purchase } => {
                    needs_timestamp_touch = true;
                    let inserted = database::insert_track_purchase(
                        &mut *self.executor,
                        &inventory.id,
                        purchase.track_purchase_id.as_ref(),
                        &purchase.track_id,
                        purchase.quantity,
                        purchase.price.amount,
                        purchase.price.currency.to_code(),
                        purchase.seller_id.as_ref().map(|s| s.to_string()),
                        &purchase.purchase_date.to_string(),
                    )
                    .await
                    .map_err(DomainError::from)?;

                    if inserted {
                        database::increment_inventory_item_quantity(
                            &mut *self.executor,
                            &inventory.id,
                            &purchase.track_id,
                            purchase.quantity,
                        )
                        .await
                        .map_err(DomainError::from)?;
                    }
                }
                TrackInventoryEvent::PurchaseUpdated { previous, purchase } => {
                    needs_timestamp_touch = true;
                    let rows = database::update_track_purchase(
                        &mut *self.executor,
                        &inventory.id,
                        purchase.track_purchase_id.as_ref(),
                        &purchase.track_id,
                        purchase.quantity,
                        purchase.price.amount,
                        purchase.price.currency.to_code(),
                        purchase.seller_id.as_ref().map(|s| s.to_string()),
                        &purchase.purchase_date.to_string(),
                    )
                    .await
                    .map_err(DomainError::from)?;

                    if rows == 0 {
                        return Err(DomainError::not_found(
                            "Track purchase",
                            purchase.track_purchase_id.to_string(),
                        ));
                    }

                    // For the same product only the difference moves, so the
                    // floor at zero applies to the net change
                    let (removed, added) = if previous.track_id == purchase.track_id {
                        let difference = purchase.quantity - previous.quantity;
                        ((-difference).max(0), difference.max(0))
                    } else {
                        (previous.quantity, purchase.quantity)
                    };

                    if removed > 0 {
                        database::decrement_inventory_item_quantity(
                            &mut *self.executor,
                            &inventory.id,
                            &previous.track_id,
                            removed,
                        )
                        .await
                        .map_err(DomainError::from)?;
                    }
                    if added > 0 {
                        database::increment_inventory_item_quantity(
                            &mut *self.executor,
                            &inventory.id,
                            &purchase.track_id,
                            added,
                        )
                        .await
                        .map_err(DomainError::from)?;
                    }
                }

                TrackInventoryEvent::PurchaseRemoved { purchase } => {
                    needs_timestamp_touch = true;
                    let rows = database::delete_track_purchase(
                        &mut *self.executor,
                        &inventory.id,
                        purchase.track_purchase_id.as_ref(),
                    )
                    .await
                    .map_err(DomainError::from)?;

                    if rows > 0 {
                        database::decrement_inventory_item_quantity(
                            &mut *self.executor,
                            &inventory.id,
                            &purchase.track_id,
                            purchase.quantity,
                        )
                        .await
                        .map_err(DomainError::from)?;
                    }
                }

                TrackInventoryEvent::ItemRequiredSet { track_id, required } => {
                    needs_timestamp_touch = true;
                    let rows = database::set_inventory_item_required(
                        &mut *self.executor,
                        &inventory.id,
                        &track_id,
                        required,
                    )
                    .await
                    .map_err(DomainError::from)?;

                    if rows == 0 {
                        return Err(DomainError::not_found(
                            "Track inventory item",
                            track_id.to_string(),
                        ));
                    }
                }
            }
        }

        if needs_timestamp_touch {
            database::touch_inventory_updated_at(&mut *self.executor, &inventory.id)
                .await
                .map_err(DomainError::from)?;
        }

        inventory.clear_events();
        Ok(())
    }

    /// Deletes the inventory identified by `id`.
    ///
    /// Cascading deletes on `track_inventory_items` and `track_purchases` are
    /// expected to be enforced by database foreign-key constraints.
    async fn delete(&mut self, id: &TrackInventoryId) -> Result<(), DomainError> {
        database::delete_track_inventory(&mut *self.executor, id)
            .await
            .map_err(DomainError::from)
    }

    /// Returns summary list items for all inventories (item count + total
    /// quantity aggregated via SQL).
    async fn find_all_summaries(&mut self) -> Result<Vec<TrackInventoryListItem>, DomainError> {
        let rows = database::find_all_inventory_summaries(&mut *self.executor)
            .await
            .map_err(DomainError::from)?;

        Ok(rows.into_iter().map(TrackInventoryListItem::from).collect())
    }

    /// Returns a fully-populated view model for a single inventory, or `None`
    /// when the inventory does not exist.
    async fn find_view_by_id(
        &mut self,
        id: &TrackInventoryId,
        lang: Language,
    ) -> Result<Option<TrackInventoryView>, DomainError> {
        let header = database::find_inventory_header_view(&mut *self.executor, id)
            .await
            .map_err(DomainError::from)?;

        let header = match header {
            Some(h) => h,
            None => return Ok(None),
        };

        let item_rows = database::find_inventory_item_views(&mut *self.executor, id, lang)
            .await
            .map_err(DomainError::from)?;

        let purchase_rows = database::find_inventory_purchase_views(&mut *self.executor, id, lang)
            .await
            .map_err(DomainError::from)?;

        Ok(Some(mappers::assemble_inventory_view(
            header,
            item_rows,
            purchase_rows,
        )))
    }
}

/// SQLite-backed repository for [`TrackProduct`] master-data records.
pub struct SqliteTrackProductRepository<'conn> {
    /// Mutable reference to the active database connection/transaction.
    executor: &'conn mut SqliteConnection,
}

impl<'conn> SqliteTrackProductRepository<'conn> {
    /// Creates a new repository bound to the given executor.
    pub fn new(executor: &'conn mut SqliteConnection) -> Self {
        Self { executor }
    }

    /// The length in millimetres, as it is stored.
    fn sqlite_length(length: Option<Length>) -> Result<Option<f64>, DomainError> {
        length
            .map(|length| {
                length
                    .get_value_as(MeasureUnit::Millimeters)
                    .to_f64()
                    .ok_or_else(|| {
                        DomainError::validation_general("The length or radius cannot be stored")
                    })
            })
            .transpose()
    }
}

#[async_trait::async_trait]
impl<'conn> TrackProductRepository for SqliteTrackProductRepository<'conn> {
    /// Finds a [`TrackProduct`] by its canonical `TrackId`.
    ///
    /// Returns `Ok(None)` when no matching record exists.
    async fn find_by_id(&mut self, id: &TrackId) -> Result<Option<TrackProduct>, DomainError> {
        let row = database::find_track_product_by_id(&mut *self.executor, id)
            .await
            .map_err(DomainError::from)?;

        row.map(TrackProduct::try_from).transpose()
    }

    /// Finds a [`TrackProduct`] by manufacturer ID and product code.
    ///
    /// Returns `Ok(None)` when no matching record exists.
    async fn find_by_product_code(
        &mut self,
        manufacturer_id: &ManufacturerId,
        product_code: &str,
    ) -> Result<Option<TrackProduct>, DomainError> {
        let row = database::find_track_product_by_code(
            &mut *self.executor,
            manufacturer_id.as_ref(),
            product_code,
        )
        .await
        .map_err(DomainError::from)?;

        row.map(TrackProduct::try_from).transpose()
    }

    /// Returns all track products as display views joined with manufacturer names.
    async fn find_all_views(
        &mut self,
        lang: Language,
    ) -> Result<Vec<TrackProductView>, DomainError> {
        let rows = database::find_all_product_views(&mut *self.executor, lang)
            .await
            .map_err(DomainError::from)?;

        Ok(rows.into_iter().map(TrackProductView::from).collect())
    }

    /// Inserts a [`TrackProduct`] master record.
    async fn insert_track(&mut self, track: &TrackProduct) -> Result<(), DomainError> {
        let length_mm = Self::sqlite_length(track.length)?;
        let radius_mm = Self::sqlite_length(track.radius)?;

        database::insert_track_product(
            &mut *self.executor,
            &track.track_id,
            track.manufacturer_id.as_ref(),
            &track.product_code,
            if track.with_roadbed { 1 } else { 0 },
            length_mm,
            radius_mm,
            track.track_code.clone(),
            track.track_type.clone(),
            track.scale.as_ref().map(Scale::as_code),
            track.power_method,
        )
        .await
        .map_err(DomainError::from)?;

        Ok(())
    }

    /// Creates or replaces one translation row.
    async fn upsert_translation(
        &mut self,
        track_id: &TrackId,
        lang: Language,
        description: Option<String>,
        details: Option<String>,
    ) -> Result<(), DomainError> {
        database::upsert_track_product_translation(
            &mut *self.executor,
            track_id,
            &lang.to_string(),
            description,
            details,
        )
        .await
        .map_err(DomainError::from)?;

        Ok(())
    }

    /// Updates the master record of a [`TrackProduct`].
    async fn update_track(&mut self, track: &TrackProduct) -> Result<(), DomainError> {
        let length_mm = Self::sqlite_length(track.length)?;
        let radius_mm = Self::sqlite_length(track.radius)?;

        let updated = database::update_track_product(
            &mut *self.executor,
            &track.track_id,
            track.manufacturer_id.as_ref(),
            &track.product_code,
            i64::from(track.with_roadbed),
            length_mm,
            radius_mm,
            track.track_code.clone(),
            track.track_type.clone(),
            track.scale.as_ref().map(Scale::as_code),
            track.power_method,
        )
        .await
        .map_err(DomainError::from)?;

        if updated == 0 {
            return Err(DomainError::not_found(
                "Track product",
                track.track_id.to_string(),
            ));
        }
        Ok(())
    }

    /// Sets the description in one language.
    async fn update_description(
        &mut self,
        track_id: &TrackId,
        lang: Language,
        description: &str,
    ) -> Result<(), DomainError> {
        database::upsert_track_product_description(
            &mut *self.executor,
            track_id,
            &lang.to_string(),
            description,
        )
        .await
        .map_err(DomainError::from)
    }

    /// Sets or removes the details in one language.
    async fn update_details(
        &mut self,
        track_id: &TrackId,
        lang: Language,
        details: Option<String>,
    ) -> Result<(), DomainError> {
        database::set_track_product_details(
            &mut *self.executor,
            track_id,
            &lang.to_string(),
            details.as_deref(),
        )
        .await
        .map_err(DomainError::from)
    }
}

impl TracksInventoryUowExt for SqliteUnitOfWork {
    /// Returns a boxed [`TrackProductRepository`] bound to this unit of work's
    /// transaction lifetime.
    fn track_products_repo(&mut self) -> Box<dyn TrackProductRepository + '_> {
        Box::new(SqliteTrackProductRepository::new(&mut self.tx))
    }

    /// Returns a boxed [`TrackInventoryRepository`] bound to this unit of work's
    /// transaction lifetime.
    fn track_inventories_repo(&mut self) -> Box<dyn TrackInventoryRepository + '_> {
        Box::new(SqliteTrackInventoryRepository::new(&mut self.tx))
    }
}

impl TrackProductUowExt for SqliteUnitOfWork {
    /// Returns a boxed [`TrackProductRepository`] bound to this unit of work's
    /// transaction lifetime.
    ///
    /// This focused extension mirrors [`TracksInventoryUowExt::track_products_repo`]
    /// for callers that only need product master data.
    fn track_products_repo(&mut self) -> Box<dyn TrackProductRepository + '_> {
        Box::new(SqliteTrackProductRepository::new(&mut self.tx))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::accessories::domain::railway_tracks::TracksInventoryUowExt;
    use crate::core::infrastructure::unit_of_work::SqliteUnitOfWork;
    use pretty_assertions::assert_eq;

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_find_no_track_inventory_by_an_unknown_id(pool: sqlx::SqlitePool) {
        let mut uow = SqliteUnitOfWork::new(&pool)
            .await
            .expect("unit of work creation should succeed");

        let missing_id = crate::accessories::domain::railway_tracks::TrackInventoryId::try_from(
            "trn:track-inventory:00000000-0000-0000-0000-999999999999",
        )
        .unwrap();

        let mut repo = uow.track_inventories_repo();
        let result = repo.find_by_id(&missing_id).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_find_no_track_product_by_an_unknown_id(pool: sqlx::SqlitePool) {
        let mut uow = SqliteUnitOfWork::new(&pool)
            .await
            .expect("unit of work creation should succeed");

        let missing_id =
            crate::accessories::domain::railway_tracks::TrackId::try_from("trn:track:acme:99999")
                .unwrap();

        let mut repo = TracksInventoryUowExt::track_products_repo(&mut uow);
        let result: Result<
            Option<crate::accessories::domain::railway_tracks::TrackProduct>,
            DomainError,
        > = repo.find_by_id(&missing_id).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_keep_the_required_event_when_saving_the_inventory_fails(
        pool: sqlx::SqlitePool,
    ) {
        let mut uow = SqliteUnitOfWork::new(&pool)
            .await
            .expect("unit of work creation should succeed");

        let inventory_id = crate::accessories::domain::railway_tracks::TrackInventoryId::default();
        let mut inventory = crate::accessories::domain::railway_tracks::TrackInventory::new(
            inventory_id.clone(),
            "Test Inventory".to_string(),
            None,
        );

        {
            let mut repo = uow.track_inventories_repo();
            repo.save(&mut inventory)
                .await
                .expect("created inventory should persist");
        }

        let track_id =
            crate::accessories::domain::railway_tracks::TrackId::try_from("trn:track:acme:60100")
                .unwrap();
        inventory
            .set_item_required(track_id, 3)
            .expect("required quantity should be valid");

        let mut repo = uow.track_inventories_repo();
        let result = repo.save(&mut inventory).await;

        assert!(matches!(result, Err(DomainError::NotFound { .. })));
        assert_eq!(inventory.pending_events().len(), 1);
    }
}
