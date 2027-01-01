use crate::core::domain::Language;
use crate::core::domain::domain_error::{DomainError, RefusalReason};
use crate::core::domain::identifiers::Identifier;
use crate::core::domain::metadata::Metadata;
use crate::core::infrastructure::timestamps::parse_db_timestamp;
use crate::prototypes::domain::classification::{RollingStockCategory, RollingStockType};
use crate::prototypes::domain::prototype::{PrototypeId, PrototypeRepository, PrototypeView};
use crate::prototypes::infrastructure::prototype::SqlitePrototypeRepository;
use crate::train_formations::domain::formation::assignment::{
    AssignmentSnapshot, OwnedVehicle, SlotRequirement,
};
use crate::train_formations::domain::formation::formation_element::FormationElement;
use crate::train_formations::domain::formation::formation_source::FormationSource;
use crate::train_formations::domain::formation::matching::{MatchRule, VehicleProfile};
use crate::train_formations::domain::formation::train_formation::{TrainFormation, is_same_name};
use crate::train_formations::domain::formation::wagon_load::WagonLoad;
use crate::train_formations::domain::missing_models::MissingPlace;
use crate::train_formations::domain::views::{FormationCandidateView, FormationUsageView};
use crate::train_formations::infrastructure::entities::{
    FormationCategoryRow, FormationElementDetailRow, FormationElementRow, OwnedVehicleRow,
    TrainFormationRow, TrainFormationSummaryRow, WagonLoadRow,
};
use crate::train_formations::infrastructure::mappers::{
    self, FormationCategoryView, FormationElementView, TrainFormationDetail, TrainFormationSummary,
    TrainFormationView,
};
use chrono::Utc;
use sqlx::SqliteConnection;
use std::collections::{HashMap, HashSet};

/// The owned vehicles the user has at home: not sold or removed, and not a preorder
/// that has yet to arrive. The SQL counterpart of `CollectionItemView::is_owned`.
///
/// There is a row for each language: every query needs a condition on `language_code`.
const OWNED_VEHICLES: &str = r#"(SELECT ors.id, ci.id AS collection_item_id, ci.railway_model_id,
                          rs.language_code, rs.category, rs.series_code, rs.road_number, rs.livery,
                          rs.prototype_id, rs.railway_company_id, rs.railway_company_name,
                          rs.variant_code, rs.series_label, rs.rolling_stock_type,
                          rs.service_level, rs.livery_id, p.family_code, p.is_custom
                   FROM owned_rolling_stocks ors
                   JOIN collection_items ci ON ci.id = ors.collection_item_id
                   JOIN rolling_stock_details rs ON rs.rolling_stock_id = ors.rolling_stock_id
                   JOIN prototypes p ON p.id = rs.prototype_id
                   WHERE ci.removed_date IS NULL
                     AND NOT EXISTS (
                         SELECT 1 FROM purchase_infos pi
                         WHERE pi.collection_item_id = ci.id
                           AND pi.purchase_type IN ('PREORDER', 'SOLD')
                     ))"#;

const ELEMENT_DETAIL_COLUMNS: &str = r#"SELECT
                   fe.id,
                   fe.formation_id,
                   fe.prototype_id,
                   fe.owned_rolling_stock_id,
                   fe.snapshot_series_code,
                   fe.snapshot_company_name,
                   fe.position_order,
                   fe.traction_override,
                   fe.match_rule,
                   fe.service_level,
                   fe.livery_id,
                   fe.road_number,
                   fe.note,
                   fe.evidence,
                   (SELECT t.name FROM livery_translations t WHERE t.livery_id = fe.livery_id
                    ORDER BY t.language_code = ?1 DESC, t.language_code = 'en' DESC, t.language_code
                    LIMIT 1) AS livery,
                   rm.scale AS model_scale,
                   rs.length_inches,
                   rs.length_millimeters,
                   m.name AS model_manufacturer,
                   rm.product_code AS model_product_code,
                   v.collection_item_id AS assigned_collection_item_id,
                   v.railway_model_id AS assigned_railway_model_id,
                   v.series_code AS assigned_series_code,
                   v.road_number AS assigned_road_number,
                   v.livery_id AS assigned_livery_id,
                   v.livery AS assigned_livery,
                   rm.epoch AS assigned_epoch"#;

/// Query for [`FormationElementDetailRow`]s that match the condition on `formation_elements fe`,
/// with the livery in the language `?1`.
///
/// A sold or removed vehicle stays in the collection's tables, so its article can still be read.
fn element_detail_query(condition: &str) -> String {
    format!(
        "{ELEMENT_DETAIL_COLUMNS}
               FROM formation_elements fe
               LEFT JOIN {OWNED_VEHICLES} v
                   ON v.id = fe.owned_rolling_stock_id AND v.language_code = ?1
               LEFT JOIN owned_rolling_stocks ors ON ors.id = fe.owned_rolling_stock_id
               LEFT JOIN rolling_stocks rs ON rs.id = ors.rolling_stock_id
               LEFT JOIN collection_items ci ON ci.id = ors.collection_item_id
               LEFT JOIN railway_models rm ON rm.id = ci.railway_model_id
               LEFT JOIN manufacturers m ON m.id = rm.manufacturer_id
               WHERE {condition}"
    )
}

/// Moves positions out of the way while they are renumbered; no formation is this long.
const SHIFT_OFFSET: i32 = 1_000_000;

/// Repository for [`TrainFormation`] backed by an SQLite transaction.
pub struct SqlxTrainFormationRepository<'conn> {
    conn: &'conn mut SqliteConnection,
}

fn map_unique_violation(error: sqlx::Error, message: impl Into<String>) -> DomainError {
    if let sqlx::Error::Database(db_error) = &error
        && db_error.is_unique_violation()
    {
        return DomainError::business_rule(RefusalReason::DuplicateName, message.into());
    }

    DomainError::infrastructure(error.to_string())
}

impl<'conn> SqlxTrainFormationRepository<'conn> {
    /// Create a new repository bound to an existing transaction.
    pub fn new(conn: &'conn mut SqliteConnection) -> Self {
        Self { conn }
    }

    /// Upsert a [`TrainFormation`] — INSERT on new, UPDATE on existing.
    pub async fn save(&mut self, formation: &TrainFormation) -> Result<(), DomainError> {
        let now = Utc::now().to_rfc3339();
        let expected_version = i64::from(formation.metadata.version);

        let updated_rows = sqlx::query(
            r#"UPDATE train_formations
               SET name = ?, category_id = ?, start_year = ?, end_year = ?,
                   epoch = ?, notes = ?, origin = ?, destination = ?, train_number = ?,
                   updated_at = ?,
                   version = version + 1
               WHERE id = ? AND version = ?"#,
        )
        .bind(&formation.name)
        .bind(&formation.category_id)
        .bind(formation.start_year)
        .bind(formation.end_year)
        .bind(&formation.epoch)
        .bind(&formation.notes)
        .bind(&formation.route.origin)
        .bind(&formation.route.destination)
        .bind(&formation.route.train_number)
        .bind(&now)
        .bind(&formation.id)
        .bind(expected_version)
        .execute(&mut *self.conn)
        .await
        .map_err(|e| {
            map_unique_violation(
                e,
                format!("A formation named '{}' already exists", formation.name),
            )
        })?
        .rows_affected();

        if updated_rows > 0 {
            return Ok(());
        }

        let exists: i64 =
            sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM train_formations WHERE id = ?)")
                .bind(&formation.id)
                .fetch_one(&mut *self.conn)
                .await
                .map_err(|e| DomainError::infrastructure(e.to_string()))?;

        if exists != 0 {
            return Err(DomainError::conflict(
                RefusalReason::ModifiedElsewhere,
                "Formation was modified by another operation",
            ));
        }

