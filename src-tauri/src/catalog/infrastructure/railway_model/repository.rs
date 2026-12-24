use crate::catalog::domain::railway_model::RailwayModelEvent;
use crate::catalog::domain::railway_model::railway_model_translation::RailwayModelTranslations;
use crate::catalog::domain::railway_model::{
    RailwayModel, RailwayModelId, RailwayModelParams, RailwayModelRepository, RailwayModelUowExt,
    RailwayModelView, RollingStock, RollingStockId, RollingStockView,
};
use crate::catalog::domain::scale::Scale;
use crate::catalog::infrastructure::entities::{RailwayModelRow, RollingStockRow};
use crate::catalog::infrastructure::mappers::{reconstruct_total_length, resolved_language};
use crate::core::domain::LocalizedText;
use crate::core::domain::{Language, domain_error::DomainError};
use crate::core::infrastructure::unit_of_work::SqliteUnitOfWork;
use crate::search::infrastructure::rebuild_search_index;
use chrono::TimeZone;
use rust_decimal::prelude::ToPrimitive;
use sqlx::SqliteConnection;
use sqlx::{QueryBuilder, Row};

/// An SQLite-specific implementation of the `RailwayModelRepository`.
///
/// It holds a mutable reference to a connection, which in this architecture
/// is provided by the `SqliteUnitOfWork`'s active transaction.
pub struct SqliteRailwayModelRepository<'conn> {
    /// A mutable reference to the database connection/executor.
    executor: &'conn mut SqliteConnection,
}

impl<'conn> SqliteRailwayModelRepository<'conn> {
    /// Creates a new instance of the `SqliteRailwayModelRepository`.
    ///
    /// # Arguments
    /// * `executor` - A mutable reference to the database connection/executor.
    ///
    /// # Returns
    /// A new `SqliteRailwayModelRepository` instance.
    pub fn new(executor: &'conn mut SqliteConnection) -> Self {
        Self { executor }
    }

    /// Fetch a railway model row by its ID with language-aware text resolution.
    ///
    /// The description and the details fall back separately to English, and then to any other
    /// language, when they are missing in `lang`.
    async fn select_railway_model_by_id(
        &mut self,
        id: &RailwayModelId,
        lang: Language,
    ) -> Result<Option<RailwayModelRow>, DomainError> {
        let sql = r#"
            SELECT
                rm.id,
                rm.manufacturer_id,
                m.name AS manufacturer_name,
                rm.product_code,
                t_description.language_code AS description_lang,
                t_description.description,
                t_details.language_code     AS details_lang,
                t_details.details,
                rm.power_method,
                rm.scale,
                rm.epoch,
                rm.category,
                rm.delivery_date,
                rm.availability_status,
                rm.total_length_mm,
                rm.created_at,
                rm.updated_at,
                rm.version
            FROM railway_models AS rm
            JOIN manufacturers AS m ON m.id = rm.manufacturer_id
            LEFT JOIN railway_model_translations AS t_description
                ON t_description.railway_model_id = rm.id AND t_description.language_code = (
                    SELECT language_code FROM railway_model_translations
                    WHERE railway_model_id = rm.id AND TRIM(COALESCE(description, '')) <> ''
                    ORDER BY language_code <> ?1, language_code <> 'en', language_code
                    LIMIT 1
                )
            LEFT JOIN railway_model_translations AS t_details
                ON t_details.railway_model_id = rm.id AND t_details.language_code = (
                    SELECT language_code FROM railway_model_translations
                    WHERE railway_model_id = rm.id AND TRIM(COALESCE(details, '')) <> ''
                    ORDER BY language_code <> ?1, language_code <> 'en', language_code
                    LIMIT 1
                )
            WHERE rm.id = ?2
            LIMIT 1"#;

        let row = sqlx::query_as::<_, RailwayModelRow>(sql)
            .bind(lang.to_string())
            .bind(id)
            .fetch_optional(&mut *self.executor)
            .await
            .map_err(DomainError::from)?;

        Ok(row)
    }

    /// Fetch the rolling stocks of a railway model, with the texts in the given language.
    async fn select_rolling_stocks_by_id(
        &mut self,
        railway_model_id: &RailwayModelId,
        lang: Language,
    ) -> Result<Vec<RollingStockRow>, DomainError> {
        let sql = r#"
            SELECT
                rs.id,
                rs.railway_model_id,
                rs.prototype_id,
                d.category,
                d.railway_company_id,
                d.railway_company_name,
                d.railway_company_country_code,
                d.series_code,
                COALESCE(p.locomotive_type, p.passenger_car_type, p.freight_car_type,
                         p.railcar_type, p.electric_multiple_unit_type) AS prototype_type,
                p.service_level AS prototype_service_level,
                rs.type_override,
                rs.service_level_override,
                rs.friendly_name AS own_friendly_name,
                d.series_label AS series,
                d.friendly_name,
                d.livery,
                rs.livery_id,
                rs.road_number,
                rs.depot,
                rs.length_inches,
                rs.length_millimeters,
                rs.technical_minimum_radius_mm,
                rs.technical_coupling_socket,
                rs.technical_coupling_close_couplers,
                rs.technical_coupling_digital_shunting,
                rs.technical_flywheel_fitted,
                rs.technical_body_shell,
                rs.technical_chassis,
                rs.technical_interior_lights,
                rs.technical_lights,
                rs.technical_sprung_buffers,
                rs.dcc_interface,
                rs.control,
                rs.is_dummy
            FROM rolling_stocks AS rs
            JOIN prototypes AS p ON p.id = rs.prototype_id
            JOIN rolling_stock_details AS d
                ON d.rolling_stock_id = rs.id AND d.language_code = ?2
            WHERE rs.railway_model_id = ?1
            ORDER BY rs.id"#;

        Ok(sqlx::query_as::<_, RollingStockRow>(sql)
            .bind(railway_model_id)
            .bind(lang.to_string())
            .fetch_all(&mut *self.executor)
            .await?)
    }

