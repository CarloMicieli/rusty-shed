use crate::core::domain::domain_error::DomainError;
use crate::core::domain::metadata::Metadata;
use crate::trains::domain::formation::formation_element::FormationElement;
use crate::trains::domain::formation::train_formation::TrainFormation;
use crate::trains::infrastructure::entities::{
    FormationCategoryRow, FormationElementDetailRow, FormationElementRow, PrototypeRow,
    PrototypeWithCompanyRow, TrainFormationRow, TrainFormationSummaryRow,
};
use crate::trains::infrastructure::mappers::{
    self, FormationCategoryView, FormationElementView, PrototypeGroupView, PrototypeView,
    TrainFormationDetail, TrainFormationSummary, TrainFormationView,
};
use chrono::{DateTime, NaiveDateTime, Utc};
use sqlx::SqliteConnection;
use std::collections::HashSet;

/// The owned vehicles the user has at home: not sold or removed, and not a preorder
/// that has yet to arrive. The SQL counterpart of `CollectionItemView::is_owned`.
const OWNED_VEHICLES: &str = r#"(SELECT ors.id, ci.id AS collection_item_id, ci.railway_model_id,
                          rs.category, rs.series_code, rs.road_number, rs.livery
                   FROM owned_rolling_stocks ors
                   JOIN collection_items ci ON ci.id = ors.collection_item_id
                   JOIN rolling_stocks rs ON rs.id = ors.rolling_stock_id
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
                   p.railway_company_id AS proto_railway_company_id,
                   rc.name AS proto_company_name,
                   p.series_code AS proto_series_code,
                   p.friendly_name AS proto_friendly_name,
                   p.is_motorized AS proto_is_motorized,
                   p.default_is_dummy AS proto_default_is_dummy,
                   p.is_custom AS proto_is_custom,
                   p.specification_type AS proto_specification_type,
                   p.locomotive_type AS proto_locomotive_type,
                   p.locomotive_series AS proto_locomotive_series,
                   p.service_level AS proto_service_level,
                   p.passenger_car_type AS proto_passenger_car_type,
                   p.freight_car_type AS proto_freight_car_type,
                   p.railcar_type AS proto_railcar_type,
                   p.electric_multiple_unit_type AS proto_electric_multiple_unit_type,
                   p.elements_count AS proto_elements_count,
                   p.is_permanently_coupled AS proto_is_permanently_coupled,
                   v.collection_item_id AS assigned_collection_item_id,
                   v.railway_model_id AS assigned_railway_model_id,
                   v.series_code AS assigned_series_code,
                   v.road_number AS assigned_road_number,
                   v.livery AS assigned_livery"#;

/// Query for [`FormationElementDetailRow`]s that match the condition on `formation_elements fe`.
fn element_detail_query(condition: &str) -> String {
    format!(
        "{ELEMENT_DETAIL_COLUMNS}
               FROM formation_elements fe
               LEFT JOIN prototypes p ON p.id = fe.prototype_id
               LEFT JOIN railway_companies rc ON rc.id = p.railway_company_id
               LEFT JOIN {OWNED_VEHICLES} v ON v.id = fe.owned_rolling_stock_id
               WHERE {condition}"
    )
}

/// Moves positions out of the way while they are renumbered; no formation is this long.
const SHIFT_OFFSET: i32 = 1_000_000;

/// Parameters for [`SqlxTrainFormationRepository::save_prototype`].
pub struct SavePrototypeParams<'a> {
    pub id: &'a str,
    pub railway_company_id: &'a str,
    pub series_code: &'a str,
    pub friendly_name: Option<&'a str>,
    pub is_motorized: bool,
    pub default_is_dummy: bool,
    pub notes: Option<&'a str>,
    /// Specification discriminator: `LOCOMOTIVE` | `PASSENGER_CAR` | `FREIGHT_CAR` |
    /// `RAILCAR` | `ELECTRIC_MULTIPLE_UNIT`
    pub specification_type: &'a str,
    // Locomotive-specific
    pub locomotive_type: Option<&'a str>,
    pub locomotive_series: Option<&'a str>,
    // PassengerCar-specific
    pub service_level: Option<&'a str>,
    pub passenger_car_type: Option<&'a str>,
    // FreightCar-specific
    pub freight_car_type: Option<&'a str>,
    // Railcar-specific
    pub railcar_type: Option<&'a str>,
    // ElectricMultipleUnit-specific
    pub electric_multiple_unit_type: Option<&'a str>,
    pub elements_count: Option<i64>,
    pub is_permanently_coupled: Option<bool>,
}

/// Repository for [`TrainFormation`] backed by an SQLite transaction.
pub struct SqlxTrainFormationRepository<'conn> {
    conn: &'conn mut SqliteConnection,
}

fn map_unique_violation(error: sqlx::Error, message: impl Into<String>) -> DomainError {
    if let sqlx::Error::Database(db_error) = &error
        && db_error.is_unique_violation()
    {
        return DomainError::business_rule(message.into());
    }

    DomainError::infrastructure(error.to_string())
}

/// Railcars and multiple units are one kind; the other categories are a kind each.
fn vehicle_kind(category: &str) -> &str {
    match category {
        "ELECTRIC_MULTIPLE_UNIT" => "RAILCAR",
        other => other,
    }
}

