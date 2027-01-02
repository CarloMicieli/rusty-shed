use super::publication_records::{local_publication_ids, persist_publications};
use super::purchase_conversions::{import_conversions, known_purchases};
use crate::accessories::infrastructure::scenery_kits::search_index::rebuild_scenery_search_index;
use crate::backup::application::ports::{
    AllDuplicates, ImportRepository, ImportedRecords, PersistResult,
};
use crate::backup::domain::{
    BackupError, BudgetYearRecord, CollectionItemRecord, DataContainerDto, ImageFailure,
    ImportIssueReason, ImportRecordType, LocalizedTextRecord, MaintenanceCardRecord, MoneyRecord,
    PurchaseRecord, RailwayModelRecord, RecordCounts, SpareProductRecord, TrackProductRecord,
    WishlistItemRecord,
};
use crate::backup::infrastructure::ArchiveExtractor;
use crate::backup::infrastructure::DuplicateChecker;
use crate::backup::infrastructure::import_issues::IssueLog;
use crate::backup::infrastructure::local_ids::{LocalizedData, use_local_ids};
use crate::backup::infrastructure::replace_data::replace_data;
use crate::backup::infrastructure::schema_mapper::{
    schema_box_condition_to_db, schema_category_to_db, schema_maintenance_type_to_db,
    schema_manufacturer_status_to_db, schema_model_condition_to_db, schema_power_method_to_db,
    schema_purchase_condition_to_db, schema_purchase_type_to_db,
    schema_railway_company_status_to_db, schema_seller_type_to_db,
};
use crate::backup::infrastructure::user_records::count_user_records;
use crate::catalog::domain::railway_model::RailwayModelId;
use crate::core::domain::domain_error::DomainError;
use crate::core::domain::identifiers::Identifier;
use crate::core::infrastructure::unit_of_work::begin_write;
use crate::maintenance::domain::SpareMovementId;
use crate::media::domain::{RailwayModelImageId, RailwayModelImageRepository};
use crate::media::infrastructure::SqliteRailwayModelImageRepository;
use crate::media::infrastructure::image_layout::{ImageFolder, file_name};
use crate::purchases::domain::PurchaseKind;
use crate::purchases::infrastructure::REFRESH_COLLECTION_TOTALS;
use crate::search::infrastructure::sqlite_global_search_repository::rebuild_search_index;
use crate::wishlists::domain::wishlist_name::TakenNames;
use async_trait::async_trait;
use chrono::Datelike;
use sqlx::{Sqlite, SqlitePool, Transaction};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use tracing::warn;
use uuid::Uuid;

const DEFAULT_COLLECTION_ID: &str = "trn:collection:1";

/// The length or radius of a track, unless it is zero or less: older versions of the application
/// accepted and exported those, which are not measures.
fn track_measure(millimeters: Option<f64>) -> Option<f64> {
    millimeters.filter(|value| *value > 0.0)
}

#[derive(Debug, Default)]
struct NewIdSets {
    manufacturer_ids: HashSet<String>,
    model_ids: HashSet<String>,
    item_ids: HashSet<String>,
    seller_ids: HashSet<String>,
    track_product_ids: HashSet<String>,
    track_inventory_ids: HashSet<String>,
    scenery_product_ids: HashSet<String>,
    scenery_inventory_ids: HashSet<String>,
    publication_ids: HashSet<String>,
    formation_category_ids: HashSet<String>,
    train_formation_ids: HashSet<String>,
    prototype_ids: HashSet<String>,
    livery_ids: HashSet<String>,
    wishlist_ids: HashSet<String>,
    wishlist_item_ids: HashSet<String>,
    decoder_ids: HashSet<String>,
    decoder_purchase_ids: HashSet<String>,
    digital_roster_ids: HashSet<String>,
    extra_budget_ids: HashSet<String>,
}

#[derive(Debug, Default)]
struct PersistAccumulator {
    added: RecordCounts,
    skipped: RecordCounts,
    pending_images: Vec<PendingImage>,
    log: IssueLog,
}

impl PersistAccumulator {
    /// Counts the records a section added; the others were already here, unless there is an issue.
    fn record(
        &mut self,
        field: fn(&mut RecordCounts) -> &mut u32,
        record_type: ImportRecordType,
        total: usize,
        added: u32,
    ) {
        *field(&mut self.added) = added;
        *field(&mut self.skipped) =
            (total as u32).saturating_sub(added + self.log.left_out(record_type));
    }
}

/// An image to copy out of the archive once the records are saved.
#[derive(Debug)]
struct PendingImage {
    /// The name in the `images/` folder of the archive
    source: String,
    target: ImportTarget,
}

#[derive(Debug)]
enum ImportTarget {
    /// One of the images of a railway model, which gets a new id
    RailwayModel {
        model_id: String,
        /// Whether the user chose it to stand for the model
        is_preferred: bool,
    },
    /// The only image of a product, named after its id, which may be another one in the archive
    Owner {
        folder: ImageFolder,
        id: String,
        is_new: bool,
    },
}

/// The image files there are for an id, in any supported format.
fn stored_images(media_root: &Path, folder: ImageFolder, id: &str) -> Vec<PathBuf> {
    folder
        .candidates(media_root, id)
        .into_iter()
        .filter(|path| path.exists())
        .collect()
}

/// The images of the railway models, in order.
///
/// Older archives have one image at most, usually stated by the collection items.
fn railway_model_images(data: &DataContainerDto) -> Vec<PendingImage> {
    let mut item_images: HashMap<&str, &String> = HashMap::new();
    for item in &data.collection_items {
        if let Some(image) = &item.image {
            item_images.entry(&item.railway_model_id).or_insert(image);
        }
    }

    let mut pending = Vec::new();
    for model in &data.railway_models {
        let mut sources: Vec<&String> = model.images.iter().collect();
        if let Some(image) = &model.image
            && !sources.contains(&image)
        {
            sources.push(image);
        }
        if sources.is_empty() {
            sources.extend(item_images.get(model.id.as_str()));
        }
        pending.extend(sources.into_iter().map(|source| PendingImage {
            source: source.clone(),
            target: ImportTarget::RailwayModel {
                model_id: model.id.clone(),
                is_preferred: model.image.as_ref() == Some(source),
            },
        }));
    }
    pending
}

/// Whether a railway model is here and has no images yet.
async fn lacks_images(pool: &SqlitePool, model_id: &str) -> Result<bool, BackupError> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM railway_models WHERE id = ?1) \
         AND NOT EXISTS (SELECT 1 FROM railway_model_images WHERE railway_model_id = ?1)",
    )
    .bind(model_id)
    .fetch_one(pool)
    .await
    .map_err(|e| BackupError::DatabaseError(e.to_string()))
}

/// Records an image of a railway model whose file was just stored.
async fn record_model_image(
    pool: &SqlitePool,
    model_id: &str,
    image_id: RailwayModelImageId,
    is_preferred: bool,
) -> Result<(), BackupError> {
    let database_error = |e: sqlx::Error| BackupError::DatabaseError(e.to_string());
    let domain_error = |e: DomainError| BackupError::DatabaseError(e.to_string());
    // An import can keep models with ids in another format
    let model_id = RailwayModelId::from_string_unchecked(model_id.to_string());
    let mut tx = begin_write(pool).await.map_err(database_error)?;
    let mut images = SqliteRailwayModelImageRepository::new(&mut tx);
    images
        .add(&model_id, image_id)
        .await
        .map_err(domain_error)?;
    if is_preferred {
        images
            .set_preferred(&model_id, image_id)
            .await
            .map_err(domain_error)?;
    }
    tx.commit().await.map_err(database_error)
}

async fn save_image(
    pool: &SqlitePool,
    media_root: &Path,
    image: &PendingImage,
    bytes: &[u8],
) -> Result<(), BackupError> {
    let io_error = |e: std::io::Error| BackupError::IoError(e.to_string());
    if !ArchiveExtractor::is_valid_image_extension(&image.source) {
        return Err(BackupError::IoError(
            "Only .png, .jpg, .jpeg, .webp and .avif images are supported".to_string(),
        ));
    }
    let extension = Path::new(&image.source)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("jpg")
        .to_lowercase();
    let image_id = RailwayModelImageId::generate();
    let (folder, name, previous) = match &image.target {
        ImportTarget::RailwayModel { .. } => (
            ImageFolder::Models,
            file_name(&image_id.to_string(), &extension),
            vec![],
        ),
        ImportTarget::Owner { folder, id, .. } => {
            let name = file_name(id, &extension);
            if !is_plain_file_name(&name) {
                return Err(BackupError::IoError(format!("Invalid image name: {name}")));
            }
            (*folder, name, stored_images(media_root, *folder, id))
        }
    };
    let folder = folder.path(media_root);
    tokio::fs::create_dir_all(&folder).await.map_err(io_error)?;
    for old in previous {
        tokio::fs::remove_file(old).await.map_err(io_error)?;
    }
    let path = folder.join(name);
    tokio::fs::write(&path, bytes).await.map_err(io_error)?;

    if let ImportTarget::RailwayModel {
        model_id,
        is_preferred,
    } = &image.target
        && let Err(error) = record_model_image(pool, model_id, image_id, *is_preferred).await
    {
        // Without its record the file is of no use
        if let Err(e) = tokio::fs::remove_file(&path).await {
            warn!("Failed to remove the image {}: {e}", path.display());
        }
        return Err(error);
    }
    Ok(())
}

fn is_plain_file_name(name: &str) -> bool {
    !name.contains(['/', '\\']) && ArchiveExtractor::is_safe_archive_path(name)
}

fn build_new_id_sets(duplicates: &AllDuplicates) -> NewIdSets {
    NewIdSets {
        manufacturer_ids: duplicates
            .manufacturer_dupes
            .new_ids
            .iter()
            .cloned()
            .collect(),
        model_ids: duplicates
            .railway_model_dupes
            .new_ids
            .iter()
            .cloned()
            .collect(),
        item_ids: duplicates
            .collection_item_dupes
            .new_ids
            .iter()
            .cloned()
            .collect(),
        seller_ids: duplicates.seller_dupes.new_ids.iter().cloned().collect(),
        track_product_ids: duplicates
            .track_product_dupes
            .new_ids
            .iter()
            .cloned()
            .collect(),
        track_inventory_ids: duplicates
            .track_inventory_dupes
            .new_ids
            .iter()
            .cloned()
            .collect(),
        scenery_product_ids: duplicates
            .scenery_product_dupes
            .new_ids
            .iter()
            .cloned()
            .collect(),
        scenery_inventory_ids: duplicates
            .scenery_inventory_dupes
            .new_ids
            .iter()
            .cloned()
            .collect(),
        publication_ids: duplicates
            .publication_dupes
            .new_ids
            .iter()
            .cloned()
            .collect(),
        formation_category_ids: duplicates
            .formation_category_dupes
            .new_ids
            .iter()
            .cloned()
            .collect(),
        train_formation_ids: duplicates
            .train_formation_dupes
            .new_ids
            .iter()
            .cloned()
            .collect(),
        prototype_ids: duplicates.prototype_dupes.new_ids.iter().cloned().collect(),
        livery_ids: duplicates.livery_dupes.new_ids.iter().cloned().collect(),
        wishlist_ids: duplicates.wishlist_dupes.new_ids.iter().cloned().collect(),
        wishlist_item_ids: duplicates
            .wishlist_item_dupes
            .new_ids
            .iter()
            .cloned()
            .collect(),
        decoder_ids: duplicates.decoder_dupes.new_ids.iter().cloned().collect(),
        decoder_purchase_ids: duplicates
            .decoder_purchase_dupes
            .new_ids
            .iter()
            .cloned()
            .collect(),
        digital_roster_ids: duplicates
            .digital_roster_dupes
            .new_ids
            .iter()
            .cloned()
            .collect(),
        extra_budget_ids: duplicates
            .extra_budget_dupes
            .new_ids
            .iter()
            .cloned()
            .collect(),
    }
}

fn synthesize_rolling_stock_id(
    model_id: &str,
    prototype_id: &str,
    road_number: Option<&str>,
    index: usize,
) -> String {
    format!(
        "rs::{model_id}::{prototype_id}::{}::{index}",
        road_number.unwrap_or_default()
    )
}

/// Map a sqlx error to a `BackupError`, producing a human-readable message for
/// SQLite foreign key violations (error code 787) instead of the raw SQLite error string.
fn map_db_error(e: sqlx::Error, context: &str) -> BackupError {
    if let sqlx::Error::Database(ref db_err) = e
        && db_err.code().as_deref() == Some("787")
    {
        return BackupError::DatabaseError(format!(
            "Foreign key constraint failed while inserting {context}: \
             a referenced record does not exist in the database. \
             Ensure all manufacturers, railway companies, and sellers \
             in the manifest are present and consistent.",
        ));
    }
    BackupError::DatabaseError(e.to_string())
}

/// SQLite-backed implementation of the `ImportRepository` port.
///
/// Handles all raw SQL, duplicate checking, and transactional writes for the import pipeline.
pub struct SqliteImportRepository {
    pool: SqlitePool,
}