    /// Inserts a new railway model into the database.
    async fn insert_railway_model(
        &mut self,
        railway_model: &RailwayModelParams,
    ) -> Result<RailwayModelId, DomainError> {
        let insert_cmd = r#"
        INSERT INTO railway_models (
            id, manufacturer_id, product_code,
            power_method, scale, epoch, category, delivery_date, availability_status, created_at, updated_at)
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP);
        "#;

        let id = RailwayModelId::new(&railway_model.manufacturer_id, &railway_model.product_code)
            .map_err(|e| DomainError::validation(e.to_string()))?;

        sqlx::query(insert_cmd)
            .bind(&id)
            .bind(&railway_model.manufacturer_id)
            .bind(railway_model.product_code.to_string())
            .bind(railway_model.power_method.to_string())
            .bind(&railway_model.scale)
            .bind(&railway_model.epoch.0)
            .bind(railway_model.category.to_string())
            .bind(railway_model.delivery_date.as_ref().map(|d| d.to_string()))
            .bind(
                railway_model
                    .availability_status
                    .as_ref()
                    .map(|s| s.to_string()),
            )
            .execute(&mut *self.executor)
            .await
            .map_err(DomainError::from)?;

        for lang in Language::ALL {
            self.apply_translation_upserted(
                &id,
                lang,
                railway_model.description.get(lang).map(str::to_string),
                railway_model.details.get(lang).map(str::to_string),
            )
            .await?;
        }

        Ok(id)
    }

    /// Inserts a rolling stock, or replaces the one with the same identifier.
    async fn save_rolling_stock(
        &mut self,
        railway_model_id: &RailwayModelId,
        rolling_stock: &RollingStock,
    ) -> Result<(), DomainError> {
        let length = rolling_stock.length_over_buffers.as_ref();
        let length_inches = length
            .and_then(|length| length.inches())
            .and_then(|length| length.quantity().to_f64());
        let length_millimeters = length
            .and_then(|length| length.millimeters())
            .and_then(|length| length.quantity().to_f64());
        let specifications = rolling_stock
            .technical_specifications
            .clone()
            .unwrap_or_default();
        let minimum_radius = specifications
            .minimum_radius
            .and_then(|radius| radius.value().quantity().to_f64());
        let coupling = specifications.coupling.unwrap_or_default();

        sqlx::query(
            r#"
            INSERT INTO rolling_stocks (
                id, railway_model_id, prototype_id, livery_id, type_override,
                service_level_override, road_number, friendly_name, depot, length_inches,
                length_millimeters, technical_minimum_radius_mm, technical_coupling_socket,
                technical_coupling_close_couplers, technical_coupling_digital_shunting,
                technical_flywheel_fitted, technical_body_shell, technical_chassis,
                technical_interior_lights, technical_lights, technical_sprung_buffers,
                dcc_interface, control, is_dummy
            ) VALUES (
                ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18,
                ?19, ?20, ?21, ?22, ?23, ?24
            )
            ON CONFLICT (id) DO UPDATE SET
                prototype_id = excluded.prototype_id,
                livery_id = excluded.livery_id,
                type_override = excluded.type_override,
                service_level_override = excluded.service_level_override,
                road_number = excluded.road_number,
                friendly_name = excluded.friendly_name,
                depot = excluded.depot,
                length_inches = excluded.length_inches,
                length_millimeters = excluded.length_millimeters,
                technical_minimum_radius_mm = excluded.technical_minimum_radius_mm,
                technical_coupling_socket = excluded.technical_coupling_socket,
                technical_coupling_close_couplers = excluded.technical_coupling_close_couplers,
                technical_coupling_digital_shunting = excluded.technical_coupling_digital_shunting,
                technical_flywheel_fitted = excluded.technical_flywheel_fitted,
                technical_body_shell = excluded.technical_body_shell,
                technical_chassis = excluded.technical_chassis,
                technical_interior_lights = excluded.technical_interior_lights,
                technical_lights = excluded.technical_lights,
                technical_sprung_buffers = excluded.technical_sprung_buffers,
                dcc_interface = excluded.dcc_interface,
                control = excluded.control,
                is_dummy = excluded.is_dummy"#,
        )
        .bind(&rolling_stock.id)
        .bind(railway_model_id)
        .bind(&rolling_stock.prototype.id)
        .bind(&rolling_stock.livery_id)
        .bind(rolling_stock.type_override.map(|value| value.to_string()))
        .bind(rolling_stock.service_level_override)
        .bind(&rolling_stock.road_number)
        .bind(&rolling_stock.friendly_name)
        .bind(&rolling_stock.depot)
        .bind(length_inches)
        .bind(length_millimeters)
        .bind(minimum_radius)
        .bind(coupling.socket)
        .bind(coupling.close_couplers)
        .bind(coupling.digital_shunting)
        .bind(specifications.flywheel_fitted)
        .bind(specifications.body_shell)
        .bind(specifications.chassis)
        .bind(specifications.interior_lights)
        .bind(specifications.lights)
        .bind(specifications.sprung_buffers)
        .bind(rolling_stock.dcc_interface)
        .bind(rolling_stock.control)
        .bind(rolling_stock.is_dummy)
        .execute(&mut *self.executor)
        .await?;
        Ok(())
    }

    async fn apply_railway_model_updated(
        &mut self,
        railway_model_id: &RailwayModelId,
        changed: &serde_json::Value,
    ) -> Result<(), DomainError> {
        let serde_json::Value::Object(map) = changed else {
            return Ok(());
        };
        let mut query = QueryBuilder::<sqlx::Sqlite>::new("UPDATE railway_models SET ");
        let mut has_update = false;

        for (key, column) in [
            ("availability_status", "availability_status"),
            ("epoch", "epoch"),
            ("category", "category"),
            ("power_method", "power_method"),
        ] {
            if let Some(value) = map.get(key) {
                let text = value
                    .as_str()
                    .ok_or_else(|| DomainError::validation(format!("{key} must be a string")))?;
                if has_update {
                    query.push(", ");
                }
                query.push(column).push(" = ").push_bind(text);
                has_update = true;
            }
        }

        if let Some(value) = map.get("scale") {
            let scale_text = value
                .as_str()
                .ok_or_else(|| DomainError::validation("scale must be a string".to_string()))?;
            let scale = Scale::try_from(scale_text)
                .map_err(|error| DomainError::validation(error.to_string()))?;
            if has_update {
                query.push(", ");
            }
            query.push("scale = ").push_bind(&scale);
            has_update = true;
        }

        if let Some(value) = map.get("delivery_date") {
            let date_text = value.as_str();
            if has_update {
                query.push(", ");
            }
            query.push("delivery_date = ").push_bind(date_text);
            has_update = true;
        }

        if let Some(value) = map.get("total_length_mm") {
            if has_update {
                query.push(", ");
            }
            query.push("total_length_mm = ").push_bind(value.as_f64());
            has_update = true;
        }

        if !has_update {
            return Ok(());
        }

        query.push(", updated_at = CURRENT_TIMESTAMP, version = version + 1");
        query.push(" WHERE id = ").push_bind(railway_model_id);
        let result = query
            .build()
            .execute(&mut *self.executor)
            .await
            .map_err(DomainError::from)?;

        if result.rows_affected() == 0 {
            return Err(DomainError::NotFound {
                id: crate::core::domain::ErrorId::generate(),
                resource: "RailwayModel".to_string(),
                identifier: railway_model_id.to_string(),
            });
        }

        Ok(())
    }

    async fn apply_translation_upserted(
        &mut self,
        railway_model_id: &RailwayModelId,
        lang: Language,
        description: Option<String>,
        details: Option<String>,
    ) -> Result<(), DomainError> {
        let lang_str = lang.to_string();

        if description.is_none() && details.is_none() {
            return Ok(());
        }

        let existing = sqlx::query_as::<_, (Option<String>, Option<String>)>(
            r#"SELECT description, details
               FROM railway_model_translations
               WHERE railway_model_id = ?1 AND language_code = ?2"#,
        )
        .bind(railway_model_id)
        .bind(&lang_str)
        .fetch_optional(&mut *self.executor)
        .await
        .map_err(DomainError::from)?;

        let (existing_description, existing_details) = existing.unwrap_or((None, None));

        let final_description = match description.as_deref() {
            None => existing_description,
            Some("") => None,
            Some(value) => Some(value.to_string()),
        };
        let final_details = match details.as_deref() {
            None => existing_details,
            Some("") => None,
            Some(value) => Some(value.to_string()),
        };

        if final_description.is_none() && final_details.is_none() {
            sqlx::query(
                r#"DELETE FROM railway_model_translations
                   WHERE railway_model_id = ?1 AND language_code = ?2"#,
            )
            .bind(railway_model_id)
            .bind(&lang_str)
            .execute(&mut *self.executor)
            .await
            .map_err(DomainError::from)?;

            return Ok(());
        }

        sqlx::query(
            r#"INSERT INTO railway_model_translations
                   (railway_model_id, language_code, description, details, updated_at)
               VALUES (?1, ?2, ?3, ?4, CURRENT_TIMESTAMP)
               ON CONFLICT(railway_model_id, language_code)
               DO UPDATE SET
                   description = ?3,
                   details     = ?4,
                   updated_at  = CURRENT_TIMESTAMP"#,
        )
        .bind(railway_model_id)
        .bind(&lang_str)
        .bind(&final_description)
        .bind(&final_details)
        .execute(&mut *self.executor)
        .await
        .map_err(DomainError::from)?;

        Ok(())
    }

    async fn apply_rolling_stock_removed(
        &mut self,
        rolling_stock_id: &RollingStockId,
    ) -> Result<(), DomainError> {
        let delete_cmd = r#"DELETE FROM rolling_stocks WHERE id = ?1;"#;
        let result = sqlx::query(delete_cmd)
            .bind(rolling_stock_id)
            .execute(&mut *self.executor)
            .await
            .map_err(DomainError::from)?;
        if result.rows_affected() == 0 {
            return Err(DomainError::NotFound {
                id: crate::core::domain::ErrorId::generate(),
                resource: "RollingStock".to_string(),
                identifier: rolling_stock_id.to_string(),
            });
        }

        Ok(())
    }
}

