use crate::catalog::domain::railway_model::RailwayModelEvent;
use crate::catalog::domain::railway_model::railway_model_translation::{
    RailwayModelTranslationEntry, RailwayModelTranslations,
};
use crate::catalog::domain::railway_model::{
    RailwayModel, RailwayModelId, RailwayModelParams, RailwayModelRepository, RailwayModelUowExt,
    RollingStock, RollingStockCategory, RollingStockId, RollingStockParams,
};
use crate::catalog::domain::railway_model::{
    RailwayModelView, RollingStockRailway, RollingStockView,
};
use crate::catalog::domain::scale::Scale;
use crate::catalog::infrastructure::entities::{RailwayModelRow, RollingStockRow};
use crate::catalog::infrastructure::mappers::{
    reconstruct_length_over_buffers, reconstruct_technical_specifications,
};
use crate::core::domain::{Language, domain_error::DomainError};
use crate::core::infrastructure::unit_of_work::SqliteUnitOfWork;
use crate::search::infrastructure::rebuild_search_index;
use chrono::TimeZone;
use rust_decimal::prelude::ToPrimitive;
use sqlx::SqliteConnection;
use sqlx::{QueryBuilder, Row};
use uuid::Uuid;

/// An SQLite-specific implementation of the `RailwayModelRepository`.
///
/// It holds a mutable reference to a connection, which in this architecture
/// is provided by the `SqliteUnitOfWork`'s active transaction.
pub struct SqliteRailwayModelRepository<'conn> {
    /// A mutable reference to the database connection/executor.
    executor: &'conn mut SqliteConnection,
}