        sqlx::query(
            r#"INSERT INTO train_formations
               (id, name, category_id, start_year, end_year, epoch, notes,
                origin, destination, train_number, created_at, updated_at, version)
               VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, 0)"#,
        )
        .bind(&formation.id)
        .bind(&formation.name)
        .bind(&formation.category_id)
        .bind(formation.start_year)
        .bind(formation.end_year)
        .bind(&formation.epoch)
        .bind(&formation.notes)
        .bind(&formation.route.origin)
        .bind(&formation.route.destination)
        .bind(&formation.route.train_number)
        .bind(&now)
        .bind(&now)
        .execute(&mut *self.conn)
        .await
        .map_err(|e| {
            map_unique_violation(
                e,
                format!("A formation named '{}' already exists", formation.name),
            )
        })?;
        Ok(())
    }

    /// Fetch a formation row + its elements by ID.
    pub async fn find_by_id_raw(&mut self, id: &str) -> Result<TrainFormation, DomainError> {
        let row: Option<TrainFormationRow> = sqlx::query_as(
            "SELECT id, name, category_id, start_year, end_year, epoch, notes,
                    origin, destination, train_number, created_at, updated_at, version
             FROM train_formations WHERE id = ?",
        )
        .bind(id)
        .fetch_optional(&mut *self.conn)
        .await
        .map_err(|e| DomainError::infrastructure(e.to_string()))?;

        let row = row.ok_or_else(|| DomainError::NotFound {
            id: crate::core::domain::ErrorId::generate(),
            resource: "TrainFormation".into(),
            identifier: id.into(),
        })?;

        let elements: Vec<FormationElementRow> = sqlx::query_as(
            r#"SELECT id, formation_id, prototype_id, owned_rolling_stock_id,
                      snapshot_series_code, snapshot_company_name,
                      position_order, traction_override, match_rule, service_level, livery_id,
                      road_number, note, evidence, created_at, updated_at
               FROM formation_elements
               WHERE formation_id = ?
               ORDER BY position_order ASC"#,
        )
        .bind(id)
        .fetch_all(&mut *self.conn)
        .await
        .map_err(|e| DomainError::infrastructure(e.to_string()))?;

        let mut loads = self.loads_of_formation(id).await?;
        let domain_elements: Vec<FormationElement> = elements
            .into_iter()
            .map(|e| FormationElement {
                loads: loads.remove(&e.id).unwrap_or_default(),
                id: e.id,
                prototype_id: e.prototype_id,
                owned_rolling_stock_id: e.owned_rolling_stock_id,
                snapshot: e.snapshot_series_code.zip(e.snapshot_company_name).map(
                    |(series_code, company_name)| AssignmentSnapshot {
                        series_code,
                        company_name,
                    },
                ),
                position_order: e.position_order,
                traction_override: e.traction_override,
                match_rule: e.match_rule,
                details: e.details,
            })
            .collect();

        let version = u32::try_from(row.version).map_err(|_| {
            DomainError::infrastructure(format!(
                "train formation version out of range: {}",
                row.version
            ))
        })?;
        let created_at = parse_db_timestamp(&row.created_at)
            .map_err(|error| DomainError::infrastructure(format!("invalid created_at: {error}")))?;
        let updated_at = parse_db_timestamp(&row.updated_at)
            .map_err(|error| DomainError::infrastructure(format!("invalid updated_at: {error}")))?;

        Ok(TrainFormation {
            id: row.id,
            name: row.name,
            category_id: row.category_id,
            start_year: row.start_year,
            end_year: row.end_year,
            epoch: row.epoch,
            notes: row.notes,
            route: row.route,
            elements: domain_elements,
            pending_events: Vec::new(),
            metadata: Metadata {
                version,
                created_at,
                updated_at,
            },
        })
    }

    /// Delete a formation (elements cascade).
    pub async fn delete(&mut self, id: &str) -> Result<(), DomainError> {
        let rows_affected = sqlx::query("DELETE FROM train_formations WHERE id = ?")
            .bind(id)
            .execute(&mut *self.conn)
            .await
            .map_err(|e| DomainError::infrastructure(e.to_string()))?
            .rows_affected();

        if rows_affected == 0 {
            return Err(DomainError::NotFound {
                id: crate::core::domain::ErrorId::generate(),
                resource: "TrainFormation".into(),
                identifier: id.into(),
            });
        }
        Ok(())
    }

    /// Return the full [`TrainFormationDetail`] with joined element data.
    pub async fn get_detail(
        &mut self,
        id: &str,
        lang: Language,
    ) -> Result<TrainFormationDetail, DomainError> {
        let row: Option<TrainFormationRow> = sqlx::query_as(
            "SELECT id, name, category_id, start_year, end_year, epoch, notes,
                    origin, destination, train_number, created_at, updated_at, version
             FROM train_formations WHERE id = ?",
        )
        .bind(id)
        .fetch_optional(&mut *self.conn)
        .await
        .map_err(|e| DomainError::infrastructure(e.to_string()))?;

        let row = row.ok_or_else(|| DomainError::NotFound {
            id: crate::core::domain::ErrorId::generate(),
            resource: "TrainFormation".into(),
            identifier: id.into(),
        })?;

        let category = self.get_category_view(row.category_id.as_deref()).await?;

        let query = element_detail_query("fe.formation_id = ?2 ORDER BY fe.position_order ASC");
        let element_rows: Vec<FormationElementDetailRow> =
            sqlx::query_as(sqlx::AssertSqlSafe(query))
                .bind(lang.to_string())
                .bind(id)
                .fetch_all(&mut *self.conn)
                .await
                .map_err(|e| DomainError::infrastructure(e.to_string()))?;

        let elements = self.element_views(element_rows, lang).await?;

        let has_traction = elements.iter().any(|e| e.is_traction_slot);

        Ok(TrainFormationDetail {
            id: row.id,
            name: row.name,
            category,
            start_year: row.start_year,
            end_year: row.end_year,
            epoch: row.epoch,
            notes: row.notes,
            route: row.route,
            sources: self.list_sources(id).await?,
            elements,
            has_traction,
        })
    }

    /// Return the sources of a formation, in their order.
    pub async fn list_sources(
        &mut self,
        formation_id: &str,
    ) -> Result<Vec<FormationSource>, DomainError> {
        sqlx::query_as(
            "SELECT id, title, link, note FROM formation_sources
             WHERE formation_id = ? ORDER BY position",
        )
        .bind(formation_id)
        .fetch_all(&mut *self.conn)
        .await
        .map_err(|e| DomainError::infrastructure(e.to_string()))
    }

    /// Return a list of formation summaries.
    pub async fn list_summaries(&mut self) -> Result<Vec<TrainFormationSummary>, DomainError> {
        let query = format!(
            r#"SELECT
                   tf.id,
                   tf.name,
                   tf.category_id,
                   fc.name AS category_name,
                   fc.is_custom AS category_is_custom,
                   tf.start_year,
                   tf.end_year,
                   tf.epoch,
                   tf.origin,
                   tf.destination,
                   tf.train_number,
                   COUNT(fe.id) AS element_count,
                   COUNT(v.id) AS owned_count,
                   tf.version,
                   CAST(SUM(CASE
                       WHEN (p.is_motorized = 1 AND p.default_is_dummy = 0 AND fe.traction_override != -1)
                            OR fe.traction_override = 1
                       THEN 1 ELSE 0
                   END) > 0 AS INTEGER) AS has_traction
               FROM train_formations tf
               LEFT JOIN formation_categories fc ON fc.id = tf.category_id
               LEFT JOIN formation_elements fe ON fe.formation_id = tf.id
               LEFT JOIN prototypes p ON p.id = fe.prototype_id
               LEFT JOIN {OWNED_VEHICLES} v
                   ON v.id = fe.owned_rolling_stock_id AND v.language_code = 'en'
               GROUP BY tf.id
               ORDER BY tf.name COLLATE NOCASE ASC"#,
        );
        let rows: Vec<TrainFormationSummaryRow> = sqlx::query_as(sqlx::AssertSqlSafe(query))
            .fetch_all(&mut *self.conn)
            .await
            .map_err(|e| DomainError::infrastructure(e.to_string()))?;

        let mut summaries = Vec::with_capacity(rows.len());
        for row in rows {
            let has_traction = row.has_traction != 0;
            let category = if let Some(ref cat_id) = row.category_id {
                row.category_name
                    .as_ref()
                    .map(|name| FormationCategoryView {
                        id: cat_id.clone(),
                        name: name.clone(),
                        is_custom: row.category_is_custom.unwrap_or_default(),
                    })
            } else {
                None
            };
            summaries.push(mappers::summary_row_to_view(row, category, has_traction));
        }
        Ok(summaries)
    }

    /// Return a [`TrainFormationView`] (post-write response).
    pub async fn get_view(&mut self, id: &str) -> Result<TrainFormationView, DomainError> {
        let row: TrainFormationRow = sqlx::query_as(
            "SELECT id, name, category_id, start_year, end_year, epoch, notes,
                    origin, destination, train_number, created_at, updated_at, version
             FROM train_formations WHERE id = ?",
        )
        .bind(id)
        .fetch_optional(&mut *self.conn)
        .await
        .map_err(|e| DomainError::infrastructure(e.to_string()))?
        .ok_or_else(|| DomainError::NotFound {
            id: crate::core::domain::ErrorId::generate(),
            resource: "TrainFormation".into(),
            identifier: id.into(),
        })?;

        let category = self.get_category_view(row.category_id.as_deref()).await?;
        let element_count: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM formation_elements WHERE formation_id = ?")
                .bind(id)
                .fetch_one(&mut *self.conn)
                .await
                .map_err(|e| DomainError::infrastructure(e.to_string()))?;
        let has_traction = self.compute_has_traction(id).await?;
        Ok(mappers::formation_row_to_view(
            row,
            category,
            element_count,
            has_traction,
        ))
    }

    /// Append a new element to a formation (position = current max + 1).
    pub async fn add_element(
        &mut self,
        formation_id: &str,
        element: &FormationElement,
    ) -> Result<(), DomainError> {
        // Compute next position
        let max_pos: Option<i32> = sqlx::query_scalar(
            "SELECT MAX(position_order) FROM formation_elements WHERE formation_id = ?",
        )
        .bind(formation_id)
        .fetch_optional(&mut *self.conn)
        .await
        .map_err(|e| DomainError::infrastructure(e.to_string()))?
        .flatten();

        let position = max_pos.map(|p| p + 1).unwrap_or(0);
        if element.position_order != position {
            return Err(DomainError::business_rule(
                RefusalReason::Other,
                format!("position_order must be {position} for append operation"),
            ));
        }
        let now = Utc::now().to_rfc3339();

        sqlx::query(
            r#"INSERT INTO formation_elements
               (id, formation_id, prototype_id, owned_rolling_stock_id,
                snapshot_series_code, snapshot_company_name,
                position_order, traction_override, match_rule, service_level, livery_id,
                road_number, note, evidence, created_at, updated_at)
               VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"#,
        )
        .bind(&element.id)
        .bind(formation_id)
        .bind(&element.prototype_id)
        .bind(&element.owned_rolling_stock_id)
        .bind(element.snapshot.as_ref().map(|s| &s.series_code))
        .bind(element.snapshot.as_ref().map(|s| &s.company_name))
        .bind(position)
        .bind(element.traction_override)
        .bind(element.match_rule)
        .bind(element.details.service_level)
        .bind(&element.details.livery_id)
        .bind(&element.details.road_number)
        .bind(&element.details.note)
        .bind(element.details.evidence)
        .bind(&now)
        .bind(&now)
        .execute(&mut *self.conn)
        .await
        .map_err(|e| DomainError::infrastructure(e.to_string()))?;

        self.insert_loads(element).await
    }

    async fn insert_loads(&mut self, element: &FormationElement) -> Result<(), DomainError> {
        for (position, load) in (0_i64..).zip(&element.loads) {
            sqlx::query(
                "INSERT INTO formation_element_loads (element_id, position, size, livery, quantity)
                 VALUES (?, ?, ?, ?, ?)",
            )
            .bind(&element.id)
            .bind(position)
            .bind(load.size)
            .bind(&load.livery)
            .bind(load.quantity)
            .execute(&mut *self.conn)
            .await
            .map_err(|e| DomainError::infrastructure(e.to_string()))?;
        }
        Ok(())
    }

    /// Save the containers on the wagon of an element, in place of those that it had.
    pub async fn save_loads(&mut self, element: &FormationElement) -> Result<(), DomainError> {
        let rows = sqlx::query("UPDATE formation_elements SET updated_at = ? WHERE id = ?")
            .bind(Utc::now().to_rfc3339())
            .bind(&element.id)
            .execute(&mut *self.conn)
            .await
            .map_err(|e| DomainError::infrastructure(e.to_string()))?
            .rows_affected();
        if rows == 0 {
            return Err(DomainError::not_found("FormationElement", &element.id));
        }
        sqlx::query("DELETE FROM formation_element_loads WHERE element_id = ?")
            .bind(&element.id)
            .execute(&mut *self.conn)
            .await
            .map_err(|e| DomainError::infrastructure(e.to_string()))?;
        self.insert_loads(element).await
    }

    /// Fetch the containers on the wagons of a formation, by element.
    async fn loads_of_formation(
        &mut self,
        formation_id: &str,
    ) -> Result<HashMap<String, Vec<WagonLoad>>, DomainError> {
        let rows: Vec<WagonLoadRow> = sqlx::query_as(
            "SELECT l.element_id, l.size, l.livery, l.quantity
             FROM formation_element_loads l
             JOIN formation_elements fe ON fe.id = l.element_id
             WHERE fe.formation_id = ?
             ORDER BY l.element_id, l.position",
        )
        .bind(formation_id)
        .fetch_all(&mut *self.conn)
        .await
        .map_err(|e| DomainError::infrastructure(e.to_string()))?;
        let mut loads: HashMap<String, Vec<WagonLoad>> = HashMap::new();
        for row in rows {
            loads.entry(row.element_id).or_default().push(row.load);
        }
        Ok(loads)
    }

    /// Remove an element and shift subsequent elements' `position_order` down.
    pub async fn remove_element_and_shift(&mut self, element_id: &str) -> Result<(), DomainError> {
        let row: Option<(String, i32)> = sqlx::query_as(
            "SELECT formation_id, position_order FROM formation_elements WHERE id = ?",
        )
        .bind(element_id)
        .fetch_optional(&mut *self.conn)
        .await
        .map_err(|e| DomainError::infrastructure(e.to_string()))?;

        let (formation_id, pos) = row.ok_or_else(|| DomainError::NotFound {
            id: crate::core::domain::ErrorId::generate(),
            resource: "FormationElement".into(),
            identifier: element_id.into(),
        })?;
        let now = Utc::now().to_rfc3339();

        sqlx::query("DELETE FROM formation_elements WHERE id = ?")
            .bind(element_id)
            .execute(&mut *self.conn)
            .await
            .map_err(|e| DomainError::infrastructure(e.to_string()))?;

        // Close the gap in two steps, as SQLite checks that positions are unique row by row:
        // moving a row straight to a position that is still taken would fail.
        for shift in [SHIFT_OFFSET, -SHIFT_OFFSET - 1] {
            sqlx::query(
                "UPDATE formation_elements
                 SET position_order = position_order + ?, updated_at = ?
                 WHERE formation_id = ? AND position_order > ?",
            )
            .bind(shift)
            .bind(&now)
            .bind(&formation_id)
            .bind(pos)
            .execute(&mut *self.conn)
            .await
            .map_err(|e| DomainError::infrastructure(e.to_string()))?;
        }

        Ok(())
    }

    /// Atomically bulk-update `position_order` for all elements in a formation.
    pub async fn bulk_reorder(
        &mut self,
        formation_id: &str,
        ordered_ids: &[String],
    ) -> Result<(), DomainError> {
        let existing_ids: Vec<String> =
            sqlx::query_scalar("SELECT id FROM formation_elements WHERE formation_id = ?")
                .bind(formation_id)
                .fetch_all(&mut *self.conn)
                .await
                .map_err(|e| DomainError::infrastructure(e.to_string()))?;

        let existing_set: HashSet<&str> = existing_ids.iter().map(String::as_str).collect();
        let mut requested_set: HashSet<&str> = HashSet::with_capacity(ordered_ids.len());
        for id in ordered_ids {
            if !requested_set.insert(id.as_str()) {
                return Err(DomainError::business_rule(
                    RefusalReason::Other,
                    "Invalid formation element ordering: duplicate IDs provided",
                ));
            }
        }

        if requested_set.len() != existing_set.len() || requested_set != existing_set {
            return Err(DomainError::business_rule(
                RefusalReason::Other,
                "Invalid formation element ordering: IDs must match formation elements exactly",
            ));
        }

        let now = Utc::now().to_rfc3339();
        let offset = i32::try_from(existing_ids.len())
            .map_err(|_| DomainError::infrastructure("too many formation elements to reorder"))?
            + 1;
        sqlx::query(
            "UPDATE formation_elements
             SET position_order = position_order + ?, updated_at = ?
             WHERE formation_id = ?",
        )
        .bind(offset)
        .bind(&now)
        .bind(formation_id)
        .execute(&mut *self.conn)
        .await
        .map_err(|e| DomainError::infrastructure(e.to_string()))?;

        for (idx, element_id) in ordered_ids.iter().enumerate() {
            sqlx::query(
                "UPDATE formation_elements
                 SET position_order = ?, updated_at = ?
                 WHERE id = ? AND formation_id = ?",
            )
            .bind(idx as i32)
            .bind(&now)
            .bind(element_id)
            .bind(formation_id)
            .execute(&mut *self.conn)
            .await
            .map_err(|e| DomainError::infrastructure(e.to_string()))?;
        }
        Ok(())
    }

    /// Fetch the formation that an element belongs to.
    pub async fn find_by_element_id(
        &mut self,
        element_id: &str,
    ) -> Result<TrainFormation, DomainError> {
        let formation_id: String =
            sqlx::query_scalar("SELECT formation_id FROM formation_elements WHERE id = ?")
                .bind(element_id)
                .fetch_optional(&mut *self.conn)
                .await
                .map_err(|e| DomainError::infrastructure(e.to_string()))?
                .ok_or_else(|| DomainError::not_found("FormationElement", element_id))?;
        self.find_by_id_raw(&formation_id).await
    }

    /// Fetch every formation in which a vehicle has a slot.
    pub async fn find_with_vehicle(
        &mut self,
        vehicle_id: &str,
    ) -> Result<Vec<TrainFormation>, DomainError> {
        let formation_ids: Vec<String> = sqlx::query_scalar(
            "SELECT DISTINCT formation_id FROM formation_elements
             WHERE owned_rolling_stock_id = ? ORDER BY formation_id",
        )
        .bind(vehicle_id)
        .fetch_all(&mut *self.conn)
        .await
        .map_err(|e| DomainError::infrastructure(e.to_string()))?;

        let mut formations = Vec::with_capacity(formation_ids.len());
        for id in &formation_ids {
            formations.push(self.find_by_id_raw(id).await?);
        }
        Ok(formations)
    }

    /// Look for another formation with the same name, whatever the case of the letters.
    ///
    /// The comparison is not in SQL, as SQLite knows the case of ASCII letters only.
    pub async fn find_with_name(
        &mut self,
        name: &str,
        except: &str,
    ) -> Result<Option<String>, DomainError> {
        let formations: Vec<(String, String)> =
            sqlx::query_as("SELECT id, name FROM train_formations WHERE id != ? ORDER BY id")
                .bind(except)
                .fetch_all(&mut *self.conn)
                .await
                .map_err(|e| DomainError::infrastructure(e.to_string()))?;
        Ok(formations
            .into_iter()
            .find(|(_, other)| is_same_name(other, name))
            .map(|(id, _)| id))
    }

    /// Return which formations use which vehicles, derived from the slots.
    pub async fn list_usages(&mut self) -> Result<Vec<FormationUsageView>, DomainError> {
        let rows: Vec<(String, String, String)> = sqlx::query_as(
            "SELECT DISTINCT fe.owned_rolling_stock_id, tf.id AS formation_id,
                    tf.name AS formation_name
             FROM formation_elements fe
             JOIN train_formations tf ON tf.id = fe.formation_id
             WHERE fe.owned_rolling_stock_id IS NOT NULL
             ORDER BY tf.name COLLATE NOCASE, tf.id, fe.owned_rolling_stock_id",
        )
        .fetch_all(&mut *self.conn)
        .await
        .map_err(|e| DomainError::infrastructure(e.to_string()))?;

        Ok(rows
            .into_iter()
            .map(
                |(owned_rolling_stock_id, formation_id, formation_name)| FormationUsageView {
                    owned_rolling_stock_id,
                    formation_id,
                    formation_name,
                },
            )
            .collect())
    }

    /// Fetch what a slot with the given prototype asks for.
    pub async fn slot_requirement(
        &mut self,
        prototype_id: &str,
    ) -> Result<SlotRequirement, DomainError> {
        let row: Option<(RollingStockCategory, String, String, Option<String>)> = sqlx::query_as(
            r#"SELECT p.specification_type, p.series_code, rc.name, p.family_code
               FROM prototypes p
               JOIN railway_companies rc ON rc.id = p.railway_company_id
               WHERE p.id = ?"#,
        )
        .bind(prototype_id)
        .fetch_optional(&mut *self.conn)
        .await
        .map_err(|e| DomainError::infrastructure(e.to_string()))?;

        let (category, series_code, company_name, family_code) =
            row.ok_or_else(|| DomainError::not_found("Prototype", prototype_id))?;
        Ok(SlotRequirement {
            category,
            series_code,
            company_name,
            family_code,
        })
    }

    /// Fetch the vehicles at home, or only one, with what is compared with a slot.
    async fn owned_vehicle_rows(
        &mut self,
        id: Option<&str>,
        lang: Language,
    ) -> Result<Vec<OwnedVehicleRow>, DomainError> {
        let condition = if id.is_some() { "AND v.id = ?" } else { "" };
        let query = format!(
            "SELECT * FROM {OWNED_VEHICLES} v
             WHERE v.language_code = ? {condition} ORDER BY v.id"
        );
        let mut query = sqlx::query_as(sqlx::AssertSqlSafe(query)).bind(lang.to_string());
        if let Some(id) = id {
            query = query.bind(id);
        }
        query
            .fetch_all(&mut *self.conn)
            .await
            .map_err(|e| DomainError::infrastructure(e.to_string()))
    }

    /// Fetch the vehicles of the kind of an element, compared with what it asks for.
    pub async fn list_candidates(
        &mut self,
        element_id: &str,
        lang: Language,
    ) -> Result<Vec<FormationCandidateView>, DomainError> {
        let element = self.get_element_view(element_id, lang).await?;
        let slot = self.slot_requirement(element.prototype.id.as_ref()).await?;
        let formation = self.find_by_element_id(element_id).await?;
        let wanted =
            VehicleProfile::of_place(&element.prototype, &formation.element(element_id)?.details);
        self.owned_vehicle_rows(None, lang)
            .await?
            .into_iter()
            .map(|row| mappers::owned_vehicle_row_to_candidate(row, &wanted, element.match_rule))
            .filter(|candidate| match candidate {
                Ok(candidate) => slot.accepts(&OwnedVehicle {
                    id: candidate.owned_rolling_stock_id.clone(),
                    category: candidate.facts.category,
                    rolling_stock_type: candidate.facts.rolling_stock_type,
                }),
                Err(_) => true,
            })
            .collect()
    }

    /// Save which vehicles are the right ones for an element.
    pub async fn save_match_rule(&mut self, element: &FormationElement) -> Result<(), DomainError> {
        let rows = sqlx::query(
            "UPDATE formation_elements SET match_rule = ?, updated_at = ? WHERE id = ?",
        )
        .bind(element.match_rule)
        .bind(Utc::now().to_rfc3339())
        .bind(&element.id)
        .execute(&mut *self.conn)
        .await
        .map_err(|e| DomainError::infrastructure(e.to_string()))?
        .rows_affected();
        if rows == 0 {
            return Err(DomainError::not_found("FormationElement", &element.id));
        }
        Ok(())
    }

    /// Save what is known of the vehicle of an element.
    pub async fn save_details(&mut self, element: &FormationElement) -> Result<(), DomainError> {
        let details = &element.details;
        let rows = sqlx::query(
            "UPDATE formation_elements
             SET service_level = ?, livery_id = ?, road_number = ?, note = ?, evidence = ?,
                 updated_at = ?
             WHERE id = ?",
        )
        .bind(details.service_level)
        .bind(&details.livery_id)
        .bind(&details.road_number)
        .bind(&details.note)
        .bind(details.evidence)
        .bind(Utc::now().to_rfc3339())
        .bind(&element.id)
        .execute(&mut *self.conn)
        .await
        .map_err(|e| match &e {
            sqlx::Error::Database(error) if error.is_foreign_key_violation() => {
                DomainError::not_found(
                    "Livery",
                    details
                        .livery_id
                        .as_ref()
                        .map(ToString::to_string)
                        .unwrap_or_default(),
                )
            }
            _ => DomainError::infrastructure(e.to_string()),
        })?
        .rows_affected();
        if rows == 0 {
            return Err(DomainError::not_found("FormationElement", &element.id));
        }
        Ok(())
    }

    /// Fetch a vehicle, as long as the user has it at home.
    pub async fn owned_vehicle(&mut self, id: &str) -> Result<OwnedVehicle, DomainError> {
        let query = format!(
            "SELECT category, rolling_stock_type FROM {OWNED_VEHICLES} WHERE id = ? LIMIT 1"
        );
        let (category, rolling_stock_type): (RollingStockCategory, Option<String>) =
            sqlx::query_as(sqlx::AssertSqlSafe(query))
                .bind(id)
                .fetch_optional(&mut *self.conn)
                .await
                .map_err(|e| DomainError::infrastructure(e.to_string()))?
                .ok_or_else(|| DomainError::not_found("OwnedRollingStock", id))?;
        Ok(OwnedVehicle {
            id: id.to_string(),
            category,
            rolling_stock_type: rolling_stock_type
                .map(|value| RollingStockType::parse(category, &value))
                .transpose()
                .map_err(|error| DomainError::infrastructure(format!("{id}: {error}")))?,
        })
    }

    /// Save the model assigned to an element with its snapshot (FR-020), or that it has none.
    pub async fn save_assignment(&mut self, element: &FormationElement) -> Result<(), DomainError> {
        let snapshot = element.snapshot.as_ref();
        let rows = sqlx::query(
            r#"UPDATE formation_elements
               SET owned_rolling_stock_id = ?,
                   snapshot_series_code = ?,
                   snapshot_company_name = ?,
                   updated_at = ?
               WHERE id = ?"#,
        )
        .bind(&element.owned_rolling_stock_id)
        .bind(snapshot.map(|s| &s.series_code))
        .bind(snapshot.map(|s| &s.company_name))
        .bind(Utc::now().to_rfc3339())
        .bind(&element.id)
        .execute(&mut *self.conn)
        .await
        .map_err(|e| DomainError::infrastructure(e.to_string()))?
        .rows_affected();
        if rows == 0 {
            return Err(DomainError::not_found("FormationElement", &element.id));
        }
        Ok(())
    }

    /// Update the `traction_override` for an element.
    pub async fn set_traction_override(
        &mut self,
        element_id: &str,
        traction_override: i32,
        lang: Language,
    ) -> Result<FormationElementView, DomainError> {
        let now = Utc::now().to_rfc3339();
        let rows = sqlx::query(
            "UPDATE formation_elements SET traction_override = ?, updated_at = ? WHERE id = ?",
        )
        .bind(traction_override)
        .bind(&now)
        .bind(element_id)
        .execute(&mut *self.conn)
        .await
        .map_err(|e| DomainError::infrastructure(e.to_string()))?
        .rows_affected();

        if rows == 0 {
            return Err(DomainError::NotFound {
                id: crate::core::domain::ErrorId::generate(),
                resource: "FormationElement".into(),
                identifier: element_id.into(),
            });
        }
        self.get_element_view(element_id, lang).await
    }

    /// Reads a prototype, or takes it from the ones read before.
    async fn prototype_view(
        &mut self,
        id: &str,
        lang: Language,
        known: &mut HashMap<String, PrototypeView>,
    ) -> Result<PrototypeView, DomainError> {
        if let Some(prototype) = known.get(id) {
            return Ok(prototype.clone());
        }
        let prototype_id = PrototypeId::from_string_unchecked(id.to_string());
        let prototype = SqlitePrototypeRepository::new(self.conn)
            .find_view_by_id(&prototype_id, lang)
            .await?
            .ok_or_else(|| DomainError::not_found("Prototype", id))?;
        known.insert(id.to_string(), prototype.clone());
        Ok(prototype)
    }

    /// Return the places without a model at home, in the order of the formations.
    pub async fn list_missing_places(
        &mut self,
        lang: Language,
    ) -> Result<Vec<MissingPlace>, DomainError> {
        let query = format!(
            "SELECT tf.id, tf.name, fe.prototype_id, fe.match_rule
             FROM formation_elements fe
             JOIN train_formations tf ON tf.id = fe.formation_id
             LEFT JOIN {OWNED_VEHICLES} v
                 ON v.id = fe.owned_rolling_stock_id AND v.language_code = 'en'
             WHERE v.id IS NULL
             ORDER BY tf.name COLLATE NOCASE, tf.id, fe.position_order"
        );
        let rows: Vec<(String, String, String, MatchRule)> =
            sqlx::query_as(sqlx::AssertSqlSafe(query))
                .fetch_all(&mut *self.conn)
                .await
                .map_err(|e| DomainError::infrastructure(e.to_string()))?;

        let mut prototypes = HashMap::new();
        let mut places = Vec::with_capacity(rows.len());
        for (formation_id, formation_name, prototype_id, match_rule) in rows {
            places.push(MissingPlace {
                formation_id,
                formation_name,
                prototype: self
                    .prototype_view(&prototype_id, lang, &mut prototypes)
                    .await?,
                match_rule,
            });
        }
        Ok(places)
    }

    /// Adds the prototypes to the elements, and compares their vehicles with them.
    async fn element_views(
        &mut self,
        rows: Vec<FormationElementDetailRow>,
        lang: Language,
    ) -> Result<Vec<FormationElementView>, DomainError> {
        // The rows are all of the same formation
        let mut loads = match rows.first() {
            Some(row) => self.loads_of_formation(&row.formation_id).await?,
            None => HashMap::new(),
        };
        let mut prototypes: HashMap<String, PrototypeView> = HashMap::new();
        let mut views = Vec::with_capacity(rows.len());
        for row in rows {
            let prototype = self
                .prototype_view(&row.prototype_id, lang, &mut prototypes)
                .await?;
            let mut vehicle = None;
            if row.assigned_collection_item_id.is_some()
                && let Some(found) = self
                    .owned_vehicle_rows(row.owned_rolling_stock_id.as_deref(), lang)
                    .await?
                    .pop()
            {
                vehicle = Some(mappers::owned_vehicle_row_to_candidate(
                    found,
                    &VehicleProfile::of_place(&prototype, &row.details),
                    row.match_rule,
                )?);
            }
            let loads = loads.remove(&row.id).unwrap_or_default();
            views.push(mappers::element_detail_row_to_view(
                row, prototype, vehicle, loads,
            ));
        }
        Ok(views)
    }

    /// Fetch a single element view (used as return value for write operations).
    pub async fn get_element_view(
        &mut self,
        element_id: &str,
        lang: Language,
    ) -> Result<FormationElementView, DomainError> {
        let query = element_detail_query("fe.id = ?2");
        let row: Option<FormationElementDetailRow> = sqlx::query_as(sqlx::AssertSqlSafe(query))
            .bind(lang.to_string())
            .bind(element_id)
            .fetch_optional(&mut *self.conn)
            .await
            .map_err(|e| DomainError::infrastructure(e.to_string()))?;

        let row = row.ok_or_else(|| DomainError::NotFound {
            id: crate::core::domain::ErrorId::generate(),
            resource: "FormationElement".into(),
            identifier: element_id.into(),
        })?;

        self.element_views(vec![row], lang)
            .await?
            .pop()
            .ok_or_else(|| DomainError::not_found("FormationElement", element_id.to_string()))
    }

    // ── Category queries ──────────────────────────────────────────────────────

    /// Return all formation categories.
    pub async fn list_categories(&mut self) -> Result<Vec<FormationCategoryView>, DomainError> {
        let rows: Vec<FormationCategoryRow> = sqlx::query_as(
            "SELECT id, name, is_custom FROM formation_categories ORDER BY name ASC",
        )
        .fetch_all(&mut *self.conn)
        .await
        .map_err(|e| DomainError::infrastructure(e.to_string()))?;

        Ok(rows
            .into_iter()
            .map(mappers::category_row_to_view)
            .collect())
    }

    /// Create a custom formation category.
    pub async fn create_category(
        &mut self,
        id: &str,
        name: &str,
    ) -> Result<FormationCategoryView, DomainError> {
        let now = Utc::now().to_rfc3339();
        sqlx::query(
            "INSERT INTO formation_categories (id, name, is_custom, created_at) VALUES (?, ?, 1, ?)",
        )
        .bind(id)
        .bind(name)
        .bind(&now)
        .execute(&mut *self.conn)
        .await
        .map_err(|e| map_unique_violation(e, format!("Category '{name}' already exists")))?;

        Ok(FormationCategoryView {
            id: id.to_string(),
            name: name.to_string(),
            is_custom: true,
        })
    }

    // ── Private helpers ───────────────────────────────────────────────────────

    /// The ID of a category whose name is the same, apart from the case of the letters.
    pub async fn find_other_category(
        &mut self,
        name: &str,
        except: &str,
    ) -> Result<Option<String>, DomainError> {
        Ok(self
            .list_categories()
            .await?
            .into_iter()
            .find(|other| other.id != except && is_same_name(&other.name, name))
            .map(|other| other.id))
    }

    async fn get_category_view(
        &mut self,
        category_id: Option<&str>,
    ) -> Result<Option<FormationCategoryView>, DomainError> {
        let Some(id) = category_id else {
            return Ok(None);
        };
        let row: Option<FormationCategoryRow> =
            sqlx::query_as("SELECT id, name, is_custom FROM formation_categories WHERE id = ?")
                .bind(id)
                .fetch_optional(&mut *self.conn)
                .await
                .map_err(|e| DomainError::infrastructure(e.to_string()))?;

        Ok(row.map(mappers::category_row_to_view))
    }

    /// Check whether a formation has at least one effective traction slot.
    async fn compute_has_traction(&mut self, formation_id: &str) -> Result<bool, DomainError> {
        // A slot is a traction slot when:
        //   (is_motorized=1 AND default_is_dummy=0 AND traction_override != -1)
        //   OR traction_override = 1
        let count: i64 = sqlx::query_scalar(
            r#"SELECT COUNT(*)
               FROM formation_elements fe
               LEFT JOIN prototypes p ON p.id = fe.prototype_id
               WHERE fe.formation_id = ?
                 AND (
                   (p.is_motorized = 1 AND p.default_is_dummy = 0 AND fe.traction_override != -1)
                   OR fe.traction_override = 1
                 )"#,
        )
        .bind(formation_id)
        .fetch_one(&mut *self.conn)
        .await
        .map_err(|e| DomainError::infrastructure(e.to_string()))?;

        Ok(count > 0)
    }
}