#[async_trait::async_trait]
impl<'conn> RailwayModelRepository for SqliteRailwayModelRepository<'conn> {
    async fn create(&mut self, params: &RailwayModelParams) -> Result<RailwayModelId, DomainError> {
        let railway_model_id = self.insert_railway_model(params).await?;

        for rolling_stock in &params.rolling_stocks {
            self.save_rolling_stock(&railway_model_id, rolling_stock)
                .await?;
        }

        // Here rather than in the callers, so that none of them can forget it.
        rebuild_search_index(railway_model_id.as_ref(), self.executor).await?;

        Ok(railway_model_id)
    }

    async fn find_by_id(
        &mut self,
        id: &RailwayModelId,
        lang: Language,
    ) -> Result<Option<RailwayModel>, DomainError> {
        let row_opt = self.select_railway_model_by_id(id, lang).await?;

        if let Some(row) = row_opt {
            let mut rm = RailwayModel::try_from(row)?;

            // fetch rolling stocks
            let child_rows = self.select_rolling_stocks_by_id(id, lang).await?;

            let mut rolling_stocks = Vec::with_capacity(child_rows.len());
            for cr in child_rows {
                let rs = RollingStock::try_from(cr)?;
                rolling_stocks.push(rs);
            }

            rm.rolling_stocks = rolling_stocks;

            Ok(Some(rm))
        } else {
            Ok(None)
        }
    }

    async fn exists_by_id(&mut self, id: &RailwayModelId) -> Result<bool, DomainError> {
        let count: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM railway_models WHERE id = ?1 LIMIT 1")
                .bind(id.as_ref())
                .fetch_one(&mut *self.executor)
                .await
                .map_err(|e| DomainError::infrastructure(e.to_string()))?;
        Ok(count > 0)
    }