enum PatchRoute {
    RailwayCompany,
    FullSpecifications,
    DccAndLength,
    SingleField {
        column: &'static str,
        key: &'static str,
    },
    Category,
    Identification,
    Ignore,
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
    /// Uses COALESCE double-LEFT-JOIN to resolve description/details in `lang`,
    /// falling back to English, then to any other language, when the requested one is absent.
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
                COALESCE(t_req.language_code, t_any.language_code, 'en') AS resolved_lang,
                COALESCE(t_req.description,  t_any.description)          AS description,
                COALESCE(t_req.details,      t_any.details)               AS details,
                rm.power_method,
                rm.scale,
                rm.epoch,
                rm.category,
                rm.delivery_date,
                rm.availability_status,
                rm.created_at,
                rm.updated_at,
                rm.version
            FROM railway_models AS rm
            JOIN manufacturers AS m ON m.id = rm.manufacturer_id
            LEFT JOIN railway_model_translations AS t_req
                ON t_req.railway_model_id = rm.id AND t_req.language_code = ?1
            LEFT JOIN railway_model_translations AS t_any
                ON t_any.railway_model_id = rm.id AND t_any.language_code = (
                    SELECT language_code FROM railway_model_translations
                    WHERE railway_model_id = rm.id
                    ORDER BY language_code <> 'en', language_code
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

    /// Fetch rolling stocks for a given railway model id.
    async fn select_rolling_stocks_by_id(
        &mut self,
        railway_model_id: &RailwayModelId,
    ) -> Result<Vec<RollingStockRow>, DomainError> {
        let sql = r#"
            SELECT 
                rs.id, 
                rs.railway_model_id, 
                rs.category, 
                rs.railway_company_id,
                rc.name as railway_company_name, 
                rc.country_code as railway_company_country_code,
                rs.prototype_id,
                rs.livery, 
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
                rs.series_code, 
                rs.friendly_name, 
                rs.road_number, 
                rs.series, 
                rs.depot, 
                rs.electric_multiple_unit_type, 
                rs.freight_car_type, 
                rs.locomotive_type, 
                rs.passenger_car_type, 
                rs.railcar_type, 
                rs.service_level, 
                rs.dcc_interface, 
                rs.control, 
                rs.is_dummy 
            FROM rolling_stocks AS rs
            JOIN railway_companies AS rc ON rs.railway_company_id = rc.id
            WHERE rs.railway_model_id = ?1
            ORDER BY rs.id"#;

        let rows = sqlx::query_as::<_, RollingStockRow>(sql)
            .bind(railway_model_id)
            .fetch_all(&mut *self.executor)
            .await
            .map_err(DomainError::from)?;

        Ok(rows)
    }

    /// Apply a minimal patch update to a rolling stock row from a `changed` JSON object.
    ///
    /// Detects the patch type from the keys present in `changed`:
    /// - Only `railway_company_id` → railway company patch (1 column)
    /// - `series_code` but no `flywheel_fitted` → identification patch (4 columns)
    /// - `series_code` with `flywheel_fitted` → full specifications patch (14 columns)
    async fn update_single_optional_text_field(
        &mut self,
        rolling_stock_id: &RollingStockId,
        column: &str,
        value: Option<&str>,
    ) -> Result<(), DomainError> {
        let query = match column {
            "locomotive_type" => "UPDATE rolling_stocks SET locomotive_type = ?1 WHERE id = ?2",
            "freight_car_type" => "UPDATE rolling_stocks SET freight_car_type = ?1 WHERE id = ?2",
            "passenger_car_type" => {
                "UPDATE rolling_stocks SET passenger_car_type = ?1 WHERE id = ?2"
            }
            "electric_multiple_unit_type" => {
                "UPDATE rolling_stocks SET electric_multiple_unit_type = ?1 WHERE id = ?2"
            }
            "railcar_type" => "UPDATE rolling_stocks SET railcar_type = ?1 WHERE id = ?2",
            "service_level" => "UPDATE rolling_stocks SET service_level = ?1 WHERE id = ?2",
            _ => {
                return Err(DomainError::validation(format!(
                    "unsupported rolling-stock column update: {column}"
                )));
            }
        };

        let result = sqlx::query(query)
            .bind(value)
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

    fn detect_patch_route(map: &serde_json::Map<String, serde_json::Value>) -> PatchRoute {
        if map.contains_key("railway_company_id") {
            PatchRoute::RailwayCompany
        } else if map.contains_key("series_code") && map.contains_key("flywheel_fitted") {
            PatchRoute::FullSpecifications
        } else if map.contains_key("dcc_interface") || map.contains_key("dcc_length_mm") {
            PatchRoute::DccAndLength
        } else if map.contains_key("locomotive_type") {
            PatchRoute::SingleField {
                column: "locomotive_type",
                key: "locomotive_type",
            }
        } else if map.contains_key("freight_car_type") {
            PatchRoute::SingleField {
                column: "freight_car_type",
                key: "freight_car_type",
            }
        } else if map.contains_key("passenger_car_type") {
            PatchRoute::SingleField {
                column: "passenger_car_type",
                key: "passenger_car_type",
            }
        } else if map.contains_key("electric_multiple_unit_type") {
            PatchRoute::SingleField {
                column: "electric_multiple_unit_type",
                key: "electric_multiple_unit_type",
            }
        } else if map.contains_key("railcar_type") {
            PatchRoute::SingleField {
                column: "railcar_type",
                key: "railcar_type",
            }
        } else if map.contains_key("service_level") {
            PatchRoute::SingleField {
                column: "service_level",
                key: "service_level",
            }
        } else if map.contains_key("rolling_stock_category") {
            PatchRoute::Category
        } else if map.contains_key("series_code") {
            PatchRoute::Identification
        } else {
            PatchRoute::Ignore
        }
    }

    async fn apply_railway_company_patch(
        &mut self,
        rolling_stock_id: &RollingStockId,
        map: &serde_json::Map<String, serde_json::Value>,
    ) -> Result<(), DomainError> {
        let company_id = map
            .get("railway_company_id")
            .and_then(|v| v.as_str())
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| {
                DomainError::validation("railway_company_id must be a non-empty string".to_string())
            })?;
        let result = sqlx::query("UPDATE rolling_stocks SET railway_company_id = ?1 WHERE id = ?2")
            .bind(company_id)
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

    async fn apply_full_specifications_patch(
        &mut self,
        rolling_stock_id: &RollingStockId,
        map: &serde_json::Map<String, serde_json::Value>,
    ) -> Result<(), DomainError> {
        let mut query = QueryBuilder::<sqlx::Sqlite>::new("UPDATE rolling_stocks SET ");
        let mut has_update = false;
        let columns = [
            ("series_code", "series_code"),
            ("road_number", "road_number"),
            ("livery", "livery"),
            ("depot", "depot"),
            ("series", "series"),
            ("friendly_name", "friendly_name"),
            ("flywheel_fitted", "technical_flywheel_fitted"),
            ("body_shell", "technical_body_shell"),
            ("chassis", "technical_chassis"),
            ("interior_lights", "technical_interior_lights"),
            ("lights", "technical_lights"),
            ("sprung_buffers", "technical_sprung_buffers"),
            ("dcc_interface", "dcc_interface"),
            ("control", "control"),
            ("coupling_socket", "technical_coupling_socket"),
            ("close_couplers", "technical_coupling_close_couplers"),
            ("digital_shunting", "technical_coupling_digital_shunting"),
        ];

        for (key, column) in columns {
            if let Some(value) = map.get(key) {
                if has_update {
                    query.push(", ");
                }
                let text = value.as_str();
                query.push(column).push(" = ").push_bind(text);
                has_update = true;
            }
        }

        if let Some(value) = map.get("is_dummy") {
            if has_update {
                query.push(", ");
            }
            let is_dummy = value.as_bool();
            query.push("is_dummy = ").push_bind(is_dummy);
            has_update = true;
        }

        if let Some(value) = map.get("minimum_radius") {
            if has_update {
                query.push(", ");
            }
            query
                .push("technical_minimum_radius_mm = ")
                .push_bind(parse_patch_millimeters("minimum_radius", value)?);
            has_update = true;
        }

        if !has_update {
            return Ok(());
        }

        query.push(" WHERE id = ").push_bind(rolling_stock_id);
        let result = query
            .build()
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

    async fn apply_dcc_and_length_patch(
        &mut self,
        rolling_stock_id: &RollingStockId,
        map: &serde_json::Map<String, serde_json::Value>,
    ) -> Result<(), DomainError> {
        let mut query = QueryBuilder::<sqlx::Sqlite>::new("UPDATE rolling_stocks SET ");
        let mut has_update = false;

        if let Some(value) = map.get("dcc_control") {
            if has_update {
                query.push(", ");
            }
            let control = value.as_str();
            query.push("control = ").push_bind(control);
            has_update = true;
        }

        if let Some(value) = map.get("dcc_interface") {
            if has_update {
                query.push(", ");
            }
            let dcc_interface = value.as_str();
            query.push("dcc_interface = ").push_bind(dcc_interface);
            has_update = true;
        }

        if let Some(value) = map.get("dcc_length_mm") {
            let length_mm = parse_patch_millimeters("dcc_length_mm", value)?;

            if has_update {
                query.push(", ");
            }
            let length_inches = length_mm.map(|length| (length / 25.4 * 10000.0).round() / 10000.0);
            query
                .push("length_millimeters = ")
                .push_bind(length_mm)
                .push(", length_inches = ")
                .push_bind(length_inches);
            has_update = true;
        }

        if !has_update {
            return Ok(());
        }

        query.push(" WHERE id = ").push_bind(rolling_stock_id);
        let result = query
            .build()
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

    async fn apply_category_patch(
        &mut self,
        rolling_stock_id: &RollingStockId,
        map: &serde_json::Map<String, serde_json::Value>,
    ) -> Result<(), DomainError> {
        let category = map
            .get("rolling_stock_category")
            .and_then(|v| v.as_str())
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| {
                DomainError::validation(
                    "rolling_stock_category must be a non-empty string".to_string(),
                )
            })?;

        let result = sqlx::query("UPDATE rolling_stocks SET category = ?1 WHERE id = ?2")
            .bind(category)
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

    async fn apply_identification_patch(
        &mut self,
        rolling_stock_id: &RollingStockId,
        map: &serde_json::Map<String, serde_json::Value>,
    ) -> Result<(), DomainError> {
        let mut query = QueryBuilder::<sqlx::Sqlite>::new("UPDATE rolling_stocks SET ");
        let mut has_update = false;

        for (key, column) in [
            ("series_code", "series_code"),
            ("road_number", "road_number"),
            ("livery", "livery"),
            ("depot", "depot"),
        ] {
            if let Some(value) = map.get(key) {
                if has_update {
                    query.push(", ");
                }
                if key == "series_code" {
                    let series_code = value.as_str().ok_or_else(|| {
                        DomainError::validation("series_code must be a string".to_string())
                    })?;
                    if series_code.trim().is_empty() {
                        return Err(DomainError::validation(
                            "series_code must not be empty".to_string(),
                        ));
                    }
                    query.push(column).push(" = ").push_bind(series_code);
                } else {
                    let text = value.as_str();
                    query.push(column).push(" = ").push_bind(text);
                }
                has_update = true;
            }
        }

        if !has_update {
            return Ok(());
        }

        query.push(" WHERE id = ").push_bind(rolling_stock_id);
        let result = query
            .build()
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

    async fn update_rolling_stock_from_patch(
        &mut self,
        rolling_stock_id: &RollingStockId,
        changed: &serde_json::Value,
    ) -> Result<(), DomainError> {
        let map = match changed {
            serde_json::Value::Object(m) => m,
            _ => return Ok(()),
        };

        match Self::detect_patch_route(map) {
            PatchRoute::RailwayCompany => {
                self.apply_railway_company_patch(rolling_stock_id, map)
                    .await?;
            }
            PatchRoute::FullSpecifications => {
                self.apply_full_specifications_patch(rolling_stock_id, map)
                    .await?;
            }
            PatchRoute::DccAndLength => {
                self.apply_dcc_and_length_patch(rolling_stock_id, map)
                    .await?;
            }
            PatchRoute::SingleField { column, key } => {
                let value = map.get(key).and_then(|v| v.as_str());
                self.update_single_optional_text_field(rolling_stock_id, column, value)
                    .await?;
            }
            PatchRoute::Category => {
                self.apply_category_patch(rolling_stock_id, map).await?;
            }
            PatchRoute::Identification => {
                self.apply_identification_patch(rolling_stock_id, map)
                    .await?;
            }
            PatchRoute::Ignore => {}
        }

        Ok(())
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

        // Insert the EN translation for description/details
        sqlx::query(
            r#"INSERT INTO railway_model_translations (railway_model_id, language_code, description, details)
               VALUES (?1, 'en', ?2, ?3)"#,
        )
        .bind(&id)
        .bind(&railway_model.description)
        .bind(&railway_model.details)
        .execute(&mut *self.executor)
        .await
        .map_err(DomainError::from)?;

        Ok(id)
    }

    /// Inserts a new rolling stock into the database.
    async fn insert_rolling_stock(
        &mut self,
        id: &RollingStockId,
        railway_model_id: &RailwayModelId,
        rolling_stock: &RollingStockParams,
    ) -> Result<(), DomainError> {
        let length_inches = rolling_stock
            .length_over_buffers()
            .and_then(|length| length.inches())
            .and_then(|length| length.quantity().to_f64());
        let length_millimeters = rolling_stock
            .length_over_buffers()
            .and_then(|length| length.millimeters())
            .and_then(|length| length.quantity().to_f64());
        let technical_minimum_radius_mm = rolling_stock
            .technical_specifications()
            .and_then(|specifications| specifications.minimum_radius)
            .map(|radius| radius.value().quantity())
            .and_then(|radius| radius.to_f64());

        let (
            technical_coupling,
            technical_flywheel_fitted,
            technical_body_shell,
            technical_chassis,
            technical_interior_lights,
            technical_lights,
            technical_sprung_buffers,
        ) = if let Some(tech_specs) = rolling_stock.technical_specifications() {
            (
                tech_specs.coupling,
                tech_specs.flywheel_fitted,
                tech_specs.body_shell,
                tech_specs.chassis,
                tech_specs.interior_lights,
                tech_specs.lights,
                tech_specs.sprung_buffers,
            )
        } else {
            (None, None, None, None, None, None, None)
        };

        let (
            technical_coupling_socket,
            technical_coupling_close_couplers,
            technical_coupling_digital_shunting,
        ) = if let Some(coupling) = technical_coupling {
            (
                coupling.socket(),
                coupling.close_couplers(),
                coupling.digital_shunting(),
            )
        } else {
            (None, None, None)
        };

        match rolling_stock {
            RollingStockParams::ElectricMultipleUnitParams {
                railway_company_id,
                livery,
                length_over_buffers: _,
                technical_specifications: _,
                friendly_name,
                series_code,
                road_number,
                series,
                depot,
                electric_multiple_unit_type,
                dcc_interface,
                control,
                is_dummy,
            } => {
                let insert_cmd = r#"                
                    INSERT INTO rolling_stocks (
                        id, railway_model_id, category, railway_company_id, livery,
                        length_inches, length_millimeters, technical_minimum_radius_mm, 
                        technical_coupling_socket, technical_coupling_close_couplers, technical_coupling_digital_shunting,
                        technical_flywheel_fitted, technical_body_shell, technical_chassis, technical_interior_lights,
                        technical_lights, technical_sprung_buffers, series_code, friendly_name,
                        road_number, series, depot, electric_multiple_unit_type, dcc_interface, control, is_dummy
                    ) VALUES (
                        ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21, ?22, ?23, ?24, ?25, ?26
                    );"#;

                sqlx::query(insert_cmd)
                    .bind(id)
                    .bind(railway_model_id)
                    .bind(RollingStockCategory::ElectricMultipleUnit)
                    .bind(railway_company_id)
                    .bind(livery)
                    .bind(length_inches)
                    .bind(length_millimeters)
                    .bind(technical_minimum_radius_mm)
                    .bind(technical_coupling_socket)
                    .bind(technical_coupling_close_couplers)
                    .bind(technical_coupling_digital_shunting)
                    .bind(technical_flywheel_fitted)
                    .bind(technical_body_shell)
                    .bind(technical_chassis)
                    .bind(technical_interior_lights)
                    .bind(technical_lights)
                    .bind(technical_sprung_buffers)
                    .bind(series_code)
                    .bind(friendly_name)
                    .bind(road_number)
                    .bind(series)
                    .bind(depot)
                    .bind(electric_multiple_unit_type)
                    .bind(dcc_interface)
                    .bind(control)
                    .bind(is_dummy)
                    .execute(&mut *self.executor)
                    .await
                    .map_err(DomainError::from)?;
            }
            RollingStockParams::LocomotiveParams {
                railway_company_id,
                livery,
                length_over_buffers: _,
                technical_specifications: _,
                friendly_name,
                series_code,
                road_number,
                series,
                depot,
                locomotive_type,
                dcc_interface,
                control,
                is_dummy,
            } => {
                let insert_cmd = r#"
                    INSERT INTO rolling_stocks (
                        id, railway_model_id, category, railway_company_id, livery,
                        length_inches, length_millimeters, technical_minimum_radius_mm, 
                        technical_coupling_socket, technical_coupling_close_couplers, technical_coupling_digital_shunting,
                        technical_flywheel_fitted, technical_body_shell, technical_chassis, technical_interior_lights,
                        technical_lights, technical_sprung_buffers, series_code, friendly_name,
                        road_number, series, depot, locomotive_type, dcc_interface, control, is_dummy
                    ) VALUES (
                        ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21, ?22, ?23, ?24, ?25, ?26
                    );"#;
                sqlx::query(insert_cmd)
                    .bind(id)
                    .bind(railway_model_id)
                    .bind(RollingStockCategory::Locomotive)
                    .bind(railway_company_id)
                    .bind(livery)
                    .bind(length_inches)
                    .bind(length_millimeters)
                    .bind(technical_minimum_radius_mm)
                    .bind(technical_coupling_socket)
                    .bind(technical_coupling_close_couplers)
                    .bind(technical_coupling_digital_shunting)
                    .bind(technical_flywheel_fitted)
                    .bind(technical_body_shell)
                    .bind(technical_chassis)
                    .bind(technical_interior_lights)
                    .bind(technical_lights)
                    .bind(technical_sprung_buffers)
                    .bind(series_code)
                    .bind(friendly_name)
                    .bind(road_number)
                    .bind(series)
                    .bind(depot)
                    .bind(locomotive_type)
                    .bind(dcc_interface)
                    .bind(control)
                    .bind(is_dummy)
                    .execute(&mut *self.executor)
                    .await
                    .map_err(DomainError::from)?;
            }
            RollingStockParams::PassengerCarParams {
                railway_company_id,
                livery,
                length_over_buffers: _,
                technical_specifications: _,
                friendly_name,
                series_code,
                road_number,
                series,
                passenger_car_type,
                service_level,
            } => {
                let insert_cmd = r#"
                    INSERT INTO rolling_stocks (
                        id, railway_model_id, category, railway_company_id, livery,
                        length_inches, length_millimeters, technical_minimum_radius_mm, 
                        technical_coupling_socket, technical_coupling_close_couplers, technical_coupling_digital_shunting,
                        technical_flywheel_fitted, technical_body_shell, technical_chassis, technical_interior_lights,
                        technical_lights, technical_sprung_buffers, series_code, friendly_name,
                        road_number, series, passenger_car_type, service_level
                    ) VALUES (
                        ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21, ?22, ?23
                    );"#;
                sqlx::query(insert_cmd)
                    .bind(id)
                    .bind(railway_model_id)
                    .bind(RollingStockCategory::PassengerCar)
                    .bind(railway_company_id)
                    .bind(livery)
                    .bind(length_inches)
                    .bind(length_millimeters)
                    .bind(technical_minimum_radius_mm)
                    .bind(technical_coupling_socket)
                    .bind(technical_coupling_close_couplers)
                    .bind(technical_coupling_digital_shunting)
                    .bind(technical_flywheel_fitted)
                    .bind(technical_body_shell)
                    .bind(technical_chassis)
                    .bind(technical_interior_lights)
                    .bind(technical_lights)
                    .bind(technical_sprung_buffers)
                    .bind(series_code)
                    .bind(friendly_name)
                    .bind(road_number)
                    .bind(series)
                    .bind(passenger_car_type)
                    .bind(service_level)
                    .execute(&mut *self.executor)
                    .await
                    .map_err(DomainError::from)?;
            }
            RollingStockParams::FreightCarParams {
                railway_company_id,
                livery,
                length_over_buffers: _,
                technical_specifications: _,
                friendly_name,
                series_code,
                series,
                road_number,
                freight_car_type,
            } => {
                let insert_cmd = r#"
                    INSERT INTO rolling_stocks (
                        id, railway_model_id, category, railway_company_id, livery,
                        length_inches, length_millimeters, technical_minimum_radius_mm,
                        technical_coupling_socket, technical_coupling_close_couplers, technical_coupling_digital_shunting,
                        technical_flywheel_fitted, technical_body_shell, technical_chassis, technical_interior_lights,
                        technical_lights, technical_sprung_buffers, series_code, series, friendly_name,
                        road_number, freight_car_type
                    ) VALUES (
                        ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21, ?22
                    );"#;
                sqlx::query(insert_cmd)
                    .bind(id)
                    .bind(railway_model_id)
                    .bind(RollingStockCategory::FreightCar)
                    .bind(railway_company_id)
                    .bind(livery)
                    .bind(length_inches)
                    .bind(length_millimeters)
                    .bind(technical_minimum_radius_mm)
                    .bind(technical_coupling_socket)
                    .bind(technical_coupling_close_couplers)
                    .bind(technical_coupling_digital_shunting)
                    .bind(technical_flywheel_fitted)
                    .bind(technical_body_shell)
                    .bind(technical_chassis)
                    .bind(technical_interior_lights)
                    .bind(technical_lights)
                    .bind(technical_sprung_buffers)
                    .bind(series_code)
                    .bind(series)
                    .bind(friendly_name)
                    .bind(road_number)
                    .bind(freight_car_type)
                    .execute(&mut *self.executor)
                    .await
                    .map_err(DomainError::from)?;
            }
            RollingStockParams::RailcarParams {
                railway_company_id,
                livery,
                length_over_buffers: _,
                technical_specifications: _,
                friendly_name,
                series_code,
                road_number,
                series,
                depot,
                railcar_type,
                dcc_interface,
                control,
                is_dummy,
            } => {
                let insert_cmd = r#"
                INSERT INTO rolling_stocks (
                    id, railway_model_id, category, railway_company_id, livery,
                    length_inches, length_millimeters, technical_minimum_radius_mm, 
                    technical_coupling_socket, technical_coupling_close_couplers, technical_coupling_digital_shunting,
                    technical_flywheel_fitted, technical_body_shell, technical_chassis, technical_interior_lights,
                    technical_lights, technical_sprung_buffers, series_code, friendly_name,
                    road_number, series, depot, railcar_type, dcc_interface, control, is_dummy
                ) VALUES (
                    ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21, ?22, ?23, ?24, ?25, ?26
                );"#;
                sqlx::query(insert_cmd)
                    .bind(id)
                    .bind(railway_model_id)
                    .bind(RollingStockCategory::Railcar)
                    .bind(railway_company_id)
                    .bind(livery)
                    .bind(length_inches)
                    .bind(length_millimeters)
                    .bind(technical_minimum_radius_mm)
                    .bind(technical_coupling_socket)
                    .bind(technical_coupling_close_couplers)
                    .bind(technical_coupling_digital_shunting)
                    .bind(technical_flywheel_fitted)
                    .bind(technical_body_shell)
                    .bind(technical_chassis)
                    .bind(technical_interior_lights)
                    .bind(technical_lights)
                    .bind(technical_sprung_buffers)
                    .bind(series_code)
                    .bind(friendly_name)
                    .bind(road_number)
                    .bind(series)
                    .bind(depot)
                    .bind(railcar_type)
                    .bind(dcc_interface)
                    .bind(control)
                    .bind(is_dummy)
                    .execute(&mut *self.executor)
                    .await
                    .map_err(DomainError::from)?;
            }
        }
        Ok(())
    }

    async fn apply_railway_model_created(
        &mut self,
        params: &RailwayModelParams,
    ) -> Result<(), DomainError> {
        let railway_model_id = self.insert_railway_model(params).await?;
        for rolling_stock in &params.rolling_stocks {
            let rs_id = RollingStockId::from_uuid(&Uuid::new_v4());
            self.insert_rolling_stock(&rs_id, &railway_model_id, rolling_stock)
                .await?;
        }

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

    async fn apply_rolling_stock_added(
        &mut self,
        railway_model_id: &RailwayModelId,
        rolling_stock_id: &RollingStockId,
        rolling_stock_params: &RollingStockParams,
    ) -> Result<(), DomainError> {
        self.insert_rolling_stock(rolling_stock_id, railway_model_id, rolling_stock_params)
            .await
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

    async fn apply_rolling_stock_updated(
        &mut self,
        rolling_stock_id: &RollingStockId,
        changed: &serde_json::Value,
    ) -> Result<(), DomainError> {
        self.update_rolling_stock_from_patch(rolling_stock_id, changed)
            .await
    }

    fn map_rolling_stock_row_to_view(cr: RollingStockRow) -> RollingStockView {
        let railway = RollingStockRailway {
            railway_company_id: cr.railway_company_id.clone(),
            display: cr.railway_company_name.clone(),
            country_code: cr.railway_company_country_code.clone(),
        };

        let length_over_buffer = reconstruct_length_over_buffers(&cr);
        let technical_specifications = reconstruct_technical_specifications(&cr);

        match cr.category {
            RollingStockCategory::Locomotive => RollingStockView::Locomotive {
                id: cr.id,
                railway,
                prototype_id: cr.prototype_id,
                livery: cr.livery,
                length_over_buffer,
                technical_specifications,
                friendly_name: cr.friendly_name,
                series_code: cr.series_code,
                road_number: cr.road_number,
                series: cr.series,
                depot: cr.depot,
                locomotive_type: cr.locomotive_type.unwrap_or_default(),
                dcc_interface: cr.dcc_interface,
                control: cr.control,
                is_dummy: cr.is_dummy,
            },
            RollingStockCategory::FreightCar => RollingStockView::FreightCar {
                id: cr.id,
                railway,
                prototype_id: cr.prototype_id,
                livery: cr.livery,
                length_over_buffer,
                technical_specifications,
                friendly_name: cr.friendly_name,
                series_code: cr.series_code,
                road_number: cr.road_number,
                freight_car_type: cr.freight_car_type,
            },
            RollingStockCategory::PassengerCar => RollingStockView::PassengerCar {
                id: cr.id,
                railway,
                prototype_id: cr.prototype_id,
                livery: cr.livery,
                length_over_buffer,
                technical_specifications,
                friendly_name: cr.friendly_name,
                series_code: cr.series_code,
                road_number: cr.road_number,
                series: cr.series,
                passenger_car_type: cr.passenger_car_type,
                service_level: cr.service_level,
            },
            RollingStockCategory::ElectricMultipleUnit => RollingStockView::ElectricMultipleUnit {
                id: cr.id,
                railway,
                prototype_id: cr.prototype_id,
                livery: cr.livery,
                length_over_buffer,
                technical_specifications,
                friendly_name: cr.friendly_name,
                series_code: cr.series_code,
                road_number: cr.road_number,
                series: cr.series,
                depot: cr.depot,
                electric_multiple_unit_type: cr.electric_multiple_unit_type.unwrap_or_default(),
                dcc_interface: cr.dcc_interface,
                control: cr.control,
                is_dummy: cr.is_dummy,
            },
            RollingStockCategory::Railcar => RollingStockView::Railcar {
                id: cr.id,
                railway,
                prototype_id: cr.prototype_id,
                livery: cr.livery,
                length_over_buffer,
                technical_specifications,
                friendly_name: cr.friendly_name,
                series_code: cr.series_code,
                road_number: cr.road_number,
                series: cr.series,
                depot: cr.depot,
                railcar_type: cr.railcar_type.unwrap_or_default(),
                dcc_interface: cr.dcc_interface,
                control: cr.control,
                is_dummy: cr.is_dummy,
            },
        }
    }
}

#[async_trait::async_trait]
impl<'conn> RailwayModelRepository for SqliteRailwayModelRepository<'conn> {
    async fn create(&mut self, params: &RailwayModelParams) -> Result<RailwayModelId, DomainError> {
        let railway_model_id = self.insert_railway_model(params).await?;

        for rs in params.rolling_stocks.iter() {
            let rs_id = RollingStockId::from_uuid(&Uuid::new_v4());
            self.insert_rolling_stock(&rs_id, &railway_model_id, rs)
                .await?;
        }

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
            let child_rows = self.select_rolling_stocks_by_id(id).await?;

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
            let child_rows = self.select_rolling_stocks_by_id(id).await?;
            let rolling_stock_views = child_rows
                .into_iter()
                .map(Self::map_rolling_stock_row_to_view)
                .collect::<Vec<_>>();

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

            let lang = Language::try_from(row.resolved_lang.as_str()).unwrap_or(Language::English);

            let details_lang = row.details.as_ref().map(|_| lang);

            let view = RailwayModelView {
                id: row.id,
                manufacturer,
                product_code: row.product_code,
                description: row.description.unwrap_or_default(),
                description_lang: lang,
                details: row.details,
                details_lang,
                power_method: row.power_method,
                scale: row.scale,
                epoch: row.epoch,
                category: row.category,
                delivery_date: row.delivery_date,
                availability_status: row.availability_status,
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
                    self.apply_railway_model_created(&params).await?;
                    search_changed = true;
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
                    rolling_stock_id,
                    rolling_stock_params,
                    ..
                } => {
                    self.apply_rolling_stock_added(
                        &railway_model_id,
                        &rolling_stock_id,
                        &rolling_stock_params,
                    )
                    .await?;
                    search_changed = true;
                }
                RailwayModelEvent::RollingStockRemoved {
                    rolling_stock_id, ..
                } => {
                    self.apply_rolling_stock_removed(&rolling_stock_id).await?;
                    search_changed = true;
                }
                RailwayModelEvent::RollingStockUpdated {
                    rolling_stock_id,
                    changed,
                    ..
                } => {
                    self.apply_rolling_stock_updated(&rolling_stock_id, &changed)
                        .await?;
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

        let mut en: Option<RailwayModelTranslationEntry> = None;
        let mut it: Option<RailwayModelTranslationEntry> = None;

        for row in rows {
            let lang_code: String = row.get("language_code");
            let description: Option<String> = row.get("description");
            let details: Option<String> = row.get("details");
            let entry = RailwayModelTranslationEntry {
                description,
                details,
            };
            match lang_code.as_str() {
                "en" => en = Some(entry),
                "it" => it = Some(entry),
                _ => {}
            }
        }

        Ok(Some(RailwayModelTranslations {
            railway_model_id: id.clone(),
            en,
            it,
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

/// Read an optional millimeters value from a rolling stock patch; `null` clears the column.
fn parse_patch_millimeters(
    field: &str,
    value: &serde_json::Value,
) -> Result<Option<f64>, DomainError> {
    let parsed = match value {
        serde_json::Value::Null => return Ok(None),
        serde_json::Value::Number(number) => number.as_f64(),
        serde_json::Value::String(text) => text.parse::<f64>().ok(),
        _ => None,
    };
    let parsed = parsed
        .ok_or_else(|| DomainError::validation(format!("{field} must be a finite number")))?;
    if !parsed.is_finite() || parsed < 0.0 {
        return Err(DomainError::validation(format!(
            "{field} must be non-negative and finite"
        )));
    }
    Ok(Some(parsed))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::domain::manufacturer::ManufacturerId;
    use crate::catalog::domain::railway_company::RailwayCompanyId;
    use crate::catalog::domain::railway_model::AvailabilityStatus;
    use crate::catalog::domain::railway_model::Control;
    use crate::catalog::domain::railway_model::DccInterface;
    use crate::catalog::domain::railway_model::LengthOverBuffers;
    use crate::catalog::domain::railway_model::LocalizedField;
    use crate::catalog::domain::railway_model::Radius;
    use crate::catalog::domain::railway_model::RailwayModel;
    use crate::catalog::domain::railway_model::RailwayModelEvent;
    use crate::catalog::domain::railway_model::RollingStockId;
    use crate::catalog::domain::railway_model::RollingStockParams;
    use crate::catalog::domain::railway_model::TechnicalSpecifications;
    use crate::catalog::domain::railway_model::{
        Category, DeliveryDate, Epoch, PowerMethod, ProductCode, ServiceLevel,
    };
    use crate::catalog::domain::railway_model::{
        ElectricMultipleUnitType, FreightCarType, LocomotiveType, PassengerCarType, RailcarType,
    };
    use crate::catalog::domain::scale::Scale;
    use crate::core::domain::Language;
    use chrono::Utc;
    use pretty_assertions::assert_eq;
    use rust_decimal_macros::dec;
    use serde_json::json;
    use sqlx::Row;
    use uuid::Uuid;

    const TEST_RAILWAY_MODEL_ID: &str = "trn:railway-model:acme:1234";
    const RAILWAY_MODEL_QUERY: &str = r#"
                SELECT *
                FROM railway_models
                WHERE id = ?1
            "#;
    const ROLLING_STOCK_QUERY: &str = r#"
                SELECT *
                FROM rolling_stocks
                WHERE railway_model_id = ?1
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
            rolling_stocks: vec![],
            pending_events: vec![],
        }
    }

    fn make_locomotive_params(is_dummy: bool) -> RollingStockParams {
        RollingStockParams::LocomotiveParams {
            railway_company_id: RailwayCompanyId::try_from("trn:railway-company:fs").unwrap(),
            livery: Some("Blue".to_string()),
            length_over_buffers: None,
            technical_specifications: None,
            friendly_name: "Blue Loco".to_string(),
            series_code: Some("SC".to_string()),
            road_number: "RN100".to_string(),
            series: Some("S1".to_string()),
            depot: Some("Depot".to_string()),
            locomotive_type: LocomotiveType::DieselLocomotive,
            dcc_interface: Some(DccInterface::Nem652),
            control: Some(Control::DccReady),
            is_dummy,
        }
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_railway_model.sql")
    )]
    async fn save_updates_availability_status_from_event(pool: sqlx::SqlitePool) {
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
    async fn save_updates_scale_epoch_category_and_delivery_date_from_event(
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
    async fn save_clears_delivery_date_when_patch_contains_null(pool: sqlx::SqlitePool) {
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
    async fn save_returns_validation_error_for_invalid_scale_patch(pool: sqlx::SqlitePool) {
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
    async fn save_ignores_non_object_patch_for_model_update(pool: sqlx::SqlitePool) {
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
    async fn save_upserts_translation_from_event(pool: sqlx::SqlitePool) {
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
    async fn save_adds_rolling_stock_from_event(pool: sqlx::SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repo = SqliteRailwayModelRepository::new(&mut conn);

        let mut aggregate = make_test_aggregate("trn:railway-model:acme:60100");
        let rolling_stock_id = RollingStockId::from_uuid(&Uuid::new_v4());
        let params = RollingStockParams::LocomotiveParams {
            railway_company_id: RailwayCompanyId::try_from("trn:railway-company:fs")
                .expect("railway company id"),
            livery: Some("Test Livery".to_string()),
            length_over_buffers: None,
            technical_specifications: None,
            friendly_name: "Test Locomotive".to_string(),
            series_code: Some("TST".to_string()),
            road_number: "001".to_string(),
            series: None,
            depot: None,
            locomotive_type: LocomotiveType::ElectricLocomotive,
            dcc_interface: None,
            control: None,
            is_dummy: false,
        };

        aggregate.push_event(RailwayModelEvent::RollingStockAdded {
            event_id: Uuid::new_v4(),
            railway_model_id: aggregate.id.clone(),
            timestamp: Utc::now().naive_utc(),
            rolling_stock_id: rolling_stock_id.clone(),
            rolling_stock_params: params,
        });

        repo.save(&mut aggregate)
            .await
            .expect("save should process rolling stock added event");

        let count: i64 = sqlx::query_scalar("SELECT COUNT(1) FROM rolling_stocks WHERE id = ?1")
            .bind(rolling_stock_id.to_string())
            .fetch_one(&mut *conn)
            .await
            .expect("rolling stock count should be queryable");

        assert_eq!(count, 1);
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
            description: "Test Model".to_string(),
            details: None,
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

        // Verify EN translation was inserted into railway_model_translations
        let translation_row = sqlx::query(
            "SELECT description FROM railway_model_translations WHERE railway_model_id = ?1 AND language_code = 'en'",
        )
        .bind(&railway_model_id)
        .fetch_one(&mut *conn)
        .await
        .expect("should find EN translation");
        let description: String = translation_row.get("description");

        assert_eq!(manufacturer_id, "trn:manufacturer:acme");
        assert_eq!(product_code, "9999");
        assert_eq!(description, "Test Model");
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
    async fn it_should_insert_locomotive_rolling_stocks(pool: sqlx::SqlitePool) {
        let railway_model_id =
            RailwayModelId::try_from(TEST_RAILWAY_MODEL_ID).expect("should parse railway model id");
        let mut conn = pool.acquire().await.expect("should acquire connection");

        let params = RollingStockParams::LocomotiveParams {
            railway_company_id: RailwayCompanyId::try_from("trn:railway-company:fs").unwrap(),
            livery: Some("Blue".to_string()),
            length_over_buffers: None,
            technical_specifications: None,
            friendly_name: "Blue Loco".to_string(),
            series_code: Some("SC".to_string()),
            road_number: "RN100".to_string(),
            series: Some("S1".to_string()),
            depot: Some("Depot".to_string()),
            locomotive_type: LocomotiveType::ElectricLocomotive,
            dcc_interface: Some(DccInterface::Nem651),
            control: Some(Control::DccReady),
            is_dummy: false,
        };

        let mut repo = SqliteRailwayModelRepository::new(&mut conn);
        let result = repo
            .insert_rolling_stock(&RollingStockId::default(), &railway_model_id, &params)
            .await;

        assert!(result.is_ok(), "should insert rolling stock without errors");

        let row = sqlx::query(ROLLING_STOCK_QUERY)
            .bind(&railway_model_id)
            .fetch_one(&mut *conn)
            .await
            .expect("should fetch one rolling stock row");

        let company: String = row.get("railway_company_id");
        let livery: Option<String> = row.get("livery");
        let series_code: Option<String> = row.get("series_code");
        let series: Option<String> = row.get("series");
        let depot: Option<String> = row.get("depot");
        let friendly_name: String = row.get("friendly_name");
        let road_number: Option<String> = row.get("road_number");
        let locomotive_type: Option<String> = row.get("locomotive_type");
        let is_dummy: i64 = row.get("is_dummy");
        let dcc_interface: Option<String> = row.get("dcc_interface");
        let control: Option<String> = row.get("control");

        assert_eq!(company, "trn:railway-company:fs");
        assert_eq!(series_code, Some("SC".to_string()));
        assert_eq!(series, Some("S1".to_string()));
        assert_eq!(friendly_name, "Blue Loco");
        assert_eq!(depot, Some("Depot".to_string()));
        assert_eq!(road_number, Some("RN100".to_string()));
        assert_eq!(locomotive_type, Some("ELECTRIC_LOCOMOTIVE".to_string()));
        assert_eq!(livery, Some("Blue".to_string()));
        assert_eq!(is_dummy, 0);
        assert_eq!(dcc_interface, Some("NEM_651".to_string()));
        assert_eq!(control, Some("DCC_READY".to_string()));
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_railway_model.sql")
    )]
    async fn it_should_insert_freight_car_rolling_stocks(pool: sqlx::SqlitePool) {
        let railway_model_id =
            RailwayModelId::try_from(TEST_RAILWAY_MODEL_ID).expect("should parse railway model id");
        let mut conn = pool.acquire().await.expect("should acquire connection");

        let params = RollingStockParams::FreightCarParams {
            railway_company_id: RailwayCompanyId::try_from("trn:railway-company:fs").unwrap(),
            livery: Some("Blue".to_string()),
            length_over_buffers: Some(
                LengthOverBuffers::new(Some(dec!(0.65)), Some(dec!(16.51)))
                    .expect("length should be valid"),
            ),
            technical_specifications: Some(TechnicalSpecifications {
                minimum_radius: Some(
                    Radius::from_millimeters(dec!(360.0)).expect("radius should be valid"),
                ),
                coupling: None,
                flywheel_fitted: None,
                body_shell: None,
                chassis: None,
                interior_lights: None,
                lights: None,
                sprung_buffers: None,
            }),
            friendly_name: "Blue Loco".to_string(),
            series_code: Some("SC".to_string()),
            road_number: Some("RN100".to_string()),
            series: Some("S1".to_string()),
            freight_car_type: Some(FreightCarType::AutoTransportCars),
        };

        let mut repo = SqliteRailwayModelRepository::new(&mut conn);
        let result = repo
            .insert_rolling_stock(&RollingStockId::default(), &railway_model_id, &params)
            .await;

        assert!(result.is_ok(), "should insert rolling stock without errors");

        let row = sqlx::query(ROLLING_STOCK_QUERY)
            .bind(&railway_model_id)
            .fetch_one(&mut *conn)
            .await
            .expect("should fetch one rolling stock row");

        let company: String = row.get("railway_company_id");
        let livery: Option<String> = row.get("livery");
        let series_code: Option<String> = row.get("series_code");
        let series: Option<String> = row.get("series");
        let friendly_name: String = row.get("friendly_name");
        let road_number: Option<String> = row.get("road_number");
        let freight_car_type: Option<String> = row.get("freight_car_type");
        let is_dummy: i64 = row.get("is_dummy");
        let category: String = row.get("category");
        let length_inches: Option<f64> = row.get("length_inches");
        let length_millimeters: Option<f64> = row.get("length_millimeters");
        let technical_minimum_radius_mm: Option<f64> = row.get("technical_minimum_radius_mm");

        assert_eq!(company, "trn:railway-company:fs");
        assert_eq!(series_code, Some("SC".to_string()));
        assert_eq!(series, Some("S1".to_string()));
        assert_eq!(friendly_name, "Blue Loco");
        assert_eq!(road_number, Some("RN100".to_string()));
        assert_eq!(freight_car_type, Some("AUTO_TRANSPORT_CARS".to_string()));
        assert_eq!(livery, Some("Blue".to_string()));
        assert_eq!(is_dummy, 0);
        assert_eq!(category, "FREIGHT_CAR");
        assert_eq!(length_inches, Some(0.65));
        assert_eq!(length_millimeters, Some(16.51));
        assert_eq!(technical_minimum_radius_mm, Some(360.0));
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_railway_model.sql")
    )]
    async fn it_should_insert_passenger_car_rolling_stocks(pool: sqlx::SqlitePool) {
        let railway_model_id =
            RailwayModelId::try_from(TEST_RAILWAY_MODEL_ID).expect("should parse railway model id");
        let mut conn = pool.acquire().await.expect("should acquire connection");

        let params = RollingStockParams::PassengerCarParams {
            railway_company_id: RailwayCompanyId::try_from("trn:railway-company:fs").unwrap(),
            livery: Some("Blue".to_string()),
            length_over_buffers: None,
            technical_specifications: None,
            friendly_name: "Blue Loco".to_string(),
            series_code: Some("SC".to_string()),
            road_number: Some("RN100".to_string()),
            series: Some("S1".to_string()),
            passenger_car_type: Some(PassengerCarType::OpenCoach),
            service_level: Some(ServiceLevel::First),
        };

        let mut repo = SqliteRailwayModelRepository::new(&mut conn);
        let result = repo
            .insert_rolling_stock(&RollingStockId::default(), &railway_model_id, &params)
            .await;

        assert!(result.is_ok(), "should insert rolling stock without errors");

        let row = sqlx::query(ROLLING_STOCK_QUERY)
            .bind(&railway_model_id)
            .fetch_one(&mut *conn)
            .await
            .expect("should fetch one rolling stock row");

        let company: String = row.get("railway_company_id");
        let livery: Option<String> = row.get("livery");
        let series_code: Option<String> = row.get("series_code");
        let series: Option<String> = row.get("series");
        let friendly_name: String = row.get("friendly_name");
        let road_number: Option<String> = row.get("road_number");
        let passenger_car_type: Option<String> = row.get("passenger_car_type");
        let service_level: Option<String> = row.get("service_level");
        let is_dummy: i64 = row.get("is_dummy");

        assert_eq!(company, "trn:railway-company:fs");
        assert_eq!(series_code, Some("SC".to_string()));
        assert_eq!(series, Some("S1".to_string()));
        assert_eq!(friendly_name, "Blue Loco");
        assert_eq!(road_number, Some("RN100".to_string()));
        assert_eq!(passenger_car_type, Some("OPEN_COACH".to_string()));
        assert_eq!(livery, Some("Blue".to_string()));
        assert_eq!(service_level, Some("FIRST".to_string()));
        assert_eq!(is_dummy, 0);
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_railway_model.sql")
    )]
    async fn it_should_insert_railcar_rolling_stocks(pool: sqlx::SqlitePool) {
        let railway_model_id =
            RailwayModelId::try_from(TEST_RAILWAY_MODEL_ID).expect("should parse railway model id");
        let mut conn = pool.acquire().await.expect("should acquire connection");

        let params = RollingStockParams::RailcarParams {
            railway_company_id: RailwayCompanyId::try_from("trn:railway-company:fs").unwrap(),
            livery: Some("Blue".to_string()),
            length_over_buffers: None,
            technical_specifications: None,
            friendly_name: "Blue Loco".to_string(),
            series_code: Some("SC".to_string()),
            road_number: Some("RN100".to_string()),
            series: Some("S1".to_string()),
            depot: Some("Depot".to_string()),
            railcar_type: RailcarType::PowerCar,
            dcc_interface: Some(DccInterface::Nem651),
            control: Some(Control::DccReady),
            is_dummy: false,
        };

        let mut repo = SqliteRailwayModelRepository::new(&mut conn);
        let result = repo
            .insert_rolling_stock(&RollingStockId::default(), &railway_model_id, &params)
            .await;

        assert!(result.is_ok(), "should insert rolling stock without errors");

        let row = sqlx::query(ROLLING_STOCK_QUERY)
            .bind(&railway_model_id)
            .fetch_one(&mut *conn)
            .await
            .expect("should fetch one rolling stock row");

        let company: String = row.get("railway_company_id");
        let livery: Option<String> = row.get("livery");
        let series_code: Option<String> = row.get("series_code");
        let series: Option<String> = row.get("series");
        let depot: Option<String> = row.get("depot");
        let friendly_name: String = row.get("friendly_name");
        let road_number: Option<String> = row.get("road_number");
        let railcar_type: Option<String> = row.get("railcar_type");
        let is_dummy: i64 = row.get("is_dummy");
        let dcc_interface: Option<String> = row.get("dcc_interface");
        let control: Option<String> = row.get("control");

        assert_eq!(company, "trn:railway-company:fs");
        assert_eq!(series_code, Some("SC".to_string()));
        assert_eq!(series, Some("S1".to_string()));
        assert_eq!(friendly_name, "Blue Loco");
        assert_eq!(depot, Some("Depot".to_string()));
        assert_eq!(road_number, Some("RN100".to_string()));
        assert_eq!(railcar_type, Some("POWER_CAR".to_string()));
        assert_eq!(livery, Some("Blue".to_string()));
        assert_eq!(is_dummy, 0);
        assert_eq!(dcc_interface, Some("NEM_651".to_string()));
        assert_eq!(control, Some("DCC_READY".to_string()));
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_railway_model.sql")
    )]
    async fn it_should_insert_emu_rolling_stocks(pool: sqlx::SqlitePool) {
        let railway_model_id =
            RailwayModelId::try_from(TEST_RAILWAY_MODEL_ID).expect("should parse railway model id");
        let mut conn = pool.acquire().await.expect("should acquire connection");

        let params = RollingStockParams::ElectricMultipleUnitParams {
            railway_company_id: RailwayCompanyId::try_from("trn:railway-company:fs").unwrap(),
            livery: Some("Blue".to_string()),
            length_over_buffers: None,
            technical_specifications: None,
            friendly_name: "Blue Loco".to_string(),
            series_code: Some("SC".to_string()),
            road_number: Some("RN100".to_string()),
            series: Some("S1".to_string()),
            depot: Some("Depot".to_string()),
            electric_multiple_unit_type: ElectricMultipleUnitType::DrivingCar,
            dcc_interface: Some(DccInterface::Nem651),
            control: Some(Control::DccReady),
            is_dummy: true,
        };

        let mut repo = SqliteRailwayModelRepository::new(&mut conn);
        let result = repo
            .insert_rolling_stock(&RollingStockId::default(), &railway_model_id, &params)
            .await;

        assert!(result.is_ok(), "should insert rolling stock without errors");

        let row = sqlx::query(ROLLING_STOCK_QUERY)
            .bind(&railway_model_id)
            .fetch_one(&mut *conn)
            .await
            .expect("should fetch one rolling stock row");

        let company: String = row.get("railway_company_id");
        let livery: Option<String> = row.get("livery");
        let series_code: Option<String> = row.get("series_code");
        let series: Option<String> = row.get("series");
        let depot: Option<String> = row.get("depot");
        let friendly_name: String = row.get("friendly_name");
        let road_number: Option<String> = row.get("road_number");
        let electric_multiple_unit_type: Option<String> = row.get("electric_multiple_unit_type");
        let is_dummy: i64 = row.get("is_dummy");
        let dcc_interface: Option<String> = row.get("dcc_interface");
        let control: Option<String> = row.get("control");

        assert_eq!(company, "trn:railway-company:fs");
        assert_eq!(series_code, Some("SC".to_string()));
        assert_eq!(series, Some("S1".to_string()));
        assert_eq!(friendly_name, "Blue Loco");
        assert_eq!(depot, Some("Depot".to_string()));
        assert_eq!(road_number, Some("RN100".to_string()));
        assert_eq!(electric_multiple_unit_type, Some("DRIVING_CAR".to_string()));
        assert_eq!(livery, Some("Blue".to_string()));
        assert_eq!(is_dummy, 1);
        assert_eq!(dcc_interface, Some("NEM_651".to_string()));
        assert_eq!(control, Some("DCC_READY".to_string()));
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_railway_model.sql")
    )]
    async fn it_should_update_is_dummy_through_spec_patch(pool: sqlx::SqlitePool) {
        let railway_model_id =
            RailwayModelId::try_from(TEST_RAILWAY_MODEL_ID).expect("should parse railway model id");
        let mut conn = pool.acquire().await.expect("should acquire connection");

        let rs_id = RollingStockId::default();
        let params = make_locomotive_params(false);

        let mut repo = SqliteRailwayModelRepository::new(&mut conn);
        repo.insert_rolling_stock(&rs_id, &railway_model_id, &params)
            .await
            .expect("should insert rolling stock");

        // Apply a patch that changes is_dummy to true
        let patch = serde_json::json!({
            "series_code": "SC-NEW",
            "flywheel_fitted": "NOT_APPLICABLE",
            "is_dummy": true
        });

        repo.update_rolling_stock_from_patch(&rs_id, &patch)
            .await
            .expect("should apply patch");

        let row = sqlx::query("SELECT is_dummy FROM rolling_stocks WHERE id = ?1")
            .bind(&rs_id)
            .fetch_one(&mut *conn)
            .await
            .expect("should fetch updated row");

        let is_dummy: i64 = row.get("is_dummy");
        assert_eq!(is_dummy, 1, "is_dummy should be persisted as 1 (true)");
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_railway_model.sql")
    )]
    async fn it_should_set_keep_and_clear_minimum_radius_through_spec_patch(
        pool: sqlx::SqlitePool,
    ) {
        let railway_model_id =
            RailwayModelId::try_from(TEST_RAILWAY_MODEL_ID).expect("should parse railway model id");
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let rs_id = RollingStockId::default();
        SqliteRailwayModelRepository::new(&mut conn)
            .insert_rolling_stock(&rs_id, &railway_model_id, &make_locomotive_params(false))
            .await
            .expect("should insert rolling stock");

        let radius = Radius::from_millimeters(dec!(420.5)).expect("radius should be valid");
        let steps = [
            (
                serde_json::json!({
                    "series_code": "SC",
                    "flywheel_fitted": "YES",
                    "minimum_radius": radius.value().quantity(),
                }),
                Some(420.5),
            ),
            (
                serde_json::json!({ "series_code": "SC", "flywheel_fitted": "NO" }),
                Some(420.5),
            ),
            (
                serde_json::json!({ "series_code": "SC", "flywheel_fitted": "NO", "minimum_radius": null }),
                None,
            ),
        ];

        for (patch, expected) in steps {
            SqliteRailwayModelRepository::new(&mut conn)
                .update_rolling_stock_from_patch(&rs_id, &patch)
                .await
                .expect("should apply patch");

            let stored: Option<f64> = sqlx::query_scalar(
                "SELECT technical_minimum_radius_mm FROM rolling_stocks WHERE id = ?1",
            )
            .bind(&rs_id)
            .fetch_one(&mut *conn)
            .await
            .expect("should fetch updated row");
            assert_eq!(stored, expected, "after patch {patch}");
        }
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_railway_model.sql")
    )]
    async fn find_view_by_id_maps_existing_model_and_rolling_stock(pool: sqlx::SqlitePool) {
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
        match first {
            RollingStockView::Locomotive {
                railway,
                series_code,
                locomotive_type,
                ..
            } => {
                assert_eq!(railway.display, "FS");
                assert!(!series_code.is_empty());
                assert_eq!(*locomotive_type, LocomotiveType::ElectricLocomotive);
            }
            other => panic!("expected locomotive view in fixture, got: {other:?}"),
        }
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_railway_model.sql")
    )]
    async fn update_rolling_stock_from_patch_identification_branch(pool: sqlx::SqlitePool) {
        let railway_model_id =
            RailwayModelId::try_from(TEST_RAILWAY_MODEL_ID).expect("should parse railway model id");
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let rs_id = RollingStockId::default();

        let mut repo = SqliteRailwayModelRepository::new(&mut conn);
        repo.insert_rolling_stock(&rs_id, &railway_model_id, &make_locomotive_params(false))
            .await
            .expect("should insert rolling stock");

        let patch = serde_json::json!({
            "series_code": "SC-IDENT",
            "road_number": "RN200"
        });

        repo.update_rolling_stock_from_patch(&rs_id, &patch)
            .await
            .expect("should apply identification patch");

        let row = sqlx::query(
            "SELECT series_code, road_number, livery, depot, friendly_name FROM rolling_stocks WHERE id = ?1",
        )
        .bind(&rs_id)
        .fetch_one(&mut *conn)
        .await
        .expect("should fetch updated row");

        let series_code: Option<String> = row.get("series_code");
        let road_number: Option<String> = row.get("road_number");
        let livery: Option<String> = row.get("livery");
        let depot: Option<String> = row.get("depot");
        let friendly_name: String = row.get("friendly_name");

        assert_eq!(series_code, Some("SC-IDENT".to_string()));
        assert_eq!(road_number, Some("RN200".to_string()));
        assert_eq!(livery, Some("Blue".to_string()));
        assert_eq!(depot, Some("Depot".to_string()));
        assert_eq!(friendly_name, "Blue Loco");
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_railway_model.sql")
    )]
    async fn update_rolling_stock_from_patch_dcc_and_length_branch(pool: sqlx::SqlitePool) {
        let railway_model_id =
            RailwayModelId::try_from(TEST_RAILWAY_MODEL_ID).expect("should parse railway model id");
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let rs_id = RollingStockId::default();

        let mut repo = SqliteRailwayModelRepository::new(&mut conn);
        repo.insert_rolling_stock(&rs_id, &railway_model_id, &make_locomotive_params(false))
            .await
            .expect("should insert rolling stock");

        let patch = serde_json::json!({
            "dcc_control": "DCC_SOUND",
            "dcc_interface": "PLUX22",
            "dcc_length_mm": "254.0"
        });

        repo.update_rolling_stock_from_patch(&rs_id, &patch)
            .await
            .expect("should apply dcc patch");

        let row = sqlx::query(
            "SELECT control, dcc_interface, length_millimeters, length_inches FROM rolling_stocks WHERE id = ?1",
        )
        .bind(&rs_id)
        .fetch_one(&mut *conn)
        .await
        .expect("should fetch updated row");

        let control: Option<String> = row.get("control");
        let dcc_interface: Option<String> = row.get("dcc_interface");
        let length_mm: Option<f64> = row.get("length_millimeters");
        let length_inches: Option<f64> = row.get("length_inches");

        assert_eq!(control, Some("DCC_SOUND".to_string()));
        assert_eq!(dcc_interface, Some("PLUX22".to_string()));
        let parsed_mm = length_mm.expect("length_millimeters should be present");
        let parsed_inches = length_inches.expect("length_inches should be present");

        assert!((parsed_mm - 254.0).abs() < f64::EPSILON);
        assert!((parsed_inches - 10.0).abs() < f64::EPSILON);
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_railway_model.sql")
    )]
    async fn update_rolling_stock_from_patch_single_field_routes(pool: sqlx::SqlitePool) {
        let railway_model_id =
            RailwayModelId::try_from(TEST_RAILWAY_MODEL_ID).expect("should parse railway model id");
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let rs_id = RollingStockId::default();

        let mut repo = SqliteRailwayModelRepository::new(&mut conn);
        repo.insert_rolling_stock(&rs_id, &railway_model_id, &make_locomotive_params(false))
            .await
            .expect("should insert rolling stock");

        repo.update_rolling_stock_from_patch(
            &rs_id,
            &serde_json::json!({ "service_level": "PREMIUM" }),
        )
        .await
        .expect("should update service level");
        repo.update_rolling_stock_from_patch(
            &rs_id,
            &serde_json::json!({ "locomotive_type": "ELECTRIC_LOCOMOTIVE" }),
        )
        .await
        .expect("should update locomotive type");
        repo.update_rolling_stock_from_patch(
            &rs_id,
            &serde_json::json!({ "rolling_stock_category": "FREIGHT_CAR" }),
        )
        .await
        .expect("should update rolling stock category");

        let row = sqlx::query(
            "SELECT service_level, locomotive_type, category FROM rolling_stocks WHERE id = ?1",
        )
        .bind(&rs_id)
        .fetch_one(&mut *conn)
        .await
        .expect("should fetch updated row");

        let service_level: Option<String> = row.get("service_level");
        let locomotive_type: Option<String> = row.get("locomotive_type");
        let category: String = row.get("category");

        assert_eq!(service_level, Some("PREMIUM".to_string()));
        assert_eq!(locomotive_type, Some("ELECTRIC_LOCOMOTIVE".to_string()));
        assert_eq!(category, "FREIGHT_CAR");
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_railway_model.sql")
    )]
    async fn update_rolling_stock_from_patch_ignores_non_object(pool: sqlx::SqlitePool) {
        let railway_model_id =
            RailwayModelId::try_from(TEST_RAILWAY_MODEL_ID).expect("should parse railway model id");
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let rs_id = RollingStockId::default();

        let mut repo = SqliteRailwayModelRepository::new(&mut conn);
        repo.insert_rolling_stock(&rs_id, &railway_model_id, &make_locomotive_params(false))
            .await
            .expect("should insert rolling stock");

        repo.update_rolling_stock_from_patch(&rs_id, &serde_json::json!("not-an-object"))
            .await
            .expect("non-object patch should be ignored");

        let row = sqlx::query("SELECT series_code FROM rolling_stocks WHERE id = ?1")
            .bind(&rs_id)
            .fetch_one(&mut *conn)
            .await
            .expect("should fetch unchanged row");

        let series_code: Option<String> = row.get("series_code");
        assert_eq!(series_code, Some("SC".to_string()));
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_railway_model.sql")
    )]
    async fn find_translations_returns_none_when_model_does_not_exist(pool: sqlx::SqlitePool) {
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
    async fn find_translations_returns_en_entry_and_missing_it(pool: sqlx::SqlitePool) {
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
            translations.en.and_then(|entry| entry.description),
            Some("Locomotiva elettrica E.444.005 Tartaruga".to_string())
        );
        assert!(translations.it.is_none());
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_railway_model.sql")
    )]
    async fn find_translations_ignores_non_supported_languages(pool: sqlx::SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");

        sqlx::query(
            "INSERT INTO railway_model_translations (railway_model_id, language_code, description, details) \
             VALUES (?1, 'de', 'Deutsche Beschreibung', 'Zusatz')",
        )
        .bind("trn:railway-model:acme:60100")
        .execute(&mut *conn)
        .await
        .expect("should insert non-supported translation");

        let mut repo = SqliteRailwayModelRepository::new(&mut conn);
        let id = RailwayModelId::try_from("trn:railway-model:acme:60100").expect("valid id");

        let translations = repo
            .find_translations(&id)
            .await
            .expect("query should not fail")
            .expect("model exists");

        assert!(translations.it.is_none());
        assert_eq!(
            translations.en.and_then(|entry| entry.details),
            None,
            "unexpected language rows must not leak into supported entries"
        );
    }
}