// ---------------------------------------------------------------------------
// TrainFormationsRepository trait implementation
// ---------------------------------------------------------------------------

use crate::train_formations::domain::repository::{
    TrainFormationsRepository, TrainFormationsUowExt,
};
use async_trait::async_trait;

#[async_trait]
impl TrainFormationsRepository for SqlxTrainFormationRepository<'_> {
    async fn find_formation_by_id(&mut self, id: &str) -> Result<TrainFormation, DomainError> {
        self.find_by_id_raw(id).await
    }

    async fn find_formation_by_element_id(
        &mut self,
        element_id: &str,
    ) -> Result<TrainFormation, DomainError> {
        self.find_by_element_id(element_id).await
    }

    async fn find_slot_requirement(
        &mut self,
        prototype_id: &str,
    ) -> Result<SlotRequirement, DomainError> {
        self.slot_requirement(prototype_id).await
    }

    async fn find_owned_vehicle(&mut self, id: &str) -> Result<OwnedVehicle, DomainError> {
        self.owned_vehicle(id).await
    }

    async fn find_formations_with_vehicle(
        &mut self,
        vehicle_id: &str,
    ) -> Result<Vec<TrainFormation>, DomainError> {
        self.find_with_vehicle(vehicle_id).await
    }

    async fn find_formation_with_name(
        &mut self,
        name: &str,
        except: &str,
    ) -> Result<Option<String>, DomainError> {
        self.find_with_name(name, except).await
    }

    async fn get_formation_usages(&mut self) -> Result<Vec<FormationUsageView>, DomainError> {
        self.list_usages().await
    }

    async fn save_formation(&mut self, formation: &TrainFormation) -> Result<(), DomainError> {
        self.save(formation).await
    }

    async fn delete_formation(&mut self, id: &str) -> Result<(), DomainError> {
        self.delete(id).await
    }

    async fn get_formation_view(&mut self, id: &str) -> Result<TrainFormationView, DomainError> {
        self.get_view(id).await
    }

    async fn get_formation_detail(
        &mut self,
        id: &str,
        lang: Language,
    ) -> Result<TrainFormationDetail, DomainError> {
        self.get_detail(id, lang).await
    }

    async fn get_all_formation_summaries(
        &mut self,
    ) -> Result<Vec<TrainFormationSummary>, DomainError> {
        self.list_summaries().await
    }

    async fn add_formation_element(
        &mut self,
        formation_id: &str,
        element: FormationElement,
    ) -> Result<(), DomainError> {
        self.add_element(formation_id, &element).await
    }

    async fn remove_formation_element(&mut self, element_id: &str) -> Result<(), DomainError> {
        self.remove_element_and_shift(element_id).await
    }

    async fn reorder_formation_elements(
        &mut self,
        formation_id: &str,
        element_ids: Vec<String>,
    ) -> Result<(), DomainError> {
        self.bulk_reorder(formation_id, &element_ids).await
    }

    async fn get_formation_element_view(
        &mut self,
        element_id: &str,
        lang: Language,
    ) -> Result<FormationElementView, DomainError> {
        self.get_element_view(element_id, lang).await
    }

    async fn save_element_match_rule(
        &mut self,
        element: &FormationElement,
    ) -> Result<(), DomainError> {
        self.save_match_rule(element).await
    }

    async fn save_element_details(
        &mut self,
        element: &FormationElement,
    ) -> Result<(), DomainError> {
        self.save_details(element).await
    }

    async fn save_element_loads(&mut self, element: &FormationElement) -> Result<(), DomainError> {
        self.save_loads(element).await
    }

    async fn get_element_candidates(
        &mut self,
        element_id: &str,
        lang: Language,
    ) -> Result<Vec<FormationCandidateView>, DomainError> {
        self.list_candidates(element_id, lang).await
    }

    async fn save_element_assignment(
        &mut self,
        element: &FormationElement,
    ) -> Result<(), DomainError> {
        self.save_assignment(element).await
    }

    async fn set_element_traction_override(
        &mut self,
        element_id: &str,
        traction_override: i32,
        lang: Language,
    ) -> Result<FormationElementView, DomainError> {
        self.set_traction_override(element_id, traction_override, lang)
            .await
    }

    async fn get_all_categories(&mut self) -> Result<Vec<FormationCategoryView>, DomainError> {
        self.list_categories().await
    }

    async fn create_formation_category(
        &mut self,
        id: &str,
        name: &str,
    ) -> Result<FormationCategoryView, DomainError> {
        self.create_category(id, name).await
    }

    async fn find_category(&mut self, id: &str) -> Result<FormationCategoryView, DomainError> {
        self.get_category_view(Some(id))
            .await?
            .ok_or_else(|| DomainError::NotFound {
                id: crate::core::domain::ErrorId::generate(),
                resource: "FormationCategory".into(),
                identifier: id.into(),
            })
    }

    async fn find_category_with_name(
        &mut self,
        name: &str,
        except: &str,
    ) -> Result<Option<String>, DomainError> {
        self.find_other_category(name, except).await
    }

    async fn is_category_in_use(&mut self, id: &str) -> Result<bool, DomainError> {
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM train_formations WHERE category_id = ?)")
            .bind(id)
            .fetch_one(&mut *self.conn)
            .await
            .map_err(|e| DomainError::infrastructure(e.to_string()))
    }

    async fn rename_formation_category(&mut self, id: &str, name: &str) -> Result<(), DomainError> {
        sqlx::query("UPDATE formation_categories SET name = ? WHERE id = ?")
            .bind(name)
            .bind(id)
            .execute(&mut *self.conn)
            .await
            .map_err(|e| map_unique_violation(e, format!("Category '{name}' already exists")))?;
        Ok(())
    }

    async fn get_missing_places(
        &mut self,
        lang: Language,
    ) -> Result<Vec<MissingPlace>, DomainError> {
        self.list_missing_places(lang).await
    }

    async fn add_formation_source(
        &mut self,
        formation_id: &str,
        source: &FormationSource,
    ) -> Result<(), DomainError> {
        sqlx::query(
            "INSERT INTO formation_sources (id, formation_id, position, title, link, note)
             VALUES (?1, ?2, (SELECT COALESCE(MAX(position) + 1, 0) FROM formation_sources
                              WHERE formation_id = ?2), ?3, ?4, ?5)",
        )
        .bind(&source.id)
        .bind(formation_id)
        .bind(&source.content.title)
        .bind(&source.content.link)
        .bind(&source.content.note)
        .execute(&mut *self.conn)
        .await
        .map_err(|e| DomainError::infrastructure(e.to_string()))?;
        Ok(())
    }

    async fn get_formation_sources(
        &mut self,
        formation_id: &str,
    ) -> Result<Vec<FormationSource>, DomainError> {
        self.list_sources(formation_id).await
    }

    async fn find_formation_source(&mut self, id: &str) -> Result<FormationSource, DomainError> {
        sqlx::query_as("SELECT id, title, link, note FROM formation_sources WHERE id = ?")
            .bind(id)
            .fetch_optional(&mut *self.conn)
            .await
            .map_err(|e| DomainError::infrastructure(e.to_string()))?
            .ok_or_else(|| DomainError::not_found("FormationSource", id))
    }

    async fn update_formation_source(
        &mut self,
        source: &FormationSource,
    ) -> Result<(), DomainError> {
        sqlx::query("UPDATE formation_sources SET title = ?, link = ?, note = ? WHERE id = ?")
            .bind(&source.content.title)
            .bind(&source.content.link)
            .bind(&source.content.note)
            .bind(&source.id)
            .execute(&mut *self.conn)
            .await
            .map_err(|e| DomainError::infrastructure(e.to_string()))?;
        Ok(())
    }

    async fn delete_formation_source(&mut self, id: &str) -> Result<(), DomainError> {
        sqlx::query("DELETE FROM formation_sources WHERE id = ?")
            .bind(id)
            .execute(&mut *self.conn)
            .await
            .map_err(|e| DomainError::infrastructure(e.to_string()))?;
        Ok(())
    }

    async fn delete_formation_category(&mut self, id: &str) -> Result<(), DomainError> {
        sqlx::query("DELETE FROM formation_categories WHERE id = ?")
            .bind(id)
            .execute(&mut *self.conn)
            .await
            .map_err(|e| DomainError::infrastructure(e.to_string()))?;
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// TrainFormationsUowExt for SqliteUnitOfWork
// ---------------------------------------------------------------------------

use crate::core::infrastructure::unit_of_work::SqliteUnitOfWork;

impl TrainFormationsUowExt for SqliteUnitOfWork {
    fn train_formations_repo(&mut self) -> Box<dyn TrainFormationsRepository + '_> {
        Box::new(SqlxTrainFormationRepository::new(&mut self.tx))
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// T080 Integration tests — train_formation_repo & prototype_repo
// ─────────────────────────────────────────────────────────────────────────────
#[cfg(test)]
mod tests {
    use super::{SqlxTrainFormationRepository, TrainFormationsRepository, TrainFormationsUowExt};
    use crate::core::domain::Language;
    use crate::core::domain::domain_error::{DomainError, RefusalReason};
    use crate::core::domain::identifiers::Identifier;
    use crate::core::infrastructure::unit_of_work::SqliteUnitOfWork;
    use crate::prototypes::domain::classification::ServiceLevel;
    use crate::prototypes::domain::livery::{LiveryId, LiveryRepository};
    use crate::prototypes::infrastructure::livery::SqliteLiveryRepository;
    use crate::train_formations::application::add_formation_element::{
        AddFormationElementUseCase, NewPlaces,
    };
    use crate::train_formations::application::assign_rolling_stock_to_element::AssignRollingStockToElementUseCase;
    use crate::train_formations::application::move_rolling_stock_to_element::MoveRollingStockToElementUseCase;
    use crate::train_formations::application::set_match_rule::SetMatchRuleUseCase;
    use crate::train_formations::application::set_place_details::SetPlaceDetailsUseCase;
    use crate::train_formations::application::set_wagon_loads::SetWagonLoadsUseCase;
    use crate::train_formations::domain::PlaceDetailsView;
    use crate::train_formations::domain::formation::formation_element::FormationElement;
    use crate::train_formations::domain::formation::matching::{
        MatchAspect, MatchOutcome, MatchRule,
    };
    use crate::train_formations::domain::formation::place_details::{Evidence, PlaceDetails};
    use crate::train_formations::domain::formation::train_formation::TrainFormation;
    use crate::train_formations::domain::formation::wagon_load::WagonLoad;
    use crate::train_formations::domain::formation::wagon_load::{ContainerSize, LoadsTooLong};
    use crate::train_formations::domain::{AssignedModelView, FormationElementView};
    use chrono::Utc;
    use pretty_assertions::assert_eq;
    use sqlx::{SqliteConnection, SqlitePool};

    // ── Test helpers ──────────────────────────────────────────────────────────

    /// Lets a use case run on the connection of a repository.
    struct ConnectionUow<'c>(&'c mut SqliteConnection);

    impl TrainFormationsUowExt for ConnectionUow<'_> {
        fn train_formations_repo(&mut self) -> Box<dyn TrainFormationsRepository + '_> {
            Box::new(SqlxTrainFormationRepository::new(&mut *self.0))
        }
    }

    /// The article of `insert_owned_stock_for_prototype`.
    fn test_model() -> AssignedModelView {
        AssignedModelView {
            manufacturer: "Test Manufacturer".into(),
            product_code: "RM-001".into(),
        }
    }

    async fn assign(
        repo: &mut SqlxTrainFormationRepository<'_>,
        element_id: &str,
        owned_id: Option<&str>,
    ) -> Result<FormationElementView, DomainError> {
        AssignRollingStockToElementUseCase::execute(
            &mut ConnectionUow(&mut *repo.conn),
            element_id.into(),
            owned_id.map(Into::into),
            Language::English,
        )
        .await
    }

    async fn move_vehicle(
        repo: &mut SqlxTrainFormationRepository<'_>,
        element_id: &str,
        owned_id: &str,
    ) -> Result<FormationElementView, DomainError> {
        MoveRollingStockToElementUseCase::execute(
            &mut ConnectionUow(&mut *repo.conn),
            element_id.into(),
            owned_id.into(),
            Language::English,
        )
        .await
    }

    /// The vehicles in use, each with the name of a formation that it is in.
    async fn usages(repo: &mut SqlxTrainFormationRepository<'_>) -> Vec<(String, String)> {
        repo.list_usages()
            .await
            .expect("list usages")
            .into_iter()
            .map(|usage| (usage.owned_rolling_stock_id, usage.formation_name))
            .collect()
    }

    /// Saves a formation with one empty slot; the ID of the slot is `el-<id>`.
    async fn save_other_formation(
        repo: &mut SqlxTrainFormationRepository<'_>,
        id: &str,
        name: &str,
        prototype_id: &str,
    ) {
        let formation = TrainFormation::create(id.into(), name.into()).expect("create");
        repo.save(&formation).await.expect("save");
        let slot = FormationElement {
            id: format!("el-{id}"),
            prototype_id: prototype_id.into(),
            owned_rolling_stock_id: None,
            snapshot: None,
            position_order: 0,
            traction_override: 0,
            match_rule: MatchRule::default(),
            details: PlaceDetails::default(),
            loads: Vec::new(),
        };
        repo.add_element(id, &slot).await.expect("add slot");
    }

    async fn add_with_vehicle(
        repo: &mut SqlxTrainFormationRepository<'_>,
        prototype_id: &str,
        owned_id: &str,
    ) -> Result<FormationElementView, DomainError> {
        AddFormationElementUseCase::execute(
            &mut ConnectionUow(&mut *repo.conn),
            "tf".into(),
            NewPlaces {
                prototype_id: prototype_id.into(),
                owned_rolling_stock_id: Some(owned_id.into()),
                match_rule: MatchRule::default(),
                count: 1,
                position: None,
            },
            Language::English,
        )
        .await
        .map(|mut added| added.remove(0))
    }

    /// Insert the three railway companies referenced by the default prototype seeds.
    async fn insert_test_companies(pool: &SqlitePool) {
        for (id, name, reg, code) in [
            ("trn:railway-company:fs", "FS", "Ferrovie dello Stato", "IT"),
            (
                "trn:railway-company:sbb-cff-ffs",
                "SBB",
                "SBB CFF FFS",
                "CH",
            ),
            ("trn:railway-company:db", "DB", "Deutsche Bahn", "DE"),
        ] {
            sqlx::query(
                "INSERT OR IGNORE INTO railway_companies
                 (id, name, registered_company_name, country_code, status, operating_since)
                 VALUES (?, ?, ?, ?, 'ACTIVE', '1900-01-01')",
            )
            .bind(id)
            .bind(name)
            .bind(reg)
            .bind(code)
            .execute(pool)
            .await
            .unwrap_or_else(|e| panic!("insert {name} railway company: {e}"));
        }
    }

    /// Insert a motorised (non-dummy) locomotive prototype.
    async fn insert_locomotive(pool: &SqlitePool, id: &str, company_id: &str, series: &str) {
        let now = Utc::now().to_rfc3339();
        sqlx::query(
            "INSERT INTO prototypes
             (id, railway_company_id, series_code, specification_type,
              locomotive_type, is_motorized, default_is_dummy, is_custom,
              created_at, updated_at, version)
             VALUES (?, ?, ?, 'LOCOMOTIVE', 'ELECTRIC_LOCOMOTIVE', 1, 0, 0, ?, ?, 0)",
        )
        .bind(id)
        .bind(company_id)
        .bind(series)
        .bind(&now)
        .bind(&now)
        .execute(pool)
        .await
        .unwrap_or_else(|e| panic!("insert locomotive {id}: {e}"));
    }

    async fn insert_prototype(pool: &SqlitePool, id: &str, specification_type: &str) {
        sqlx::query(
            "INSERT INTO prototypes
             (id, railway_company_id, series_code, specification_type, is_motorized,
              default_is_dummy, is_custom, created_at, updated_at, version)
             VALUES (?, 'trn:railway-company:fs', ?, ?, 0, 0, 0, '2026-01-01', '2026-01-01', 0)",
        )
        .bind(id)
        .bind(id)
        .bind(specification_type)
        .execute(pool)
        .await
        .unwrap_or_else(|e| panic!("insert prototype {id}: {e}"));
    }

    /// Saves a formation with a slot for each prototype; their ids are `el-0`, `el-1`...
    async fn save_formation_of(repo: &mut SqlxTrainFormationRepository<'_>, prototypes: &[&str]) {
        let formation = TrainFormation::create("tf".into(), "Formation".into()).expect("create");
        repo.save(&formation).await.expect("save");
        for (position, prototype_id) in prototypes.iter().enumerate() {
            let element = FormationElement {
                id: format!("el-{position}"),
                prototype_id: (*prototype_id).into(),
                owned_rolling_stock_id: None,
                snapshot: None,
                position_order: position as i32,
                traction_override: 0,
                match_rule: MatchRule::default(),
                details: PlaceDetails::default(),
                loads: Vec::new(),
            };
            repo.add_element("tf", &element).await.expect("add element");
        }
    }

    async fn insert_owned_stock_for_prototype(
        pool: &SqlitePool,
        owned_id: &str,
        rolling_stock_id: &str,
        prototype_id: &str,
    ) {
        let now = Utc::now().to_rfc3339();
        sqlx::query(
            "INSERT INTO manufacturers (id, name, status, created_at, updated_at, version)
             VALUES ('mfg-test', 'Test Manufacturer', 'ACTIVE', ?, ?, 0)",
        )
        .bind(&now)
        .bind(&now)
        .execute(pool)
        .await
        .expect("insert manufacturer");

        sqlx::query(
            "INSERT INTO railway_models
             (id, manufacturer_id, product_code, power_method, scale, epoch, category, created_at, updated_at, version)
             VALUES ('rm-test', 'mfg-test', 'RM-001', 'DC', 'H0', 'IV', 'LOCOMOTIVES', ?, ?, 0)",
        )
        .bind(&now)
        .bind(&now)
        .execute(pool)
        .await
        .expect("insert railway model");

        sqlx::query(
            "INSERT INTO collections (id, name, created_at, updated_at, version)
             VALUES ('col-test', 'Test Collection', ?, ?, 0)",
        )
        .bind(&now)
        .bind(&now)
        .execute(pool)
        .await
        .expect("insert collection");

        sqlx::query(
            "INSERT INTO collection_items (id, collection_id, railway_model_id, added_date)
             VALUES ('ci-test', 'col-test', 'rm-test', '2024-01-01')",
        )
        .execute(pool)
        .await
        .expect("insert collection item");

        sqlx::query(
            "INSERT INTO rolling_stocks
             (id, railway_model_id, prototype_id, is_dummy)
             VALUES (?, 'rm-test', ?, 0)",
        )
        .bind(rolling_stock_id)
        .bind(prototype_id)
        .execute(pool)
        .await
        .expect("insert rolling stock");

        sqlx::query(
            "INSERT INTO owned_rolling_stocks (id, collection_item_id, rolling_stock_id)
             VALUES (?, 'ci-test', ?)",
        )
        .bind(owned_id)
        .bind(rolling_stock_id)
        .execute(pool)
        .await
        .expect("insert owned rolling stock");
    }

    // ── train_formation_repo tests ────────────────────────────────────────────

    /// Insert a record and fetch it back; all fields must round-trip correctly.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_roundtrip_a_created_formation(pool: SqlitePool) {
        let mut uow = SqliteUnitOfWork::new(&pool).await.expect("create uow");
        let mut repo = SqlxTrainFormationRepository::new(&mut uow.tx);

        let formation = TrainFormation::create("tf-rt-1".into(), "Gottardo 1974".into())
            .expect("construct formation");
        repo.save(&formation).await.expect("save");

        let fetched = repo.find_by_id_raw("tf-rt-1").await.expect("find");
        assert_eq!(fetched.id, "tf-rt-1");
        assert_eq!(fetched.name, "Gottardo 1974");
        assert!(fetched.elements.is_empty());
    }

    /// Inserting two formations with the same name must return a `BusinessRule` error.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_handle_a_duplicate_formation_name(pool: SqlitePool) {
        let mut uow = SqliteUnitOfWork::new(&pool).await.expect("create uow");
        let mut repo = SqlxTrainFormationRepository::new(&mut uow.tx);

        let f1 = TrainFormation::create("tf-dup-1".into(), "Duplicate Name".into()).expect("first");
        repo.save(&f1).await.expect("save first");

        let f2 =
            TrainFormation::create("tf-dup-2".into(), "Duplicate Name".into()).expect("second");
        let result = repo.save(&f2).await;

        assert!(result.is_err(), "duplicate name must fail");
        assert!(
            matches!(result.unwrap_err(), DomainError::BusinessRule { .. }),
            "expected BusinessRule error"
        );
    }

    /// Updating metadata must persist changed fields and increment `version`.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_update_the_formation_metadata(pool: SqlitePool) {
        let mut uow = SqliteUnitOfWork::new(&pool).await.expect("create uow");
        {
            let mut repo = SqlxTrainFormationRepository::new(&mut uow.tx);

            let mut formation =
                TrainFormation::create("tf-upd-1".into(), "Original Name".into()).expect("create");
            repo.save(&formation).await.expect("save initial");

            formation.rename("Updated Name".into()).expect("rename");
            formation
                .update_metadata(
                    None,
                    Some(1975),
                    Some(1985),
                    Some("IV".into()),
                    Some("Test notes".into()),
                )
                .expect("update metadata");
            repo.save(&formation).await.expect("save update");
        }
        uow.commit().await.expect("commit");

        // Verify updated fields and version increment via pool
        let name: String = sqlx::query_scalar("SELECT name FROM train_formations WHERE id = ?")
            .bind("tf-upd-1")
            .fetch_one(&pool)
            .await
            .expect("name");
        let epoch: Option<String> =
            sqlx::query_scalar("SELECT epoch FROM train_formations WHERE id = ?")
                .bind("tf-upd-1")
                .fetch_one(&pool)
                .await
                .expect("epoch");
        let version: i64 = sqlx::query_scalar("SELECT version FROM train_formations WHERE id = ?")
            .bind("tf-upd-1")
            .fetch_one(&pool)
            .await
            .expect("version");

        assert_eq!(name, "Updated Name");
        assert_eq!(epoch, Some("IV".into()));
        assert_eq!(version, 1, "version must be incremented from 0 to 1");
    }

    /// Saving with a stale optimistic version must return a `Conflict` error.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_a_conflict_on_a_stale_version(pool: SqlitePool) {
        let mut uow = SqliteUnitOfWork::new(&pool).await.expect("create uow");
        let mut repo = SqlxTrainFormationRepository::new(&mut uow.tx);

        let formation = TrainFormation::create("tf-stale-1".into(), "Stale Version".into())
            .expect("construct formation");
        repo.save(&formation).await.expect("save");

        let mut fetched = repo.find_by_id_raw("tf-stale-1").await.expect("find");
        fetched.metadata.version = fetched.metadata.version.saturating_add(5);

        let result = repo.save(&fetched).await;
        assert!(matches!(result, Err(DomainError::Conflict { .. })));
    }

    /// The version used to be read into a `u8`, which locked a formation after 256 saves.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_save_and_extend_a_formation_saved_many_times(pool: SqlitePool) {
        insert_test_companies(&pool).await;
        insert_locomotive(&pool, "loco", "trn:railway-company:fs", "E.626").await;
        let mut uow = SqliteUnitOfWork::new(&pool).await.expect("create uow");
        let mut repo = SqlxTrainFormationRepository::new(&mut uow.tx);
        save_formation_of(&mut repo, &["loco"]).await;

        for stored in [255_u32, 256, 100_000] {
            sqlx::query("UPDATE train_formations SET version = ?")
                .bind(stored)
                .execute(&mut *repo.conn)
                .await
                .expect("set the version");

            let mut formation = repo.find_by_id_raw("tf").await.expect("find");
            assert_eq!(formation.metadata.version, stored);
            formation.rename(format!("Save {stored}")).expect("rename");
            repo.save(&formation).await.expect("save");

            let formation = repo.find_by_id_raw("tf").await.expect("find again");
            assert_eq!(formation.name, format!("Save {stored}"));
            assert_eq!(formation.metadata.version, stored + 1);
        }

        AddFormationElementUseCase::execute(
            &mut uow,
            "tf".into(),
            NewPlaces {
                prototype_id: "loco".into(),
                owned_rolling_stock_id: None,
                match_rule: MatchRule::default(),
                count: 1,
                position: None,
            },
            Language::English,
        )
        .await
        .expect("add a vehicle");
    }

    /// Deleting a formation must cascade-delete all its elements.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_cascade_formation_deletion_to_elements(pool: SqlitePool) {
        insert_test_companies(&pool).await;
        insert_locomotive(&pool, "proto-del-loco", "trn:railway-company:fs", "E.444").await;

        let mut uow = SqliteUnitOfWork::new(&pool).await.expect("create uow");
        {
            let mut repo = SqlxTrainFormationRepository::new(&mut uow.tx);

            let formation = TrainFormation::create("tf-del-1".into(), "Formation To Delete".into())
                .expect("create");
            repo.save(&formation).await.expect("save formation");

            for (eid, pos) in [("el-del-1", 0i32), ("el-del-2", 1i32)] {
                let el = FormationElement {
                    id: eid.to_string(),
                    prototype_id: "proto-del-loco".into(),
                    owned_rolling_stock_id: None,
                    snapshot: None,
                    position_order: pos,
                    traction_override: 0,
                    match_rule: MatchRule::default(),
                    details: PlaceDetails::default(),
                    loads: Vec::new(),
                };
                repo.add_element("tf-del-1", &el)
                    .await
                    .expect("add element");
            }

            repo.delete("tf-del-1").await.expect("delete formation");
        }
        uow.commit().await.expect("commit");

        let count: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM formation_elements WHERE formation_id = ?")
                .bind("tf-del-1")
                .fetch_one(&pool)
                .await
                .expect("count elements");
        assert_eq!(
            count, 0,
            "elements must be cascade-deleted with their formation"
        );
    }

    /// A formation summary must report `has_traction = true` when it has a locomotive element.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_the_traction_flag_when_listing(pool: SqlitePool) {
        insert_test_companies(&pool).await;
        insert_locomotive(&pool, "proto-trac-loco", "trn:railway-company:fs", "E.646").await;

        let mut uow = SqliteUnitOfWork::new(&pool).await.expect("create uow");
        let mut repo = SqlxTrainFormationRepository::new(&mut uow.tx);

        let formation = TrainFormation::create("tf-trac-1".into(), "Traction Formation".into())
            .expect("create");
        repo.save(&formation).await.expect("save");

        let loco = FormationElement {
            id: "el-trac-loco".into(),
            prototype_id: "proto-trac-loco".into(),
            owned_rolling_stock_id: None,
            snapshot: None,
            position_order: 0,
            traction_override: 0,
            match_rule: MatchRule::default(),
            details: PlaceDetails::default(),
            loads: Vec::new(),
        };
        repo.add_element("tf-trac-1", &loco)
            .await
            .expect("add loco");

        let summaries = repo.list_summaries().await.expect("list summaries");
        let summary = summaries
            .iter()
            .find(|s| s.id == "tf-trac-1")
            .expect("formation must appear in summary list");

        assert!(
            summary.has_traction,
            "formation with a locomotive must have has_traction=true"
        );
    }

    /// Removing a middle element must close the gap by shifting later elements left.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_compact_positions_after_removing_an_element(pool: SqlitePool) {
        insert_test_companies(&pool).await;
        insert_locomotive(&pool, "proto-shift-loco", "trn:railway-company:fs", "E.646").await;

        let mut uow = SqliteUnitOfWork::new(&pool).await.expect("create uow");
        {
            let mut repo = SqlxTrainFormationRepository::new(&mut uow.tx);

            let formation =
                TrainFormation::create("tf-shift-1".into(), "Shift Test".into()).expect("create");
            repo.save(&formation).await.expect("save formation");

            for (eid, pos) in [
                ("el-shift-1", 0i32),
                ("el-shift-2", 1i32),
                ("el-shift-3", 2i32),
            ] {
                let element = FormationElement {
                    id: eid.to_string(),
                    prototype_id: "proto-shift-loco".into(),
                    owned_rolling_stock_id: None,
                    snapshot: None,
                    position_order: pos,
                    traction_override: 0,
                    match_rule: MatchRule::default(),
                    details: PlaceDetails::default(),
                    loads: Vec::new(),
                };
                repo.add_element("tf-shift-1", &element)
                    .await
                    .expect("add element");
            }

            repo.remove_element_and_shift("el-shift-2")
                .await
                .expect("remove middle element");
        }
        uow.commit().await.expect("commit");

        let positions: Vec<(String, i32)> = sqlx::query_as(
            "SELECT id, position_order FROM formation_elements WHERE formation_id = ? ORDER BY position_order ASC",
        )
        .bind("tf-shift-1")
        .fetch_all(&pool)
        .await
        .expect("load positions");

        assert_eq!(
            positions,
            vec![("el-shift-1".to_string(), 0), ("el-shift-3".to_string(), 1)]
        );

        let missing: Option<i32> =
            sqlx::query_scalar("SELECT position_order FROM formation_elements WHERE id = ?")
                .bind("el-shift-2")
                .fetch_optional(&pool)
                .await
                .expect("query removed element");
        assert!(missing.is_none());
    }

    /// Removing the first element must shift every remaining element down by one.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_compact_positions_after_removing_the_first_element(pool: SqlitePool) {
        insert_test_companies(&pool).await;
        insert_locomotive(
            &pool,
            "proto-shift-first-loco",
            "trn:railway-company:fs",
            "E.656",
        )
        .await;

        let mut uow = SqliteUnitOfWork::new(&pool).await.expect("create uow");
        {
            let mut repo = SqlxTrainFormationRepository::new(&mut uow.tx);
            let formation = TrainFormation::create("tf-shift-first".into(), "Shift First".into())
                .expect("create");
            repo.save(&formation).await.expect("save formation");

            for (eid, pos) in [
                ("el-first-1", 0i32),
                ("el-first-2", 1i32),
                ("el-first-3", 2i32),
            ] {
                let element = FormationElement {
                    id: eid.to_string(),
                    prototype_id: "proto-shift-first-loco".into(),
                    owned_rolling_stock_id: None,
                    snapshot: None,
                    position_order: pos,
                    traction_override: 0,
                    match_rule: MatchRule::default(),
                    details: PlaceDetails::default(),
                    loads: Vec::new(),
                };
                repo.add_element("tf-shift-first", &element)
                    .await
                    .expect("add element");
            }

            repo.remove_element_and_shift("el-first-1")
                .await
                .expect("remove first element");
        }
        uow.commit().await.expect("commit");

        let positions: Vec<(String, i32)> = sqlx::query_as(
            "SELECT id, position_order FROM formation_elements WHERE formation_id = ? ORDER BY position_order ASC",
        )
        .bind("tf-shift-first")
        .fetch_all(&pool)
        .await
        .expect("load positions");

        assert_eq!(
            positions,
            vec![("el-first-2".to_string(), 0), ("el-first-3".to_string(), 1)]
        );
    }

    /// Bulk reorder must reject duplicate element IDs.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_reject_duplicate_ids_on_bulk_reorder(pool: SqlitePool) {
        insert_test_companies(&pool).await;
        insert_locomotive(
            &pool,
            "proto-reorder-dup-loco",
            "trn:railway-company:fs",
            "E.633",
        )
        .await;

        let mut uow = SqliteUnitOfWork::new(&pool).await.expect("create uow");
        let mut repo = SqlxTrainFormationRepository::new(&mut uow.tx);
        let formation = TrainFormation::create("tf-reorder-dup".into(), "Reorder Duplicate".into())
            .expect("create");
        repo.save(&formation).await.expect("save");

        for (eid, pos) in [("el-rd-1", 0i32), ("el-rd-2", 1i32), ("el-rd-3", 2i32)] {
            let element = FormationElement {
                id: eid.to_string(),
                prototype_id: "proto-reorder-dup-loco".into(),
                owned_rolling_stock_id: None,
                snapshot: None,
                position_order: pos,
                traction_override: 0,
                match_rule: MatchRule::default(),
                details: PlaceDetails::default(),
                loads: Vec::new(),
            };
            repo.add_element("tf-reorder-dup", &element)
                .await
                .expect("add element");
        }

        let result = repo
            .bulk_reorder(
                "tf-reorder-dup",
                &["el-rd-1".into(), "el-rd-1".into(), "el-rd-3".into()],
            )
            .await;

        assert!(matches!(result, Err(DomainError::BusinessRule { .. })));
    }

    /// Bulk reorder must reject incomplete element lists.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_reject_missing_ids_on_bulk_reorder(pool: SqlitePool) {
        insert_test_companies(&pool).await;
        insert_locomotive(
            &pool,
            "proto-reorder-miss-loco",
            "trn:railway-company:fs",
            "E.632",
        )
        .await;

        let mut uow = SqliteUnitOfWork::new(&pool).await.expect("create uow");
        let mut repo = SqlxTrainFormationRepository::new(&mut uow.tx);
        let formation = TrainFormation::create("tf-reorder-miss".into(), "Reorder Missing".into())
            .expect("create");
        repo.save(&formation).await.expect("save");

        for (eid, pos) in [("el-rm-1", 0i32), ("el-rm-2", 1i32), ("el-rm-3", 2i32)] {
            let element = FormationElement {
                id: eid.to_string(),
                prototype_id: "proto-reorder-miss-loco".into(),
                owned_rolling_stock_id: None,
                snapshot: None,
                position_order: pos,
                traction_override: 0,
                match_rule: MatchRule::default(),
                details: PlaceDetails::default(),
                loads: Vec::new(),
            };
            repo.add_element("tf-reorder-miss", &element)
                .await
                .expect("add element");
        }

        let result = repo
            .bulk_reorder("tf-reorder-miss", &["el-rm-1".into(), "el-rm-3".into()])
            .await;

        assert!(matches!(result, Err(DomainError::BusinessRule { .. })));
    }

    /// Bulk reorder must reject IDs that do not belong to the target formation.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_reject_foreign_formation_ids_on_bulk_reorder(pool: SqlitePool) {
        insert_test_companies(&pool).await;
        insert_locomotive(
            &pool,
            "proto-reorder-foreign-loco",
            "trn:railway-company:fs",
            "E.631",
        )
        .await;

        let mut uow = SqliteUnitOfWork::new(&pool).await.expect("create uow");
        let mut repo = SqlxTrainFormationRepository::new(&mut uow.tx);
        let f1 = TrainFormation::create("tf-reorder-foreign-1".into(), "Reorder F1".into())
            .expect("create f1");
        let f2 = TrainFormation::create("tf-reorder-foreign-2".into(), "Reorder F2".into())
            .expect("create f2");
        repo.save(&f1).await.expect("save f1");
        repo.save(&f2).await.expect("save f2");

        let f1_el = FormationElement {
            id: "el-rf-1".into(),
            prototype_id: "proto-reorder-foreign-loco".into(),
            owned_rolling_stock_id: None,
            snapshot: None,
            position_order: 0,
            traction_override: 0,
            match_rule: MatchRule::default(),
            details: PlaceDetails::default(),
            loads: Vec::new(),
        };
        let f2_el = FormationElement {
            id: "el-rf-2".into(),
            prototype_id: "proto-reorder-foreign-loco".into(),
            owned_rolling_stock_id: None,
            snapshot: None,
            position_order: 0,
            traction_override: 0,
            match_rule: MatchRule::default(),
            details: PlaceDetails::default(),
            loads: Vec::new(),
        };
        repo.add_element("tf-reorder-foreign-1", &f1_el)
            .await
            .expect("add f1 element");
        repo.add_element("tf-reorder-foreign-2", &f2_el)
            .await
            .expect("add f2 element");

        let result = repo
            .bulk_reorder("tf-reorder-foreign-1", &["el-rf-2".into()])
            .await;
        assert!(matches!(result, Err(DomainError::BusinessRule { .. })));
    }

    /// Assigning stock to a missing element must return `NotFound`.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_not_found_when_assigning_to_a_missing_element(pool: SqlitePool) {
        let mut uow = SqliteUnitOfWork::new(&pool).await.expect("create uow");
        let mut repo = SqlxTrainFormationRepository::new(&mut uow.tx);

        let result = assign(&mut repo, "missing-element", Some("ors-1")).await;
        assert!(matches!(result, Err(DomainError::NotFound { .. })));
    }

    /// Assigning an incompatible owned stock must be rejected.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_reject_an_incompatible_owned_stock(pool: SqlitePool) {
        insert_test_companies(&pool).await;
        insert_prototype(&pool, "proto-assign-a", "PASSENGER_CAR").await;
        insert_locomotive(&pool, "proto-assign-b", "trn:railway-company:fs", "E.428").await;
        insert_owned_stock_for_prototype(
            &pool,
            "ors-incompatible",
            "rs-incompatible",
            "proto-assign-b",
        )
        .await;

        let mut uow = SqliteUnitOfWork::new(&pool).await.expect("create uow");
        let mut repo = SqlxTrainFormationRepository::new(&mut uow.tx);
        let formation =
            TrainFormation::create("tf-assign".into(), "Assign Test".into()).expect("create");
        repo.save(&formation).await.expect("save");
        let element = FormationElement {
            id: "el-assign-1".into(),
            prototype_id: "proto-assign-a".into(),
            owned_rolling_stock_id: None,
            snapshot: None,
            position_order: 0,
            traction_override: 0,
            match_rule: MatchRule::default(),
            details: PlaceDetails::default(),
            loads: Vec::new(),
        };
        repo.add_element("tf-assign", &element)
            .await
            .expect("add element");

        let result = assign(&mut repo, "el-assign-1", Some("ors-incompatible")).await;
        assert!(matches!(result, Err(DomainError::BusinessRule { .. })));
    }

    /// The vehicle may be of another class than the slot asks for: the same kind is enough.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_assign_rolling_stock_of_the_same_kind(pool: SqlitePool) {
        insert_test_companies(&pool).await;
        insert_locomotive(&pool, "loco", "trn:railway-company:fs", "E.626").await;
        insert_locomotive(&pool, "other-loco", "trn:railway-company:fs", "E.636").await;
        insert_prototype(&pool, "railcar", "RAILCAR").await;
        insert_prototype(&pool, "emu", "ELECTRIC_MULTIPLE_UNIT").await;
        insert_owned_stock_for_prototype(&pool, "ors", "rs", "other-loco").await;
        sqlx::query("UPDATE rolling_stocks SET road_number = 'E.636.001'")
            .execute(&pool)
            .await
            .expect("set the road number");

        let mut uow = SqliteUnitOfWork::new(&pool).await.expect("create uow");
        let mut repo = SqlxTrainFormationRepository::new(&mut uow.tx);
        save_formation_of(&mut repo, &["loco", "railcar"]).await;

        let view = assign(&mut repo, "el-0", Some("ors"))
            .await
            .expect("assign a locomotive");
        let vehicle = view.assigned_vehicle.expect("assigned vehicle");
        assert_eq!(vehicle.collection_item_id, "ci-test");
        assert_eq!(vehicle.road_number.as_deref(), Some("E.636.001"));
        assert!(!view.stock_not_found);
        assert_eq!(view.assigned_model, Some(test_model()));

        sqlx::query("UPDATE rolling_stocks SET prototype_id = 'emu'")
            .execute(&mut *repo.conn)
            .await
            .expect("change the prototype");
        assign(&mut repo, "el-0", None).await.expect("unassign");
        assign(&mut repo, "el-1", Some("ors"))
            .await
            .expect("assign a multiple unit as a railcar");
    }

    /// The two commands that assign a vehicle follow the same rules, and note the same.
    /// The drawer, the list and the summary show the same comparison.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_compare_the_vehicles_with_what_the_slot_accepts(pool: SqlitePool) {
        insert_test_companies(&pool).await;
        insert_prototype(&pool, "wanted", "PASSENGER_CAR").await;
        insert_prototype(&pool, "sibling", "PASSENGER_CAR").await;
        insert_prototype(&pool, "loner", "PASSENGER_CAR").await;
        insert_owned_stock_for_prototype(&pool, "ors", "rs", "sibling").await;
        sqlx::raw_sql(
            "UPDATE prototypes SET passenger_car_type = 'OPEN_COACH', service_level = 'SECOND';
             UPDATE prototypes SET family_code = 'Coaches' WHERE id <> 'loner';",
        )
        .execute(&pool)
        .await
        .expect("set the family");

        let mut uow = SqliteUnitOfWork::new(&pool).await.expect("create uow");
        let mut repo = SqlxTrainFormationRepository::new(&mut uow.tx);
        save_formation_of(&mut repo, &["wanted", "loner"]).await;
        let set_rule = async |repo: &mut SqlxTrainFormationRepository<'_>, id: &str| {
            SetMatchRuleUseCase::execute(
                &mut ConnectionUow(&mut *repo.conn),
                id.into(),
                MatchRule::Family,
                Language::English,
            )
            .await
        };

        let view = assign(&mut repo, "el-0", Some("ors"))
            .await
            .expect("assign");
        assert_eq!(view.match_rule, MatchRule::Prototype);
        let vehicle = view.assigned_vehicle.expect("vehicle");
        assert_eq!(vehicle.comparison.outcome, MatchOutcome::Substitute);
        assert_eq!(vehicle.comparison.different, [MatchAspect::Prototype]);
        assert_eq!(vehicle.facts.series_code, "sibling");

        let view = set_rule(&mut repo, "el-0")
            .await
            .expect("accept the family");
        assert_eq!(view.match_rule, MatchRule::Family);
        let vehicle = view.assigned_vehicle.expect("vehicle");
        assert_eq!(vehicle.comparison.outcome, MatchOutcome::Meets);
        let refused = set_rule(&mut repo, "el-1").await;
        assert!(matches!(refused, Err(DomainError::Validation { .. })));

        // A class of its own, which its prototype doesn't have
        sqlx::query("UPDATE rolling_stocks SET service_level_override = 'FIRST'")
            .execute(&mut *repo.conn)
            .await
            .expect("change the class");
        let candidates = repo
            .list_candidates("el-0", Language::English)
            .await
            .expect("candidates");
        assert_eq!(candidates.len(), 1);
        assert_eq!(candidates[0].owned_rolling_stock_id, "ors");
        assert_eq!(
            candidates[0].comparison.different,
            [MatchAspect::ServiceLevel]
        );
        let detail = repo
            .get_detail("tf", Language::English)
            .await
            .expect("detail");
        let vehicle = detail.elements[0].assigned_vehicle.as_ref();
        assert_eq!(
            vehicle.map(|vehicle| &vehicle.comparison),
            Some(&candidates[0].comparison)
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_the_livery_of_the_assigned_vehicle(pool: SqlitePool) {
        insert_test_companies(&pool).await;
        insert_prototype(&pool, "coach", "PASSENGER_CAR").await;
        insert_owned_stock_for_prototype(&pool, "ors", "rs", "coach").await;
        sqlx::raw_sql(
            "INSERT INTO liveries (id, railway_company_id, code)
             VALUES ('trn:livery:green', 'trn:railway-company:fs', 'green');
             INSERT INTO livery_translations (livery_id, language_code, name)
             VALUES ('trn:livery:green', 'en', 'Green');
             UPDATE rolling_stocks SET livery_id = 'trn:livery:green';",
        )
        .execute(&pool)
        .await
        .expect("give the vehicle a livery");

        let mut uow = SqliteUnitOfWork::new(&pool).await.expect("create uow");
        let mut repo = SqlxTrainFormationRepository::new(&mut uow.tx);
        save_formation_of(&mut repo, &["coach"]).await;
        let view = assign(&mut repo, "el-0", Some("ors"))
            .await
            .expect("assign");

        let vehicle = view.assigned_vehicle.expect("vehicle");
        assert_eq!(
            vehicle.livery_id,
            Some(LiveryId::new_from_parts(&["green"]))
        );
        assert_eq!(vehicle.livery.as_deref(), Some("Green"));
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_save_what_the_real_train_had(pool: SqlitePool) {
        insert_test_companies(&pool).await;
        insert_prototype(&pool, "coach", "PASSENGER_CAR").await;
        insert_owned_stock_for_prototype(&pool, "ors", "rs", "coach").await;
        sqlx::raw_sql(
            "INSERT INTO liveries (id, railway_company_id, code)
             VALUES ('trn:livery:grey', 'trn:railway-company:fs', 'grey');
             INSERT INTO livery_translations (livery_id, language_code, name)
             VALUES ('trn:livery:grey', 'it', 'Grigio');
             UPDATE rolling_stocks SET road_number = '61 83', service_level_override = 'FIRST';",
        )
        .execute(&pool)
        .await
        .expect("insert the livery");

        let mut uow = SqliteUnitOfWork::new(&pool).await.expect("create uow");
        let mut repo = SqlxTrainFormationRepository::new(&mut uow.tx);
        save_formation_of(&mut repo, &["coach"]).await;
        let view = assign(&mut repo, "el-0", Some("ors"))
            .await
            .expect("assign");
        assert_eq!(view.details, PlaceDetailsView::default());
        let vehicle = view.assigned_vehicle.expect("vehicle");
        assert_eq!(vehicle.comparison.outcome, MatchOutcome::Meets);

        let details = |livery: &str| PlaceDetails {
            service_level: Some(ServiceLevel::Second),
            livery_id: Some(LiveryId::new_from_parts(&[livery])),
            road_number: Some("61-83".into()),
            note: Some("From a photo".into()),
            evidence: Some(Evidence::Documented),
        };
        let set = async |repo: &mut SqlxTrainFormationRepository<'_>, details: PlaceDetails| {
            SetPlaceDetailsUseCase::execute(
                &mut ConnectionUow(&mut *repo.conn),
                "el-0".into(),
                details,
                Language::English,
            )
            .await
        };
        let missing = set(&mut repo, details("missing")).await;
        assert!(matches!(missing, Err(DomainError::NotFound { .. })));

        let view = set(&mut repo, details("grey")).await.expect("details");
        assert_eq!(
            view.details,
            PlaceDetailsView {
                service_level: Some(ServiceLevel::Second),
                livery_id: Some(LiveryId::new_from_parts(&["grey"])),
                livery: Some("Grigio".into()),
                road_number: Some("61-83".into()),
                note: Some("From a photo".into()),
                evidence: Some(Evidence::Documented),
            }
        );
        let vehicle = view.assigned_vehicle.expect("vehicle");
        assert_eq!(vehicle.comparison.different, [MatchAspect::ServiceLevel]);
        assert_eq!(vehicle.comparison.unknown, [MatchAspect::Livery]);
        let candidates = repo
            .list_candidates("el-0", Language::English)
            .await
            .expect("candidates");
        assert_eq!(candidates[0].comparison, vehicle.comparison);

        // The livery is in use now, though no model has it
        let in_use = SqliteLiveryRepository::new(&mut *repo.conn)
            .find_usage_count(&LiveryId::new_from_parts(&["grey"]))
            .await
            .expect("count");
        assert_eq!(in_use, 1);

        let view = set(&mut repo, PlaceDetails::default())
            .await
            .expect("clear");
        assert_eq!(view.details, PlaceDetailsView::default());
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_keep_the_loads_when_the_vehicle_of_a_place_changes(pool: SqlitePool) {
        insert_test_companies(&pool).await;
        insert_prototype(&pool, "wagon", "FREIGHT_CAR").await;
        insert_prototype(&pool, "coach", "PASSENGER_CAR").await;
        insert_owned_stock_for_prototype(&pool, "ors", "rs", "wagon").await;

        let mut uow = SqliteUnitOfWork::new(&pool).await.expect("create uow");
        let mut repo = SqlxTrainFormationRepository::new(&mut uow.tx);
        save_formation_of(&mut repo, &["wagon", "coach"]).await;
        let load = |size, quantity| WagonLoad {
            size,
            livery: Some("Hapag-Lloyd".into()),
            quantity,
        };
        let set = async |repo: &mut SqlxTrainFormationRepository<'_>, id: &str, loads| {
            SetWagonLoadsUseCase::execute(
                &mut ConnectionUow(&mut *repo.conn),
                id.into(),
                loads,
                Language::English,
            )
            .await
        };
        let loads = vec![
            load(ContainerSize::Feet45, 1),
            load(ContainerSize::Feet20, 2),
        ];
        let coach = set(&mut repo, "el-1", loads.clone()).await;
        assert!(matches!(coach, Err(DomainError::Validation { .. })));

        // Without a wagon, and with one of unknown length, there is nothing to compare
        let view = set(&mut repo, "el-0", loads.clone()).await.expect("loads");
        assert_eq!((&view.loads, view.loads_too_long), (&loads, None));
        let view = assign(&mut repo, "el-0", Some("ors"))
            .await
            .expect("assign");
        assert_eq!((&view.loads, view.loads_too_long), (&loads, None));

        sqlx::query("UPDATE rolling_stocks SET length_millimeters = 228.7")
            .execute(&mut *repo.conn)
            .await
            .expect("set the length");
        let detail = repo
            .get_detail("tf", Language::English)
            .await
            .expect("detail");
        let too_long = Some(LoadsTooLong {
            loads_mm: 296.9,
            wagon_mm: 228.7,
        });
        assert_eq!(
            (&detail.elements[0].loads, detail.elements[0].loads_too_long),
            (&loads, too_long)
        );
        assert_eq!(detail.elements[1].loads, []);

        let view = assign(&mut repo, "el-0", None).await.expect("unassign");
        assert_eq!((&view.loads, view.loads_too_long), (&loads, None));

        let fewer = vec![load(ContainerSize::Feet40, 1)];
        let view = set(&mut repo, "el-0", fewer.clone()).await.expect("fewer");
        assert_eq!(view.loads, fewer);
        repo.remove_element_and_shift("el-0").await.expect("remove");
        let left: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM formation_element_loads")
            .fetch_one(&mut *repo.conn)
            .await
            .expect("count");
        assert_eq!(left, 0);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_apply_the_same_rules_when_adding_a_slot_with_a_vehicle(pool: SqlitePool) {
        insert_test_companies(&pool).await;
        insert_locomotive(&pool, "loco", "trn:railway-company:fs", "E.626").await;
        insert_prototype(&pool, "coach", "PASSENGER_CAR").await;
        insert_owned_stock_for_prototype(&pool, "ors", "rs", "loco").await;
        let mut uow = SqliteUnitOfWork::new(&pool).await.expect("create uow");
        let mut repo = SqlxTrainFormationRepository::new(&mut uow.tx);
        save_formation_of(&mut repo, &["loco"]).await;

        let result = add_with_vehicle(&mut repo, "coach", "ors").await;
        assert!(matches!(
            result,
            Err(DomainError::BusinessRule {
                reason: RefusalReason::IncompatibleVehicle,
                ..
            })
        ));
        for (prototype, vehicle) in [("loco", "unknown"), ("unknown", "ors")] {
            let result = add_with_vehicle(&mut repo, prototype, vehicle).await;
            assert!(matches!(result, Err(DomainError::NotFound { .. })));
        }

        let assigned = assign(&mut repo, "el-0", Some("ors"))
            .await
            .expect("assign");
        let result = add_with_vehicle(&mut repo, "loco", "ors").await;
        assert!(matches!(
            result,
            Err(DomainError::BusinessRule {
                reason: RefusalReason::VehicleInFormation,
                ..
            })
        ));
        let formation = repo.find_by_id_raw("tf").await.expect("find");
        assert_eq!(formation.elements.len(), 1);

        assign(&mut repo, "el-0", None).await.expect("unassign");
        let added = add_with_vehicle(&mut repo, "loco", "ors")
            .await
            .expect("add with the vehicle");
        assert_eq!(added.owned_rolling_stock_id.as_deref(), Some("ors"));
        assert_eq!(added.snapshot_series_code.as_deref(), Some("E.626"));
        assert_eq!(added.snapshot_company_name.as_deref(), Some("FS"));
        assert_eq!(added.snapshot_series_code, assigned.snapshot_series_code);
        assert_eq!(added.snapshot_company_name, assigned.snapshot_company_name);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_assign_a_vehicle_once_in_each_formation(pool: SqlitePool) {
        insert_test_companies(&pool).await;
        insert_locomotive(&pool, "loco", "trn:railway-company:fs", "E.626").await;
        insert_owned_stock_for_prototype(&pool, "ors", "rs", "loco").await;
        let mut uow = SqliteUnitOfWork::new(&pool).await.expect("create uow");
        let mut repo = SqlxTrainFormationRepository::new(&mut uow.tx);
        save_formation_of(&mut repo, &["loco", "loco"]).await;
        save_other_formation(&mut repo, "other", "Other", "loco").await;

        for element_id in ["el-0", "el-0", "el-other"] {
            assign(&mut repo, element_id, Some("ors"))
                .await
                .unwrap_or_else(|error| panic!("assign to {element_id}: {error}"));
        }
        let result = assign(&mut repo, "el-1", Some("ors")).await;
        assert!(matches!(
            result,
            Err(DomainError::BusinessRule {
                reason: RefusalReason::VehicleInFormation,
                ..
            })
        ));

        // Whatever skips the rule is stopped by the database
        let result = sqlx::query(
            "UPDATE formation_elements SET owned_rolling_stock_id = 'ors' WHERE id = 'el-1'",
        )
        .execute(&mut *repo.conn)
        .await;
        assert!(result.is_err());
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_list_the_formations_that_use_a_vehicle(pool: SqlitePool) {
        insert_test_companies(&pool).await;
        insert_locomotive(&pool, "loco", "trn:railway-company:fs", "E.626").await;
        insert_owned_stock_for_prototype(&pool, "ors", "rs", "loco").await;
        // Another copy of the same article
        sqlx::query(
            "INSERT INTO owned_rolling_stocks (id, collection_item_id, rolling_stock_id)
             VALUES ('ors-copy', 'ci-test', 'rs')",
        )
        .execute(&pool)
        .await
        .expect("insert the copy");
        let mut uow = SqliteUnitOfWork::new(&pool).await.expect("create uow");
        let mut repo = SqlxTrainFormationRepository::new(&mut uow.tx);
        save_formation_of(&mut repo, &["loco", "loco"]).await;
        save_other_formation(&mut repo, "a", "a train", "loco").await;
        save_other_formation(&mut repo, "b", "B train", "loco").await;
        assert_eq!(usages(&mut repo).await, []);

        for (element_id, vehicle) in [
            ("el-0", "ors"),
            ("el-1", "ors-copy"),
            ("el-b", "ors"),
            ("el-a", "ors"),
        ] {
            assign(&mut repo, element_id, Some(vehicle))
                .await
                .expect("assign");
        }
        let used = |vehicle: &str, formation: &str| (vehicle.to_string(), formation.to_string());
        assert_eq!(
            usages(&mut repo).await,
            [
                used("ors", "a train"),
                used("ors", "B train"),
                used("ors", "Formation"),
                used("ors-copy", "Formation"),
            ]
        );

        // A sold vehicle keeps its slots, so it is still in use
        sqlx::query("UPDATE collection_items SET removed_date = '2026-01-01'")
            .execute(&mut *repo.conn)
            .await
            .expect("sell");
        assert_eq!(usages(&mut repo).await.len(), 4);

        repo.remove_element_and_shift("el-0")
            .await
            .expect("remove the slot");
        repo.delete("b").await.expect("delete the formation");
        assert_eq!(
            usages(&mut repo).await,
            [used("ors", "a train"), used("ors-copy", "Formation")]
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_move_a_vehicle_from_every_other_formation(pool: SqlitePool) {
        insert_test_companies(&pool).await;
        insert_locomotive(&pool, "loco", "trn:railway-company:fs", "E.626").await;
        insert_owned_stock_for_prototype(&pool, "ors", "rs", "loco").await;
        let mut uow = SqliteUnitOfWork::new(&pool).await.expect("create uow");
        let mut repo = SqlxTrainFormationRepository::new(&mut uow.tx);
        save_formation_of(&mut repo, &["loco", "loco"]).await;
        save_other_formation(&mut repo, "a", "A", "loco").await;
        save_other_formation(&mut repo, "b", "B", "loco").await;
        for element_id in ["el-a", "el-b"] {
            assign(&mut repo, element_id, Some("ors"))
                .await
                .expect("assign");
        }

        let moved = move_vehicle(&mut repo, "el-1", "ors").await.expect("move");

        assert_eq!(moved.id, "el-1");
        assert_eq!(moved.owned_rolling_stock_id.as_deref(), Some("ors"));
        assert_eq!(
            usages(&mut repo).await,
            [("ors".to_string(), "Formation".to_string())]
        );
        // The slots stay, empty
        let freed = repo.find_by_id_raw("a").await.expect("find");
        assert_eq!(freed.elements.len(), 1);
        assert!(freed.elements[0].snapshot.is_none());

        let result = move_vehicle(&mut repo, "el-0", "ors").await;
        assert!(matches!(
            result,
            Err(DomainError::BusinessRule {
                reason: RefusalReason::VehicleInFormation,
                ..
            })
        ));
    }

    /// A vehicle that was sold is no longer there to assign, nor to count as owned.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_miss_a_sold_vehicle_from_the_formation(pool: SqlitePool) {
        insert_test_companies(&pool).await;
        insert_locomotive(&pool, "loco", "trn:railway-company:fs", "E.626").await;
        insert_owned_stock_for_prototype(&pool, "ors", "rs", "loco").await;

        let mut uow = SqliteUnitOfWork::new(&pool).await.expect("create uow");
        let mut repo = SqlxTrainFormationRepository::new(&mut uow.tx);
        save_formation_of(&mut repo, &["loco", "loco"]).await;
        assign(&mut repo, "el-0", Some("ors"))
            .await
            .expect("assign");
        let summary = repo.list_summaries().await.expect("list").remove(0);
        assert_eq!((summary.owned_count, summary.planned_count), (1, 1));

        sqlx::query("UPDATE collection_items SET removed_date = '2026-01-01'")
            .execute(&mut *repo.conn)
            .await
            .expect("sell");

        let summary = repo.list_summaries().await.expect("list").remove(0);
        assert_eq!((summary.owned_count, summary.planned_count), (0, 2));
        let detail = repo
            .get_detail("tf", Language::English)
            .await
            .expect("detail");
        assert!(detail.elements[0].stock_not_found);
        assert!(detail.elements[0].assigned_vehicle.is_none());
        assert_eq!(detail.elements[0].assigned_model, Some(test_model()));
        assert_eq!(detail.elements[1].assigned_model, None);
        assert!(!detail.elements[1].stock_not_found);
        let result = assign(&mut repo, "el-1", Some("ors")).await;
        assert!(matches!(result, Err(DomainError::NotFound { .. })));
    }

    /// The database used to refuse the value that excludes a vehicle from traction.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_exclude_a_locomotive_from_traction(pool: SqlitePool) {
        insert_test_companies(&pool).await;
        insert_locomotive(&pool, "loco", "trn:railway-company:fs", "E.626").await;
        let mut uow = SqliteUnitOfWork::new(&pool).await.expect("create uow");
        let mut repo = SqlxTrainFormationRepository::new(&mut uow.tx);
        save_formation_of(&mut repo, &["loco"]).await;

        let view = repo
            .set_traction_override("el-0", -1, Language::English)
            .await
            .expect("exclude from traction");

        assert!(!view.is_traction_slot);
        assert!(
            !repo
                .get_detail("tf", Language::English)
                .await
                .expect("detail")
                .has_traction
        );
    }

    /// Positions are unique, so closing the gap must work in any storage order.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_remove_an_element_after_reordering(pool: SqlitePool) {
        insert_test_companies(&pool).await;
        insert_locomotive(&pool, "loco", "trn:railway-company:fs", "E.626").await;
        let mut uow = SqliteUnitOfWork::new(&pool).await.expect("create uow");
        let mut repo = SqlxTrainFormationRepository::new(&mut uow.tx);
        save_formation_of(&mut repo, &["loco"; 5]).await;
        let reversed: Vec<String> = (0..5).rev().map(|n| format!("el-{n}")).collect();
        repo.bulk_reorder("tf", &reversed).await.expect("reorder");

        repo.remove_element_and_shift("el-4").await.expect("remove");

        let detail = repo
            .get_detail("tf", Language::English)
            .await
            .expect("detail");
        let order: Vec<_> = detail
            .elements
            .iter()
            .map(|e| (e.id.as_str(), e.position_order))
            .collect();
        assert_eq!(order, [("el-3", 0), ("el-2", 1), ("el-1", 2), ("el-0", 3)]);
    }

    /// Assigning a non-existing owned stock must return `NotFound`.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_not_found_when_assigning_a_missing_owned_stock(pool: SqlitePool) {
        insert_test_companies(&pool).await;
        insert_locomotive(
            &pool,
            "proto-assign-missing-stock",
            "trn:railway-company:fs",
            "E.625",
        )
        .await;

        let mut uow = SqliteUnitOfWork::new(&pool).await.expect("create uow");
        let mut repo = SqlxTrainFormationRepository::new(&mut uow.tx);
        let formation = TrainFormation::create("tf-assign-missing".into(), "Assign Missing".into())
            .expect("create");
        repo.save(&formation).await.expect("save");
        let element = FormationElement {
            id: "el-assign-missing".into(),
            prototype_id: "proto-assign-missing-stock".into(),
            owned_rolling_stock_id: None,
            snapshot: None,
            position_order: 0,
            traction_override: 0,
            match_rule: MatchRule::default(),
            details: PlaceDetails::default(),
            loads: Vec::new(),
        };
        repo.add_element("tf-assign-missing", &element)
            .await
            .expect("add element");

        let result = assign(&mut repo, "el-assign-missing", Some("ors-not-found")).await;
        assert!(matches!(result, Err(DomainError::NotFound { .. })));
    }

    /// Removing a missing element must return a `NotFound` error.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_not_found_when_removing_a_missing_element(pool: SqlitePool) {
        let mut uow = SqliteUnitOfWork::new(&pool).await.expect("create uow");
        let mut repo = SqlxTrainFormationRepository::new(&mut uow.tx);

        let result = repo.remove_element_and_shift("el-missing").await;

        assert!(result.is_err(), "missing element must fail");
        assert!(
            matches!(result.unwrap_err(), DomainError::NotFound { .. }),
            "expected NotFound error"
        );
    }

    // ── prototype_repo tests ──────────────────────────────────────────────────

    /// Attempting to delete a prototype referenced by a formation element must fail
    /// with a FOREIGN KEY constraint error (`ON DELETE RESTRICT`).
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_restrict_deleting_a_prototype_in_use(pool: SqlitePool) {
        insert_test_companies(&pool).await;
        insert_locomotive(
            &pool,
            "proto-restricted",
            "trn:railway-company:fs",
            "E.444 Restricted",
        )
        .await;

        let mut uow = SqliteUnitOfWork::new(&pool).await.expect("create uow");
        {
            let mut repo = SqlxTrainFormationRepository::new(&mut uow.tx);

            let formation =
                TrainFormation::create("tf-restrict-1".into(), "Formation With Prototype".into())
                    .expect("create");
            repo.save(&formation).await.expect("save");

            let element = FormationElement {
                id: "el-restrict-1".into(),
                prototype_id: "proto-restricted".into(),
                owned_rolling_stock_id: None,
                snapshot: None,
                position_order: 0,
                traction_override: 0,
                match_rule: MatchRule::default(),
                details: PlaceDetails::default(),
                loads: Vec::new(),
            };
            repo.add_element("tf-restrict-1", &element)
                .await
                .expect("add element");
        }
        uow.commit().await.expect("commit");

        // Direct SQL delete must fail — FK ON DELETE RESTRICT blocks it
        let result = sqlx::query("DELETE FROM prototypes WHERE id = 'proto-restricted'")
            .execute(&pool)
            .await;

        assert!(
            result.is_err(),
            "deleting a prototype in use must be blocked by FK RESTRICT constraint"
        );
    }
}