    async fn find_view_by_id(
        &mut self,
        id: &RailwayModelId,
        lang: Language,
    ) -> Result<Option<RailwayModelView>, DomainError> {
        let row_opt = self.select_railway_model_by_id(id, lang).await?;

        if let Some(row) = row_opt {
            // fetch rolling stocks
            let child_rows = self.select_rolling_stocks_by_id(id, lang).await?;
            let rolling_stock_views = child_rows
                .into_iter()
                .map(RollingStockView::try_from)
                .collect::<Result<Vec<_>, _>>()?;

            let manufacturer = crate::catalog::domain::railway_model::RailwayModelManufacturer {
                manufacturer_id: row.manufacturer_id,
                display: row.manufacturer_name,
            };

            let metadata = crate::core::domain::metadata::Metadata {
                version: u8::try_from(row.version).map_err(|error| {
                    DomainError::infrastructure(format!(
                        "invalid railway model metadata version {}: {error}",
                        row.version
                    ))
                })?,
                created_at: chrono::Utc.from_utc_datetime(&row.created_at),
                updated_at: chrono::Utc.from_utc_datetime(&row.updated_at),
            };

            let description_lang = resolved_language(row.description_lang.as_deref());
            let details_lang = row
                .details
                .as_ref()
                .map(|_| resolved_language(row.details_lang.as_deref()));

            let view = RailwayModelView {
                id: row.id,
                manufacturer,
                product_code: row.product_code,
                description: row.description.unwrap_or_default(),
                description_lang,
                details: row.details,
                details_lang,
                power_method: row.power_method,
                scale: row.scale,
                epoch: row.epoch,
                category: row.category,
                delivery_date: row.delivery_date,
                availability_status: row.availability_status,
                total_length: reconstruct_total_length(row.total_length_mm),
                rolling_stock: rolling_stock_views,
                metadata,
            };

            Ok(Some(view))
        } else {
            Ok(None)
        }
    }

    async fn save(&mut self, aggregate: &mut RailwayModel) -> Result<(), DomainError> {
        // Snapshot pending events without consuming them. They remain retryable
        // until the surrounding Unit of Work successfully completes.
        let events = aggregate.pending_events.clone();
        let mut search_changed = false;

        for ev in events.into_iter() {
            match ev {
                RailwayModelEvent::RailwayModelCreated { params, .. } => {
                    // This also adds the model to the search index.
                    self.create(&params).await?;
                }
                RailwayModelEvent::RailwayModelUpdated {
                    railway_model_id,
                    changed,
                    ..
                } => {
                    self.apply_railway_model_updated(&railway_model_id, &changed)
                        .await?;
                    search_changed = true;
                }
                RailwayModelEvent::TranslationUpserted {
                    railway_model_id,
                    lang,
                    description,
                    details,
                    ..
                } => {
                    self.apply_translation_upserted(&railway_model_id, lang, description, details)
                        .await?;
                    search_changed = true;
                }
                RailwayModelEvent::RollingStockAdded {
                    railway_model_id,
                    rolling_stock,
                    ..
                }
                | RailwayModelEvent::RollingStockUpdated {
                    railway_model_id,
                    rolling_stock,
                    ..
                } => {
                    self.save_rolling_stock(&railway_model_id, &rolling_stock)
                        .await?;
                    search_changed = true;
                }
                RailwayModelEvent::RollingStockRemoved {
                    rolling_stock_id, ..
                } => {
                    self.apply_rolling_stock_removed(&rolling_stock_id).await?;
                    search_changed = true;
                }
            }
        }

        if search_changed {
            // Rebuild the FTS5 search index for this model within the same transaction.
            rebuild_search_index(aggregate.id.as_ref(), self.executor).await?;
        }

        aggregate.pending_events.clear();
        Ok(())
    }

    async fn find_translations(
        &mut self,
        id: &RailwayModelId,
    ) -> Result<Option<RailwayModelTranslations>, DomainError> {
        // Check if the model exists first
        let exists: bool =
            sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM railway_models WHERE id = ?1)")
                .bind(id)
                .fetch_one(&mut *self.executor)
                .await
                .map_err(DomainError::from)?;

        if !exists {
            return Ok(None);
        }

        let rows = sqlx::query(
            "SELECT language_code, description, details FROM railway_model_translations WHERE railway_model_id = ?1",
        )
        .bind(id)
        .fetch_all(&mut *self.executor)
        .await
        .map_err(DomainError::from)?;

        let mut description = LocalizedText::default();
        let mut details = LocalizedText::default();
        for row in rows {
            let code: String = row.get("language_code");
            if let Ok(lang) = Language::try_from(code.as_str()) {
                description.set(lang, row.get("description"));
                details.set(lang, row.get("details"));
            }
        }

        Ok(Some(RailwayModelTranslations {
            railway_model_id: id.clone(),
            description: description.trimmed(),
            details: details.trimmed(),
        }))
    }

    async fn search(&mut self, query: &str) -> Result<Vec<RailwayModelId>, DomainError> {
        // Use runtime query (not query!) for FTS5 MATCH — see research R-001
        let rows = sqlx::query(
            r#"SELECT DISTINCT railway_model_id
               FROM railway_model_search_idx
               WHERE railway_model_search_idx MATCH ?1
               ORDER BY rank
               LIMIT 200"#,
        )
        .bind(query)
        .fetch_all(&mut *self.executor)
        .await
        .map_err(DomainError::from)?;

        let ids = rows
            .into_iter()
            .map(|row| {
                let id_str: String = row.get("railway_model_id");
                RailwayModelId::try_from(id_str.as_str())
                    .map_err(|e| DomainError::validation(e.to_string()))
            })
            .collect::<Result<Vec<_>, _>>()?;

        Ok(ids)
    }
}