fn parse_db_timestamp(value: &str) -> Result<DateTime<Utc>, DomainError> {
    if let Ok(dt) = DateTime::parse_from_rfc3339(value) {
        return Ok(dt.with_timezone(&Utc));
    }

    if let Ok(dt) = NaiveDateTime::parse_from_str(value, "%Y-%m-%d %H:%M:%S") {
        return Ok(DateTime::from_naive_utc_and_offset(dt, Utc));
    }

    Err(DomainError::infrastructure(format!(
        "invalid timestamp format: {value}"
    )))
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
                   epoch = ?, notes = ?, updated_at = ?,
                   version = version + 1
               WHERE id = ? AND version = ?"#,
        )
        .bind(&formation.name)
        .bind(&formation.category_id)
        .bind(formation.start_year)
        .bind(formation.end_year)
        .bind(&formation.epoch)
        .bind(&formation.notes)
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
                "Formation was modified by another operation",
            ));
        }

        sqlx::query(
            r#"INSERT INTO train_formations
               (id, name, category_id, start_year, end_year, epoch, notes,
                created_at, updated_at, version)
               VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, 0)"#,
        )
        .bind(&formation.id)
        .bind(&formation.name)
        .bind(&formation.category_id)
        .bind(formation.start_year)
        .bind(formation.end_year)
        .bind(&formation.epoch)
        .bind(&formation.notes)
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
                    created_at, updated_at, version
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
                      position_order, traction_override, created_at, updated_at
               FROM formation_elements
               WHERE formation_id = ?
               ORDER BY position_order ASC"#,
        )
        .bind(id)
        .fetch_all(&mut *self.conn)
        .await
        .map_err(|e| DomainError::infrastructure(e.to_string()))?;

        let domain_elements: Vec<FormationElement> = elements
            .into_iter()
            .map(|e| FormationElement {
                id: e.id,
                prototype_id: e.prototype_id,
                owned_rolling_stock_id: e.owned_rolling_stock_id,
                position_order: e.position_order,
                traction_override: e.traction_override,
            })
            .collect();

        let version = u8::try_from(row.version).map_err(|_| {
            DomainError::infrastructure(format!(
                "train formation version out of range for u8: {}",
                row.version
            ))
        })?;
        let created_at = parse_db_timestamp(&row.created_at)?;
        let updated_at = parse_db_timestamp(&row.updated_at)?;

        Ok(TrainFormation {
            id: row.id,
            name: row.name,
            category_id: row.category_id,
            start_year: row.start_year,
            end_year: row.end_year,
            epoch: row.epoch,
            notes: row.notes,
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
    pub async fn get_detail(&mut self, id: &str) -> Result<TrainFormationDetail, DomainError> {
        let row: Option<TrainFormationRow> = sqlx::query_as(
            "SELECT id, name, category_id, start_year, end_year, epoch, notes,
                    created_at, updated_at, version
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

        let query = element_detail_query("fe.formation_id = ? ORDER BY fe.position_order ASC");
        let element_rows: Vec<FormationElementDetailRow> =
            sqlx::query_as(sqlx::AssertSqlSafe(query))
                .bind(id)
                .fetch_all(&mut *self.conn)
                .await
                .map_err(|e| DomainError::infrastructure(e.to_string()))?;

        let elements: Vec<FormationElementView> = element_rows
            .into_iter()
            .map(mappers::element_detail_row_to_view)
            .collect();

        let has_traction = elements.iter().any(|e| e.is_traction_slot);

        Ok(TrainFormationDetail {
            id: row.id,
            name: row.name,
            category,
            start_year: row.start_year,
            end_year: row.end_year,
            epoch: row.epoch,
            notes: row.notes,
            elements,
            has_traction,
        })
    }

    /// Return a list of formation summaries.
    pub async fn list_summaries(&mut self) -> Result<Vec<TrainFormationSummary>, DomainError> {
        let query = format!(
            r#"SELECT
                   tf.id,
                   tf.name,
                   tf.category_id,
                   fc.name AS category_name,
                   tf.start_year,
                   tf.end_year,
                   tf.epoch,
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
               LEFT JOIN {OWNED_VEHICLES} v ON v.id = fe.owned_rolling_stock_id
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
                        is_custom: false,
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
                    created_at, updated_at, version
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
            return Err(DomainError::business_rule(format!(
                "position_order must be {position} for append operation"
            )));
        }
        let now = Utc::now().to_rfc3339();

        sqlx::query(
            r#"INSERT INTO formation_elements
               (id, formation_id, prototype_id, owned_rolling_stock_id,
                snapshot_series_code, snapshot_company_name,
                position_order, traction_override, created_at, updated_at)
               VALUES (?, ?, ?, ?, NULL, NULL, ?, ?, ?, ?)"#,
        )
        .bind(&element.id)
        .bind(formation_id)
        .bind(&element.prototype_id)
        .bind(&element.owned_rolling_stock_id)
        .bind(position)
        .bind(element.traction_override)
        .bind(&now)
        .bind(&now)
        .execute(&mut *self.conn)
        .await
        .map_err(|e| DomainError::infrastructure(e.to_string()))?;

        Ok(())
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
                    "Invalid formation element ordering: duplicate IDs provided",
                ));
            }
        }

        if requested_set.len() != existing_set.len() || requested_set != existing_set {
            return Err(DomainError::business_rule(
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

    /// Assign or unassign an owned model to/from an element.
    ///
    /// Any vehicle of the same kind as the prototype can be assigned, as long as the user has
    /// it at home. Railcars and multiple units count as one kind: which of the two a vehicle
    /// is depends on who catalogued it.
    ///
    /// When assigning, persists `snapshot_series_code` + `snapshot_company_name`
    /// from the prototype/company at assignment time (FR-020).
    /// When unassigning (`owned_id = None`), snapshots are cleared.
    pub async fn assign_rolling_stock(
        &mut self,
        element_id: &str,
        owned_id: Option<&str>,
    ) -> Result<FormationElementView, DomainError> {
        let now = Utc::now().to_rfc3339();

        if let Some(ref oid) = owned_id {
            let snapshot: Option<(String, String, String)> = sqlx::query_as(
                r#"SELECT p.specification_type, p.series_code, rc.name
                   FROM formation_elements fe
                   JOIN prototypes p ON p.id = fe.prototype_id
                   JOIN railway_companies rc ON rc.id = p.railway_company_id
                   WHERE fe.id = ?"#,
            )
            .bind(element_id)
            .fetch_optional(&mut *self.conn)
            .await
            .map_err(|e| DomainError::infrastructure(e.to_string()))?;

            let (specification_type, series_code, company_name) = snapshot.ok_or_else(|| {
                DomainError::not_found("FormationElement", element_id.to_string())
            })?;

            let query = format!("SELECT category FROM {OWNED_VEHICLES} WHERE id = ?");
            let category: Option<String> = sqlx::query_scalar(sqlx::AssertSqlSafe(query))
                .bind(oid)
                .fetch_optional(&mut *self.conn)
                .await
                .map_err(|e| DomainError::infrastructure(e.to_string()))?;
            let category = category
                .ok_or_else(|| DomainError::not_found("OwnedRollingStock", oid.to_string()))?;

            if vehicle_kind(&category) != vehicle_kind(&specification_type) {
                return Err(DomainError::business_rule(
                    "Owned rolling stock is not compatible with this formation element",
                ));
            }

            let rows = sqlx::query(
                r#"UPDATE formation_elements
                   SET owned_rolling_stock_id = ?,
                       snapshot_series_code = ?,
                       snapshot_company_name = ?,
                       updated_at = ?
                   WHERE id = ?"#,
            )
            .bind(oid)
            .bind(&series_code)
            .bind(&company_name)
            .bind(&now)
            .bind(element_id)
            .execute(&mut *self.conn)
            .await
            .map_err(|e| DomainError::infrastructure(e.to_string()))?
            .rows_affected();
            if rows == 0 {
                return Err(DomainError::not_found(
                    "FormationElement",
                    element_id.to_string(),
                ));
            }
        } else {
            let rows = sqlx::query(
                r#"UPDATE formation_elements
                   SET owned_rolling_stock_id = NULL,
                       snapshot_series_code = NULL,
                       snapshot_company_name = NULL,
                       updated_at = ?
                   WHERE id = ?"#,
            )
            .bind(&now)
            .bind(element_id)
            .execute(&mut *self.conn)
            .await
            .map_err(|e| DomainError::infrastructure(e.to_string()))?
            .rows_affected();
            if rows == 0 {
                return Err(DomainError::not_found(
                    "FormationElement",
                    element_id.to_string(),
                ));
            }
        }

        self.get_element_view(element_id).await
    }

    /// Update the `traction_override` for an element.
    pub async fn set_traction_override(
        &mut self,
        element_id: &str,
        traction_override: i32,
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
        self.get_element_view(element_id).await
    }

    /// Fetch a single element view (used as return value for write operations).
    pub async fn get_element_view(
        &mut self,
        element_id: &str,
    ) -> Result<FormationElementView, DomainError> {
        let query = element_detail_query("fe.id = ?");
        let row: Option<FormationElementDetailRow> = sqlx::query_as(sqlx::AssertSqlSafe(query))
            .bind(element_id)
            .fetch_optional(&mut *self.conn)
            .await
            .map_err(|e| DomainError::infrastructure(e.to_string()))?;

        let row = row.ok_or_else(|| DomainError::NotFound {
            id: crate::core::domain::ErrorId::generate(),
            resource: "FormationElement".into(),
            identifier: element_id.into(),
        })?;

        Ok(mappers::element_detail_row_to_view(row))
    }

    // ── Prototype queries ─────────────────────────────────────────────────────

    /// Search prototypes, optionally filtered by a query string.
    pub async fn search_prototypes(
        &mut self,
        query: Option<&str>,
    ) -> Result<Vec<PrototypeGroupView>, DomainError> {
        let rows: Vec<PrototypeWithCompanyRow> =
            if let Some(q) = query.filter(|s| !s.trim().is_empty()) {
                let normalized = q.trim().to_lowercase();
                let pattern = format!("%{normalized}%");
                sqlx::query_as(
                    r#"SELECT p.id, p.railway_company_id, rc.name AS company_name,
                              p.series_code, p.friendly_name,
                              p.is_motorized, p.default_is_dummy, p.is_custom, p.notes,
                              p.specification_type,
                              p.locomotive_type, p.locomotive_series,
                              p.service_level, p.passenger_car_type,
                              p.freight_car_type, p.railcar_type,
                              p.electric_multiple_unit_type, p.elements_count,
                              p.is_permanently_coupled, p.version
                       FROM prototypes p
                       JOIN railway_companies rc ON rc.id = p.railway_company_id
                       WHERE LOWER(p.series_code) LIKE ?
                          OR LOWER(COALESCE(p.friendly_name, '')) LIKE ?
                          OR LOWER(p.specification_type) LIKE ?
                          OR LOWER(rc.name) LIKE ?
                       ORDER BY p.railway_company_id, p.series_code"#,
                )
                .bind(&pattern)
                .bind(&pattern)
                .bind(&pattern)
                .bind(&pattern)
                .fetch_all(&mut *self.conn)
                .await
                .map_err(|e| DomainError::infrastructure(e.to_string()))?
            } else {
                sqlx::query_as(
                    r#"SELECT p.id, p.railway_company_id, rc.name AS company_name,
                              p.series_code, p.friendly_name,
                              p.is_motorized, p.default_is_dummy, p.is_custom, p.notes,
                              p.specification_type,
                              p.locomotive_type, p.locomotive_series,
                              p.service_level, p.passenger_car_type,
                              p.freight_car_type, p.railcar_type,
                              p.electric_multiple_unit_type, p.elements_count,
                              p.is_permanently_coupled, p.version
                       FROM prototypes p
                       JOIN railway_companies rc ON rc.id = p.railway_company_id
                       ORDER BY p.railway_company_id, p.series_code"#,
                )
                .fetch_all(&mut *self.conn)
                .await
                .map_err(|e| DomainError::infrastructure(e.to_string()))?
            };

        // Group by railway company preserving ORDER BY order
        let mut group_order: Vec<String> = Vec::new();
        let mut groups: std::collections::HashMap<String, (String, Vec<PrototypeView>)> =
            std::collections::HashMap::new();
        for row in rows {
            let company_id = row.railway_company_id.clone();
            let company_name = row.company_name.clone();
            let view =
                mappers::prototype_row_to_view(PrototypeRow::from(row), company_name.clone());
            if !groups.contains_key(&company_id) {
                group_order.push(company_id.clone());
                groups.insert(company_id.clone(), (company_name, Vec::new()));
            }
            if let Some(entry) = groups.get_mut(&company_id) {
                entry.1.push(view);
            }
        }

        Ok(group_order
            .into_iter()
            .filter_map(|id| {
                groups.remove(&id).map(|(name, protos)| PrototypeGroupView {
                    railway_company_id: id,
                    company_name: name,
                    prototypes: protos,
                })
            })
            .collect())
    }

    /// Save a custom prototype.
    pub async fn save_prototype(
        &mut self,
        params: SavePrototypeParams<'_>,
    ) -> Result<PrototypeView, DomainError> {
        let now = Utc::now().to_rfc3339();
        let company_name = self.get_company_name(params.railway_company_id).await?;

        sqlx::query(
            r#"INSERT INTO prototypes
               (id, railway_company_id, series_code, friendly_name,
                is_motorized, default_is_dummy, is_custom, notes,
                specification_type,
                locomotive_type, locomotive_series,
                service_level, passenger_car_type,
                freight_car_type, railcar_type,
                electric_multiple_unit_type, elements_count, is_permanently_coupled,
                created_at, updated_at, version)
               VALUES (?, ?, ?, ?, ?, ?, 1, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, 0)"#,
        )
        .bind(params.id)
        .bind(params.railway_company_id)
        .bind(params.series_code)
        .bind(params.friendly_name)
        .bind(i64::from(params.is_motorized))
        .bind(i64::from(params.default_is_dummy))
        .bind(params.notes)
        .bind(params.specification_type)
        .bind(params.locomotive_type)
        .bind(params.locomotive_series)
        .bind(params.service_level)
        .bind(params.passenger_car_type)
        .bind(params.freight_car_type)
        .bind(params.railcar_type)
        .bind(params.electric_multiple_unit_type)
        .bind(params.elements_count)
        .bind(params.is_permanently_coupled.map(i64::from))
        .bind(&now)
        .bind(&now)
        .execute(&mut *self.conn)
        .await
        .map_err(|e| {
            map_unique_violation(
                e,
                format!(
                    "A prototype with series code '{}' already exists for this company",
                    params.series_code
                ),
            )
        })?;

        Ok(PrototypeView {
            id: params.id.to_string(),
            railway_company_id: params.railway_company_id.to_string(),
            company_name,
            series_code: params.series_code.to_string(),
            friendly_name: params.friendly_name.map(str::to_string),
            is_motorized: params.is_motorized,
            default_is_dummy: params.default_is_dummy,
            is_custom: true,
            specification_type: params.specification_type.to_string(),
            locomotive_type: params.locomotive_type.map(str::to_string),
            locomotive_series: params.locomotive_series.map(str::to_string),
            service_level: params.service_level.map(str::to_string),
            passenger_car_type: params.passenger_car_type.map(str::to_string),
            freight_car_type: params.freight_car_type.map(str::to_string),
            railcar_type: params.railcar_type.map(str::to_string),
            electric_multiple_unit_type: params.electric_multiple_unit_type.map(str::to_string),
            elements_count: params.elements_count,
            is_permanently_coupled: params.is_permanently_coupled,
        })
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

    async fn get_company_name(&mut self, company_id: &str) -> Result<String, DomainError> {
        let name: Option<String> =
            sqlx::query_scalar("SELECT name FROM railway_companies WHERE id = ?")
                .bind(company_id)
                .fetch_optional(&mut *self.conn)
                .await
                .map_err(|e| DomainError::infrastructure(e.to_string()))?;

        name.ok_or_else(|| DomainError::NotFound {
            id: crate::core::domain::ErrorId::generate(),
            resource: "RailwayCompany".into(),
            identifier: company_id.into(),
        })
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
// TrainsRepository trait implementation
// ---------------------------------------------------------------------------

use crate::trains::domain::repository::{CreatePrototypeInput, TrainsRepository, TrainsUowExt};
use async_trait::async_trait;

#[async_trait]
impl TrainsRepository for SqlxTrainFormationRepository<'_> {
    async fn find_formation_by_id(&mut self, id: &str) -> Result<TrainFormation, DomainError> {
        self.find_by_id_raw(id).await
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
    ) -> Result<TrainFormationDetail, DomainError> {
        self.get_detail(id).await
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
    ) -> Result<FormationElementView, DomainError> {
        self.get_element_view(element_id).await
    }

    async fn assign_rolling_stock_to_element(
        &mut self,
        element_id: &str,
        owned_rolling_stock_id: Option<String>,
    ) -> Result<FormationElementView, DomainError> {
        self.assign_rolling_stock(element_id, owned_rolling_stock_id.as_deref())
            .await
    }

    async fn set_element_traction_override(
        &mut self,
        element_id: &str,
        traction_override: i32,
    ) -> Result<FormationElementView, DomainError> {
        self.set_traction_override(element_id, traction_override)
            .await
    }

    async fn find_prototypes_by_query(
        &mut self,
        query: Option<String>,
    ) -> Result<Vec<PrototypeGroupView>, DomainError> {
        self.search_prototypes(query.as_deref()).await
    }

    async fn create_prototype(
        &mut self,
        input: CreatePrototypeInput,
    ) -> Result<PrototypeView, DomainError> {
        self.save_prototype(SavePrototypeParams {
            id: &input.id,
            railway_company_id: &input.railway_company_id,
            series_code: &input.series_code,
            friendly_name: input.friendly_name.as_deref(),
            is_motorized: input.is_motorized,
            default_is_dummy: input.default_is_dummy,
            notes: input.notes.as_deref(),
            specification_type: &input.specification_type,
            locomotive_type: input.locomotive_type.as_deref(),
            locomotive_series: input.locomotive_series.as_deref(),
            service_level: input.service_level.as_deref(),
            passenger_car_type: input.passenger_car_type.as_deref(),
            freight_car_type: input.freight_car_type.as_deref(),
            railcar_type: input.railcar_type.as_deref(),
            electric_multiple_unit_type: input.electric_multiple_unit_type.as_deref(),
            elements_count: input.elements_count,
            is_permanently_coupled: input.is_permanently_coupled,
        })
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
}

// ---------------------------------------------------------------------------
// TrainsUowExt for SqliteUnitOfWork
// ---------------------------------------------------------------------------

use crate::core::infrastructure::unit_of_work::SqliteUnitOfWork;

impl TrainsUowExt for SqliteUnitOfWork {
    fn trains_repo(&mut self) -> Box<dyn TrainsRepository + '_> {
        Box::new(SqlxTrainFormationRepository::new(&mut self.tx))
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// T080 Integration tests — train_formation_repo & prototype_repo
// ─────────────────────────────────────────────────────────────────────────────
#[cfg(test)]
mod tests {
    use super::{SavePrototypeParams, SqlxTrainFormationRepository};
    use crate::core::domain::domain_error::DomainError;
    use crate::core::infrastructure::unit_of_work::SqliteUnitOfWork;
    use crate::trains::domain::formation::formation_element::FormationElement;
    use crate::trains::domain::formation::train_formation::TrainFormation;
    use chrono::Utc;
    use sqlx::SqlitePool;

    // ── Test helpers ──────────────────────────────────────────────────────────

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
                position_order: position as i32,
                traction_override: 0,
            };
            repo.add_element("tf", &element).await.expect("add element");
        }
    }

    async fn insert_owned_stock_for_prototype(
        pool: &SqlitePool,
        owned_id: &str,
        rolling_stock_id: &str,
        prototype_id: &str,
        company_id: &str,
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
             VALUES ('rm-test', 'mfg-test', 'RM-001', 'ELECTRIC', 'H0', 'IV', 'LOCOMOTIVE', ?, ?, 0)",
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
             (id, railway_model_id, category, railway_company_id, series_code, prototype_id, is_dummy)
             VALUES (?, 'rm-test', 'LOCOMOTIVE', ?, 'RS-001', ?, 0)",
        )
        .bind(rolling_stock_id)
        .bind(company_id)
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
    async fn test_create_formation_roundtrip(pool: SqlitePool) {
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
    async fn test_create_formation_duplicate_name(pool: SqlitePool) {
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
    async fn test_update_formation_metadata(pool: SqlitePool) {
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
    async fn test_save_with_stale_version_returns_conflict(pool: SqlitePool) {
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

    /// Deleting a formation must cascade-delete all its elements.
    #[sqlx::test(migrations = "./migrations")]
    async fn test_delete_formation_cascades_elements(pool: SqlitePool) {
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
                    position_order: pos,
                    traction_override: 0,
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
    async fn test_list_formations_returns_traction_flag(pool: SqlitePool) {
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
            position_order: 0,
            traction_override: 0,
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
    async fn test_remove_element_and_shift_compacts_positions(pool: SqlitePool) {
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
                    position_order: pos,
                    traction_override: 0,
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
    async fn test_remove_element_and_shift_first_element_compacts_positions(pool: SqlitePool) {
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
                    position_order: pos,
                    traction_override: 0,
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
    async fn test_bulk_reorder_rejects_duplicate_ids(pool: SqlitePool) {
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
                position_order: pos,
                traction_override: 0,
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
    async fn test_bulk_reorder_rejects_missing_ids(pool: SqlitePool) {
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
                position_order: pos,
                traction_override: 0,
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
    async fn test_bulk_reorder_rejects_foreign_formation_ids(pool: SqlitePool) {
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
            position_order: 0,
            traction_override: 0,
        };
        let f2_el = FormationElement {
            id: "el-rf-2".into(),
            prototype_id: "proto-reorder-foreign-loco".into(),
            owned_rolling_stock_id: None,
            position_order: 0,
            traction_override: 0,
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
    async fn test_assign_rolling_stock_missing_element_returns_not_found(pool: SqlitePool) {
        let mut uow = SqliteUnitOfWork::new(&pool).await.expect("create uow");
        let mut repo = SqlxTrainFormationRepository::new(&mut uow.tx);

        let result = repo
            .assign_rolling_stock("missing-element", Some("ors-1"))
            .await;
        assert!(matches!(result, Err(DomainError::NotFound { .. })));
    }

    /// Assigning an incompatible owned stock must be rejected.
    #[sqlx::test(migrations = "./migrations")]
    async fn test_assign_rolling_stock_incompatible_owned_stock_rejected(pool: SqlitePool) {
        insert_test_companies(&pool).await;
        insert_prototype(&pool, "proto-assign-a", "PASSENGER_CAR").await;
        insert_locomotive(&pool, "proto-assign-b", "trn:railway-company:fs", "E.428").await;
        insert_owned_stock_for_prototype(
            &pool,
            "ors-incompatible",
            "rs-incompatible",
            "proto-assign-b",
            "trn:railway-company:fs",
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
            position_order: 0,
            traction_override: 0,
        };
        repo.add_element("tf-assign", &element)
            .await
            .expect("add element");

        let result = repo
            .assign_rolling_stock("el-assign-1", Some("ors-incompatible"))
            .await;
        assert!(matches!(result, Err(DomainError::BusinessRule { .. })));
    }

    /// Nothing links an owned vehicle to a prototype, so being of the same kind is enough.
    #[sqlx::test(migrations = "./migrations")]
    async fn test_assign_rolling_stock_of_the_same_kind(pool: SqlitePool) {
        insert_test_companies(&pool).await;
        insert_locomotive(&pool, "loco", "trn:railway-company:fs", "E.626").await;
        insert_prototype(&pool, "railcar", "RAILCAR").await;
        let fs = "trn:railway-company:fs";
        insert_owned_stock_for_prototype(&pool, "ors", "rs", "loco", fs).await;
        sqlx::query("UPDATE rolling_stocks SET prototype_id = NULL, road_number = 'E.626.001'")
            .execute(&pool)
            .await
            .expect("unlink the prototype");

        let mut uow = SqliteUnitOfWork::new(&pool).await.expect("create uow");
        let mut repo = SqlxTrainFormationRepository::new(&mut uow.tx);
        save_formation_of(&mut repo, &["loco", "railcar"]).await;

        let view = repo
            .assign_rolling_stock("el-0", Some("ors"))
            .await
            .expect("assign a locomotive");
        let vehicle = view.assigned_vehicle.expect("assigned vehicle");
        assert_eq!(vehicle.collection_item_id, "ci-test");
        assert_eq!(vehicle.road_number.as_deref(), Some("E.626.001"));
        assert!(!view.stock_not_found);

        sqlx::query("UPDATE rolling_stocks SET category = 'ELECTRIC_MULTIPLE_UNIT'")
            .execute(&mut *repo.conn)
            .await
            .expect("change the category");
        repo.assign_rolling_stock("el-1", Some("ors"))
            .await
            .expect("assign a multiple unit as a railcar");
    }

    /// A vehicle that was sold is no longer there to assign, nor to count as owned.
    #[sqlx::test(migrations = "./migrations")]
    async fn test_sold_vehicle_is_missing_from_the_formation(pool: SqlitePool) {
        insert_test_companies(&pool).await;
        insert_locomotive(&pool, "loco", "trn:railway-company:fs", "E.626").await;
        let fs = "trn:railway-company:fs";
        insert_owned_stock_for_prototype(&pool, "ors", "rs", "loco", fs).await;

        let mut uow = SqliteUnitOfWork::new(&pool).await.expect("create uow");
        let mut repo = SqlxTrainFormationRepository::new(&mut uow.tx);
        save_formation_of(&mut repo, &["loco", "loco"]).await;
        repo.assign_rolling_stock("el-0", Some("ors"))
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
        let detail = repo.get_detail("tf").await.expect("detail");
        assert!(detail.elements[0].stock_not_found);
        assert!(detail.elements[0].assigned_vehicle.is_none());
        assert!(!detail.elements[1].stock_not_found);
        let result = repo.assign_rolling_stock("el-1", Some("ors")).await;
        assert!(matches!(result, Err(DomainError::NotFound { .. })));
    }

    /// The database used to refuse the value that excludes a vehicle from traction.
    #[sqlx::test(migrations = "./migrations")]
    async fn test_exclude_a_locomotive_from_traction(pool: SqlitePool) {
        insert_test_companies(&pool).await;
        insert_locomotive(&pool, "loco", "trn:railway-company:fs", "E.626").await;
        let mut uow = SqliteUnitOfWork::new(&pool).await.expect("create uow");
        let mut repo = SqlxTrainFormationRepository::new(&mut uow.tx);
        save_formation_of(&mut repo, &["loco"]).await;

        let view = repo
            .set_traction_override("el-0", -1)
            .await
            .expect("exclude from traction");

        assert!(!view.is_traction_slot);
        assert!(!repo.get_detail("tf").await.expect("detail").has_traction);
    }

    /// Positions are unique, so closing the gap must work in any storage order.
    #[sqlx::test(migrations = "./migrations")]
    async fn test_remove_element_after_reordering(pool: SqlitePool) {
        insert_test_companies(&pool).await;
        insert_locomotive(&pool, "loco", "trn:railway-company:fs", "E.626").await;
        let mut uow = SqliteUnitOfWork::new(&pool).await.expect("create uow");
        let mut repo = SqlxTrainFormationRepository::new(&mut uow.tx);
        save_formation_of(&mut repo, &["loco"; 5]).await;
        let reversed: Vec<String> = (0..5).rev().map(|n| format!("el-{n}")).collect();
        repo.bulk_reorder("tf", &reversed).await.expect("reorder");

        repo.remove_element_and_shift("el-4").await.expect("remove");

        let detail = repo.get_detail("tf").await.expect("detail");
        let order: Vec<_> = detail
            .elements
            .iter()
            .map(|e| (e.id.as_str(), e.position_order))
            .collect();
        assert_eq!(order, [("el-3", 0), ("el-2", 1), ("el-1", 2), ("el-0", 3)]);
    }

    /// Assigning a non-existing owned stock must return `NotFound`.
    #[sqlx::test(migrations = "./migrations")]
    async fn test_assign_rolling_stock_missing_owned_stock_returns_not_found(pool: SqlitePool) {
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
            position_order: 0,
            traction_override: 0,
        };
        repo.add_element("tf-assign-missing", &element)
            .await
            .expect("add element");

        let result = repo
            .assign_rolling_stock("el-assign-missing", Some("ors-not-found"))
            .await;
        assert!(matches!(result, Err(DomainError::NotFound { .. })));
    }

    /// Removing a missing element must return a `NotFound` error.
    #[sqlx::test(migrations = "./migrations")]
    async fn test_remove_element_and_shift_missing_element_returns_not_found(pool: SqlitePool) {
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

    /// Running the prototype seed twice must not change the row count (`INSERT OR IGNORE`).
    #[sqlx::test(migrations = "./migrations")]
    async fn test_seed_prototypes_idempotent(pool: SqlitePool) {
        crate::core::infrastructure::seeder::seed_railway_companies(&pool)
            .await
            .expect("seed railway companies");

        crate::core::infrastructure::seeder::seed_prototypes(&pool)
            .await
            .expect("first seed");
        let count_first: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM prototypes")
            .fetch_one(&pool)
            .await
            .expect("count after first seed");

        crate::core::infrastructure::seeder::seed_prototypes(&pool)
            .await
            .expect("second seed");
        let count_second: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM prototypes")
            .fetch_one(&pool)
            .await
            .expect("count after second seed");

        assert!(count_first > 0, "seed must insert at least one prototype");
        assert_eq!(
            count_first, count_second,
            "second seed must not change row count (INSERT OR IGNORE)"
        );
    }

    /// Saving a custom prototype must return `is_custom = true`.
    #[sqlx::test(migrations = "./migrations")]
    async fn test_create_custom_prototype(pool: SqlitePool) {
        insert_test_companies(&pool).await;

        let mut uow = SqliteUnitOfWork::new(&pool).await.expect("create uow");
        let mut repo = SqlxTrainFormationRepository::new(&mut uow.tx);

        let view = repo
            .save_prototype(SavePrototypeParams {
                id: "proto-custom-1",
                railway_company_id: "trn:railway-company:fs",
                series_code: "E.656 Custom",
                friendly_name: None,
                is_motorized: true,
                default_is_dummy: false,
                notes: None,
                specification_type: "LOCOMOTIVE",
                locomotive_type: Some("ELECTRIC_LOCOMOTIVE"),
                locomotive_series: None,
                service_level: None,
                passenger_car_type: None,
                freight_car_type: None,
                railcar_type: None,
                electric_multiple_unit_type: None,
                elements_count: None,
                is_permanently_coupled: None,
            })
            .await
            .expect("save prototype");

        assert!(
            view.is_custom,
            "is_custom must be true for custom prototypes"
        );
        assert_eq!(view.series_code, "E.656 Custom");
        assert_eq!(view.railway_company_id, "trn:railway-company:fs");
    }

    /// Searching with a query must return only matching prototypes.
    #[sqlx::test(migrations = "./migrations")]
    async fn test_search_prototypes_filters_by_query(pool: SqlitePool) {
        insert_test_companies(&pool).await;
        let now = Utc::now().to_rfc3339();
        sqlx::query(
            "INSERT INTO prototypes
             (id, railway_company_id, series_code, specification_type,
              service_level, passenger_car_type,
              is_motorized, default_is_dummy, is_custom, created_at, updated_at, version)
             VALUES
               ('proto-gc', 'trn:railway-company:fs', 'UIC-Z1 Gran Comfort', 'PASSENGER_CAR',
                'FIRST', 'OPEN_COACH', 0, 0, 0, ?, ?, 0),
               ('proto-loco-x', 'trn:railway-company:fs', 'E.444 Tartaruga', 'LOCOMOTIVE',
                NULL, NULL, 1, 0, 0, ?, ?, 0)",
        )
        .bind(&now)
        .bind(&now)
        .bind(&now)
        .bind(&now)
        .execute(&pool)
        .await
        .expect("insert test prototypes");

        let mut uow = SqliteUnitOfWork::new(&pool).await.expect("create uow");
        let mut repo = SqlxTrainFormationRepository::new(&mut uow.tx);

        let results = repo
            .search_prototypes(Some("Gran Comfort"))
            .await
            .expect("search");

        let series: Vec<&str> = results
            .iter()
            .flat_map(|g| g.prototypes.iter().map(|p| p.series_code.as_str()))
            .collect();

        assert!(
            series.contains(&"UIC-Z1 Gran Comfort"),
            "search must match 'Gran Comfort' prototype"
        );
        assert!(
            !series.contains(&"E.444 Tartaruga"),
            "search must not return unrelated prototype"
        );
    }

    /// Search query must match by railway company and ignore extra surrounding whitespace.
    #[sqlx::test(migrations = "./migrations")]
    async fn test_search_prototypes_matches_company_name_with_whitespace(pool: SqlitePool) {
        insert_test_companies(&pool).await;
        let now = Utc::now().to_rfc3339();
        sqlx::query(
            "INSERT INTO prototypes
             (id, railway_company_id, series_code, specification_type,
              is_motorized, default_is_dummy, is_custom, created_at, updated_at, version)
             VALUES
               ('proto-company-search', 'trn:railway-company:fs', 'E.645', 'LOCOMOTIVE',
                1, 0, 0, ?, ?, 0)",
        )
        .bind(&now)
        .bind(&now)
        .execute(&pool)
        .await
        .expect("insert company search prototype");

        let mut uow = SqliteUnitOfWork::new(&pool).await.expect("create uow");
        let mut repo = SqlxTrainFormationRepository::new(&mut uow.tx);

        let groups = repo
            .search_prototypes(Some("  fs  "))
            .await
            .expect("search");
        let series: Vec<&str> = groups
            .iter()
            .flat_map(|g| g.prototypes.iter().map(|p| p.series_code.as_str()))
            .collect();
        assert!(series.contains(&"E.645"));
    }

    /// Search results must be grouped by railway company.
    #[sqlx::test(migrations = "./migrations")]
    async fn test_search_prototypes_grouped_by_company(pool: SqlitePool) {
        insert_test_companies(&pool).await;
        let now = Utc::now().to_rfc3339();
        sqlx::query(
            "INSERT INTO prototypes
             (id, railway_company_id, series_code, specification_type,
              is_motorized, default_is_dummy, is_custom, created_at, updated_at, version)
             VALUES
               ('proto-grp-fs-1', 'trn:railway-company:fs', 'E.444', 'LOCOMOTIVE',
                1, 0, 0, ?, ?, 0),
               ('proto-grp-fs-2', 'trn:railway-company:fs', 'E.646', 'LOCOMOTIVE',
                1, 0, 0, ?, ?, 0),
               ('proto-grp-sbb-1', 'trn:railway-company:sbb-cff-ffs', 'Re 4/4 II', 'LOCOMOTIVE',
                1, 0, 0, ?, ?, 0)",
        )
        .bind(&now)
        .bind(&now)
        .bind(&now)
        .bind(&now)
        .bind(&now)
        .bind(&now)
        .execute(&pool)
        .await
        .expect("insert grouped prototypes");

        let mut uow = SqliteUnitOfWork::new(&pool).await.expect("create uow");
        let mut repo = SqlxTrainFormationRepository::new(&mut uow.tx);

        let groups = repo.search_prototypes(None).await.expect("search all");

        let fs = groups
            .iter()
            .find(|g| g.railway_company_id == "trn:railway-company:fs")
            .expect("FS group must exist");
        assert_eq!(fs.prototypes.len(), 2, "FS must have 2 prototypes");

        let sbb = groups
            .iter()
            .find(|g| g.railway_company_id == "trn:railway-company:sbb-cff-ffs")
            .expect("SBB group must exist");
        assert_eq!(sbb.prototypes.len(), 1, "SBB must have 1 prototype");
    }

    /// Attempting to delete a prototype referenced by a formation element must fail
    /// with a FOREIGN KEY constraint error (`ON DELETE RESTRICT`).
    #[sqlx::test(migrations = "./migrations")]
    async fn test_prototype_delete_restricted_when_in_use(pool: SqlitePool) {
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
                position_order: 0,
                traction_override: 0,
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