impl SqliteImportRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    async fn exists_by_id(
        tx: &mut Transaction<'_, Sqlite>,
        query: &'static str,
        id: &str,
    ) -> Result<bool, BackupError> {
        sqlx::query_scalar(query)
            .bind(id)
            .fetch_one(&mut **tx)
            .await
            .map(|count: i64| count > 0)
            .map_err(|e| BackupError::DatabaseError(e.to_string()))
    }

    /// Adds the rolling stocks that are not in the model yet, and returns how many they are.
    async fn insert_rolling_stocks_for_model(
        tx: &mut Transaction<'_, Sqlite>,
        model: &RailwayModelRecord,
        log: &mut IssueLog,
    ) -> Result<u32, BackupError> {
        let mut added = 0u32;

        for (index, rs) in model.rolling_stocks.iter().enumerate() {
            let rs_id = rs.id.clone().unwrap_or_else(|| {
                synthesize_rolling_stock_id(
                    &model.id,
                    &rs.prototype_id,
                    rs.road_number.as_deref(),
                    index,
                )
            });

            // Present already when the model was here before
            let exists: bool = sqlx::query_scalar(
                "SELECT EXISTS (SELECT 1 FROM rolling_stocks \
                 WHERE id = ? AND railway_model_id = ?)",
            )
            .bind(&rs_id)
            .bind(&model.id)
            .fetch_one(&mut **tx)
            .await
            .map_err(|e| BackupError::DatabaseError(e.to_string()))?;
            if exists {
                continue;
            }

            let series_code: Option<String> =
                sqlx::query_scalar("SELECT series_code FROM prototypes WHERE id = ?")
                    .bind(&rs.prototype_id)
                    .fetch_optional(&mut **tx)
                    .await
                    .map_err(|e| BackupError::DatabaseError(e.to_string()))?;
            let label = format!(
                "{}: {} {}",
                log.model(&model.id),
                series_code.as_ref().unwrap_or(&rs.prototype_id),
                rs.road_number.as_deref().unwrap_or_default()
            );
            let result = sqlx::query(
                "INSERT INTO rolling_stocks \
                 (id, railway_model_id, prototype_id, livery_id, type_override, \
                  service_level_override, road_number, friendly_name, depot, length_inches, \
                  length_millimeters, technical_minimum_radius_mm, technical_coupling_socket, \
                  technical_coupling_close_couplers, technical_coupling_digital_shunting, \
                  technical_flywheel_fitted, technical_body_shell, technical_chassis, \
                  technical_interior_lights, technical_lights, technical_sprung_buffers, \
                  dcc_interface, control, is_dummy) \
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(&rs_id)
            .bind(&model.id)
            .bind(&rs.prototype_id)
            .bind(&rs.livery_id)
            .bind(&rs.type_override)
            .bind(&rs.service_level_override)
            .bind(&rs.road_number)
            .bind(&rs.friendly_name)
            .bind(&rs.depot)
            .bind(rs.length_inches)
            .bind(rs.length_millimeters)
            .bind(rs.technical_minimum_radius_mm)
            .bind(&rs.technical_coupling_socket)
            .bind(&rs.technical_coupling_close_couplers)
            .bind(&rs.technical_coupling_digital_shunting)
            .bind(&rs.technical_flywheel_fitted)
            .bind(&rs.technical_body_shell)
            .bind(&rs.technical_chassis)
            .bind(&rs.technical_interior_lights)
            .bind(&rs.technical_lights)
            .bind(&rs.technical_sprung_buffers)
            .bind(&rs.dcc_interface)
            .bind(&rs.control)
            .bind(rs.is_dummy.unwrap_or(false) as i64)
            .execute(&mut **tx)
            .await;
            if log.saved(ImportRecordType::RollingStocks, label.trim_end(), result)? {
                added += 1;
            }
        }

        Ok(added)
    }

    /// The owned rolling stock of a card, added when it is not here yet.
    async fn resolve_maintenance_ors_id(
        tx: &mut Transaction<'_, Sqlite>,
        card: &MaintenanceCardRecord,
        label: &str,
        log: &mut IssueLog,
    ) -> Result<Option<String>, BackupError> {
        let id = match &card.owned_rolling_stock_id {
            Some(id) => {
                let exists = Self::exists_by_id(
                    tx,
                    "SELECT COUNT(1) FROM owned_rolling_stocks WHERE id = ?",
                    id,
                )
                .await?;
                if exists {
                    return Ok(Some(id.clone()));
                }
                id.clone()
            }
            None => Uuid::new_v4().to_string(),
        };
        let result =
            sqlx::query("INSERT INTO owned_rolling_stocks (id, collection_item_id) VALUES (?, ?)")
                .bind(&id)
                .bind(&card.collection_item_id)
                .execute(&mut **tx)
                .await;
        let saved = log.saved(ImportRecordType::MaintenanceCards, label, result)?;
        Ok(saved.then_some(id))
    }

    async fn ensure_default_collection(
        tx: &mut Transaction<'_, Sqlite>,
    ) -> Result<(), BackupError> {
        sqlx::query("INSERT OR IGNORE INTO collections (id, name) VALUES (?, ?)")
            .bind(DEFAULT_COLLECTION_ID)
            .bind("My Collection")
            .execute(&mut **tx)
            .await
            .map_err(|e| BackupError::DatabaseError(e.to_string()))?;

        Ok(())
    }

    async fn persist_collection_items(
        tx: &mut Transaction<'_, Sqlite>,
        data: &DataContainerDto,
        new_ids: &NewIdSets,
        log: &mut IssueLog,
    ) -> Result<u32, BackupError> {
        let mut added = 0u32;

        for item in data
            .collection_items
            .iter()
            .filter(|i| new_ids.item_ids.contains(&i.id))
        {
            let label = log.item(&item.id);
            let conditions = schema_purchase_condition_to_db(item.purchase_condition.as_deref())
                .and_then(|purchase| {
                    let model = schema_model_condition_to_db(item.model_condition.as_deref())?;
                    let packaging = schema_box_condition_to_db(item.box_condition.as_deref())?;
                    Ok((purchase, model, packaging))
                });
            let Some((purchase_condition, model_condition, box_condition)) =
                log.known(ImportRecordType::CollectionItems, &label, conditions)
            else {
                continue;
            };

            let result = sqlx::query(
                "INSERT INTO collection_items \
                 (id, collection_id, railway_model_id, added_date, removed_date, \
                  purchase_condition, model_condition, box_condition, notes) \
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(&item.id)
            .bind(DEFAULT_COLLECTION_ID)
            .bind(&item.railway_model_id)
            .bind(&item.added_date)
            .bind(&item.removed_date)
            .bind(purchase_condition)
            .bind(model_condition)
            .bind(box_condition)
            .bind(&item.notes)
            .execute(&mut **tx)
            .await;
            // The purchase belongs to a record that was not imported
            if !log.saved(ImportRecordType::CollectionItems, &label, result)? {
                continue;
            }
            added += 1;

            if let Some(ref purchase) = item.purchase {
                Self::insert_purchase(tx, item, purchase, &label, log).await?;
            }
        }

        Ok(added)
    }

    async fn insert_purchase(
        tx: &mut Transaction<'_, Sqlite>,
        item: &CollectionItemRecord,
        purchase: &PurchaseRecord,
        label: &str,
        log: &mut IssueLog,
    ) -> Result<(), BackupError> {
        let purchase_type = schema_purchase_type_to_db(&purchase.r#type);
        let Some(purchase_type) = log.known(ImportRecordType::Purchases, label, purchase_type)
        else {
            return Ok(());
        };
        let purchase_date = purchase.purchase_date.as_ref().unwrap_or(&item.added_date);
        let amount = |money: &Option<MoneyRecord>| money.as_ref().map(|m| m.amount as i64);
        let currency = |money: &Option<MoneyRecord>| money.as_ref().map(|m| m.currency.clone());

        let result = sqlx::query(
            "INSERT INTO purchase_infos \
             (id, collection_item_id, purchase_type, purchase_date, seller_id, buyer_id, \
              purchased_price_amount, purchased_price_currency, \
              sale_date, sale_price_amount, sale_price_currency, \
              deposit_amount, deposit_currency, \
              preorder_total_amount, preorder_total_currency, expected_date) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(&item.id)
        .bind(purchase_type)
        .bind(purchase_date)
        .bind(&purchase.seller_id)
        .bind(&purchase.buyer_id)
        .bind(amount(&purchase.price))
        .bind(currency(&purchase.price))
        .bind(&purchase.sale_date)
        .bind(amount(&purchase.sale_price))
        .bind(currency(&purchase.sale_price))
        .bind(amount(&purchase.deposit_amount))
        .bind(currency(&purchase.deposit_amount))
        .bind(amount(&purchase.preorder_total))
        .bind(currency(&purchase.preorder_total))
        .bind(&purchase.expected_delivery)
        .execute(&mut **tx)
        .await;
        log.saved(ImportRecordType::Purchases, label, result)?;
        Ok(())
    }

    /// The id, if the record is here; otherwise the link is reported as removed.
    async fn link_if_present<'r>(
        tx: &mut Transaction<'_, Sqlite>,
        query: &'static str,
        id: Option<&'r str>,
        label: &str,
        log: &mut IssueLog,
    ) -> Result<Option<&'r str>, BackupError> {
        let Some(id) = id else {
            return Ok(None);
        };
        if Self::exists_by_id(tx, query, id).await? {
            return Ok(Some(id));
        }
        log.add(
            ImportRecordType::OwnedRollingStocks,
            label,
            ImportIssueReason::LinkRemoved,
            Some(id.to_string()),
        );
        Ok(None)
    }

    async fn persist_owned_rolling_stocks(
        tx: &mut Transaction<'_, Sqlite>,
        data: &DataContainerDto,
        log: &mut IssueLog,
    ) -> Result<u32, BackupError> {
        let mut added = 0u32;

        for ors in &data.owned_rolling_stocks {
            let exists = Self::exists_by_id(
                tx,
                "SELECT COUNT(1) FROM owned_rolling_stocks WHERE id = ?",
                &ors.id,
            )
            .await?;
            if exists {
                continue;
            }

            let label = log.owned(&ors.id);
            let item_exists = Self::exists_by_id(
                tx,
                "SELECT COUNT(1) FROM collection_items WHERE id = ?",
                &ors.collection_item_id,
            )
            .await?;
            if !item_exists {
                log.missing(
                    ImportRecordType::OwnedRollingStocks,
                    &label,
                    &ors.collection_item_id,
                );
                continue;
            }

            let rolling_stock_id = Self::link_if_present(
                tx,
                "SELECT COUNT(1) FROM rolling_stocks WHERE id = ?",
                ors.rolling_stock_id.as_deref(),
                &label,
                log,
            )
            .await?;
            let decoder_id = Self::link_if_present(
                tx,
                "SELECT COUNT(1) FROM decoders WHERE id = ?",
                ors.installed_decoder_id.as_deref(),
                &label,
                log,
            )
            .await?;
            let coupler_id = Self::link_if_present(
                tx,
                "SELECT COUNT(1) FROM coupler_types WHERE id = ?",
                ors.current_coupler_id.as_deref(),
                &label,
                log,
            )
            .await?;

            let result = sqlx::query(
                "INSERT INTO owned_rolling_stocks \
                 (id, collection_item_id, rolling_stock_id, notes, dcc_address, \
                  installed_decoder_id, decoder_from_stock, current_coupler_id) \
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(&ors.id)
            .bind(&ors.collection_item_id)
            .bind(rolling_stock_id)
            .bind(&ors.notes)
            .bind(ors.dcc_address)
            .bind(decoder_id)
            .bind(ors.decoder_from_stock && decoder_id.is_some())
            .bind(coupler_id)
            .execute(&mut **tx)
            .await;
            if log.saved(ImportRecordType::OwnedRollingStocks, &label, result)? {
                added += 1;
            }
        }

        Ok(added)
    }

    async fn persist_digital_roster(
        tx: &mut Transaction<'_, Sqlite>,
        data: &DataContainerDto,
        new_ids: &NewIdSets,
        log: &mut IssueLog,
    ) -> Result<u32, BackupError> {
        let mut added = 0u32;

        for item in data
            .digital_rolling_stocks
            .iter()
            .filter(|i| new_ids.digital_roster_ids.contains(&i.id))
        {
            let ors_exists = Self::exists_by_id(
                tx,
                "SELECT COUNT(1) FROM owned_rolling_stocks WHERE id = ?",
                &item.owned_rolling_stock_id,
            )
            .await?;

            if !ors_exists {
                let owned_id = &item.owned_rolling_stock_id;
                log.missing(ImportRecordType::DigitalRollingStocks, &item.id, owned_id);
                continue;
            }

            let label = log.owned(&item.owned_rolling_stock_id);
            let result = sqlx::query(
                "UPDATE owned_rolling_stocks \
                 SET dcc_address = ?, installed_decoder_id = ?, decoder_from_stock = ? \
                 WHERE id = ?",
            )
            .bind(item.dcc_address)
            .bind(&item.decoder_id)
            .bind(item.decoder_from_stock && item.decoder_id.is_some())
            .bind(&item.owned_rolling_stock_id)
            .execute(&mut **tx)
            .await;
            if log.saved(ImportRecordType::DigitalRollingStocks, &label, result)? {
                added += 1;
            }
        }

        Ok(added)
    }

    /// Counts the items owned and what was paid for them, as the collection itself does:
    /// pre-orders are not owned yet, and sold items no longer count for the value.
    async fn refresh_collection_summary(
        tx: &mut Transaction<'_, Sqlite>,
    ) -> Result<(), BackupError> {
        sqlx::query(
            r#"WITH owned AS (
                SELECT rm.category
                FROM collection_items ci
                JOIN railway_models rm ON rm.id = ci.railway_model_id
                LEFT JOIN purchase_infos pi ON pi.collection_item_id = ci.id
                WHERE ci.collection_id = ?1 AND ci.removed_date IS NULL
                  AND COALESCE(pi.purchase_type, '') <> 'PREORDER'
            ), summary AS (
                SELECT COUNT(*) FILTER (WHERE category = 'LOCOMOTIVES') AS locomotives,
                       COUNT(*) FILTER (WHERE category = 'PASSENGER_CARS') AS passenger_cars,
                       COUNT(*) FILTER (WHERE category = 'FREIGHT_CARS') AS freight_cars,
                       COUNT(*) FILTER (WHERE category = 'RAILCARS') AS railcars,
                       COUNT(*) FILTER (WHERE category = 'TRAIN_SETS') AS train_sets,
                       COUNT(*) FILTER (WHERE category = 'STARTER_SETS') AS starter_sets,
                       COUNT(*) FILTER (WHERE category = 'ELECTRIC_MULTIPLE_UNITS') AS units
                FROM owned
            )
            UPDATE collections SET
                locomotives_count = summary.locomotives,
                passenger_cars_count = summary.passenger_cars,
                freight_cars_count = summary.freight_cars,
                railcars_count = summary.railcars,
                train_sets_count = summary.train_sets,
                starter_sets_count = summary.starter_sets,
                electric_multiple_units_count = summary.units
            FROM summary
            WHERE id = ?1"#,
        )
        .bind(DEFAULT_COLLECTION_ID)
        .execute(&mut **tx)
        .await
        .map_err(|e| BackupError::DatabaseError(e.to_string()))?;

        sqlx::query(REFRESH_COLLECTION_TOTALS)
            .execute(&mut **tx)
            .await
            .map_err(|e| BackupError::DatabaseError(e.to_string()))?;

        Ok(())
    }

    async fn persist_manufacturers(
        tx: &mut Transaction<'_, Sqlite>,
        data: &DataContainerDto,
        new_ids: &NewIdSets,
        log: &mut IssueLog,
    ) -> Result<u32, BackupError> {
        let mut added = 0u32;

        for manufacturer in data
            .manufacturers
            .iter()
            .filter(|m| new_ids.manufacturer_ids.contains(&m.id))
        {
            let status = schema_manufacturer_status_to_db(manufacturer.status.as_deref());
            let Some(status) =
                log.known(ImportRecordType::Manufacturers, &manufacturer.name, status)
            else {
                continue;
            };
            let label = manufacturer.name.clone();
            let result = sqlx::query(
                "INSERT INTO manufacturers \
                 (id, name, registered_company_name, country_code, website_url, status, \
                  street_address, extended_address, city, state_region, postal_code) \
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(&manufacturer.id)
            .bind(&manufacturer.name)
            .bind(&manufacturer.registered_company_name)
            .bind(&manufacturer.country_code)
            .bind(&manufacturer.website_url)
            .bind(status)
            .bind(&manufacturer.street_address)
            .bind(&manufacturer.extended_address)
            .bind(&manufacturer.city)
            .bind(&manufacturer.state_region)
            .bind(&manufacturer.postal_code)
            .execute(&mut **tx)
            .await;
            if !log.saved(ImportRecordType::Manufacturers, &label, result)? {
                continue;
            }
            added += 1;
        }

        // Also those that were here already. The archive never removes a favourite.
        for manufacturer in data
            .manufacturers
            .iter()
            .filter(|manufacturer| manufacturer.is_favourite == Some(true))
        {
            sqlx::query(
                "UPDATE manufacturers SET is_favourite = 1 WHERE id = \
                 (SELECT id FROM manufacturers WHERE id = ?1 OR LOWER(name) = LOWER(?2) \
                  ORDER BY id = ?1 DESC LIMIT 1)",
            )
            .bind(&manufacturer.id)
            .bind(&manufacturer.name)
            .execute(&mut **tx)
            .await
            .map_err(|e| BackupError::DatabaseError(e.to_string()))?;
        }

        Ok(added)
    }

    async fn persist_railway_companies(
        tx: &mut Transaction<'_, Sqlite>,
        data: &DataContainerDto,
        log: &mut IssueLog,
    ) -> Result<u32, BackupError> {
        let mut added = 0u32;

        for company in &data.railway_companies {
            let exists: bool = sqlx::query_scalar(
                "SELECT EXISTS (SELECT 1 FROM railway_companies \
                 WHERE id = ?1 OR LOWER(name) = LOWER(?2))",
            )
            .bind(&company.id)
            .bind(&company.name)
            .fetch_one(&mut **tx)
            .await
            .map_err(|e| BackupError::DatabaseError(e.to_string()))?;
            if exists {
                continue;
            }
            let status = schema_railway_company_status_to_db(company.status.as_deref());
            let Some(status) = log.known(ImportRecordType::RailwayCompanies, &company.name, status)
            else {
                continue;
            };
            let label = company.name.clone();
            let result = sqlx::query(
                "INSERT INTO railway_companies \
                 (id, name, country_code, status, operating_since, operating_until, is_custom) \
                 VALUES (?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(&company.id)
            .bind(&company.name)
            .bind(&company.country_code)
            .bind(status)
            .bind(&company.operating_since)
            .bind(&company.operating_until)
            .bind(company.is_custom == Some(true))
            .execute(&mut **tx)
            .await;
            if !log.saved(ImportRecordType::RailwayCompanies, &label, result)? {
                continue;
            }
            added += 1;
        }

        // Also those that were here already. The archive never removes a favourite.
        for company in data
            .railway_companies
            .iter()
            .filter(|company| company.is_favourite == Some(true))
        {
            sqlx::query(
                "UPDATE railway_companies SET is_favourite = 1 WHERE id = \
                 (SELECT id FROM railway_companies WHERE id = ?1 OR LOWER(name) = LOWER(?2) \
                  ORDER BY id = ?1 DESC LIMIT 1)",
            )
            .bind(&company.id)
            .bind(&company.name)
            .execute(&mut **tx)
            .await
            .map_err(|e| BackupError::DatabaseError(e.to_string()))?;
        }

        Ok(added)
    }

    async fn persist_railway_models(
        tx: &mut Transaction<'_, Sqlite>,
        data: &DataContainerDto,
        new_ids: &NewIdSets,
        duplicates: &AllDuplicates,
        log: &mut IssueLog,
    ) -> Result<u32, BackupError> {
        let mut added = 0u32;

        for model in data
            .railway_models
            .iter()
            .filter(|m| new_ids.model_ids.contains(&m.id))
        {
            let label = log.model(&model.id);
            let values = schema_power_method_to_db(&model.power_method).and_then(|power_method| {
                Ok((power_method, schema_category_to_db(&model.category)?))
            });
            let Some((power_method, category)) =
                log.known(ImportRecordType::RailwayModels, &label, values)
            else {
                continue;
            };

            let result = sqlx::query(
                "INSERT INTO railway_models \
                 (id, manufacturer_id, product_code, power_method, scale, epoch, \
                  category, delivery_date, availability_status, total_length_mm) \
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(&model.id)
            .bind(&model.manufacturer_id)
            .bind(&model.product_code)
            .bind(power_method)
            .bind(&model.scale)
            .bind(&model.epoch)
            .bind(category)
            .bind(&model.delivery_date)
            .bind(&model.availability_status)
            .bind(model.total_length_millimeters)
            .execute(&mut **tx)
            .await;
            if !log.saved(ImportRecordType::RailwayModels, &label, result)? {
                continue;
            }
            added += 1;

            for language in LocalizedTextRecord::LANGUAGES {
                let description = model.description.get(language);
                let details = model.details.as_ref().and_then(|d| d.get(language));

                if description.is_some() || details.is_some() {
                    let result = sqlx::query(
                        "INSERT INTO railway_model_translations \
                         (railway_model_id, language_code, description, details) \
                         VALUES (?, ?, ?, ?)",
                    )
                    .bind(&model.id)
                    .bind(language.to_string())
                    .bind(description)
                    .bind(details)
                    .execute(&mut **tx)
                    .await;
                    log.saved(
                        ImportRecordType::Descriptions,
                        &format!("{label} ({language})"),
                        result,
                    )?;
                }
            }

            Self::insert_rolling_stocks_for_model(tx, model, log).await?;
        }

        for model_id in &duplicates.railway_model_dupes.new_ids {
            rebuild_search_index(model_id, tx)
                .await
                .map_err(|e| BackupError::DatabaseError(e.to_string()))?;
        }

        Ok(added)
    }

    async fn persist_duplicate_model_rolling_stocks(
        tx: &mut Transaction<'_, Sqlite>,
        data: &DataContainerDto,
        new_ids: &NewIdSets,
        log: &mut IssueLog,
    ) -> Result<(), BackupError> {
        let duplicate_model_ids: Vec<&str> = data
            .railway_models
            .iter()
            .filter(|m| !new_ids.model_ids.contains(&m.id))
            .map(|m| m.id.as_str())
            .collect();

        if duplicate_model_ids.is_empty() {
            return Ok(());
        }

        let placeholders = duplicate_model_ids
            .iter()
            .map(|_| "?")
            .collect::<Vec<_>>()
            .join(", ");
        let query = format!("SELECT id FROM railway_models WHERE id IN ({placeholders})");
        let mut query_builder = sqlx::query_scalar::<_, String>(sqlx::AssertSqlSafe(query));
        for model_id in &duplicate_model_ids {
            query_builder = query_builder.bind(*model_id);
        }

        let confirmed_duplicate_ids: HashSet<String> = query_builder
            .fetch_all(&mut **tx)
            .await
            .map_err(|e| BackupError::DatabaseError(e.to_string()))?
            .into_iter()
            .collect();

        for model in data
            .railway_models
            .iter()
            .filter(|m| confirmed_duplicate_ids.contains(&m.id))
        {
            let added = Self::insert_rolling_stocks_for_model(tx, model, log).await?;
            if added > 0 {
                rebuild_search_index(&model.id, tx)
                    .await
                    .map_err(|e| BackupError::DatabaseError(e.to_string()))?;
            }
        }

        Ok(())
    }

    async fn persist_sellers(
        tx: &mut Transaction<'_, Sqlite>,
        data: &DataContainerDto,
        new_ids: &NewIdSets,
        log: &mut IssueLog,
    ) -> Result<u32, BackupError> {
        let mut added = 0u32;

        for seller in data
            .sellers
            .iter()
            .filter(|s| new_ids.seller_ids.contains(&s.id))
        {
            let seller_type = schema_seller_type_to_db(&seller.seller_type);
            let Some(seller_type) = log.known(ImportRecordType::Sellers, &seller.name, seller_type)
            else {
                continue;
            };
            let address = seller.address.as_ref();
            let label = seller.name.clone();
            let result = sqlx::query(
                "INSERT INTO sellers \
                 (id, name, type, email, phone, website_url, \
                  street_address, city, state_region, postal_code, country_code, is_favourite) \
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(&seller.id)
            .bind(&seller.name)
            .bind(seller_type)
            .bind(&seller.email)
            .bind(&seller.phone)
            .bind(&seller.website_url)
            .bind(address.and_then(|a| a.street.as_deref()))
            .bind(address.and_then(|a| a.city.as_deref()))
            .bind(address.and_then(|a| a.region.as_deref()))
            .bind(address.and_then(|a| a.postal_code.as_deref()))
            .bind(address.and_then(|a| a.country_code.as_deref()))
            .bind(seller.is_favourite)
            .execute(&mut **tx)
            .await;
            if !log.saved(ImportRecordType::Sellers, &label, result)? {
                continue;
            }
            added += 1;
        }

        // The shops that come with the application are always there already. What was decided
        // here about a seller stays.
        for seller in data
            .sellers
            .iter()
            .filter(|s| !new_ids.seller_ids.contains(&s.id) && s.is_favourite.is_some())
        {
            sqlx::query(
                "UPDATE sellers SET is_favourite = ?2 WHERE id = ?1 AND is_favourite IS NULL",
            )
            .bind(&seller.id)
            .bind(seller.is_favourite)
            .execute(&mut **tx)
            .await
            .map_err(|e| BackupError::DatabaseError(e.to_string()))?;
        }

        Ok(added)
    }

    async fn persist_track_products(
        tx: &mut Transaction<'_, Sqlite>,
        data: &DataContainerDto,
        new_ids: &NewIdSets,
        log: &mut IssueLog,
    ) -> Result<u32, BackupError> {
        let mut added = 0u32;

        for product in &data.track_products {
            if !new_ids.track_product_ids.contains(&product.track_id) {
                Self::complete_track_product(tx, product).await?;
                continue;
            }
            let product_db_id = Uuid::new_v4().to_string();
            let label = log.product(&product.manufacturer_id, &product.product_code);
            let result = sqlx::query(
                "INSERT INTO track_products \
                 (id, track_id, manufacturer_id, product_code, \
                  track_type, track_code, with_roadbed, length_mm, radius_mm, \
                  scale, power_method, \
                  created_at, updated_at, version) \
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, 0)",
            )
            .bind(&product_db_id)
            .bind(&product.track_id)
            .bind(&product.manufacturer_id)
            .bind(&product.product_code)
            .bind(&product.track_type)
            .bind(&product.track_code)
            .bind(product.with_roadbed as i64)
            .bind(track_measure(product.length))
            .bind(track_measure(product.radius))
            .bind(&product.scale)
            .bind(&product.power_method)
            .execute(&mut **tx)
            .await;
            if !log.saved(ImportRecordType::TrackProducts, &label, result)? {
                continue;
            }
            added += 1;

            for language in LocalizedTextRecord::LANGUAGES {
                let description = product.description.get(language);
                let details = product.details.as_ref().and_then(|d| d.get(language));

                if description.is_some() || details.is_some() {
                    let result = sqlx::query(
                        "INSERT INTO track_product_translations \
                         (track_id, language_code, description, details) \
                         VALUES (?, ?, ?, ?)",
                    )
                    .bind(&product.track_id)
                    .bind(language.to_string())
                    .bind(description)
                    .bind(details)
                    .execute(&mut **tx)
                    .await;
                    log.saved(ImportRecordType::Descriptions, &label, result)?;
                }
            }
        }

        Ok(added)
    }

    /// Fills in what is missing in a track product that is already present, without replacing
    /// anything.
    async fn complete_track_product(
        tx: &mut Transaction<'_, Sqlite>,
        product: &TrackProductRecord,
    ) -> Result<(), BackupError> {
        sqlx::query(
            "UPDATE track_products \
             SET scale = COALESCE(scale, ?2), power_method = COALESCE(power_method, ?3) \
             WHERE track_id = ?1",
        )
        .bind(&product.track_id)
        .bind(&product.scale)
        .bind(&product.power_method)
        .execute(&mut **tx)
        .await
        .map_err(|e| BackupError::DatabaseError(e.to_string()))?;

        for language in LocalizedTextRecord::LANGUAGES {
            let details = product.details.as_ref().and_then(|d| d.get(language));
            let Some(details) = details else {
                continue;
            };
            sqlx::query(
                "INSERT INTO track_product_translations (track_id, language_code, details) \
                 VALUES (?1, ?2, ?3) \
                 ON CONFLICT (track_id, language_code) \
                 DO UPDATE SET details = excluded.details, updated_at = CURRENT_TIMESTAMP \
                 WHERE COALESCE(details, '') = ''",
            )
            .bind(&product.track_id)
            .bind(language.to_string())
            .bind(details)
            .execute(&mut **tx)
            .await
            .map_err(|e| BackupError::DatabaseError(e.to_string()))?;
        }
        Ok(())
    }

    async fn persist_track_inventories(
        tx: &mut Transaction<'_, Sqlite>,
        data: &DataContainerDto,
        new_ids: &NewIdSets,
        log: &mut IssueLog,
    ) -> Result<u32, BackupError> {
        let mut added = 0u32;

        for inventory in data
            .track_inventories
            .iter()
            .filter(|inv| new_ids.track_inventory_ids.contains(&inv.id))
        {
            let label = inventory.name.clone();
            let result = sqlx::query(
                "INSERT INTO track_inventories \
                 (id, name, description, created_at, updated_at, version) \
                 VALUES (?, ?, ?, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, 0)",
            )
            .bind(&inventory.id)
            .bind(&inventory.name)
            .bind(&inventory.description)
            .execute(&mut **tx)
            .await;
            if !log.saved(ImportRecordType::TrackInventories, &label, result)? {
                continue;
            }
            added += 1;

            for item in &inventory.items {
                let result = sqlx::query(
                    "INSERT INTO track_inventory_items \
                     (inventory_id, track_id, quantity, required) \
                     VALUES (?, ?, ?, ?) \
                     ON CONFLICT (inventory_id, track_id) \
                     DO UPDATE SET quantity = quantity + excluded.quantity, \
                                   required = MAX(required, excluded.required)",
                )
                .bind(&inventory.id)
                .bind(&item.track_id)
                .bind(item.quantity)
                .bind(item.required)
                .execute(&mut **tx)
                .await;
                log.saved(
                    ImportRecordType::InventoryItems,
                    &format!("{label}: {}", item.track_id),
                    result,
                )?;
            }

            for purchase in &inventory.purchases {
                let result = sqlx::query(
                    "INSERT INTO track_purchases \
                     (id, inventory_id, track_id, quantity, \
                      price_amount, price_currency, seller_id, purchase_date, created_at) \
                     VALUES (?, ?, ?, ?, ?, ?, ?, ?, CURRENT_TIMESTAMP)",
                )
                .bind(&purchase.id)
                .bind(&inventory.id)
                .bind(&purchase.track_id)
                .bind(purchase.quantity)
                .bind(purchase.price.amount as i64)
                .bind(&purchase.price.currency)
                .bind(&purchase.seller_id)
                .bind(&purchase.purchase_date)
                .execute(&mut **tx)
                .await;
                log.saved(
                    ImportRecordType::InventoryPurchases,
                    &format!(
                        "{label}: {} ({})",
                        purchase.track_id, purchase.purchase_date
                    ),
                    result,
                )?;
            }
        }

        Ok(added)
    }

    async fn persist_scenery_products(
        tx: &mut Transaction<'_, Sqlite>,
        data: &DataContainerDto,
        new_ids: &NewIdSets,
        log: &mut IssueLog,
    ) -> Result<u32, BackupError> {
        let mut added = 0u32;

        for product in data
            .scenery_products
            .iter()
            .filter(|p| new_ids.scenery_product_ids.contains(&p.id))
        {
            let label = log.product(&product.manufacturer_id, &product.product_code);
            let result = sqlx::query(
                "INSERT INTO scenery_products \
                 (id, manufacturer_id, product_code, category, scale, length_mm, width_mm, \
                  height_mm, delivery_date) \
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(&product.id)
            .bind(&product.manufacturer_id)
            .bind(&product.product_code)
            .bind(&product.category)
            .bind(&product.scale)
            .bind(product.length_mm)
            .bind(product.width_mm)
            .bind(product.height_mm)
            .bind(&product.delivery_date)
            .execute(&mut **tx)
            .await;
            if !log.saved(ImportRecordType::SceneryProducts, &label, result)? {
                continue;
            }
            added += 1;

            for language in LocalizedTextRecord::LANGUAGES {
                let description = product.description.get(language);
                let details = product.details.as_ref().and_then(|d| d.get(language));
                if description.is_none() && details.is_none() {
                    continue;
                }
                let result = sqlx::query(
                    "INSERT INTO scenery_product_translations \
                     (scenery_id, language_code, description, details) VALUES (?, ?, ?, ?)",
                )
                .bind(&product.id)
                .bind(language.to_string())
                .bind(description)
                .bind(details)
                .execute(&mut **tx)
                .await;
                log.saved(ImportRecordType::Descriptions, &label, result)?;
            }

            rebuild_scenery_search_index(tx, &product.id)
                .await
                .map_err(|e| map_db_error(e, "scenery search index"))?;
        }

        Ok(added)
    }

    /// The ids of the scenery products here, by their id in the archive.
    ///
    /// A product already present may have got another id here.
    async fn local_scenery_ids<'d>(
        tx: &mut Transaction<'_, Sqlite>,
        data: &'d DataContainerDto,
    ) -> Result<HashMap<&'d str, String>, BackupError> {
        let mut local_ids = HashMap::new();
        for product in &data.scenery_products {
            let local_id: Option<String> = sqlx::query_scalar(
                "SELECT id FROM scenery_products \
                 WHERE id = ?1 OR (manufacturer_id = ?2 AND product_code = ?3) \
                 ORDER BY product_code = ?3 AND manufacturer_id = ?2 DESC LIMIT 1",
            )
            .bind(&product.id)
            .bind(&product.manufacturer_id)
            .bind(&product.product_code)
            .fetch_optional(&mut **tx)
            .await
            .map_err(|e| map_db_error(e, "scenery product"))?;
            if let Some(local_id) = local_id {
                local_ids.insert(product.id.as_str(), local_id);
            }
        }
        Ok(local_ids)
    }

    /// The images of the track and scenery products and publications, new or already present.
    async fn product_images(
        tx: &mut Transaction<'_, Sqlite>,
        data: &DataContainerDto,
        new_ids: &NewIdSets,
    ) -> Result<Vec<PendingImage>, BackupError> {
        let tracks = data.track_products.iter().filter_map(|product| {
            Some(PendingImage {
                source: product.image.clone()?,
                target: ImportTarget::Owner {
                    folder: ImageFolder::Tracks,
                    id: product.track_id.clone(),
                    is_new: new_ids.track_product_ids.contains(&product.track_id),
                },
            })
        });
        let local_ids = Self::local_scenery_ids(tx, data).await?;
        let scenery = data.scenery_products.iter().filter_map(|product| {
            Some(PendingImage {
                source: product.image.clone()?,
                target: ImportTarget::Owner {
                    folder: ImageFolder::Accessories,
                    id: local_ids.get(product.id.as_str())?.clone(),
                    is_new: new_ids.scenery_product_ids.contains(&product.id),
                },
            })
        });
        let local_ids = local_publication_ids(tx, data).await?;
        let publications = data.publications.iter().filter_map(|publication| {
            Some(PendingImage {
                source: publication.image.clone()?,
                target: ImportTarget::Owner {
                    folder: ImageFolder::Publications,
                    id: local_ids.get(publication.id.as_str())?.to_string(),
                    is_new: new_ids.publication_ids.contains(&publication.id),
                },
            })
        });
        Ok(tracks.chain(scenery).chain(publications).collect())
    }

    async fn persist_scenery_inventories(
        tx: &mut Transaction<'_, Sqlite>,
        data: &DataContainerDto,
        new_ids: &NewIdSets,
        log: &mut IssueLog,
    ) -> Result<u32, BackupError> {
        let local_ids = Self::local_scenery_ids(tx, data).await?;
        let local_id = |id: &str| local_ids.get(id).cloned().unwrap_or_else(|| id.to_string());

        let mut added = 0u32;

        for inventory in data
            .scenery_inventories
            .iter()
            .filter(|inventory| new_ids.scenery_inventory_ids.contains(&inventory.id))
        {
            let label = inventory.name.clone();
            let result = sqlx::query(
                "INSERT INTO scenery_inventories (id, name, description) VALUES (?, ?, ?)",
            )
            .bind(&inventory.id)
            .bind(&inventory.name)
            .bind(&inventory.description)
            .execute(&mut **tx)
            .await;
            if !log.saved(ImportRecordType::SceneryInventories, &label, result)? {
                continue;
            }
            added += 1;

            for item in inventory.items.iter().filter(|item| item.quantity > 0) {
                let result = sqlx::query(
                    "INSERT INTO scenery_inventory_items (inventory_id, scenery_id, quantity) \
                     VALUES (?, ?, ?) \
                     ON CONFLICT (inventory_id, scenery_id) \
                     DO UPDATE SET quantity = quantity + excluded.quantity",
                )
                .bind(&inventory.id)
                .bind(local_id(&item.scenery_id))
                .bind(item.quantity)
                .execute(&mut **tx)
                .await;
                log.saved(
                    ImportRecordType::InventoryItems,
                    &format!("{label}: {}", item.scenery_id),
                    result,
                )?;
            }

            for purchase in &inventory.purchases {
                let result = sqlx::query(
                    "INSERT INTO scenery_purchases \
                     (id, inventory_id, scenery_id, quantity, price_amount, price_currency, \
                      seller_id, purchase_date) \
                     VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
                )
                .bind(&purchase.id)
                .bind(&inventory.id)
                .bind(local_id(&purchase.scenery_id))
                .bind(purchase.quantity)
                .bind(purchase.price.amount as i64)
                .bind(&purchase.price.currency)
                .bind(&purchase.seller_id)
                .bind(&purchase.purchase_date)
                .execute(&mut **tx)
                .await;
                log.saved(
                    ImportRecordType::InventoryPurchases,
                    &format!(
                        "{label}: {} ({})",
                        purchase.scenery_id, purchase.purchase_date
                    ),
                    result,
                )?;
            }
        }

        Ok(added)
    }

    /// Adds the spare products, and to those already here the purchases and the uses they lack.
    async fn persist_spare_products(
        tx: &mut Transaction<'_, Sqlite>,
        data: &DataContainerDto,
        log: &mut IssueLog,
    ) -> Result<u32, BackupError> {
        let mut added = 0u32;

        for product in &data.spare_products {
            let label = log.product(&product.manufacturer_id, &product.name);
            let local_id: Option<String> = sqlx::query_scalar(
                "SELECT id FROM spare_products \
                 WHERE id = ?1 OR (manufacturer_id = ?2 AND name = ?3) \
                 ORDER BY id = ?1 DESC LIMIT 1",
            )
            .bind(&product.id)
            .bind(&product.manufacturer_id)
            .bind(&product.name)
            .fetch_optional(&mut **tx)
            .await
            .map_err(|e| map_db_error(e, "spare product"))?;
            let is_new = local_id.is_none();
            let id = local_id.unwrap_or_else(|| product.id.clone());

            if is_new {
                let result = sqlx::query(
                    "INSERT INTO spare_products \
                     (id, name, manufacturer_id, product_code, description, part_type, package_size) \
                     VALUES (?, ?, ?, ?, ?, ?, ?)",
                )
                .bind(&id)
                .bind(&product.name)
                .bind(&product.manufacturer_id)
                .bind(&product.product_code)
                .bind(&product.description)
                .bind(&product.part_type)
                .bind(product.package_size)
                .execute(&mut **tx)
                .await;
                if !log.saved(ImportRecordType::SpareProducts, &label, result)? {
                    continue;
                }
                added += 1;
            }

            Self::persist_spare_purchases(tx, product, &id, &label, log).await?;
            Self::persist_used_spare_parts(tx, product, &id, is_new, &label, log).await?;
        }

        Ok(added)
    }

    async fn persist_spare_purchases(
        tx: &mut Transaction<'_, Sqlite>,
        product: &SpareProductRecord,
        product_id: &str,
        label: &str,
        log: &mut IssueLog,
    ) -> Result<(), BackupError> {
        for purchase in &product.purchases {
            let is_here = Self::exists_by_id(
                tx,
                "SELECT COUNT(1) FROM spare_purchases WHERE id = ?",
                &purchase.id,
            )
            .await?;
            if is_here {
                continue;
            }
            let label = format!("{label} ({})", purchase.purchase_date);
            let result = sqlx::query(
                "INSERT INTO spare_purchases \
                 (id, spare_product_id, seller_id, quantity, package_size, unit_price_amount, \
                  price_currency, purchase_date) \
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(&purchase.id)
            .bind(product_id)
            .bind(&purchase.seller_id)
            .bind(purchase.quantity)
            .bind(purchase.package_size)
            .bind(purchase.unit_price.amount as i64)
            .bind(&purchase.unit_price.currency)
            .bind(&purchase.purchase_date)
            .execute(&mut **tx)
            .await;
            if !log.saved(ImportRecordType::InventoryPurchases, &label, result)? {
                continue;
            }
            sqlx::query(
                "INSERT INTO spare_stock_movements \
                 (id, spare_product_id, kind, quantity, movement_date, purchase_id) \
                 VALUES (?, ?, 'PURCHASE', ?, ?, ?)",
            )
            .bind(SpareMovementId::default())
            .bind(product_id)
            .bind(purchase.quantity.saturating_mul(purchase.package_size))
            .bind(&purchase.purchase_date)
            .bind(&purchase.id)
            .execute(&mut **tx)
            .await
            .map_err(|e| map_db_error(e, "spare parts stock"))?;
        }
        Ok(())
    }

    /// Takes the pieces used out of the stock, which never goes below zero.
    async fn persist_used_spare_parts(
        tx: &mut Transaction<'_, Sqlite>,
        product: &SpareProductRecord,
        product_id: &str,
        is_new: bool,
        label: &str,
        log: &mut IssueLog,
    ) -> Result<(), BackupError> {
        const KIND: ImportRecordType = ImportRecordType::UsedSpareParts;

        for used in &product.consumptions {
            let is_here = Self::exists_by_id(
                tx,
                "SELECT COUNT(1) FROM spare_stock_movements WHERE id = ?",
                &used.id,
            )
            .await?;
            if is_here {
                continue;
            }
            let label = format!("{label} ({})", used.date);

            let mut event_id = used.maintenance_event_id.as_ref();
            if let Some(id) = event_id
                && !Self::exists_by_id(
                    tx,
                    "SELECT COUNT(1) FROM maintenance_events WHERE id = ?",
                    id,
                )
                .await?
            {
                // Deleting a service returns its pieces: they must not be taken again
                if !is_new {
                    log.missing(KIND, &label, id);
                    continue;
                }
                let detail = Some(id.to_string());
                log.add(KIND, &label, ImportIssueReason::LinkRemoved, detail);
                event_id = None;
            }

            let stock: i64 = sqlx::query_scalar(
                "SELECT COALESCE(SUM(quantity), 0) FROM spare_stock_movements \
                 WHERE spare_product_id = ?",
            )
            .bind(product_id)
            .fetch_one(&mut **tx)
            .await
            .map_err(|e| map_db_error(e, "spare parts stock"))?;
            if used.quantity > stock {
                let detail = Some(format!("{} > {stock}", used.quantity));
                log.add(KIND, &label, ImportIssueReason::Rejected, detail);
                continue;
            }

            let result = sqlx::query(
                "INSERT INTO spare_stock_movements \
                 (id, spare_product_id, kind, quantity, movement_date, maintenance_event_id) \
                 VALUES (?, ?, 'MAINTENANCE', ?, ?, ?)",
            )
            .bind(&used.id)
            .bind(product_id)
            .bind(-used.quantity)
            .bind(&used.date)
            .bind(event_id)
            .execute(&mut **tx)
            .await;
            log.saved(KIND, &label, result)?;
        }
        Ok(())
    }

    async fn persist_maintenance_cards(
        tx: &mut Transaction<'_, Sqlite>,
        data: &DataContainerDto,
        log: &mut IssueLog,
    ) -> Result<u32, BackupError> {
        let mut added = 0u32;

        for card in &data.maintenance_cards {
            let card_exists = Self::exists_by_id(
                tx,
                "SELECT COUNT(1) FROM maintenance_cards WHERE id = ?",
                &card.id,
            )
            .await?;

            if card_exists {
                continue;
            }

            let item_exists = Self::exists_by_id(
                tx,
                "SELECT COUNT(1) FROM collection_items WHERE id = ?",
                &card.collection_item_id,
            )
            .await?;

            if !item_exists {
                let item_id = &card.collection_item_id;
                log.missing(ImportRecordType::MaintenanceCards, &card.id, item_id);
                continue;
            }

            let label = log.item(&card.collection_item_id);
            let Some(owned_rolling_stock_id) =
                Self::resolve_maintenance_ors_id(tx, card, &label, log).await?
            else {
                continue;
            };

            let result = sqlx::query(
                "INSERT INTO maintenance_cards \
                 (id, owned_rolling_stock_id, last_maintenance_date, next_maintenance_date) \
                 VALUES (?, ?, ?, ?)",
            )
            .bind(&card.id)
            .bind(&owned_rolling_stock_id)
            .bind(&card.last_maintenance_date)
            .bind(&card.next_maintenance_date)
            .execute(&mut **tx)
            .await;
            if !log.saved(ImportRecordType::MaintenanceCards, &label, result)? {
                continue;
            }

            for event in &card.events {
                let event_label = format!("{label}: {}", event.date);
                let maintenance_type = schema_maintenance_type_to_db(&event.r#type);
                let Some(maintenance_type) = log.known(
                    ImportRecordType::MaintenanceEvents,
                    &event_label,
                    maintenance_type,
                ) else {
                    continue;
                };
                let result = sqlx::query(
                    "INSERT INTO maintenance_events \
                     (id, maintenance_card_id, date_performed, maintenance_type, notes) \
                     VALUES (?, ?, ?, ?, ?)",
                )
                .bind(&event.id)
                .bind(&card.id)
                .bind(&event.date)
                .bind(maintenance_type)
                .bind(&event.description)
                .execute(&mut **tx)
                .await;
                log.saved(ImportRecordType::MaintenanceEvents, &event_label, result)?;
            }

            added += 1;
        }

        Ok(added)
    }

    async fn persist_formation_categories(
        tx: &mut Transaction<'_, Sqlite>,
        data: &DataContainerDto,
        new_ids: &NewIdSets,
        log: &mut IssueLog,
    ) -> Result<u32, BackupError> {
        let mut added = 0u32;

        for category in data
            .formation_categories
            .iter()
            .filter(|c| new_ids.formation_category_ids.contains(&c.id))
        {
            let label = category.name.clone();
            let result = sqlx::query(
                "INSERT INTO formation_categories \
                 (id, name, is_custom) \
                 VALUES (?, ?, ?)",
            )
            .bind(&category.id)
            .bind(&category.name)
            .bind(category.is_custom as i64)
            .execute(&mut **tx)
            .await;
            if !log.saved(ImportRecordType::FormationCategories, &label, result)? {
                continue;
            }
            added += 1;
        }

        Ok(added)
    }

    async fn persist_prototypes(
        tx: &mut Transaction<'_, Sqlite>,
        data: &DataContainerDto,
        new_ids: &NewIdSets,
        log: &mut IssueLog,
    ) -> Result<u32, BackupError> {
        let mut added = 0u32;

        for prototype in data
            .prototypes
            .iter()
            .filter(|p| new_ids.prototype_ids.contains(&p.id))
        {
            let label = prototype.series_code.clone();
            let result = sqlx::query(
                "INSERT INTO prototypes \
                 (id, railway_company_id, series_code, variant_code, \
                  specification_type, locomotive_type, \
                  service_level, passenger_car_type, \
                  freight_car_type, railcar_type, \
                  electric_multiple_unit_type, elements_count, is_permanently_coupled, \
                  is_motorized, default_is_dummy, is_custom, family_code) \
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(&prototype.id)
            .bind(&prototype.railway_company_id)
            .bind(&prototype.series_code)
            .bind(&prototype.variant_code)
            .bind(&prototype.specification_type)
            .bind(&prototype.locomotive_type)
            .bind(&prototype.service_level)
            .bind(&prototype.passenger_car_type)
            .bind(&prototype.freight_car_type)
            .bind(&prototype.railcar_type)
            .bind(&prototype.electric_multiple_unit_type)
            .bind(prototype.elements_count)
            .bind(prototype.is_permanently_coupled)
            .bind(prototype.is_motorized)
            .bind(prototype.default_is_dummy)
            .bind(prototype.is_custom)
            .bind(&prototype.family_code)
            .execute(&mut **tx)
            .await;
            if !log.saved(ImportRecordType::Prototypes, &label, result)? {
                continue;
            }
            added += 1;

            for language in LocalizedTextRecord::LANGUAGES {
                let texts = [
                    &prototype.series_label,
                    &prototype.friendly_name,
                    &prototype.notes,
                ]
                .map(|text| text.as_ref().and_then(|text| text.get(language)));
                if texts.iter().all(Option::is_none) {
                    continue;
                }
                let [series_label, friendly_name, notes] = texts;
                let result = sqlx::query(
                    "INSERT INTO prototype_translations \
                     (prototype_id, language_code, series_label, friendly_name, notes) \
                     VALUES (?, ?, ?, ?, ?)",
                )
                .bind(&prototype.id)
                .bind(language.to_string())
                .bind(series_label)
                .bind(friendly_name)
                .bind(notes)
                .execute(&mut **tx)
                .await;
                let label = format!("{label} ({language})");
                log.saved(ImportRecordType::Prototypes, &label, result)?;
            }
        }

        Ok(added)
    }

    async fn persist_liveries(
        tx: &mut Transaction<'_, Sqlite>,
        data: &DataContainerDto,
        new_ids: &NewIdSets,
        log: &mut IssueLog,
    ) -> Result<u32, BackupError> {
        let mut added = 0u32;

        for livery in data
            .liveries
            .iter()
            .filter(|livery| new_ids.livery_ids.contains(&livery.id))
        {
            let label = livery.name.any().unwrap_or(&livery.code).to_string();
            let result = sqlx::query(
                "INSERT INTO liveries (id, railway_company_id, code, is_custom) \
                 VALUES (?, ?, ?, ?)",
            )
            .bind(&livery.id)
            .bind(&livery.railway_company_id)
            .bind(&livery.code)
            .bind(livery.is_custom)
            .execute(&mut **tx)
            .await;
            if !log.saved(ImportRecordType::Liveries, &label, result)? {
                continue;
            }
            added += 1;

            for language in LocalizedTextRecord::LANGUAGES {
                let Some(name) = livery.name.get(language) else {
                    continue;
                };
                let result = sqlx::query(
                    "INSERT INTO livery_translations (livery_id, language_code, name) \
                     VALUES (?, ?, ?)",
                )
                .bind(&livery.id)
                .bind(language.to_string())
                .bind(name)
                .execute(&mut **tx)
                .await;
                let label = format!("{label} ({language})");
                log.saved(ImportRecordType::Liveries, &label, result)?;
            }
        }

        Ok(added)
    }

    async fn persist_train_formations(
        tx: &mut Transaction<'_, Sqlite>,
        data: &DataContainerDto,
        new_ids: &NewIdSets,
        log: &mut IssueLog,
    ) -> Result<u32, BackupError> {
        let mut added = 0u32;

        for formation in data
            .train_formations
            .iter()
            .filter(|f| new_ids.train_formation_ids.contains(&f.id))
        {
            let label = formation.name.clone();
            let result = sqlx::query(
                "INSERT INTO train_formations \
                 (id, name, category_id, start_year, end_year, epoch, notes, \
                  origin, destination, train_number) \
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(&formation.id)
            .bind(&formation.name)
            .bind(&formation.category_id)
            .bind(formation.start_year)
            .bind(formation.end_year)
            .bind(&formation.epoch)
            .bind(&formation.notes)
            .bind(&formation.origin)
            .bind(&formation.destination)
            .bind(&formation.train_number)
            .execute(&mut **tx)
            .await;
            if !log.saved(ImportRecordType::TrainFormations, &label, result)? {
                continue;
            }
            added += 1;

            for (position, source) in (0_i64..).zip(&formation.sources) {
                let source_label = format!("{label}: {}", source.title);
                let result = sqlx::query(
                    "INSERT INTO formation_sources (id, formation_id, position, title, link, note) \
                     VALUES (?, ?, ?, ?, ?, ?)",
                )
                .bind(&source.id)
                .bind(&formation.id)
                .bind(position)
                .bind(&source.title)
                .bind(&source.link)
                .bind(&source.note)
                .execute(&mut **tx)
                .await;
                log.saved(ImportRecordType::FormationSources, &source_label, result)?;
            }

            // A vehicle has one place at most in a formation. In an archive from before that rule
            // it keeps the first, and the others are imported without it. So is a place whose
            // vehicle is not here: without it the train would be shorter.
            let mut elements: Vec<_> = formation.elements.iter().collect();
            elements.sort_by_key(|element| element.position_order);
            let mut vehicles: HashSet<&str> = HashSet::new();
            for (index, element) in elements.into_iter().enumerate() {
                // Counted from 1, as on the page of the train
                let element_label = format!("{label}: {}", index + 1);
                let mut vehicle = element.owned_rolling_stock_id.as_deref();
                let mut place_issue = None;
                if let Some(id) = vehicle {
                    if vehicles.contains(id) {
                        place_issue = Some((ImportIssueReason::RepeatedVehicle, None));
                    } else if log.is_unmatched_vehicle(id) {
                        place_issue = Some((ImportIssueReason::PlaceWithoutVehicle, None));
                    } else if !Self::exists_by_id(
                        tx,
                        "SELECT COUNT(1) FROM owned_rolling_stocks WHERE id = ?",
                        id,
                    )
                    .await?
                    {
                        let detail = Some(id.to_string());
                        place_issue = Some((ImportIssueReason::LinkRemoved, detail));
                    }
                }
                // The place is empty, as if it never had a model
                let is_emptied = place_issue.is_some();
                if is_emptied {
                    vehicle = None;
                }
                let mut livery_id = element.livery_id.as_deref();
                let mut missing_livery = None;
                if let Some(id) = livery_id
                    && !Self::exists_by_id(tx, "SELECT COUNT(1) FROM liveries WHERE id = ?", id)
                        .await?
                {
                    missing_livery = livery_id.take();
                }
                let result = sqlx::query(
                    "INSERT INTO formation_elements \
                     (id, formation_id, prototype_id, owned_rolling_stock_id, \
                      snapshot_series_code, snapshot_company_name, \
                      position_order, traction_override, match_rule, \
                      service_level, livery_id, road_number, note, evidence) \
                     VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
                )
                .bind(&element.id)
                .bind(&formation.id)
                .bind(&element.prototype_id)
                .bind(vehicle)
                .bind(
                    element
                        .snapshot_series_code
                        .as_ref()
                        .filter(|_| !is_emptied),
                )
                .bind(
                    element
                        .snapshot_company_name
                        .as_ref()
                        .filter(|_| !is_emptied),
                )
                .bind(element.position_order)
                .bind(element.traction_override)
                .bind(element.match_rule.as_deref().unwrap_or("PROTOTYPE"))
                .bind(&element.service_level)
                .bind(livery_id)
                .bind(&element.road_number)
                .bind(&element.note)
                .bind(&element.evidence)
                .execute(&mut **tx)
                .await;
                if !log.saved(ImportRecordType::FormationElements, &element_label, result)? {
                    continue;
                }
                if let Some(id) = missing_livery {
                    log.add(
                        ImportRecordType::FormationElements,
                        &element_label,
                        ImportIssueReason::LinkRemoved,
                        Some(id.to_string()),
                    );
                }
                if let Some((reason, detail)) = place_issue {
                    log.add(
                        ImportRecordType::FormationElements,
                        &element_label,
                        reason,
                        detail,
                    );
                }
                vehicles.extend(vehicle);

                if element.loads.is_empty() {
                    continue;
                }
                if !Self::exists_by_id(
                    tx,
                    "SELECT COUNT(1) FROM prototypes \
                     WHERE id = ? AND specification_type = 'FREIGHT_CAR'",
                    &element.prototype_id,
                )
                .await?
                {
                    log.add(
                        ImportRecordType::FormationElements,
                        &element_label,
                        ImportIssueReason::InvalidValue,
                        Some("loads".to_string()),
                    );
                    continue;
                }
                for (position, load) in (0_i64..).zip(&element.loads) {
                    let result = sqlx::query(
                        "INSERT INTO formation_element_loads \
                         (element_id, position, size, livery, quantity) \
                         VALUES (?, ?, ?, ?, ?)",
                    )
                    .bind(&element.id)
                    .bind(position)
                    .bind(&load.size)
                    .bind(&load.livery)
                    .bind(load.quantity)
                    .execute(&mut **tx)
                    .await;
                    log.saved(ImportRecordType::FormationElements, &element_label, result)?;
                }
            }
        }

        Ok(added)
    }

    /// Adds the lists and the items that are not here yet, and returns how many they are.
    ///
    /// Two wishlists can't have the same name, so a new one whose name is taken gets a number.
    async fn persist_wishlists(
        tx: &mut Transaction<'_, Sqlite>,
        data: &DataContainerDto,
        new_ids: &NewIdSets,
        log: &mut IssueLog,
    ) -> Result<(u32, u32), BackupError> {
        let mut added = 0u32;
        let mut added_items = 0u32;
        let mut names: TakenNames = sqlx::query_scalar::<_, String>("SELECT name FROM wishlists")
            .fetch_all(&mut **tx)
            .await
            .map_err(|e| BackupError::DatabaseError(e.to_string()))?
            .into_iter()
            .collect();

        for wishlist in &data.wishlists {
            let is_new = new_ids.wishlist_ids.contains(&wishlist.id);
            let label = if is_new {
                names.take(&wishlist.name)
            } else {
                wishlist.name.clone()
            };
            if is_new {
                // Only one wishlist can be the default: one already stored keeps its place.
                let result = sqlx::query(
                    "INSERT INTO wishlists \
                     (id, name, notes, is_default, version, created_at, updated_at) \
                     VALUES (?, ?, ?, \
                             ? AND NOT EXISTS (SELECT 1 FROM wishlists WHERE is_default = 1), \
                             0, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)",
                )
                .bind(&wishlist.id)
                .bind(&label)
                .bind(&wishlist.notes)
                .bind(wishlist.is_default)
                .execute(&mut **tx)
                .await;
                if !log.saved(ImportRecordType::Wishlists, &label, result)? {
                    continue;
                }
                added += 1;
            }

            let mut is_changed = false;
            for item in &wishlist.items {
                let item_label = format!("{label}: {}", log.model(&item.railway_model_id));
                if new_ids.wishlist_item_ids.contains(&item.id) {
                    if !Self::insert_wishlist_item(tx, &wishlist.id, item, &item_label, log).await?
                    {
                        continue;
                    }
                    added_items += 1;
                    is_changed = true;
                }
                is_changed |= Self::insert_missing_prices(tx, item, &item_label, log).await?;
            }

            if is_changed && !is_new {
                sqlx::query("UPDATE wishlists SET updated_at = CURRENT_TIMESTAMP WHERE id = ?")
                    .bind(&wishlist.id)
                    .execute(&mut **tx)
                    .await
                    .map_err(|e| BackupError::DatabaseError(e.to_string()))?;
            }
        }

        Ok((added, added_items))
    }

    /// Tells whether the item was added.
    async fn insert_wishlist_item(
        tx: &mut Transaction<'_, Sqlite>,
        wishlist_id: &str,
        item: &WishlistItemRecord,
        label: &str,
        log: &mut IssueLog,
    ) -> Result<bool, BackupError> {
        let result = sqlx::query(
            "INSERT INTO wishlist_items \
             (id, wishlist_id, railway_model_id, priority, status, \
              desired_price_amount, desired_price_currency, \
              added_date, removed_date, notes, \
              purchased_at, purchased_price_amount, purchased_price_currency) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, NULL, ?, ?)",
        )
        .bind(&item.id)
        .bind(wishlist_id)
        .bind(&item.railway_model_id)
        .bind(&item.priority)
        .bind(&item.status)
        .bind(item.desired_price.as_ref().map(|p| p.amount as i64))
        .bind(item.desired_price.as_ref().map(|p| p.currency.as_str()))
        .bind(&item.added_date)
        .bind(&item.removed_date)
        .bind(&item.notes)
        .bind(item.purchased_price.as_ref().map(|p| p.amount as i64))
        .bind(item.purchased_price.as_ref().map(|p| p.currency.as_str()))
        .execute(&mut **tx)
        .await;
        log.saved(ImportRecordType::WishlistItems, label, result)
    }

    /// Adds the tracked prices an item does not have yet, by id or by seller, day and price, and
    /// tells whether there were any.
    async fn insert_missing_prices(
        tx: &mut Transaction<'_, Sqlite>,
        item: &WishlistItemRecord,
        label: &str,
        log: &mut IssueLog,
    ) -> Result<bool, BackupError> {
        let mut is_changed = false;
        for tracked in &item.tracked_prices {
            let is_here: bool = sqlx::query_scalar(
                "SELECT EXISTS (SELECT 1 FROM wishlist_item_prices \
                 WHERE id = ?1 OR (wishlist_item_id = ?2 AND seller_id = ?3 \
                 AND price_amount = ?4 AND price_currency = ?5 AND observed_on = ?6))",
            )
            .bind(&tracked.id)
            .bind(&item.id)
            .bind(&tracked.seller_id)
            .bind(tracked.price.amount as i64)
            .bind(&tracked.price.currency)
            .bind(&tracked.observed_on)
            .fetch_one(&mut **tx)
            .await
            .map_err(|e| BackupError::DatabaseError(e.to_string()))?;
            if is_here {
                continue;
            }
            let result = sqlx::query(
                "INSERT INTO wishlist_item_prices \
                 (id, wishlist_item_id, seller_id, price_amount, price_currency, observed_on) \
                 VALUES (?, ?, ?, ?, ?, ?)",
            )
            .bind(&tracked.id)
            .bind(&item.id)
            .bind(&tracked.seller_id)
            .bind(tracked.price.amount as i64)
            .bind(&tracked.price.currency)
            .bind(&tracked.observed_on)
            .execute(&mut **tx)
            .await;
            is_changed |= log.saved(
                ImportRecordType::WishlistPrices,
                &format!("{label} ({})", tracked.observed_on),
                result,
            )?;
        }
        Ok(is_changed)
    }

    async fn persist_decoders(
        tx: &mut Transaction<'_, Sqlite>,
        data: &DataContainerDto,
        new_ids: &NewIdSets,
        log: &mut IssueLog,
    ) -> Result<u32, BackupError> {
        let mut added = 0u32;

        for decoder in data
            .decoders
            .iter()
            .filter(|d| new_ids.decoder_ids.contains(&d.id))
        {
            let label = log.product(&decoder.manufacturer_id, &decoder.product_code);
            let result = sqlx::query(
                "INSERT INTO decoders \
                 (id, manufacturer_id, product_code, decoder_type, protocol, decoder_interface) \
                 VALUES (?, ?, ?, ?, ?, ?)",
            )
            .bind(&decoder.id)
            .bind(&decoder.manufacturer_id)
            .bind(&decoder.product_code)
            .bind(&decoder.decoder_type)
            .bind(&decoder.protocol)
            .bind(&decoder.decoder_interface)
            .execute(&mut **tx)
            .await;
            if !log.saved(ImportRecordType::Decoders, &label, result)? {
                continue;
            }
            added += 1;
        }

        Ok(added)
    }

    async fn persist_decoder_purchases(
        tx: &mut Transaction<'_, Sqlite>,
        data: &DataContainerDto,
        new_ids: &NewIdSets,
        log: &mut IssueLog,
    ) -> Result<u32, BackupError> {
        let mut added = 0u32;

        for purchase in data
            .decoder_purchases
            .iter()
            .filter(|p| new_ids.decoder_purchase_ids.contains(&p.id))
        {
            let result = sqlx::query(
                "INSERT INTO decoder_purchases \
                 (id, decoder_id, quantity, unit_price_amount, price_currency, seller_id, \
                  purchase_date) \
                 VALUES (?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(&purchase.id)
            .bind(&purchase.decoder_id)
            .bind(purchase.quantity)
            .bind(purchase.unit_price.amount as i64)
            .bind(&purchase.unit_price.currency)
            .bind(&purchase.seller_id)
            .bind(&purchase.purchase_date)
            .execute(&mut **tx)
            .await;
            let label = format!("{} ({})", purchase.decoder_id, purchase.purchase_date);
            if log.saved(ImportRecordType::DecoderPurchases, &label, result)? {
                added += 1;
            }
        }

        Ok(added)
    }

    /// Adds the budget, unless one is already set here.
    async fn persist_budget(
        tx: &mut Transaction<'_, Sqlite>,
        data: &DataContainerDto,
        log: &mut IssueLog,
    ) -> Result<u32, BackupError> {
        let Some(budget) = &data.budget else {
            return Ok(0);
        };
        let exists: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM budget_config)")
            .fetch_one(&mut **tx)
            .await
            .map_err(|e| BackupError::DatabaseError(e.to_string()))?;
        if exists {
            return Ok(0);
        }
        let last_reset_year = budget
            .last_reset_year
            .unwrap_or_else(|| chrono::Local::now().year());
        let result = sqlx::query(
            "INSERT INTO budget_config (id, mode, base_amount, currency, last_reset_year) \
             VALUES (1, ?, ?, ?, ?)",
        )
        .bind(&budget.mode)
        .bind(budget.base_amount.amount as i64)
        .bind(&budget.base_amount.currency)
        .bind(last_reset_year)
        .execute(&mut **tx)
        .await;
        if !log.saved(ImportRecordType::Budget, &budget.mode, result)? {
            return Ok(0);
        }

        let years = if budget.years.is_empty() {
            // The first year that needs one, as in the databases of the older versions
            let first_extra = data.extra_budgets.iter().map(|extra| extra.year).min();
            vec![BudgetYearRecord {
                first_year: first_extra.map_or(last_reset_year, |year| year.min(last_reset_year)),
                mode: budget.mode.clone(),
                base_amount: budget.base_amount.clone(),
            }]
        } else {
            budget.years.clone()
        };
        // Those of a budget that is gone may still be here
        sqlx::query("DELETE FROM budget_years")
            .execute(&mut **tx)
            .await
            .map_err(|e| BackupError::DatabaseError(e.to_string()))?;
        for year in years {
            let result = sqlx::query(
                "INSERT INTO budget_years (first_year, mode, base_amount, currency) \
                 VALUES (?, ?, ?, ?)",
            )
            .bind(year.first_year)
            .bind(&year.mode)
            .bind(year.base_amount.amount as i64)
            .bind(&year.base_amount.currency)
            .execute(&mut **tx)
            .await;
            log.saved(
                ImportRecordType::Budget,
                &year.first_year.to_string(),
                result,
            )?;
        }
        Ok(1)
    }

    async fn persist_extra_budgets(
        tx: &mut Transaction<'_, Sqlite>,
        data: &DataContainerDto,
        new_ids: &NewIdSets,
        log: &mut IssueLog,
    ) -> Result<u32, BackupError> {
        let mut added = 0u32;
        for extra in data
            .extra_budgets
            .iter()
            .filter(|extra| new_ids.extra_budget_ids.contains(&extra.id))
        {
            let result = sqlx::query(
                "INSERT INTO extra_budgets (id, year, month, amount, currency, reason) \
                 VALUES (?, ?, ?, ?, ?, ?)",
            )
            .bind(&extra.id)
            .bind(extra.year)
            .bind(extra.month)
            .bind(extra.amount.amount as i64)
            .bind(&extra.amount.currency)
            .bind(&extra.reason)
            .execute(&mut **tx)
            .await;
            let label = format!("{}-{:02}", extra.year, extra.month);
            if log.saved(ImportRecordType::ExtraBudgets, &label, result)? {
                added += 1;
            }
        }
        Ok(added)
    }

    async fn persist_catalog_sections(
        tx: &mut Transaction<'_, Sqlite>,
        data: &DataContainerDto,
        duplicates: &AllDuplicates,
        new_ids: &NewIdSets,
        acc: &mut PersistAccumulator,
    ) -> Result<(), BackupError> {
        let added = Self::persist_manufacturers(tx, data, new_ids, &mut acc.log).await?;
        acc.record(
            |counts| &mut counts.manufacturers,
            ImportRecordType::Manufacturers,
            data.manufacturers.len(),
            added,
        );

        let added = Self::persist_railway_companies(tx, data, &mut acc.log).await?;
        acc.record(
            |counts| &mut counts.railway_companies,
            ImportRecordType::RailwayCompanies,
            data.railway_companies.len(),
            added,
        );

        // The rolling stocks refer to them
        let added = Self::persist_prototypes(tx, data, new_ids, &mut acc.log).await?;
        acc.record(
            |counts| &mut counts.prototypes,
            ImportRecordType::Prototypes,
            data.prototypes.len(),
            added,
        );

        let added = Self::persist_liveries(tx, data, new_ids, &mut acc.log).await?;
        acc.record(
            |counts| &mut counts.liveries,
            ImportRecordType::Liveries,
            data.liveries.len(),
            added,
        );

        let added =
            Self::persist_railway_models(tx, data, new_ids, duplicates, &mut acc.log).await?;
        acc.record(
            |counts| &mut counts.railway_models,
            ImportRecordType::RailwayModels,
            data.railway_models.len(),
            added,
        );

        acc.pending_images.extend(railway_model_images(data));

        Self::persist_duplicate_model_rolling_stocks(tx, data, new_ids, &mut acc.log).await?;

        let added = Self::persist_sellers(tx, data, new_ids, &mut acc.log).await?;
        acc.record(
            |counts| &mut counts.sellers,
            ImportRecordType::Sellers,
            data.sellers.len(),
            added,
        );

        let added = Self::persist_collection_items(tx, data, new_ids, &mut acc.log).await?;
        acc.record(
            |counts| &mut counts.collection_items,
            ImportRecordType::CollectionItems,
            data.collection_items.len(),
            added,
        );

        // The owned rolling stocks refer to them
        let added = Self::persist_decoders(tx, data, new_ids, &mut acc.log).await?;
        acc.record(
            |counts| &mut counts.decoders,
            ImportRecordType::Decoders,
            data.decoders.len(),
            added,
        );

        let added = Self::persist_decoder_purchases(tx, data, new_ids, &mut acc.log).await?;
        acc.record(
            |counts| &mut counts.decoder_purchases,
            ImportRecordType::DecoderPurchases,
            data.decoder_purchases.len(),
            added,
        );

        let added = Self::persist_owned_rolling_stocks(tx, data, &mut acc.log).await?;
        acc.record(
            |counts| &mut counts.owned_rolling_stocks,
            ImportRecordType::OwnedRollingStocks,
            data.owned_rolling_stocks.len(),
            added,
        );

        Ok(())
    }

    async fn persist_inventory_sections(
        tx: &mut Transaction<'_, Sqlite>,
        data: &DataContainerDto,
        new_ids: &NewIdSets,
        acc: &mut PersistAccumulator,
    ) -> Result<(), BackupError> {
        let added = Self::persist_track_products(tx, data, new_ids, &mut acc.log).await?;
        acc.record(
            |counts| &mut counts.track_products,
            ImportRecordType::TrackProducts,
            data.track_products.len(),
            added,
        );

        let added = Self::persist_track_inventories(tx, data, new_ids, &mut acc.log).await?;
        acc.record(
            |counts| &mut counts.track_inventories,
            ImportRecordType::TrackInventories,
            data.track_inventories.len(),
            added,
        );

        let added = Self::persist_scenery_products(tx, data, new_ids, &mut acc.log).await?;
        acc.record(
            |counts| &mut counts.scenery_products,
            ImportRecordType::SceneryProducts,
            data.scenery_products.len(),
            added,
        );

        let added = Self::persist_scenery_inventories(tx, data, new_ids, &mut acc.log).await?;
        acc.record(
            |counts| &mut counts.scenery_inventories,
            ImportRecordType::SceneryInventories,
            data.scenery_inventories.len(),
            added,
        );

        let added = persist_publications(tx, data, &new_ids.publication_ids, &mut acc.log).await?;
        acc.record(
            |counts| &mut counts.publications,
            ImportRecordType::Publications,
            data.publications.len(),
            added,
        );

        let images = Self::product_images(tx, data, new_ids).await?;
        acc.pending_images.extend(images);

        let added = Self::persist_maintenance_cards(tx, data, &mut acc.log).await?;
        acc.record(
            |counts| &mut counts.maintenance_cards,
            ImportRecordType::MaintenanceCards,
            data.maintenance_cards.len(),
            added,
        );

        // After the services, which it refers to
        let added = Self::persist_spare_products(tx, data, &mut acc.log).await?;
        acc.record(
            |counts| &mut counts.spare_products,
            ImportRecordType::SpareProducts,
            data.spare_products.len(),
            added,
        );

        Ok(())
    }

    async fn persist_planning_sections(
        tx: &mut Transaction<'_, Sqlite>,
        data: &DataContainerDto,
        new_ids: &NewIdSets,
        acc: &mut PersistAccumulator,
    ) -> Result<(), BackupError> {
        let added = Self::persist_formation_categories(tx, data, new_ids, &mut acc.log).await?;
        acc.record(
            |counts| &mut counts.formation_categories,
            ImportRecordType::FormationCategories,
            data.formation_categories.len(),
            added,
        );

        let added = Self::persist_train_formations(tx, data, new_ids, &mut acc.log).await?;
        acc.record(
            |counts| &mut counts.train_formations,
            ImportRecordType::TrainFormations,
            data.train_formations.len(),
            added,
        );

        let (added, added_items) = Self::persist_wishlists(tx, data, new_ids, &mut acc.log).await?;
        acc.record(
            |counts| &mut counts.wishlists,
            ImportRecordType::Wishlists,
            data.wishlists.len(),
            added,
        );
        acc.record(
            |counts| &mut counts.wishlist_items,
            ImportRecordType::WishlistItems,
            data.wishlists.iter().map(|w| w.items.len()).sum(),
            added_items,
        );

        let added = Self::persist_digital_roster(tx, data, new_ids, &mut acc.log).await?;
        acc.record(
            |counts| &mut counts.digital_rolling_stocks,
            ImportRecordType::DigitalRollingStocks,
            data.digital_rolling_stocks.len(),
            added,
        );

        let added = Self::persist_budget(tx, data, &mut acc.log).await?;
        acc.record(
            |counts| &mut counts.budget,
            ImportRecordType::Budget,
            data.budget.iter().count(),
            added,
        );

        let added = Self::persist_extra_budgets(tx, data, new_ids, &mut acc.log).await?;
        acc.record(
            |counts| &mut counts.extra_budgets,
            ImportRecordType::ExtraBudgets,
            data.extra_budgets.len(),
            added,
        );

        Ok(())
    }

    async fn import_pending_images(
        pool: &SqlitePool,
        archive_path: &Path,
        media_root: &Path,
        mut pending_images: Vec<PendingImage>,
    ) -> Result<(u32, Vec<ImageFailure>), BackupError> {
        let mut models: HashMap<String, bool> = HashMap::new();
        for image in &pending_images {
            if let ImportTarget::RailwayModel { model_id, .. } = &image.target
                && !models.contains_key(model_id)
            {
                models.insert(model_id.clone(), lacks_images(pool, model_id).await?);
            }
        }
        // The images of what is already present are never replaced
        pending_images.retain(|image| match &image.target {
            ImportTarget::RailwayModel { model_id, .. } => models[model_id],
            ImportTarget::Owner {
                folder,
                id,
                is_new: false,
            } => stored_images(media_root, *folder, id).is_empty(),
            _ => true,
        });
        let entry_paths: Vec<String> = pending_images
            .iter()
            .map(|image| format!("images/{}", image.source))
            .collect();
        let extracted =
            ArchiveExtractor::extract_files_batch_async(archive_path.to_path_buf(), entry_paths)
                .await
                .map_err(|e| BackupError::IoError(e.to_string()))?;

        let mut images_imported: u32 = 0;
        let mut images_failed: Vec<ImageFailure> = vec![];

        for (image, (_, extracted)) in pending_images.iter().zip(extracted) {
            let result = match extracted {
                Ok(bytes) => save_image(pool, media_root, image, &bytes)
                    .await
                    .map_err(|e| e.to_string()),
                Err(e) => Err(e.to_string()),
            };
            match result {
                Ok(()) => images_imported += 1,
                Err(reason) => {
                    warn!("Failed to import image '{}': {reason}", image.source);
                    images_failed.push(ImageFailure::new(image.source.clone(), reason));
                }
            }
        }

        Ok((images_imported, images_failed))
    }
}

#[async_trait]
impl ImportRepository for SqliteImportRepository {
    async fn check_duplicates(
        &self,
        data: &DataContainerDto,
    ) -> Result<AllDuplicates, BackupError> {
        let db_error = |e: sqlx::Error| BackupError::DatabaseError(e.to_string());
        let LocalizedData {
            data,
            repeated_model_ids,
            warnings: model_warnings,
            vehicles,
            ..
        } = {
            let mut conn = self.pool.acquire().await.map_err(db_error)?;
            use_local_ids(&mut conn, data).await.map_err(db_error)?
        };
        let checker = DuplicateChecker::new(self.pool.clone());

        // All checks are independent reads — run them concurrently
        let (
            manufacturer_dupes,
            railway_company_dupes,
            mut railway_model_dupes,
            collection_item_dupes,
            mut owned_rolling_stock_dupes,
            seller_dupes,
            track_product_dupes,
            track_inventory_dupes,
            scenery_product_dupes,
            scenery_inventory_dupes,
            spare_product_dupes,
            mut maintenance_card_dupes,
            formation_category_dupes,
            train_formation_dupes,
            prototype_dupes,
            livery_dupes,
            wishlist_dupes,
            wishlist_item_dupes,
            decoder_dupes,
            decoder_purchase_dupes,
            mut digital_roster_dupes,
            budget_dupes,
            extra_budget_dupes,
        ) = tokio::try_join!(
            checker.check_manufacturers(&data.manufacturers),
            checker.check_railway_companies(&data.railway_companies),
            checker.check_railway_models(&data.railway_models),
            checker.check_collection_items(&data.collection_items),
            checker.check_owned_rolling_stocks(&data.owned_rolling_stocks),
            checker.check_sellers(&data.sellers),
            checker.check_track_products(&data.track_products),
            checker.check_track_inventories(&data.track_inventories),
            checker.check_scenery_products(&data.scenery_products),
            checker.check_scenery_inventories(&data.scenery_inventories),
            checker.check_spare_products(&data.spare_products),
            checker.check_maintenance_cards(&data.maintenance_cards),
            checker.check_formation_categories(&data.formation_categories),
            checker.check_train_formations(&data.train_formations),
            checker.check_prototypes(&data.prototypes),
            checker.check_liveries(&data.liveries),
            checker.check_wishlists(&data.wishlists),
            checker.check_wishlist_items(&data.wishlists),
            checker.check_decoders(&data.decoders),
            checker.check_decoder_purchases(&data.decoder_purchases),
            checker.check_digital_roster(&data.digital_rolling_stocks),
            checker.check_budget(data.budget.as_ref()),
            checker.check_extra_budgets(&data.extra_budgets),
        )
        .map_err(|e| BackupError::DatabaseError(e.to_string()))?;
        railway_model_dupes.duplicate_ids.extend(repeated_model_ids);
        for record in vehicles.skipped {
            let dupes = match record.record_type {
                ImportRecordType::OwnedRollingStocks => &mut owned_rolling_stock_dupes,
                ImportRecordType::DigitalRollingStocks => &mut digital_roster_dupes,
                _ => &mut maintenance_card_dupes,
            };
            dupes.duplicate_ids.push(record.id);
        }
        let publication_dupes = checker.check_publications(&data).await?;

        Ok(AllDuplicates {
            manufacturer_dupes,
            railway_company_dupes,
            railway_model_dupes,
            collection_item_dupes,
            owned_rolling_stock_dupes,
            seller_dupes,
            track_product_dupes,
            track_inventory_dupes,
            scenery_product_dupes,
            scenery_inventory_dupes,
            spare_product_dupes,
            maintenance_card_dupes,
            publication_dupes,
            formation_category_dupes,
            train_formation_dupes,
            prototype_dupes,
            livery_dupes,
            wishlist_dupes,
            wishlist_item_dupes,
            decoder_dupes,
            decoder_purchase_dupes,
            digital_roster_dupes,
            budget_dupes,
            extra_budget_dupes,
            model_warnings,
        })
    }

    async fn persist(
        &self,
        data: &DataContainerDto,
        duplicates: &AllDuplicates,
        archive_path: &Path,
        media_root: &Path,
    ) -> Result<PersistResult, BackupError> {
        let new_ids = build_new_id_sets(duplicates);
        let mut tx = begin_write(&self.pool)
            .await
            .map_err(|e| BackupError::DatabaseError(e.to_string()))?;

        Self::ensure_default_collection(&mut tx).await?;
        let mut known_purchases = known_purchases(&mut tx)
            .await
            .map_err(|e| BackupError::DatabaseError(e.to_string()))?;

        let LocalizedData {
            data,
            repeated_model_ids,
            manufacturer_names,
            vehicles,
            ..
        } = use_local_ids(&mut tx, data)
            .await
            .map_err(|e| BackupError::DatabaseError(e.to_string()))?;
        let data = &data;
        // The purchase of an item that was here stays as it is, also when it has no price
        known_purchases.extend(
            data.collection_items
                .iter()
                .filter(|item| !new_ids.item_ids.contains(&item.id))
                .map(|item| (PurchaseKind::RailwayModel, item.id.clone())),
        );
        let skipped_vehicles: Vec<_> = vehicles.skipped.iter().map(|r| r.record_type).collect();
        let mut acc = PersistAccumulator {
            log: IssueLog::new(data, manufacturer_names, vehicles),
            ..PersistAccumulator::default()
        };

        Self::persist_catalog_sections(&mut tx, data, duplicates, &new_ids, &mut acc).await?;
        Self::persist_inventory_sections(&mut tx, data, &new_ids, &mut acc).await?;
        Self::persist_planning_sections(&mut tx, data, &new_ids, &mut acc).await?;

        acc.skipped.railway_models += repeated_model_ids.len() as u32;
        for record_type in skipped_vehicles {
            *match record_type {
                ImportRecordType::OwnedRollingStocks => &mut acc.skipped.owned_rolling_stocks,
                ImportRecordType::DigitalRollingStocks => &mut acc.skipped.digital_rolling_stocks,
                _ => &mut acc.skipped.maintenance_cards,
            } += 1;
        }

        import_conversions(&mut tx, data, &known_purchases).await?;
        Self::refresh_collection_summary(&mut tx).await?;

        tx.commit()
            .await
            .map_err(|e| BackupError::DatabaseError(e.to_string()))?;

        let (images_imported, images_failed) =
            Self::import_pending_images(&self.pool, archive_path, media_root, acc.pending_images)
                .await?;

        Ok(PersistResult {
            added: acc.added,
            skipped: acc.skipped,
            images_imported,
            images_failed,
            issues: acc.log.into_issues(),
        })
    }

    async fn count_user_records(&self) -> Result<RecordCounts, BackupError> {
        count_user_records(&self.pool)
            .await
            .map_err(|e| BackupError::DatabaseError(e.to_string()))
    }

    async fn replace(
        &self,
        data: &DataContainerDto,
        archive_path: &Path,
        media_root: &Path,
    ) -> Result<ImportedRecords, BackupError> {
        replace_data(&self.pool, data, archive_path, media_root).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backup::domain::{
        CollectionItemRecord, LocalizedTextRecord, MaintenanceCardRecord, MoneyRecord,
        PurchaseRecord, RailwayCompanyRecord, RailwayModelRecord,
    };
    use pretty_assertions::assert_eq;
    use sqlx::SqlitePool;

    fn empty_duplicates() -> AllDuplicates {
        AllDuplicates::default()
    }

    fn app_repo(pool: SqlitePool) -> SqliteImportRepository {
        SqliteImportRepository::new(pool)
    }

    async fn seed_minimal_catalog(pool: &SqlitePool) {
        sqlx::query("INSERT INTO manufacturers (id, name, status) VALUES (?, ?, ?)")
            .bind("trn:manufacturer:test")
            .bind("Test Manufacturer")
            .bind("ACTIVE")
            .execute(pool)
            .await
            .expect("manufacturer seed should succeed");

        sqlx::query("INSERT INTO railway_companies (id, name, status) VALUES (?, ?, ?)")
            .bind("trn:railway-company:test")
            .bind("Test Railway")
            .bind("ACTIVE")
            .execute(pool)
            .await
            .expect("railway company seed should succeed");

        sqlx::query(
            "INSERT INTO railway_models \
             (id, manufacturer_id, product_code, power_method, scale, epoch, category) \
             VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind("trn:railway-model:test:001")
        .bind("trn:manufacturer:test")
        .bind("T-001")
        .bind("DC")
        .bind("H0")
        .bind("VI")
        .bind("LOCOMOTIVES")
        .execute(pool)
        .await
        .expect("railway model seed should succeed");

        sqlx::query(
            "INSERT INTO prototypes (id, railway_company_id, series_code, specification_type) \
             VALUES ('trn:prototype:test:e464', 'trn:railway-company:test', 'E464', 'LOCOMOTIVE')",
        )
        .execute(pool)
        .await
        .expect("prototype seed should succeed");
    }

    #[test]
    fn it_should_include_the_optional_road_number_in_a_rolling_stock_id() {
        let with_road = synthesize_rolling_stock_id("m1", "p1", Some("r1"), 3);
        let without_road = synthesize_rolling_stock_id("m1", "p1", None, 3);

        assert_eq!(with_road, "rs::m1::p1::r1::3");
        assert_eq!(without_road, "rs::m1::p1::::3");
    }

    #[test]
    fn it_should_map_every_duplicate_bucket_to_new_ids() {
        let mut duplicates = empty_duplicates();
        duplicates.manufacturer_dupes.new_ids = vec!["m1".to_string()];
        duplicates.railway_model_dupes.new_ids = vec!["rm1".to_string()];
        duplicates.collection_item_dupes.new_ids = vec!["ci1".to_string()];
        duplicates.seller_dupes.new_ids = vec!["s1".to_string()];
        duplicates.track_product_dupes.new_ids = vec!["tp1".to_string()];
        duplicates.track_inventory_dupes.new_ids = vec!["ti1".to_string()];
        duplicates.formation_category_dupes.new_ids = vec!["fc1".to_string()];
        duplicates.train_formation_dupes.new_ids = vec!["tf1".to_string()];
        duplicates.prototype_dupes.new_ids = vec!["p1".to_string()];
        duplicates.livery_dupes.new_ids = vec!["l1".to_string()];
        duplicates.wishlist_dupes.new_ids = vec!["w1".to_string()];
        duplicates.decoder_dupes.new_ids = vec!["d1".to_string()];
        duplicates.digital_roster_dupes.new_ids = vec!["dr1".to_string()];

        let sets = build_new_id_sets(&duplicates);

        assert!(sets.manufacturer_ids.contains("m1"));
        assert!(sets.model_ids.contains("rm1"));
        assert!(sets.item_ids.contains("ci1"));
        assert!(sets.seller_ids.contains("s1"));
        assert!(sets.track_product_ids.contains("tp1"));
        assert!(sets.track_inventory_ids.contains("ti1"));
        assert!(sets.formation_category_ids.contains("fc1"));
        assert!(sets.train_formation_ids.contains("tf1"));
        assert!(sets.prototype_ids.contains("p1"));
        assert!(sets.livery_ids.contains("l1"));
        assert!(sets.wishlist_ids.contains("w1"));
        assert!(sets.decoder_ids.contains("d1"));
        assert!(sets.digital_roster_ids.contains("dr1"));
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_create_a_default_collection_for_an_empty_payload(pool: SqlitePool) {
        let repo = app_repo(pool.clone());
        let data = DataContainerDto::default();
        let duplicates = empty_duplicates();

        let media_dir = tempfile::tempdir().expect("temp dir should be created");

        let result = repo
            .persist(
                &data,
                &duplicates,
                Path::new("unused.zip"),
                media_dir.path(),
            )
            .await
            .expect("persist should succeed for an empty payload");

        assert_eq!(result.images_imported, 0);
        assert!(result.images_failed.is_empty());
        assert_eq!(result.added.railway_models, 0);
        assert_eq!(result.added.collection_items, 0);
        assert_eq!(result.skipped.railway_models, 0);

        let count: i64 = sqlx::query_scalar("SELECT COUNT(1) FROM collections WHERE id = ?")
            .bind(DEFAULT_COLLECTION_ID)
            .fetch_one(&pool)
            .await
            .expect("collections should be queryable");

        assert_eq!(count, 1);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_skip_the_digital_roster_without_owned_stock(pool: SqlitePool) {
        let repo = app_repo(pool);
        let mut data = DataContainerDto::default();
        data.digital_rolling_stocks
            .push(crate::backup::domain::DigitalRollingStockRecord {
                id: "trn:owned-rolling-stock:1".to_string(),
                owned_rolling_stock_id: "trn:owned-rolling-stock:missing".to_string(),
                dcc_address: 3,
                decoder_id: None,
                decoder_from_stock: false,
            });

        let mut duplicates = empty_duplicates();
        duplicates.digital_roster_dupes.new_ids = vec!["trn:owned-rolling-stock:1".to_string()];

        let media_dir = tempfile::tempdir().expect("temp dir should be created");

        let result = repo
            .persist(
                &data,
                &duplicates,
                Path::new("unused.zip"),
                media_dir.path(),
            )
            .await
            .expect("persist should succeed and skip dangling digital roster rows");

        assert_eq!(result.added.digital_rolling_stocks, 0);
        assert_eq!(result.skipped.digital_rolling_stocks, 0);
        assert_eq!(result.issues.len(), 1);
        assert_eq!(result.issues[0].reason, ImportIssueReason::MissingReference);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_skip_owned_rolling_stock_without_its_collection_item(pool: SqlitePool) {
        let repo = app_repo(pool.clone());
        let mut data = DataContainerDto::default();
        data.owned_rolling_stocks
            .push(crate::backup::domain::OwnedRollingStockRecord {
                id: "ors-missing-item".to_string(),
                collection_item_id: "trn:collection-item:missing".to_string(),
                rolling_stock_id: None,
                notes: None,
                dcc_address: None,
                installed_decoder_id: None,
                decoder_from_stock: false,
                current_coupler_id: None,
            });

        let media_dir = tempfile::tempdir().expect("temp dir should be created");
        let result = repo
            .persist(
                &data,
                &empty_duplicates(),
                Path::new("unused.zip"),
                media_dir.path(),
            )
            .await
            .expect("persist should succeed and skip dangling owned rolling stock");

        assert_eq!(result.added.owned_rolling_stocks, 0);

        let count: i64 =
            sqlx::query_scalar("SELECT COUNT(1) FROM owned_rolling_stocks WHERE id = ?")
                .bind("ors-missing-item")
                .fetch_one(&pool)
                .await
                .expect("owned_rolling_stocks should be queryable");

        assert_eq!(count, 0);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_create_a_minimal_owned_rolling_stock_for_a_maintenance_card(
        pool: SqlitePool,
    ) {
        seed_minimal_catalog(&pool).await;
        sqlx::query("INSERT INTO collections (id, name) VALUES (?, ?)")
            .bind(DEFAULT_COLLECTION_ID)
            .bind("My Collection")
            .execute(&pool)
            .await
            .expect("collection seed should succeed");

        sqlx::query(
            "INSERT INTO collection_items \
             (id, collection_id, railway_model_id, added_date) VALUES (?, ?, ?, ?)",
        )
        .bind("trn:collection-item:test:001")
        .bind(DEFAULT_COLLECTION_ID)
        .bind("trn:railway-model:test:001")
        .bind("2025-01-10")
        .execute(&pool)
        .await
        .expect("collection item seed should succeed");

        let repo = app_repo(pool.clone());
        let mut data = DataContainerDto::default();
        data.maintenance_cards.push(MaintenanceCardRecord {
            id: "trn:maintenance-card:test:001".to_string(),
            collection_item_id: "trn:collection-item:test:001".to_string(),
            owned_rolling_stock_id: Some("ors-generated-for-card".to_string()),
            last_maintenance_date: Some("2025-01-11".to_string()),
            next_maintenance_date: None,
            events: vec![],
        });

        let media_dir = tempfile::tempdir().expect("temp dir should be created");
        let result = repo
            .persist(
                &data,
                &empty_duplicates(),
                Path::new("unused.zip"),
                media_dir.path(),
            )
            .await
            .expect("persist should create minimal ORS and maintenance card");

        assert_eq!(result.added.maintenance_cards, 1);

        let ors_count: i64 =
            sqlx::query_scalar("SELECT COUNT(1) FROM owned_rolling_stocks WHERE id = ?")
                .bind("ors-generated-for-card")
                .fetch_one(&pool)
                .await
                .expect("owned_rolling_stocks should be queryable");
        assert_eq!(ors_count, 1);

        let card_count: i64 =
            sqlx::query_scalar("SELECT COUNT(1) FROM maintenance_cards WHERE id = ?")
                .bind("trn:maintenance-card:test:001")
                .fetch_one(&pool)
                .await
                .expect("maintenance_cards should be queryable");
        assert_eq!(card_count, 1);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_recompute_the_collection_summary_from_imported_rows(pool: SqlitePool) {
        let repo = app_repo(pool.clone());
        let mut data = DataContainerDto::default();

        data.manufacturers
            .push(crate::backup::domain::ManufacturerRecord {
                id: "trn:manufacturer:sum".to_string(),
                name: "Summary Manufacturer".to_string(),
                registered_company_name: None,
                country_code: None,
                status: Some("ACTIVE".to_string()),
                website_url: None,
                street_address: None,
                extended_address: None,
                city: None,
                state_region: None,
                postal_code: None,
                is_favourite: None,
            });

        data.railway_companies.push(RailwayCompanyRecord {
            id: "trn:railway-company:sum".to_string(),
            name: "Summary Railway".to_string(),
            country_code: None,
            status: Some("ACTIVE".to_string()),
            operating_since: None,
            operating_until: None,
            is_favourite: None,
            is_custom: None,
        });

        data.railway_models.push(RailwayModelRecord {
            id: "trn:railway-model:sum:001".to_string(),
            manufacturer_id: "trn:manufacturer:sum".to_string(),
            product_code: "SUM-001".to_string(),
            description: LocalizedTextRecord {
                en: Some("Summary model".to_string()),
                ..Default::default()
            },
            scale: "H0".to_string(),
            epoch: "VI".to_string(),
            category: "LOCOMOTIVES".to_string(),
            power_method: "DC".to_string(),
            details: None,
            delivery_date: None,
            availability_status: None,
            total_length_millimeters: None,
            image: None,
            images: vec![],
            rolling_stocks: vec![],
        });

        data.collection_items.push(CollectionItemRecord {
            id: "trn:collection-item:sum:001".to_string(),
            railway_model_id: "trn:railway-model:sum:001".to_string(),
            added_date: "2025-02-10".to_string(),
            removed_date: None,
            purchase_condition: Some("NEW".to_string()),
            model_condition: Some("MINT".to_string()),
            box_condition: Some("ORIGINAL_MINT".to_string()),
            notes: None,
            image: None,
            purchase: Some(PurchaseRecord {
                conversion: None,
                r#type: "PURCHASED".to_string(),
                purchase_date: Some("2025-02-10".to_string()),
                price: Some(MoneyRecord {
                    amount: 1234,
                    currency: "EUR".to_string(),
                }),
                seller_id: None,
                sale_date: None,
                sale_price: None,
                deposit_amount: None,
                expected_delivery: None,
                preorder_total: None,
                buyer_id: None,
            }),
        });

        let mut duplicates = empty_duplicates();
        duplicates.manufacturer_dupes.new_ids = vec!["trn:manufacturer:sum".to_string()];
        duplicates.railway_model_dupes.new_ids = vec!["trn:railway-model:sum:001".to_string()];
        duplicates.collection_item_dupes.new_ids = vec!["trn:collection-item:sum:001".to_string()];

        let media_dir = tempfile::tempdir().expect("temp dir should be created");
        repo.persist(
            &data,
            &duplicates,
            Path::new("unused.zip"),
            media_dir.path(),
        )
        .await
        .expect("persist should succeed for summary recompute scenario");

        let locomotives_count: i64 =
            sqlx::query_scalar("SELECT locomotives_count FROM collections WHERE id = ?")
                .bind(DEFAULT_COLLECTION_ID)
                .fetch_one(&pool)
                .await
                .expect("collections summary should be queryable");
        assert_eq!(locomotives_count, 1);

        let total_value_amount: i64 =
            sqlx::query_scalar("SELECT total_value_amount FROM collections WHERE id = ?")
                .bind(DEFAULT_COLLECTION_ID)
                .fetch_one(&pool)
                .await
                .expect("collections total value should be queryable");
        assert_eq!(total_value_amount, 1234);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_insert_rolling_stocks_for_confirmed_duplicate_model_ids(pool: SqlitePool) {
        seed_minimal_catalog(&pool).await;

        let repo = app_repo(pool.clone());
        let mut data = DataContainerDto::default();

        data.railway_models.push(RailwayModelRecord {
            id: "trn:railway-model:test:001".to_string(),
            manufacturer_id: "trn:manufacturer:test".to_string(),
            product_code: "T-001".to_string(),
            description: LocalizedTextRecord {
                en: Some("Duplicate model payload".to_string()),
                ..Default::default()
            },
            scale: "H0".to_string(),
            epoch: "VI".to_string(),
            category: "LOCOMOTIVES".to_string(),
            power_method: "DC".to_string(),
            details: None,
            delivery_date: None,
            availability_status: None,
            total_length_millimeters: None,
            image: None,
            images: vec![],
            rolling_stocks: vec![crate::backup::domain::RollingStockRecord {
                id: Some("trn:rolling-stock:dup:001".to_string()),
                prototype_id: "trn:prototype:test:e464".to_string(),
                road_number: Some("001".to_string()),
                friendly_name: Some("Duplicate-path stock".to_string()),
                is_dummy: Some(false),
                ..Default::default()
            }],
        });

        let media_dir = tempfile::tempdir().expect("temp dir should be created");
        repo.persist(
            &data,
            &empty_duplicates(),
            Path::new("unused.zip"),
            media_dir.path(),
        )
        .await
        .expect("persist should insert rolling stocks for confirmed duplicate model ids");

        let rs_count: i64 = sqlx::query_scalar("SELECT COUNT(1) FROM rolling_stocks WHERE id = ?")
            .bind("trn:rolling-stock:dup:001")
            .fetch_one(&pool)
            .await
            .expect("rolling_stocks should be queryable");
        assert_eq!(rs_count, 1);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_find_by_search_a_rolling_stock_added_to_an_existing_model(pool: SqlitePool) {
        const MODEL_ID: &str = "trn:railway-model:test:001";
        const MATCHES: &str = "SELECT DISTINCT railway_model_id FROM railway_model_search_idx \
             WHERE railway_model_search_idx MATCH ?";

        seed_minimal_catalog(&pool).await;
        let mut conn = pool.acquire().await.expect("connection");
        rebuild_search_index(MODEL_ID, &mut conn)
            .await
            .expect("the model should be indexed");
        drop(conn);

        let mut data = DataContainerDto::default();
        data.railway_models.push(RailwayModelRecord {
            id: MODEL_ID.to_string(),
            manufacturer_id: "trn:manufacturer:test".to_string(),
            product_code: "T-001".to_string(),
            description: LocalizedTextRecord::default(),
            scale: "H0".to_string(),
            epoch: "VI".to_string(),
            category: "LOCOMOTIVES".to_string(),
            power_method: "DC".to_string(),
            details: None,
            delivery_date: None,
            availability_status: None,
            total_length_millimeters: None,
            image: None,
            images: vec![],
            rolling_stocks: vec![crate::backup::domain::RollingStockRecord {
                id: Some("trn:rolling-stock:dup:202".to_string()),
                prototype_id: "trn:prototype:test:e464".to_string(),
                road_number: Some("464202".to_string()),
                friendly_name: Some("Vivalto".to_string()),
                depot: Some("Trastevere".to_string()),
                ..Default::default()
            }],
        });

        let media_dir = tempfile::tempdir().expect("temp dir should be created");
        app_repo(pool.clone())
            .persist(
                &data,
                &empty_duplicates(),
                Path::new("unused.zip"),
                media_dir.path(),
            )
            .await
            .expect("persist should succeed");

        for text in ["464202", "e464", "vivalto", "trastevere"] {
            let found: Vec<String> = sqlx::query_scalar(MATCHES)
                .bind(text)
                .fetch_all(&pool)
                .await
                .expect("the index should be readable");
            assert_eq!(found, [MODEL_ID], "{text}");
        }
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_keep_the_stored_default_wishlist(pool: SqlitePool) {
        sqlx::query("INSERT INTO wishlists (id, name, is_default) VALUES (?, ?, 1)")
            .bind("trn:wishlist:stored")
            .bind("Stored")
            .execute(&pool)
            .await
            .expect("the stored wishlist should be inserted");

        let repo = app_repo(pool.clone());
        let mut data = DataContainerDto::default();
        data.wishlists.push(crate::backup::domain::WishlistRecord {
            id: "trn:wishlist:imported".to_string(),
            name: "Imported".to_string(),
            is_default: true,
            ..Default::default()
        });
        let mut duplicates = empty_duplicates();
        duplicates.wishlist_dupes.new_ids = vec!["trn:wishlist:imported".to_string()];

        let media_dir = tempfile::tempdir().expect("temp dir should be created");
        let result = repo
            .persist(
                &data,
                &duplicates,
                Path::new("unused.zip"),
                media_dir.path(),
            )
            .await
            .expect("persist should insert the wishlist");
        assert_eq!(result.added.wishlists, 1);

        let defaults: Vec<(String, bool)> =
            sqlx::query_as("SELECT id, is_default FROM wishlists ORDER BY id")
                .fetch_all(&pool)
                .await
                .expect("wishlists should be queryable");
        assert_eq!(
            defaults,
            vec![
                ("trn:wishlist:imported".to_string(), false),
                ("trn:wishlist:stored".to_string(), true),
            ]
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_insert_track_inventory_and_wishlist_rows(pool: SqlitePool) {
        seed_minimal_catalog(&pool).await;

        let repo = app_repo(pool.clone());
        let mut data = DataContainerDto::default();

        data.track_products
            .push(crate::backup::domain::TrackProductRecord {
                track_id: "trn:track:001".to_string(),
                manufacturer_id: "trn:manufacturer:test".to_string(),
                product_code: "TR-001".to_string(),
                description: LocalizedTextRecord {
                    en: Some("Straight track".to_string()),
                    ..Default::default()
                },
                details: None,
                track_type: Some("STRAIGHT".to_string()),
                track_code: Some("ST".to_string()),
                with_roadbed: false,
                length: Some(230.0),
                radius: None,
                scale: None,
                power_method: None,
                image: None,
            });

        data.track_inventories
            .push(crate::backup::domain::TrackInventoryRecord {
                id: "trn:track-inventory:001".to_string(),
                name: "Main layout".to_string(),
                description: Some("Inventory used in tests".to_string()),
                items: vec![crate::backup::domain::TrackInventoryItemRecord {
                    track_id: "trn:track:001".to_string(),
                    quantity: 4,
                    required: 2,
                }],
                purchases: vec![crate::backup::domain::TrackPurchaseRecord {
                    conversion: None,
                    id: "trn:track-purchase:001".to_string(),
                    track_id: "trn:track:001".to_string(),
                    quantity: 1,
                    price: MoneyRecord {
                        amount: 999,
                        currency: "EUR".to_string(),
                    },
                    seller_id: None,
                    purchase_date: "2025-03-01".to_string(),
                }],
            });

        data.wishlists.push(crate::backup::domain::WishlistRecord {
            id: "trn:wishlist:001".to_string(),
            name: "Future buys".to_string(),
            notes: Some("Generated by persist test".to_string()),
            is_default: true,
            items: vec![crate::backup::domain::WishlistItemRecord {
                id: "trn:wishlist-item:001".to_string(),
                railway_model_id: "trn:railway-model:test:001".to_string(),
                priority: "HIGH".to_string(),
                status: "WANTED".to_string(),
                added_date: "2025-03-02".to_string(),
                removed_date: None,
                notes: Some("Need this model".to_string()),
                desired_price: Some(MoneyRecord {
                    amount: 20000,
                    currency: "EUR".to_string(),
                }),
                purchased_price: None,
                tracked_prices: vec![],
            }],
        });

        let mut duplicates = empty_duplicates();
        duplicates.track_product_dupes.new_ids = vec!["trn:track:001".to_string()];
        duplicates.track_inventory_dupes.new_ids = vec!["trn:track-inventory:001".to_string()];
        duplicates.wishlist_dupes.new_ids = vec!["trn:wishlist:001".to_string()];
        duplicates.wishlist_item_dupes.new_ids = vec!["trn:wishlist-item:001".to_string()];

        let media_dir = tempfile::tempdir().expect("temp dir should be created");
        let result = repo
            .persist(
                &data,
                &duplicates,
                Path::new("unused.zip"),
                media_dir.path(),
            )
            .await
            .expect("persist should insert track inventory and wishlist rows");

        assert_eq!(result.added.track_products, 1);
        assert_eq!(result.added.track_inventories, 1);
        assert_eq!(result.added.wishlists, 1);

        let inventory_count: i64 =
            sqlx::query_scalar("SELECT COUNT(1) FROM track_inventories WHERE id = ?")
                .bind("trn:track-inventory:001")
                .fetch_one(&pool)
                .await
                .expect("track inventories should be queryable");
        assert_eq!(inventory_count, 1);

        let item_count: i64 =
            sqlx::query_scalar("SELECT COUNT(1) FROM track_inventory_items WHERE inventory_id = ?")
                .bind("trn:track-inventory:001")
                .fetch_one(&pool)
                .await
                .expect("track inventory items should be queryable");
        assert_eq!(item_count, 1);

        let purchase_count: i64 =
            sqlx::query_scalar("SELECT COUNT(1) FROM track_purchases WHERE inventory_id = ?")
                .bind("trn:track-inventory:001")
                .fetch_one(&pool)
                .await
                .expect("track purchases should be queryable");
        assert_eq!(purchase_count, 1);

        let wishlist_count: i64 = sqlx::query_scalar("SELECT COUNT(1) FROM wishlists WHERE id = ?")
            .bind("trn:wishlist:001")
            .fetch_one(&pool)
            .await
            .expect("wishlists should be queryable");
        assert_eq!(wishlist_count, 1);

        let wishlist_default: i64 =
            sqlx::query_scalar("SELECT is_default FROM wishlists WHERE id = ?")
                .bind("trn:wishlist:001")
                .fetch_one(&pool)
                .await
                .expect("wishlist default flag should be queryable");
        assert_eq!(wishlist_default, 1);

        let wishlist_item_count: i64 =
            sqlx::query_scalar("SELECT COUNT(1) FROM wishlist_items WHERE wishlist_id = ?")
                .bind("trn:wishlist:001")
                .fetch_one(&pool)
                .await
                .expect("wishlist items should be queryable");
        assert_eq!(wishlist_item_count, 1);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_insert_all_major_sections_in_one_transaction(pool: SqlitePool) {
        let repo = app_repo(pool.clone());
        let mut data = DataContainerDto::default();

        data.manufacturers
            .push(crate::backup::domain::ManufacturerRecord {
                id: "trn:manufacturer:e2e".to_string(),
                name: "E2E Manufacturer".to_string(),
                registered_company_name: None,
                country_code: Some("IT".to_string()),
                status: Some("ACTIVE".to_string()),
                website_url: None,
                street_address: None,
                extended_address: None,
                city: None,
                state_region: None,
                postal_code: None,
                is_favourite: None,
            });

        data.railway_companies.push(RailwayCompanyRecord {
            id: "trn:railway-company:e2e".to_string(),
            name: "E2E Railways".to_string(),
            country_code: Some("IT".to_string()),
            status: Some("ACTIVE".to_string()),
            operating_since: None,
            operating_until: None,
            is_favourite: None,
            is_custom: None,
        });

        data.railway_models.push(RailwayModelRecord {
            id: "trn:railway-model:e2e:001".to_string(),
            manufacturer_id: "trn:manufacturer:e2e".to_string(),
            product_code: "E2E-001".to_string(),
            description: LocalizedTextRecord {
                en: Some("E2E model".to_string()),
                it: Some("Modello E2E".to_string()),
                ..Default::default()
            },
            scale: "H0".to_string(),
            epoch: "V".to_string(),
            category: "LOCOMOTIVES".to_string(),
            power_method: "DC".to_string(),
            details: Some(LocalizedTextRecord {
                en: Some("English details".to_string()),
                it: Some("Dettagli italiani".to_string()),
                ..Default::default()
            }),
            delivery_date: Some("2025-Q1".to_string()),
            availability_status: Some("AVAILABLE".to_string()),
            total_length_millimeters: None,
            image: None,
            images: vec![],
            rolling_stocks: vec![crate::backup::domain::RollingStockRecord {
                id: Some("trn:rolling-stock:e2e:001".to_string()),
                prototype_id: "trn:prototype:e2e:001".to_string(),
                livery_id: Some("trn:livery:e2e:001".to_string()),
                road_number: Some("001".to_string()),
                friendly_name: Some("Main locomotive".to_string()),
                is_dummy: Some(false),
                length_inches: Some(10.5),
                length_millimeters: Some(267.0),
                technical_minimum_radius_mm: Some(420.0),
                control: Some("DCC_READY".to_string()),
                ..Default::default()
            }],
        });

        data.sellers.push(crate::backup::domain::SellerRecord {
            id: "trn:seller:e2e".to_string(),
            name: "E2E Seller".to_string(),
            seller_type: "SHOP".to_string(),
            is_favourite: None,
            email: None,
            phone: None,
            website_url: None,
            address: None,
        });

        data.collection_items.push(CollectionItemRecord {
            id: "trn:collection-item:e2e:001".to_string(),
            railway_model_id: "trn:railway-model:e2e:001".to_string(),
            added_date: "2025-04-01".to_string(),
            removed_date: None,
            purchase_condition: Some("NEW".to_string()),
            model_condition: Some("MINT".to_string()),
            box_condition: Some("ORIGINAL_MINT".to_string()),
            notes: Some("Main item".to_string()),
            image: None,
            purchase: Some(PurchaseRecord {
                conversion: None,
                r#type: "PURCHASED".to_string(),
                purchase_date: Some("2025-04-01".to_string()),
                price: Some(MoneyRecord {
                    amount: 15900,
                    currency: "EUR".to_string(),
                }),
                seller_id: Some("trn:seller:e2e".to_string()),
                sale_date: None,
                sale_price: None,
                deposit_amount: None,
                expected_delivery: None,
                preorder_total: None,
                buyer_id: None,
            }),
        });

        data.owned_rolling_stocks
            .push(crate::backup::domain::OwnedRollingStockRecord {
                id: "trn:ors:e2e:001".to_string(),
                collection_item_id: "trn:collection-item:e2e:001".to_string(),
                rolling_stock_id: Some("trn:rolling-stock:e2e:001".to_string()),
                notes: Some("Owned unit".to_string()),
                dcc_address: Some(12),
                installed_decoder_id: None,
                decoder_from_stock: false,
                current_coupler_id: None,
            });

        data.track_products
            .push(crate::backup::domain::TrackProductRecord {
                track_id: "trn:track:e2e:001".to_string(),
                manufacturer_id: "trn:manufacturer:e2e".to_string(),
                product_code: "TR-E2E-001".to_string(),
                description: LocalizedTextRecord {
                    en: Some("Track segment".to_string()),
                    ..Default::default()
                },
                details: None,
                track_type: Some("STRAIGHT".to_string()),
                track_code: Some("ST".to_string()),
                with_roadbed: true,
                length: Some(231.0),
                radius: None,
                scale: None,
                power_method: None,
                image: None,
            });

        data.track_inventories
            .push(crate::backup::domain::TrackInventoryRecord {
                id: "trn:track-inventory:e2e:001".to_string(),
                name: "E2E inventory".to_string(),
                description: None,
                items: vec![crate::backup::domain::TrackInventoryItemRecord {
                    track_id: "trn:track:e2e:001".to_string(),
                    quantity: 6,
                    required: 2,
                }],
                purchases: vec![crate::backup::domain::TrackPurchaseRecord {
                    conversion: None,
                    id: "trn:track-purchase:e2e:001".to_string(),
                    track_id: "trn:track:e2e:001".to_string(),
                    quantity: 3,
                    price: MoneyRecord {
                        amount: 3000,
                        currency: "EUR".to_string(),
                    },
                    seller_id: Some("trn:seller:e2e".to_string()),
                    purchase_date: "2025-04-10".to_string(),
                }],
            });

        data.maintenance_cards.push(MaintenanceCardRecord {
            id: "trn:maintenance-card:e2e:001".to_string(),
            collection_item_id: "trn:collection-item:e2e:001".to_string(),
            owned_rolling_stock_id: Some("trn:ors:e2e:001".to_string()),
            last_maintenance_date: Some("2025-04-12".to_string()),
            next_maintenance_date: Some("2025-10-12".to_string()),
            events: vec![crate::backup::domain::MaintenanceEventRecord {
                id: "trn:maintenance-event:e2e:001".to_string(),
                date: "2025-04-12".to_string(),
                r#type: "ROUTINE_CHECK".to_string(),
                description: Some("Routine check".to_string()),
                cost: None,
            }],
        });

        data.formation_categories
            .push(crate::backup::domain::FormationCategoryRecord {
                id: "trn:formation-category:e2e".to_string(),
                name: "E2E category".to_string(),
                is_custom: true,
            });

        data.prototypes
            .push(crate::backup::domain::PrototypeRecord {
                id: "trn:prototype:e2e:001".to_string(),
                railway_company_id: "trn:railway-company:e2e".to_string(),
                series_code: "E652".to_string(),
                friendly_name: Some(LocalizedTextRecord {
                    en: Some("Prototype locomotive".to_string()),
                    ..Default::default()
                }),
                specification_type: "LOCOMOTIVE".to_string(),
                locomotive_type: Some("ELECTRIC_LOCOMOTIVE".to_string()),
                is_motorized: true,
                is_custom: true,
                ..Default::default()
            });
        data.liveries.push(crate::backup::domain::LiveryRecord {
            id: "trn:livery:e2e:001".to_string(),
            railway_company_id: "trn:railway-company:e2e".to_string(),
            code: "XMPR".to_string(),
            name: LocalizedTextRecord {
                it: Some("XMPR".to_string()),
                ..Default::default()
            },
            is_custom: true,
        });

        data.train_formations
            .push(crate::backup::domain::TrainFormationRecord {
                id: "trn:formation:e2e:001".to_string(),
                name: "E2E Formation".to_string(),
                category_id: Some("trn:formation-category:e2e".to_string()),
                start_year: Some(2001),
                end_year: None,
                epoch: Some("V".to_string()),
                notes: None,
                origin: None,
                destination: None,
                train_number: None,
                sources: vec![],
                elements: vec![crate::backup::domain::FormationElementRecord {
                    id: "trn:formation-element:e2e:001".to_string(),
                    prototype_id: "trn:prototype:e2e:001".to_string(),
                    owned_rolling_stock_id: Some("trn:ors:e2e:001".to_string()),
                    snapshot_series_code: None,
                    snapshot_company_name: None,
                    position_order: 0,
                    traction_override: 0,
                    match_rule: None,
                    ..Default::default()
                }],
            });

        data.wishlists.push(crate::backup::domain::WishlistRecord {
            id: "trn:wishlist:e2e:001".to_string(),
            name: "E2E wishlist".to_string(),
            notes: None,
            is_default: false,
            items: vec![crate::backup::domain::WishlistItemRecord {
                id: "trn:wishlist-item:e2e:001".to_string(),
                railway_model_id: "trn:railway-model:e2e:001".to_string(),
                priority: "NORMAL".to_string(),
                status: "WANTED".to_string(),
                added_date: "2025-04-20".to_string(),
                removed_date: None,
                notes: None,
                desired_price: Some(MoneyRecord {
                    amount: 14000,
                    currency: "EUR".to_string(),
                }),
                purchased_price: None,
                tracked_prices: vec![],
            }],
        });

        data.decoders.push(crate::backup::domain::DecoderRecord {
            id: "trn:decoder:e2e:001".to_string(),
            manufacturer_id: "trn:manufacturer:e2e".to_string(),
            product_code: "DEC-E2E-001".to_string(),
            decoder_type: "SOUND".to_string(),
            protocol: "DCC".to_string(),
            decoder_interface: "NEM652".to_string(),
        });

        data.digital_rolling_stocks
            .push(crate::backup::domain::DigitalRollingStockRecord {
                id: "trn:owned-rolling-stock:e2e:001".to_string(),
                owned_rolling_stock_id: "trn:ors:e2e:001".to_string(),
                dcc_address: 7,
                decoder_id: Some("trn:decoder:e2e:001".to_string()),
                decoder_from_stock: false,
            });

        let mut duplicates = empty_duplicates();
        duplicates.manufacturer_dupes.new_ids = vec!["trn:manufacturer:e2e".to_string()];
        duplicates.railway_model_dupes.new_ids = vec!["trn:railway-model:e2e:001".to_string()];
        duplicates.collection_item_dupes.new_ids = vec!["trn:collection-item:e2e:001".to_string()];
        duplicates.seller_dupes.new_ids = vec!["trn:seller:e2e".to_string()];
        duplicates.track_product_dupes.new_ids = vec!["trn:track:e2e:001".to_string()];
        duplicates.track_inventory_dupes.new_ids = vec!["trn:track-inventory:e2e:001".to_string()];
        duplicates.formation_category_dupes.new_ids =
            vec!["trn:formation-category:e2e".to_string()];
        duplicates.train_formation_dupes.new_ids = vec!["trn:formation:e2e:001".to_string()];
        duplicates.prototype_dupes.new_ids = vec!["trn:prototype:e2e:001".to_string()];
        duplicates.livery_dupes.new_ids = vec!["trn:livery:e2e:001".to_string()];
        duplicates.wishlist_dupes.new_ids = vec!["trn:wishlist:e2e:001".to_string()];
        duplicates.wishlist_item_dupes.new_ids = vec!["trn:wishlist-item:e2e:001".to_string()];
        duplicates.decoder_dupes.new_ids = vec!["trn:decoder:e2e:001".to_string()];
        duplicates.digital_roster_dupes.new_ids =
            vec!["trn:owned-rolling-stock:e2e:001".to_string()];

        let media_dir = tempfile::tempdir().expect("temp dir should be created");
        let result = repo
            .persist(
                &data,
                &duplicates,
                Path::new("unused.zip"),
                media_dir.path(),
            )
            .await
            .expect("persist should handle all major sections");

        assert_eq!(result.added.manufacturers, 1);
        assert_eq!(result.added.railway_models, 1);
        assert_eq!(result.added.collection_items, 1);
        assert_eq!(result.added.sellers, 1);
        assert_eq!(result.added.track_products, 1);
        assert_eq!(result.added.track_inventories, 1);
        assert_eq!(result.added.maintenance_cards, 1);
        assert_eq!(result.added.formation_categories, 1);
        assert_eq!(result.added.prototypes, 1);
        assert_eq!(result.added.liveries, 1);
        assert_eq!(result.added.train_formations, 1);
        assert_eq!(result.added.wishlists, 1);
        assert_eq!(result.added.decoders, 1);
        assert_eq!(result.added.digital_rolling_stocks, 1);

        let rs_count: i64 = sqlx::query_scalar("SELECT COUNT(1) FROM rolling_stocks WHERE id = ?")
            .bind("trn:rolling-stock:e2e:001")
            .fetch_one(&pool)
            .await
            .expect("rolling stock should be persisted");
        assert_eq!(rs_count, 1);

        let event_count: i64 =
            sqlx::query_scalar("SELECT COUNT(1) FROM maintenance_events WHERE id = ?")
                .bind("trn:maintenance-event:e2e:001")
                .fetch_one(&pool)
                .await
                .expect("maintenance event should be persisted");
        assert_eq!(event_count, 1);

        let roster_count: i64 = sqlx::query_scalar(
            "SELECT COUNT(1) FROM owned_rolling_stocks \
             WHERE id = ? AND dcc_address = ? AND installed_decoder_id = ?",
        )
        .bind("trn:ors:e2e:001")
        .bind(7_i64)
        .bind("trn:decoder:e2e:001")
        .fetch_one(&pool)
        .await
        .expect("digital setup should be persisted on owned_rolling_stocks");
        assert_eq!(roster_count, 1);

        let formation_owned_link_count: i64 = sqlx::query_scalar(
            "SELECT COUNT(1) FROM formation_elements \
             WHERE id = ? AND owned_rolling_stock_id = ?",
        )
        .bind("trn:formation-element:e2e:001")
        .bind("trn:ors:e2e:001")
        .fetch_one(&pool)
        .await
        .expect("formation element owned rolling stock link should be restored");
        assert_eq!(formation_owned_link_count, 1);
    }
}