impl RailwayModelUowExt for SqliteUnitOfWork {
    /// Links the SQLite-specific repository to the Unit of Work.
    ///
    /// It re-borrows the internal transaction (`&mut *self.tx`) to provide
    /// the repository with a mutable executor without transferring ownership.
    fn railway_model_repository(&mut self) -> Box<dyn RailwayModelRepository + '_> {
        Box::new(SqliteRailwayModelRepository::new(&mut self.tx))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::domain::manufacturer::ManufacturerId;
    use crate::catalog::domain::railway_model::{
        AvailabilityStatus, Category, Control, DccInterface, DeliveryDate, Epoch, FeatureFlag,
        LengthOverBuffers, LocalizedField, PowerMethod, ProductCode, Radius, RollingStockDccPatch,
        RollingStockOverrides, RollingStockSpecPatch,
    };
    use crate::prototypes::domain::classification::{
        LocomotiveType, RollingStockType, ServiceLevel,
    };
    use crate::prototypes::domain::livery::LiveryRepository;
    use crate::prototypes::domain::prototype::{PrototypeId, PrototypeRepository};
    use crate::prototypes::infrastructure::livery::SqliteLiveryRepository;
    use crate::prototypes::infrastructure::prototype::SqlitePrototypeRepository;
    use chrono::Utc;
    use pretty_assertions::assert_eq;
    use rust_decimal_macros::dec;
    use serde_json::json;
    use uuid::Uuid;

    const TEST_RAILWAY_MODEL_ID: &str = "trn:railway-model:acme:1234";
    const RAILWAY_MODEL_QUERY: &str = r#"
                SELECT *
                FROM railway_models
                WHERE id = ?1
            "#;
    fn make_test_aggregate(id: &str) -> RailwayModel {
        let manufacturer_id =
            ManufacturerId::try_from("trn:manufacturer:acme").expect("manufacturer id");

        RailwayModel {
            id: RailwayModelId::try_from(id).expect("railway model id"),
            manufacturer_id,
            product_code: ProductCode::try_from("T-001").expect("product code"),
            description: LocalizedField {
                lang: Language::English,
                value: "Test".to_string(),
            },
            details: None,
            power_method: PowerMethod::DC,
            scale: Scale::H0,
            epoch: Epoch::from("IV"),
            category: Category::Locomotives,
            delivery_date: None,
            availability_status: None,
            total_length: None,
            rolling_stocks: vec![],
            pending_events: vec![],
        }
    }

    async fn load(conn: &mut SqliteConnection, lang: Language) -> RailwayModel {
        let id = RailwayModelId::try_from(TEST_RAILWAY_MODEL_ID).expect("valid id");
        SqliteRailwayModelRepository::new(conn)
            .find_by_id(&id, lang)
            .await
            .expect("query should succeed")
            .expect("model should exist")
    }

    async fn load_view(conn: &mut SqliteConnection, lang: Language) -> RollingStockView {
        let id = RailwayModelId::try_from(TEST_RAILWAY_MODEL_ID).expect("valid id");
        SqliteRailwayModelRepository::new(conn)
            .find_view_by_id(&id, lang)
            .await
            .expect("query should succeed")
            .expect("model should exist")
            .rolling_stock
            .remove(0)
    }

    /// Adds a rolling stock with the given prototype to the test model.
    async fn add_rolling_stock(conn: &mut SqliteConnection, prototype_id: &str) -> RollingStock {
        let prototype_id = PrototypeId::try_from(prototype_id).expect("valid id");
        let prototype = SqlitePrototypeRepository::new(conn)
            .find_by_id(&prototype_id)
            .await
            .expect("query should succeed")
            .expect("prototype should exist");
        let livery = SqliteLiveryRepository::new(conn)
            .find_by_company(&prototype.railway_company_id)
            .await
            .expect("query should succeed")
            .remove(0);

        let mut rolling_stock = RollingStock::new(&prototype);
        rolling_stock
            .set_livery(Some(&livery))
            .expect("same company");
        rolling_stock.road_number = Some("RN100".to_string());
        rolling_stock.depot = Some("Depot".to_string());

        let mut model = load(conn, Language::English).await;
        model.add_rolling_stock(rolling_stock.clone());
        SqliteRailwayModelRepository::new(conn)
            .save(&mut model)
            .await
            .expect("should add the rolling stock");
        rolling_stock
    }

    /// Changes the only rolling stock of the test model.
    async fn update_rolling_stock(
        conn: &mut SqliteConnection,
        change: impl FnOnce(&mut RollingStock) -> Result<(), DomainError>,
    ) {
        let mut model = load(conn, Language::English).await;
        let id = model.rolling_stocks[0].id.clone();
        model
            .update_rolling_stock(&id, change)
            .expect("valid change");
        SqliteRailwayModelRepository::new(conn)
            .save(&mut model)
            .await
            .expect("should save the rolling stock");
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_railway_model.sql")
    )]
    async fn it_should_update_the_availability_status_from_an_event(pool: sqlx::SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repo = SqliteRailwayModelRepository::new(&mut conn);

        let mut aggregate = make_test_aggregate("trn:railway-model:acme:60100");
        aggregate.push_event(RailwayModelEvent::RailwayModelUpdated {
            event_id: Uuid::new_v4(),
            railway_model_id: aggregate.id.clone(),
            timestamp: Utc::now().naive_utc(),
            changed: json!({ "availability_status": "DISCONTINUED" }),
        });

        repo.save(&mut aggregate)
            .await
            .expect("save should process model update event");

        let availability: Option<String> =
            sqlx::query_scalar("SELECT availability_status FROM railway_models WHERE id = ?1")
                .bind("trn:railway-model:acme:60100")
                .fetch_one(&mut *conn)
                .await
                .expect("availability status should be queryable");

        assert_eq!(availability.as_deref(), Some("DISCONTINUED"));
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_railway_model.sql")
    )]
    async fn it_should_update_scale_epoch_category_and_delivery_date_from_an_event(
        pool: sqlx::SqlitePool,
    ) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repo = SqliteRailwayModelRepository::new(&mut conn);

        let mut aggregate = make_test_aggregate("trn:railway-model:acme:60100");
        aggregate.push_event(RailwayModelEvent::RailwayModelUpdated {
            event_id: Uuid::new_v4(),
            railway_model_id: aggregate.id.clone(),
            timestamp: Utc::now().naive_utc(),
            changed: json!({
                "scale": "N",
                "epoch": "V",
                "category": "PASSENGER_CARS",
                "delivery_date": "2026-Q1"
            }),
        });

        repo.save(&mut aggregate)
            .await
            .expect("save should apply all model field updates");

        let row = sqlx::query(
            "SELECT scale, epoch, category, delivery_date FROM railway_models WHERE id = ?1",
        )
        .bind("trn:railway-model:acme:60100")
        .fetch_one(&mut *conn)
        .await
        .expect("updated railway model should be queryable");

        let scale: String = row.get("scale");
        let epoch: String = row.get("epoch");
        let category: String = row.get("category");
        let delivery_date: Option<String> = row.get("delivery_date");

        assert_eq!(scale, "N");
        assert_eq!(epoch, "V");
        assert_eq!(category, "PASSENGER_CARS");
        assert_eq!(delivery_date.as_deref(), Some("2026-Q1"));
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_railway_model.sql")
    )]
    async fn it_should_update_total_length_power_method_and_availability(pool: sqlx::SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repo = SqliteRailwayModelRepository::new(&mut conn);
        let id = RailwayModelId::try_from("trn:railway-model:acme:60100").expect("valid id");

        for (total_length_mm, expected) in [(json!(919.5), Some("919.5")), (json!(null), None)] {
            let mut aggregate = make_test_aggregate("trn:railway-model:acme:60100");
            aggregate.update_power_method(PowerMethod::TrixExpress);
            aggregate.set_availability_status(Some(AvailabilityStatus::Discontinued));
            aggregate.push_event(RailwayModelEvent::RailwayModelUpdated {
                event_id: Uuid::new_v4(),
                railway_model_id: aggregate.id.clone(),
                timestamp: Utc::now().naive_utc(),
                changed: json!({ "total_length_mm": total_length_mm }),
            });
            repo.save(&mut aggregate).await.expect("save should work");

            let view = repo
                .find_view_by_id(&id, Language::English)
                .await
                .expect("query should work")
                .expect("model should exist");
            assert_eq!(
                view.total_length
                    .map(|length| length.millimeters().to_string())
                    .as_deref(),
                expected
            );
            assert_eq!(view.power_method, PowerMethod::TrixExpress);
            assert_eq!(
                view.availability_status,
                Some(AvailabilityStatus::Discontinued)
            );
        }
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_railway_model.sql")
    )]
    async fn it_should_clear_the_delivery_date_on_a_null_patch(pool: sqlx::SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");

        sqlx::query("UPDATE railway_models SET delivery_date = ?1 WHERE id = ?2")
            .bind("2025-Q2")
            .bind("trn:railway-model:acme:60100")
            .execute(&mut *conn)
            .await
            .expect("seed update should succeed");

        let mut repo = SqliteRailwayModelRepository::new(&mut conn);

        let mut aggregate = make_test_aggregate("trn:railway-model:acme:60100");
        aggregate.push_event(RailwayModelEvent::RailwayModelUpdated {
            event_id: Uuid::new_v4(),
            railway_model_id: aggregate.id.clone(),
            timestamp: Utc::now().naive_utc(),
            changed: json!({ "delivery_date": null }),
        });

        repo.save(&mut aggregate)
            .await
            .expect("save should allow clearing delivery date");

        let delivery_date: Option<String> =
            sqlx::query_scalar("SELECT delivery_date FROM railway_models WHERE id = ?1")
                .bind("trn:railway-model:acme:60100")
                .fetch_one(&mut *conn)
                .await
                .expect("delivery date should be queryable");

        assert_eq!(delivery_date, None);
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_railway_model.sql")
    )]
    async fn it_should_return_a_validation_error_for_an_invalid_scale_patch(
        pool: sqlx::SqlitePool,
    ) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repo = SqliteRailwayModelRepository::new(&mut conn);

        let mut aggregate = make_test_aggregate("trn:railway-model:acme:60100");
        aggregate.push_event(RailwayModelEvent::RailwayModelUpdated {
            event_id: Uuid::new_v4(),
            railway_model_id: aggregate.id.clone(),
            timestamp: Utc::now().naive_utc(),
            changed: json!({ "scale": "INVALID" }),
        });

        let result = repo.save(&mut aggregate).await;

        assert!(matches!(result, Err(DomainError::Validation { .. })));
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_railway_model.sql")
    )]
    async fn it_should_ignore_a_non_object_model_patch(pool: sqlx::SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");

        let before_scale: String =
            sqlx::query_scalar("SELECT scale FROM railway_models WHERE id = ?1")
                .bind("trn:railway-model:acme:60100")
                .fetch_one(&mut *conn)
                .await
                .expect("scale should be queryable before save");

        let mut repo = SqliteRailwayModelRepository::new(&mut conn);

        let mut aggregate = make_test_aggregate("trn:railway-model:acme:60100");
        aggregate.push_event(RailwayModelEvent::RailwayModelUpdated {
            event_id: Uuid::new_v4(),
            railway_model_id: aggregate.id.clone(),
            timestamp: Utc::now().naive_utc(),
            changed: json!(["not", "an", "object"]),
        });

        repo.save(&mut aggregate)
            .await
            .expect("save should ignore non-object patches");

        let after_scale: String =
            sqlx::query_scalar("SELECT scale FROM railway_models WHERE id = ?1")
                .bind("trn:railway-model:acme:60100")
                .fetch_one(&mut *conn)
                .await
                .expect("scale should be queryable after save");

        assert_eq!(after_scale, before_scale);
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_railway_model.sql")
    )]
    async fn it_should_upsert_a_translation_from_an_event(pool: sqlx::SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repo = SqliteRailwayModelRepository::new(&mut conn);

        let mut aggregate = make_test_aggregate("trn:railway-model:acme:60100");
        aggregate.push_event(RailwayModelEvent::TranslationUpserted {
            event_id: Uuid::new_v4(),
            railway_model_id: aggregate.id.clone(),
            timestamp: Utc::now().naive_utc(),
            lang: Language::English,
            description: Some("Updated translation".to_string()),
            details: None,
        });

        repo.save(&mut aggregate)
            .await
            .expect("save should process translation upsert event");

        let description: Option<String> = sqlx::query_scalar(
            "SELECT description FROM railway_model_translations WHERE railway_model_id = ?1 AND language_code = 'en'",
        )
        .bind("trn:railway-model:acme:60100")
        .fetch_one(&mut *conn)
        .await
        .expect("translation should be queryable");

        assert_eq!(description.as_deref(), Some("Updated translation"));
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_railway_model.sql")
    )]
    async fn it_should_insert_railway_models(pool: sqlx::SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");

        let params = RailwayModelParams {
            manufacturer_id: ManufacturerId::try_from("trn:manufacturer:acme").unwrap(),
            product_code: ProductCode::try_from("9999").unwrap(),
            description: LocalizedText::in_language(Language::Italian, "Modello di prova"),
            details: LocalizedText::default(),
            power_method: PowerMethod::DC,
            scale: Scale::H0,
            epoch: Epoch::from("IV"),
            category: Category::Locomotives,
            delivery_date: Some(DeliveryDate::Year(2023)),
            availability_status: Some(AvailabilityStatus::Available),
            rolling_stocks: vec![],
        };
        let mut repo = SqliteRailwayModelRepository::new(&mut conn);
        let result = repo.insert_railway_model(&params).await;

        assert!(result.is_ok(), "should insert railway model without errors");

        let railway_model_id = result.unwrap();

        let row = sqlx::query(RAILWAY_MODEL_QUERY)
            .bind(&railway_model_id)
            .fetch_one(&mut *conn)
            .await
            .expect("should fetch one railway model row");

        let manufacturer_id: String = row.get("manufacturer_id");
        let product_code: String = row.get("product_code");
        let scale: String = row.get("scale");
        let power_method: String = row.get("power_method");
        let epoch: String = row.get("epoch");
        let category: String = row.get("category");
        let delivery_date: Option<String> = row.get("delivery_date");
        let availability_status: Option<String> = row.get("availability_status");

        // The text is stored in its own language only
        let translations: Vec<(String, String)> = sqlx::query_as(
            "SELECT language_code, description FROM railway_model_translations WHERE railway_model_id = ?1",
        )
        .bind(&railway_model_id)
        .fetch_all(&mut *conn)
        .await
        .expect("should find the translations");

        assert_eq!(manufacturer_id, "trn:manufacturer:acme");
        assert_eq!(product_code, "9999");
        assert_eq!(
            translations,
            [("it".to_string(), "Modello di prova".to_string())]
        );
        assert_eq!(scale, "H0"); // SQLx stores the enum variant name, not Display format
        assert_eq!(power_method, "DC");
        assert_eq!(epoch, "IV");
        assert_eq!(category, "LOCOMOTIVES");
        assert_eq!(delivery_date, Some("2023".to_string()));
        assert_eq!(availability_status, Some("AVAILABLE".to_string()));
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_railway_model.sql")
    )]
    async fn it_should_map_an_existing_model_and_its_rolling_stock(pool: sqlx::SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repo = SqliteRailwayModelRepository::new(&mut conn);
        let id = RailwayModelId::try_from("trn:railway-model:acme:60100")
            .expect("valid fixture railway model id");

        let view = repo
            .find_view_by_id(&id, Language::English)
            .await
            .expect("query should succeed")
            .expect("fixture model should exist");

        assert_eq!(view.id, id);
        assert_eq!(view.manufacturer.display, "ACME");
        assert_eq!(view.product_code.to_string(), "60100");
        assert_eq!(view.description_lang, Language::English);
        assert!(!view.rolling_stock.is_empty());

        let first = &view.rolling_stock[0];
        assert_eq!(first.railway.display, "FS");
        assert_eq!(first.series_code, "E.444");
        assert_eq!(first.friendly_name.as_deref(), Some("Tartaruga"));
        assert_eq!(
            first.rolling_stock_type,
            Some(RollingStockType::Locomotive(
                LocomotiveType::ElectricLocomotive
            ))
        );
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_railway_model.sql")
    )]
    async fn it_should_return_no_translations_for_a_missing_model(pool: sqlx::SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repo = SqliteRailwayModelRepository::new(&mut conn);

        let id =
            RailwayModelId::try_from("trn:railway-model:acme:missing").expect("valid model id");

        let result = repo
            .find_translations(&id)
            .await
            .expect("query should not fail");

        assert!(result.is_none());
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_railway_model.sql")
    )]
    async fn it_should_leave_out_missing_languages(pool: sqlx::SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repo = SqliteRailwayModelRepository::new(&mut conn);

        let id = RailwayModelId::try_from("trn:railway-model:acme:60100").expect("valid id");

        let translations = repo
            .find_translations(&id)
            .await
            .expect("query should not fail")
            .expect("model exists so translations envelope should exist");

        assert_eq!(translations.railway_model_id, id);
        assert_eq!(
            translations.description,
            LocalizedText::in_language(
                Language::English,
                "Locomotiva elettrica E.444.005 Tartaruga"
            )
        );
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_railway_model.sql")
    )]
    async fn it_should_change_no_other_language_on_edit(pool: sqlx::SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repo = SqliteRailwayModelRepository::new(&mut conn);
        let id = RailwayModelId::try_from("trn:railway-model:acme:60100").expect("valid id");
        let before = repo
            .find_translations(&id)
            .await
            .expect("query should not fail")
            .expect("model exists");

        let mut model = repo
            .find_by_id(&id, Language::Italian)
            .await
            .expect("query should not fail")
            .expect("model exists");
        model
            .update_description(Language::Italian, "Tartaruga".to_string())
            .expect("valid description");
        model.update_details(Language::Italian, "Dettagli".to_string());
        repo.save(&mut model).await.expect("save");
        model.update_details(Language::Italian, String::new());
        repo.save(&mut model).await.expect("save");

        let after = repo
            .find_translations(&id)
            .await
            .expect("query should not fail")
            .expect("model exists");
        assert_eq!(after.description.en, before.description.en);
        assert_eq!(after.description.it.as_deref(), Some("Tartaruga"));
        assert_eq!(after.details, before.details);

        model
            .update_texts(
                LocalizedText::in_language(Language::German, "Lok"),
                LocalizedText::default(),
            )
            .expect("valid texts");
        repo.save(&mut model).await.expect("save");
        let rows: Vec<String> = sqlx::query_scalar(
            "SELECT language_code FROM railway_model_translations WHERE railway_model_id = ?1",
        )
        .bind(&id)
        .fetch_all(&mut *conn)
        .await
        .expect("query translations");
        assert_eq!(rows, ["de"]);
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_railway_model.sql")
    )]
    async fn it_should_fall_back_for_each_text_on_its_own(pool: sqlx::SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");

        sqlx::query(
            "INSERT INTO railway_model_translations (railway_model_id, language_code, description, details) \
             VALUES (?1, 'de', 'Deutsche Beschreibung', 'Zusatz')",
        )
        .bind("trn:railway-model:acme:60100")
        .execute(&mut *conn)
        .await
        .expect("should insert the German translation");

        let mut repo = SqliteRailwayModelRepository::new(&mut conn);
        let id = RailwayModelId::try_from("trn:railway-model:acme:60100").expect("valid id");

        let translations = repo
            .find_translations(&id)
            .await
            .expect("query should not fail")
            .expect("model exists");

        assert_eq!(translations.details.de.as_deref(), Some("Zusatz"));
        assert_eq!(translations.details.en, None);

        let view = repo
            .find_view_by_id(&id, Language::Italian)
            .await
            .expect("query should not fail")
            .expect("model exists");
        assert_eq!(view.description_lang, Language::English);
        assert_eq!(view.details.as_deref(), Some("Zusatz"));
        assert_eq!(view.details_lang, Some(Language::German));
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_railway_model.sql")
    )]
    async fn it_should_read_back_a_new_rolling_stock_as_it_was(pool: sqlx::SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let added = add_rolling_stock(&mut conn, "trn:prototype:fs-e444").await;

        let model = load(&mut conn, Language::Italian).await;
        assert_eq!(model.rolling_stocks, vec![added]);
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_railway_model.sql")
    )]
    async fn it_should_return_texts_in_the_requested_language(pool: sqlx::SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        add_rolling_stock(&mut conn, "trn:prototype:fs-uic-x-1970").await;

        let italian = load_view(&mut conn, Language::Italian).await;
        assert_eq!(
            italian.livery.as_deref(),
            Some("Grigio nebbia / Blu orientale")
        );
        assert_eq!(italian.series.as_deref(), Some("Tipo 1970"));

        let german = load_view(&mut conn, Language::German).await;
        assert_eq!(
            german.livery.as_deref(),
            Some("Fog grey / Oriental blue"),
            "falls back to English"
        );
        assert_eq!(
            german.series.as_deref(),
            Some("Tipo 1970"),
            "falls back to the only language"
        );
        assert_eq!(german.livery_id, italian.livery_id);
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_railway_model.sql")
    )]
    async fn it_should_save_what_differs_from_the_prototype(pool: sqlx::SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        add_rolling_stock(&mut conn, "trn:prototype:fs-uic-x-1970").await;
        let view = load_view(&mut conn, Language::English).await;
        assert_eq!(view.service_level, Some(ServiceLevel::Second));

        let overrides = |service_level| RollingStockOverrides {
            service_level: Some(service_level),
            friendly_name: Some("Camilla".to_string()),
            ..Default::default()
        };
        update_rolling_stock(&mut conn, |rolling_stock| {
            rolling_stock.set_overrides(overrides(ServiceLevel::First))
        })
        .await;
        let view = load_view(&mut conn, Language::English).await;
        assert_eq!(view.service_level, Some(ServiceLevel::First));
        assert_eq!(view.friendly_name.as_deref(), Some("Camilla"));
        assert_eq!(view.own_values.service_level, Some(ServiceLevel::First));

        update_rolling_stock(&mut conn, |rolling_stock| {
            rolling_stock.set_overrides(overrides(ServiceLevel::Second))
        })
        .await;
        let view = load_view(&mut conn, Language::English).await;
        assert_eq!(view.service_level, Some(ServiceLevel::Second));
        assert_eq!(view.own_values.service_level, None);
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_railway_model.sql")
    )]
    async fn it_should_save_specifications_and_dcc(pool: sqlx::SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        add_rolling_stock(&mut conn, "trn:prototype:fs-e444").await;
        let radius = Radius::from_millimeters(dec!(420.5)).expect("valid radius");
        let patch = RollingStockSpecPatch {
            road_number: Some("RN200".to_string()),
            flywheel_fitted: Some(FeatureFlag::Yes),
            is_dummy: Some(true),
            minimum_radius: Some(radius),
            ..Default::default()
        };

        update_rolling_stock(&mut conn, |rolling_stock| {
            rolling_stock.apply_specifications(patch.clone());
            Ok(())
        })
        .await;
        let view = load_view(&mut conn, Language::English).await;
        let specifications = view.technical_specifications.expect("specifications");
        assert_eq!(view.road_number.as_deref(), Some("RN200"));
        assert_eq!(view.depot, None);
        assert!(view.is_dummy);
        assert_eq!(specifications.minimum_radius, Some(radius));
        assert_eq!(specifications.flywheel_fitted, Some(FeatureFlag::Yes));

        update_rolling_stock(&mut conn, |rolling_stock| {
            rolling_stock.apply_specifications(RollingStockSpecPatch {
                minimum_radius: None,
                is_dummy: None,
                ..patch
            });
            rolling_stock.apply_dcc(RollingStockDccPatch {
                control: Some(Control::DccSound),
                dcc_interface: Some(DccInterface::Plux22),
                length_over_buffers: LengthOverBuffers::new(Some(dec!(10)), Some(dec!(254))).ok(),
            });
            Ok(())
        })
        .await;
        let view = load_view(&mut conn, Language::English).await;
        let specifications = view.technical_specifications.expect("specifications");
        assert_eq!(specifications.minimum_radius, None);
        assert!(view.is_dummy, "kept when not given");
        assert_eq!(view.control, Some(Control::DccSound));
        assert_eq!(view.dcc_interface, Some(DccInterface::Plux22));
        let stored: (f64, f64) = sqlx::query_as(
            "SELECT length_millimeters, length_inches FROM rolling_stocks WHERE id = ?1",
        )
        .bind(&view.id)
        .fetch_one(&mut *conn)
        .await
        .expect("should read the length");
        assert_eq!(stored, (254.0, 10.0));
    }
}
