use serde_json::{Map, Value, json};
use sqlx::{Row, SqlitePool};
use std::collections::HashMap;
use std::path::Path;

use super::publication_records::export_publications;
use super::purchase_conversions::export_conversions;
use crate::backup::domain::{ExportEntitySelection, ExportError, MANIFEST_VERSION};
use crate::media::infrastructure::ImageFolder;

// ─── DB-to-schema value converters ──────────────────────────────────────────

fn db_category_to_schema(db_value: &str) -> &'static str {
    match db_value {
        "LOCOMOTIVES" => "LOCOMOTIVES",
        "PASSENGER_CARS" => "PASSENGER_CARS",
        "FREIGHT_CARS" => "FREIGHT_CARS",
        "ELECTRIC_MULTIPLE_UNITS" => "ELECTRIC_MULTIPLE_UNITS",
        "RAILCARS" => "RAILCARS",
        "TRAIN_SETS" => "TRAIN_SETS",
        "STARTER_SETS" => "STARTER_SETS",
        _ => "LOCOMOTIVES",
    }
}

fn db_power_method_to_schema(db_value: &str) -> &'static str {
    match db_value {
        "AC" => "AC",
        "TRIX_EXPRESS" => "TRIX_EXPRESS",
        _ => "DC",
    }
}

fn db_manufacturer_status_to_schema(s: &str) -> Option<&'static str> {
    match s {
        "ACTIVE" => Some("ACTIVE"),
        "MERGED" => Some("MERGED"),
        "OUT_OF_BUSINESS" => Some("OUT_OF_BUSINESS"),
        _ => None,
    }
}

fn db_railway_company_status_to_schema(s: &str) -> Option<&'static str> {
    match s {
        "ACTIVE" => Some("ACTIVE"),
        "INACTIVE" => Some("INACTIVE"),
        "MERGED" => Some("MERGED"),
        _ => None,
    }
}

fn db_availability_status_to_schema(s: &str) -> Option<&'static str> {
    match s {
        "AVAILABLE" => Some("AVAILABLE"),
        "ANNOUNCED" => Some("ANNOUNCED"),
        "CANCELLED" => Some("CANCELLED"),
        "DISCONTINUED" => Some("DISCONTINUED"),
        _ => None,
    }
}

fn db_seller_type_to_schema(s: &str) -> Option<&'static str> {
    match s {
        "SHOP" => Some("SHOP"),
        "PRIVATE" => Some("PRIVATE"),
        "MARKETPLACE" => Some("MARKETPLACE"),
        "DISTRIBUTOR" => Some("DISTRIBUTOR"),
        _ => None,
    }
}

fn db_purchase_type_to_schema(s: &str) -> Option<&'static str> {
    match s.to_ascii_uppercase().as_str() {
        "PURCHASED" => Some("purchased"),
        "SOLD" => Some("sold"),
        "PREORDER" | "PRE_ORDERED" | "PREORDERED" => Some("preOrdered"),
        _ => None,
    }
}

fn db_purchase_condition_to_schema(s: &str) -> Option<&'static str> {
    match s {
        "NEW" => Some("NEW"),
        "PRE_OWNED" | "USED" => Some("PRE_OWNED"),
        _ => None,
    }
}

fn db_model_condition_to_schema(s: &str) -> Option<&'static str> {
    match s {
        "MINT" => Some("MINT"),
        "NEAR_MINT" => Some("NEAR_MINT"),
        "EXCELLENT" => Some("EXCELLENT"),
        "VERY_GOOD" => Some("VERY_GOOD"),
        "GOOD" => Some("GOOD"),
        "FAIR" => Some("FAIR"),
        "POOR" => Some("POOR"),
        "FOR_PARTS" => Some("FOR_PARTS"),
        _ => None,
    }
}

fn db_box_condition_to_schema(s: &str) -> Option<&'static str> {
    match s {
        "ORIGINAL_MINT" => Some("ORIGINAL_MINT"),
        "ORIGINAL_GOOD" => Some("ORIGINAL_GOOD"),
        "ORIGINAL_WORN" => Some("ORIGINAL_WORN"),
        "REPLACEMENT_BOX" => Some("REPLACEMENT_BOX"),
        "NO_BOX" => Some("NO_BOX"),
        _ => None,
    }
}

fn db_maintenance_type_to_schema(s: &str) -> Option<&'static str> {
    match s {
        "WHEEL_CLEANING" | "TRACK_CLEANING" | "CONTACT_CLEANING" => Some("cleaning"),
        "LUBRICATION" | "GEAR_GREASE" => Some("lubrication"),
        "MOTOR_BRUSH_REPLACEMENT"
        | "TRACTION_TIRE_REPLACEMENT"
        | "SPEAKER_REPAIR"
        | "COUPLER_ADJUSTMENT"
        | "DETAIL_REPAIR"
        | "DECODER_INSTALL"
        | "FIRMWARE_UPDATE"
        | "STAY_ALIVE_INSTALL"
        | "OTHER" => Some("repair"),
        "COUPLER_CHANGE" => Some("couplerReplacement"),
        "WEATHERING" => Some("modification"),
        "GENERAL_INSPECTION" => Some("inspection"),
        _ => None,
    }
}

// ─── JSON helpers ────────────────────────────────────────────────────────────

/// The length or radius of a track, in millimeters.
///
/// A whole number is written without decimals: versions of the application from before decimals
/// were kept refuse an archive with any.
fn track_measure(millimeters: Option<f64>) -> Value {
    match millimeters {
        Some(value) if value.fract() == 0.0 => json!(value as i64),
        value => json!(value),
    }
}

/// Remove null-valued fields from JSON objects (recursive).
///
/// The import JSON schema uses `additionalProperties: false` and typed fields
/// without nullable support. When a DB column is NULL, `serde_json::json!`
/// produces `"field": null`, which fails schema validation. Stripping null
/// fields before writing the manifest ensures only present values are included.
fn strip_null_fields(value: Value) -> Value {
    match value {
        Value::Object(map) => {
            let filtered: Map<String, Value> = map
                .into_iter()
                .filter(|(_, v)| !v.is_null())
                .map(|(k, v)| (k, strip_null_fields(v)))
                .collect();
            Value::Object(filtered)
        }
        Value::Array(arr) => Value::Array(arr.into_iter().map(strip_null_fields).collect()),
        other => other,
    }
}

/// Convert an optional DB enum string to its schema representation.
fn enum_value<F>(raw: Option<String>, converter: F) -> Value
where
    F: Fn(&str) -> Option<&'static str>,
{
    raw.as_deref()
        .and_then(converter)
        .map(|s| Value::String(s.to_string()))
        .unwrap_or(Value::Null)
}

/// Collect the `description` and `details` of translation rows by language.
fn localized_texts(rows: &[sqlx::sqlite::SqliteRow]) -> (Map<String, Value>, Map<String, Value>) {
    let mut description = Map::new();
    let mut details = Map::new();
    for row in rows {
        let Ok(language) = row.try_get::<String, _>("language_code") else {
            continue;
        };
        for (column, texts) in [("description", &mut description), ("details", &mut details)] {
            if let Some(text) = row.try_get::<Option<String>, _>(column).ok().flatten()
                && !text.trim().is_empty()
            {
                texts.insert(language.clone(), Value::String(text));
            }
        }
    }
    (description, details)
}

/// Build a seller JSON value from a database row.
///
/// Centralises the field mapping so both the explicit-sellers export and the
/// auto-include-sellers-for-track-purchases path produce identical output.
/// Expects the row to contain: id, name, type, email, phone, website_url,
/// street_address, city, state_region, postal_code, country_code, is_favourite.
fn build_seller_value(row: &sqlx::sqlite::SqliteRow) -> Value {
    let address_obj = strip_null_fields(json!({
        "street": row.try_get::<Option<String>, _>("street_address").ok().flatten(),
        "city": row.try_get::<Option<String>, _>("city").ok().flatten(),
        "region": row.try_get::<Option<String>, _>("state_region").ok().flatten(),
        "postalCode": row.try_get::<Option<String>, _>("postal_code").ok().flatten(),
        "countryCode": row.try_get::<Option<String>, _>("country_code").ok().flatten(),
    }));
    let address = if address_obj
        .as_object()
        .map(|o| !o.is_empty())
        .unwrap_or(false)
    {
        address_obj
    } else {
        Value::Null
    };
    strip_null_fields(json!({
        "id": row.try_get::<String, _>("id").ok(),
        "name": row.try_get::<String, _>("name").ok(),
        "sellerType": enum_value(row.try_get::<String, _>("type").ok(), db_seller_type_to_schema),
        "email": row.try_get::<Option<String>, _>("email").ok().flatten(),
        "phone": row.try_get::<Option<String>, _>("phone").ok().flatten(),
        "websiteUrl": row.try_get::<Option<String>, _>("website_url").ok().flatten(),
        "address": address,
        "isFavourite": row.try_get::<Option<bool>, _>("is_favourite").ok().flatten(),
    }))
}

/// The name of the image file stored for `id`, if there is one.
fn probe_image(media_root: &Path, folder: ImageFolder, id: &str) -> Option<String> {
    let path = folder
        .candidates(media_root, id)
        .into_iter()
        .find(|path| path.exists())?;
    Some(path.file_name()?.to_str()?.to_owned())
}

#[derive(Debug, Clone, Copy)]
struct ExportInclusions {
    include_maintenance_logs: bool,
    include_collection_items: bool,
    include_wishlists: bool,
    include_railway_models: bool,
    include_track_inventory: bool,
    include_scenery_inventory: bool,
    include_spare_parts: bool,
    include_publications: bool,
    include_sellers: bool,
    include_dcc_roster: bool,
}

fn resolve_export_inclusions(selection: &ExportEntitySelection) -> ExportInclusions {
    let include_maintenance_logs = selection.include_maintenance_logs;
    let include_collection_items = selection.include_collection_items || include_maintenance_logs;
    let include_wishlists = selection.include_wishlists;
    let include_railway_models =
        selection.include_railway_models || include_collection_items || include_wishlists;
    let include_track_inventory = selection.include_track_inventory;
    let include_scenery_inventory = selection.include_scenery_inventory;
    let include_spare_parts = selection.include_spare_parts;
    let include_publications = selection.include_publications;
    let include_sellers = selection.include_sellers;
    let include_dcc_roster = selection.include_dcc_roster;

    ExportInclusions {
        include_maintenance_logs,
        include_collection_items,
        include_wishlists,
        include_railway_models,
        include_track_inventory,
        include_scenery_inventory,
        include_spare_parts,
        include_publications,
        include_sellers,
        include_dcc_roster,
    }
}

async fn export_manufacturers_if_needed(
    data: &mut Value,
    pool: &SqlitePool,
    should_export: bool,
) -> Result<(), ExportError> {
    if !should_export {
        return Ok(());
    }

    let rows = sqlx::query(
        "SELECT id, name, registered_company_name, country_code, status, website_url, \
                street_address, extended_address, city, state_region, postal_code, is_favourite \
         FROM manufacturers ORDER BY name",
    )
    .fetch_all(pool)
    .await
    .map_err(|e| ExportError::DatabaseError(e.to_string()))?;

    let manufacturers: Vec<Value> = rows
        .iter()
        .map(|row| {
            strip_null_fields(json!({
                "id": row.try_get::<String, _>("id").ok(),
                "name": row.try_get::<String, _>("name").ok(),
                "registeredCompanyName": row.try_get::<Option<String>, _>("registered_company_name").ok().flatten(),
                "countryCode": row.try_get::<Option<String>, _>("country_code").ok().flatten(),
                "status": enum_value(row.try_get::<String, _>("status").ok(), db_manufacturer_status_to_schema),
                "websiteUrl": row.try_get::<Option<String>, _>("website_url").ok().flatten(),
                "streetAddress": row.try_get::<Option<String>, _>("street_address").ok().flatten(),
                "extendedAddress": row.try_get::<Option<String>, _>("extended_address").ok().flatten(),
                "city": row.try_get::<Option<String>, _>("city").ok().flatten(),
                "stateRegion": row.try_get::<Option<String>, _>("state_region").ok().flatten(),
                "postalCode": row.try_get::<Option<String>, _>("postal_code").ok().flatten(),
                "isFavourite": row.try_get::<bool, _>("is_favourite").ok().filter(|favourite| *favourite),
            }))
        })
        .collect();
    data["manufacturers"] = json!(manufacturers);

    Ok(())
}

/// The names of the image files of a railway model, in order, and that of the chosen one.
async fn railway_model_images(
    pool: &SqlitePool,
    media_root: &Path,
    model_id: &str,
) -> Result<(Vec<String>, Option<String>), ExportError> {
    let rows: Vec<(String, bool)> = sqlx::query_as(
        "SELECT id, is_preferred FROM railway_model_images \
         WHERE railway_model_id = ? ORDER BY position",
    )
    .bind(model_id)
    .fetch_all(pool)
    .await
    .map_err(|e| ExportError::DatabaseError(e.to_string()))?;

    let mut names = Vec::new();
    let mut preferred = None;
    for (id, is_preferred) in rows {
        let Some(name) = probe_image(media_root, ImageFolder::Models, &id) else {
            continue;
        };
        if is_preferred {
            preferred = Some(name.clone());
        }
        names.push(name);
    }
    Ok((names, preferred))
}

async fn export_railway_models_if_needed(
    data: &mut Value,
    pool: &SqlitePool,
    media_root: &Path,
    should_export: bool,
) -> Result<(), ExportError> {
    if !should_export {
        return Ok(());
    }

    let rc_rows = sqlx::query(
        "SELECT id, name, country_code, status, operating_since, operating_until, is_favourite, is_custom \
         FROM railway_companies ORDER BY name",
    )
    .fetch_all(pool)
    .await
    .map_err(|e| ExportError::DatabaseError(e.to_string()))?;

    let railway_companies: Vec<Value> = rc_rows
        .iter()
        .map(|row| {
            strip_null_fields(json!({
                "id": row.try_get::<String, _>("id").ok(),
                "name": row.try_get::<String, _>("name").ok(),
                "countryCode": row.try_get::<Option<String>, _>("country_code").ok().flatten(),
                "status": enum_value(row.try_get::<Option<String>, _>("status").ok().flatten(), db_railway_company_status_to_schema),
                "operatingSince": row.try_get::<Option<String>, _>("operating_since").ok().flatten(),
                "operatingUntil": row.try_get::<Option<String>, _>("operating_until").ok().flatten(),
                "isFavourite": row.try_get::<bool, _>("is_favourite").ok().filter(|favourite| *favourite),
                "isCustom": row.try_get::<bool, _>("is_custom").ok().filter(|custom| *custom),
            }))
        })
        .collect();
    data["railwayCompanies"] = json!(railway_companies);

    let model_rows = sqlx::query(
        "SELECT rm.id, rm.manufacturer_id, rm.product_code, rm.category, rm.scale, \
                                    rm.power_method, rm.epoch, rm.delivery_date, rm.availability_status, \
                                    rm.total_length_mm \
                     FROM railway_models rm \
         ORDER BY rm.id",
    )
    .fetch_all(pool)
    .await
    .map_err(|e| ExportError::DatabaseError(e.to_string()))?;

    let mut models: Vec<Value> = Vec::new();
    for row in &model_rows {
        let model_id: String = row
            .try_get("id")
            .map_err(|e| ExportError::DatabaseError(e.to_string()))?;

        let rs_rows = sqlx::query(
            "SELECT id, prototype_id, livery_id, type_override, service_level_override, \
                road_number, friendly_name, depot, length_inches, length_millimeters, \
                technical_minimum_radius_mm, technical_coupling_socket, \
                technical_coupling_close_couplers, technical_coupling_digital_shunting, \
                technical_flywheel_fitted, technical_body_shell, technical_chassis, \
                technical_interior_lights, technical_lights, technical_sprung_buffers, \
                dcc_interface, control, is_dummy \
             FROM rolling_stocks WHERE railway_model_id = ? ORDER BY rowid",
        )
        .bind(&model_id)
        .fetch_all(pool)
        .await
        .map_err(|e| ExportError::DatabaseError(e.to_string()))?;

        let rolling_stocks: Vec<Value> = rs_rows
            .iter()
            .map(|rs| {
                strip_null_fields(json!({
                    "id": rs.try_get::<String, _>("id").ok(),
                    "prototypeId": rs.try_get::<String, _>("prototype_id").ok(),
                    "liveryId": rs.try_get::<Option<String>, _>("livery_id").ok().flatten(),
                    "typeOverride": rs.try_get::<Option<String>, _>("type_override").ok().flatten(),
                    "serviceLevelOverride": rs.try_get::<Option<String>, _>("service_level_override").ok().flatten(),
                    "roadNumber": rs.try_get::<Option<String>, _>("road_number").ok().flatten(),
                    "depot": rs.try_get::<Option<String>, _>("depot").ok().flatten(),
                    "friendlyName": rs.try_get::<Option<String>, _>("friendly_name").ok().flatten(),
                    "isDummy": rs.try_get::<i64, _>("is_dummy").ok().map(|v| v != 0),
                    "lengthInches": rs.try_get::<Option<f64>, _>("length_inches").ok().flatten(),
                    "lengthMillimeters": rs.try_get::<Option<f64>, _>("length_millimeters").ok().flatten(),
                    "technicalMinimumRadiusMm": rs.try_get::<Option<f64>, _>("technical_minimum_radius_mm").ok().flatten(),
                    "technicalCouplingSocket": rs.try_get::<Option<String>, _>("technical_coupling_socket").ok().flatten(),
                    "technicalCouplingCloseCouplers": rs.try_get::<Option<String>, _>("technical_coupling_close_couplers").ok().flatten(),
                    "technicalCouplingDigitalShunting": rs.try_get::<Option<String>, _>("technical_coupling_digital_shunting").ok().flatten(),
                    "technicalFlywheelFitted": rs.try_get::<Option<String>, _>("technical_flywheel_fitted").ok().flatten(),
                    "technicalBodyShell": rs.try_get::<Option<String>, _>("technical_body_shell").ok().flatten(),
                    "technicalChassis": rs.try_get::<Option<String>, _>("technical_chassis").ok().flatten(),
                    "technicalInteriorLights": rs.try_get::<Option<String>, _>("technical_interior_lights").ok().flatten(),
                    "technicalLights": rs.try_get::<Option<String>, _>("technical_lights").ok().flatten(),
                    "technicalSprungBuffers": rs.try_get::<Option<String>, _>("technical_sprung_buffers").ok().flatten(),
                    "dccInterface": rs.try_get::<Option<String>, _>("dcc_interface").ok().flatten(),
                    "control": rs.try_get::<Option<String>, _>("control").ok().flatten(),
                }))
            })
            .collect();

        let category_db: String = row
            .try_get("category")
            .unwrap_or_else(|_| "LOCOMOTIVES".to_string());
        let power_method_db: String = row
            .try_get("power_method")
            .unwrap_or_else(|_| "DC".to_string());
        let product_code: String = row.try_get("product_code").unwrap_or_default();

        let translation_rows = sqlx::query(
            "SELECT language_code, description, details \
             FROM railway_model_translations WHERE railway_model_id = ?",
        )
        .bind(&model_id)
        .fetch_all(pool)
        .await
        .map_err(|e| ExportError::DatabaseError(e.to_string()))?;
        let (description, details) = localized_texts(&translation_rows);

        let availability_status = enum_value(
            row.try_get::<Option<String>, _>("availability_status")
                .ok()
                .flatten(),
            db_availability_status_to_schema,
        );

        let (images, image) = railway_model_images(pool, media_root, &model_id).await?;

        models.push(strip_null_fields(json!({
            "id": model_id,
            "manufacturerId": row.try_get::<String, _>("manufacturer_id").ok(),
            "productCode": product_code,
            "description": Value::Object(description),
            "details": if details.is_empty() { Value::Null } else { Value::Object(details) },
            "scale": row.try_get::<String, _>("scale").ok(),
            "epoch": row.try_get::<String, _>("epoch").ok(),
            "category": db_category_to_schema(&category_db),
            "powerMethod": db_power_method_to_schema(&power_method_db),
            "deliveryDate": row.try_get::<Option<String>, _>("delivery_date").ok().flatten(),
            "availabilityStatus": availability_status,
            "totalLengthMillimeters": row.try_get::<Option<f64>, _>("total_length_mm").ok().flatten(),
            "image": image,
            "images": if images.is_empty() { Value::Null } else { json!(images) },
            "rollingStocks": rolling_stocks,
        })));
    }
    data["railwayModels"] = json!(models);

    Ok(())
}

async fn export_collection_items_if_needed(
    data: &mut Value,
    pool: &SqlitePool,
    should_export: bool,
) -> Result<(), ExportError> {
    if !should_export {
        return Ok(());
    }

    let item_rows = sqlx::query(
        "SELECT ci.id, ci.railway_model_id, ci.added_date, ci.removed_date, \
                ci.purchase_condition, ci.model_condition, ci.box_condition, ci.notes, \
                pi.purchase_type, pi.purchase_date, pi.seller_id, \
                pi.purchased_price_amount, pi.purchased_price_currency, \
                pi.sale_date, pi.sale_price_amount, pi.sale_price_currency, \
                pi.deposit_amount, pi.deposit_currency, pi.expected_date, \
                pi.preorder_total_amount, pi.preorder_total_currency, pi.buyer_id \
         FROM collection_items ci \
         LEFT JOIN purchase_infos pi ON pi.collection_item_id = ci.id \
         ORDER BY ci.id",
    )
    .fetch_all(pool)
    .await
    .map_err(|e| ExportError::DatabaseError(e.to_string()))?;

    let items: Vec<Value> = item_rows
        .iter()
        .map(|row| {
            let purchase_type_raw: Option<String> = row
                .try_get::<Option<String>, _>("purchase_type")
                .ok()
                .flatten();

            let schema_purchase_type = purchase_type_raw.as_deref().and_then(db_purchase_type_to_schema);

            let purchase = if let Some(pt) = schema_purchase_type {
                let purchase_date: Option<String> =
                    row.try_get::<Option<String>, _>("purchase_date").ok().flatten();
                let sale_date: Option<String> =
                    row.try_get::<Option<String>, _>("sale_date").ok().flatten();
                let seller_id: Option<String> =
                    row.try_get::<Option<String>, _>("seller_id").ok().flatten();

                let conditions_met = match pt {
                    "purchased" => purchase_date.is_some(),
                    "sold" => purchase_date.is_some() && sale_date.is_some(),
                    _ => true,
                };

                if conditions_met {
                    let money = |amount: &str, currency: &str| {
                        let amount = row.try_get::<Option<i64>, _>(amount).ok().flatten();
                        let currency = row.try_get::<Option<String>, _>(currency).ok().flatten();
                        match (amount, currency) {
                            (Some(amount), Some(currency)) => {
                                json!({ "amount": amount, "currency": currency })
                            }
                            _ => Value::Null,
                        }
                    };

                    strip_null_fields(json!({
                        "type": pt,
                        "purchaseDate": purchase_date,
                        "sellerId": seller_id,
                        "buyerId": row.try_get::<Option<String>, _>("buyer_id").ok().flatten(),
                        "price": money("purchased_price_amount", "purchased_price_currency"),
                        "salePrice": money("sale_price_amount", "sale_price_currency"),
                        "depositAmount": money("deposit_amount", "deposit_currency"),
                        "preorderTotal": money("preorder_total_amount", "preorder_total_currency"),
                        "saleDate": sale_date,
                        "expectedDelivery": row.try_get::<Option<String>, _>("expected_date").ok().flatten(),
                    }))
                } else {
                    Value::Null
                }
            } else {
                Value::Null
            };

            strip_null_fields(json!({
                "id": row.try_get::<String, _>("id").ok(),
                "railwayModelId": row.try_get::<String, _>("railway_model_id").ok(),
                "addedDate": row.try_get::<String, _>("added_date").ok(),
                "removedDate": row.try_get::<Option<String>, _>("removed_date").ok().flatten(),
                "purchaseCondition": enum_value(
                    row.try_get::<Option<String>, _>("purchase_condition").ok().flatten(),
                    db_purchase_condition_to_schema,
                ),
                "modelCondition": enum_value(
                    row.try_get::<Option<String>, _>("model_condition").ok().flatten(),
                    db_model_condition_to_schema,
                ),
                "boxCondition": enum_value(
                    row.try_get::<Option<String>, _>("box_condition").ok().flatten(),
                    db_box_condition_to_schema,
                ),
                "notes": row.try_get::<Option<String>, _>("notes").ok().flatten(),
                "purchase": purchase,
            }))
        })
        .collect();
    data["collectionItems"] = json!(items);

    let ors_rows = sqlx::query(
        "SELECT id, collection_item_id, rolling_stock_id, notes, dcc_address, \
                installed_decoder_id, decoder_from_stock, current_coupler_id \
         FROM owned_rolling_stocks \
         WHERE collection_item_id IN (SELECT id FROM collection_items) \
         ORDER BY id",
    )
    .fetch_all(pool)
    .await
    .map_err(|e| ExportError::DatabaseError(e.to_string()))?;

    let owned_rolling_stocks: Vec<Value> = ors_rows
        .iter()
        .map(|row| {
            strip_null_fields(json!({
                "id": row.try_get::<String, _>("id").ok(),
                "collectionItemId": row.try_get::<String, _>("collection_item_id").ok(),
                "rollingStockId": row.try_get::<Option<String>, _>("rolling_stock_id").ok().flatten(),
                "notes": row.try_get::<Option<String>, _>("notes").ok().flatten(),
                "dccAddress": row.try_get::<Option<i64>, _>("dcc_address").ok().flatten(),
                "installedDecoderId": row.try_get::<Option<String>, _>("installed_decoder_id").ok().flatten(),
                "decoderFromStock": decoder_from_stock(row),
                "currentCouplerId": row.try_get::<Option<String>, _>("current_coupler_id").ok().flatten(),
            }))
        })
        .collect();
    data["ownedRollingStocks"] = json!(owned_rolling_stocks);

    Ok(())
}

async fn export_sellers_if_needed(
    data: &mut Value,
    pool: &SqlitePool,
    should_export: bool,
) -> Result<(), ExportError> {
    if !should_export {
        return Ok(());
    }

    let rows = sqlx::query(
        "SELECT id, name, type, email, phone, website_url, \
                street_address, city, state_region, postal_code, country_code, is_favourite \
         FROM sellers ORDER BY name",
    )
    .fetch_all(pool)
    .await
    .map_err(|e| ExportError::DatabaseError(e.to_string()))?;

    let sellers: Vec<Value> = rows.iter().map(build_seller_value).collect();
    data["sellers"] = json!(sellers);

    Ok(())
}

async fn export_maintenance_logs_if_needed(
    data: &mut Value,
    pool: &SqlitePool,
    should_export: bool,
) -> Result<(), ExportError> {
    if !should_export {
        return Ok(());
    }

    let card_rows = sqlx::query(
        "SELECT mc.id, ors.collection_item_id, ors.id AS owned_rolling_stock_id, \
                mc.last_maintenance_date, mc.next_maintenance_date \
         FROM maintenance_cards mc \
         JOIN owned_rolling_stocks ors ON ors.id = mc.owned_rolling_stock_id \
         ORDER BY mc.id",
    )
    .fetch_all(pool)
    .await
    .map_err(|e| ExportError::DatabaseError(e.to_string()))?;

    let mut maintenance_cards: Vec<Value> = Vec::new();
    for card_row in &card_rows {
        let card_id: String = card_row
            .try_get("id")
            .map_err(|e| ExportError::DatabaseError(e.to_string()))?;

        let event_rows = sqlx::query(
            "SELECT id, date_performed, maintenance_type, notes \
             FROM maintenance_events \
             WHERE maintenance_card_id = ? \
             ORDER BY date_performed",
        )
        .bind(&card_id)
        .fetch_all(pool)
        .await
        .map_err(|e| ExportError::DatabaseError(e.to_string()))?;

        let events: Vec<Value> = event_rows
            .iter()
            .map(|ev| {
                let schema_type = ev
                    .try_get::<Option<String>, _>("maintenance_type")
                    .ok()
                    .flatten()
                    .as_deref()
                    .and_then(db_maintenance_type_to_schema)
                    .unwrap_or("repair");
                strip_null_fields(json!({
                    "id": ev.try_get::<String, _>("id").ok(),
                    "date": ev.try_get::<String, _>("date_performed").ok(),
                    "type": schema_type,
                    "description": ev.try_get::<Option<String>, _>("notes").ok().flatten(),
                }))
            })
            .collect();

        maintenance_cards.push(strip_null_fields(json!({
            "id": card_id,
            "collectionItemId": card_row.try_get::<String, _>("collection_item_id").ok(),
            "ownedRollingStockId": card_row.try_get::<String, _>("owned_rolling_stock_id").ok(),
            "lastMaintenanceDate": card_row.try_get::<Option<String>, _>("last_maintenance_date").ok().flatten(),
            "nextMaintenanceDate": card_row.try_get::<Option<String>, _>("next_maintenance_date").ok().flatten(),
            "events": events,
        })));
    }
    data["maintenanceCards"] = json!(maintenance_cards);

    Ok(())
}

async fn export_track_inventory_if_needed(
    data: &mut Value,
    pool: &SqlitePool,
    media_root: &Path,
    should_export: bool,
) -> Result<(), ExportError> {
    if !should_export {
        return Ok(());
    }

    let tp_rows = sqlx::query(
        "SELECT track_id, manufacturer_id, product_code, \
                track_type, track_code, with_roadbed, length_mm, radius_mm, \
                scale, power_method \
         FROM track_products ORDER BY track_id",
    )
    .fetch_all(pool)
    .await
    .map_err(|e| ExportError::DatabaseError(e.to_string()))?;

    let mut track_products: Vec<Value> = Vec::with_capacity(tp_rows.len());
    for row in &tp_rows {
        let track_id: String = row
            .try_get("track_id")
            .map_err(|e| ExportError::DatabaseError(e.to_string()))?;
        let product_code: String = row.try_get("product_code").unwrap_or_default();
        let translation_rows = sqlx::query(
            "SELECT language_code, description, details \
             FROM track_product_translations WHERE track_id = ?",
        )
        .bind(&track_id)
        .fetch_all(pool)
        .await
        .map_err(|e| ExportError::DatabaseError(e.to_string()))?;
        let (description, details) = localized_texts(&translation_rows);

        track_products.push(strip_null_fields(json!({
            "trackId": track_id,
            "manufacturerId": row.try_get::<String, _>("manufacturer_id").ok(),
            "productCode": product_code,
            "description": description,
            "details": if details.is_empty() { Value::Null } else { Value::Object(details) },
            "trackType": row.try_get::<Option<String>, _>("track_type").ok().flatten(),
            "trackCode": row.try_get::<Option<String>, _>("track_code").ok().flatten(),
            "withRoadbed": row.try_get::<i64, _>("with_roadbed").ok().map(|v| v != 0),
            "length": track_measure(row.try_get("length_mm").map_err(|e| ExportError::DatabaseError(e.to_string()))?),
            "radius": track_measure(row.try_get("radius_mm").map_err(|e| ExportError::DatabaseError(e.to_string()))?),
            "scale": row.try_get::<Option<String>, _>("scale").map_err(|e| ExportError::DatabaseError(e.to_string()))?,
            "powerMethod": row.try_get::<Option<String>, _>("power_method").map_err(|e| ExportError::DatabaseError(e.to_string()))?,
            "image": probe_image(media_root, ImageFolder::Tracks, &track_id),
        })));
    }
    data["trackProducts"] = json!(track_products);

    let inv_rows = sqlx::query("SELECT id, name, description FROM track_inventories ORDER BY id")
        .fetch_all(pool)
        .await
        .map_err(|e| ExportError::DatabaseError(e.to_string()))?;

    let mut referenced_seller_ids: std::collections::HashSet<String> =
        std::collections::HashSet::new();
    let mut track_inventories: Vec<Value> = Vec::new();
    for inv_row in &inv_rows {
        let inv_id: String = inv_row
            .try_get("id")
            .map_err(|e| ExportError::DatabaseError(e.to_string()))?;

        let item_rows = sqlx::query(
            "SELECT track_id, quantity, required \
             FROM track_inventory_items WHERE inventory_id = ? ORDER BY track_id",
        )
        .bind(&inv_id)
        .fetch_all(pool)
        .await
        .map_err(|e| ExportError::DatabaseError(e.to_string()))?;

        let items: Vec<Value> = item_rows
            .iter()
            .map(|row| {
                strip_null_fields(json!({
                    "trackId": row.try_get::<String, _>("track_id").ok(),
                    "quantity": row.try_get::<i64, _>("quantity").ok(),
                    "required": row.try_get::<i64, _>("required").ok(),
                }))
            })
            .collect();

        let purchase_rows = sqlx::query(
            "SELECT id, track_id, quantity, price_amount, price_currency, \
                    seller_id, purchase_date \
             FROM track_purchases WHERE inventory_id = ? ORDER BY purchase_date",
        )
        .bind(&inv_id)
        .fetch_all(pool)
        .await
        .map_err(|e| ExportError::DatabaseError(e.to_string()))?;

        let purchases: Vec<Value> = purchase_rows
            .iter()
            .map(|row| {
                let seller_id: Option<String> =
                    row.try_get::<Option<String>, _>("seller_id").ok().flatten();
                if let Some(ref sid) = seller_id {
                    referenced_seller_ids.insert(sid.clone());
                }
                let price_amount: i64 = row.try_get::<i64, _>("price_amount").unwrap_or(0);
                let price_currency: String = row
                    .try_get::<String, _>("price_currency")
                    .unwrap_or_else(|_| "EUR".to_string());
                strip_null_fields(json!({
                    "id": row.try_get::<String, _>("id").ok(),
                    "trackId": row.try_get::<String, _>("track_id").ok(),
                    "quantity": row.try_get::<i64, _>("quantity").ok(),
                    "price": { "amount": price_amount, "currency": price_currency },
                    "sellerId": seller_id,
                    "purchaseDate": row.try_get::<String, _>("purchase_date").ok(),
                }))
            })
            .collect();

        track_inventories.push(strip_null_fields(json!({
            "id": inv_id,
            "name": inv_row.try_get::<String, _>("name").ok(),
            "description": inv_row.try_get::<Option<String>, _>("description").ok().flatten(),
            "items": items,
            "purchases": purchases,
        })));
    }
    data["trackInventories"] = json!(track_inventories);

    add_referenced_sellers(data, pool, &referenced_seller_ids).await
}

/// Adds the sellers that exported purchases and tracked prices refer to, unless they are already there.
async fn add_referenced_sellers(
    data: &mut Value,
    pool: &SqlitePool,
    referenced_seller_ids: &std::collections::HashSet<String>,
) -> Result<(), ExportError> {
    if referenced_seller_ids.is_empty() {
        return Ok(());
    }

    let existing_sellers: Vec<Value> = data["sellers"].as_array().cloned().unwrap_or_default();
    let existing_ids: std::collections::HashSet<String> = existing_sellers
        .iter()
        .filter_map(|seller| seller["id"].as_str().map(|id| id.to_string()))
        .collect();

    let missing_ids: Vec<&String> = referenced_seller_ids
        .iter()
        .filter(|id| !existing_ids.contains(*id))
        .collect();

    if !missing_ids.is_empty() {
        let placeholders = missing_ids
            .iter()
            .map(|_| "?")
            .collect::<Vec<_>>()
            .join(", ");
        let query = format!(
            "SELECT id, name, type, email, phone, website_url, \
                    street_address, city, state_region, postal_code, country_code, is_favourite \
             FROM sellers WHERE id IN ({}) ORDER BY name",
            placeholders
        );
        let mut q = sqlx::query(sqlx::AssertSqlSafe(query));
        for id in &missing_ids {
            q = q.bind(id.as_str());
        }
        let seller_rows = q
            .fetch_all(pool)
            .await
            .map_err(|e| ExportError::DatabaseError(e.to_string()))?;

        let mut all_sellers = existing_sellers;
        for row in &seller_rows {
            all_sellers.push(build_seller_value(row));
        }
        data["sellers"] = json!(all_sellers);
    }

    Ok(())
}

/// Id, packages, pieces per package, price of a package, currency, seller and date
type SparePurchaseRow = (String, i64, i64, i64, String, Option<String>, String);

/// The services are referred to only when they are exported too.
async fn export_spare_parts_if_needed(
    data: &mut Value,
    pool: &SqlitePool,
    should_export: bool,
    with_services: bool,
) -> Result<(), ExportError> {
    if !should_export {
        return Ok(());
    }
    let db_error = |e: sqlx::Error| ExportError::DatabaseError(e.to_string());

    type ProductRow = (
        String,
        String,
        String,
        Option<String>,
        Option<String>,
        String,
        i64,
    );
    let product_rows: Vec<ProductRow> = sqlx::query_as(
        "SELECT id, name, manufacturer_id, product_code, description, part_type, package_size \
         FROM spare_products ORDER BY id",
    )
    .fetch_all(pool)
    .await
    .map_err(db_error)?;

    let mut referenced_seller_ids = std::collections::HashSet::new();
    let mut products: Vec<Value> = Vec::with_capacity(product_rows.len());
    for (id, name, manufacturer_id, product_code, description, part_type, package_size) in
        product_rows
    {
        let purchase_rows: Vec<SparePurchaseRow> = sqlx::query_as(
            "SELECT id, quantity, package_size, unit_price_amount, price_currency, seller_id, \
                        purchase_date \
                 FROM spare_purchases WHERE spare_product_id = ? ORDER BY purchase_date, rowid",
        )
        .bind(&id)
        .fetch_all(pool)
        .await
        .map_err(db_error)?;
        let mut purchases: Vec<Value> = Vec::with_capacity(purchase_rows.len());
        for (id, quantity, package_size, amount, currency, seller_id, date) in purchase_rows {
            referenced_seller_ids.extend(seller_id.clone());
            purchases.push(strip_null_fields(json!({
                "id": id,
                "quantity": quantity,
                "packageSize": package_size,
                "unitPrice": { "amount": amount, "currency": currency },
                "sellerId": seller_id,
                "purchaseDate": date,
            })));
        }

        let consumptions: Vec<Value> = sqlx::query_as::<_, (String, i64, String, Option<String>)>(
            "SELECT id, -quantity, movement_date, maintenance_event_id \
             FROM spare_stock_movements \
             WHERE spare_product_id = ? AND kind = 'MAINTENANCE' ORDER BY movement_date, rowid",
        )
        .bind(&id)
        .fetch_all(pool)
        .await
        .map_err(db_error)?
        .into_iter()
        .map(|(id, quantity, date, event_id)| {
            strip_null_fields(json!({
                "id": id,
                "quantity": quantity,
                "date": date,
                "maintenanceEventId": event_id.filter(|_| with_services),
            }))
        })
        .collect();

        products.push(strip_null_fields(json!({
            "id": id,
            "name": name,
            "manufacturerId": manufacturer_id,
            "productCode": product_code,
            "description": description,
            "partType": part_type,
            "packageSize": package_size,
            "purchases": purchases,
            "consumptions": consumptions,
        })));
    }
    data["spareProducts"] = json!(products);

    add_referenced_sellers(data, pool, &referenced_seller_ids).await
}

async fn export_scenery_inventory_if_needed(
    data: &mut Value,
    pool: &SqlitePool,
    media_root: &Path,
    should_export: bool,
) -> Result<(), ExportError> {
    if !should_export {
        return Ok(());
    }
    let db_error = |e: sqlx::Error| ExportError::DatabaseError(e.to_string());

    let product_rows = sqlx::query(
        "SELECT id, manufacturer_id, product_code, category, scale, length_mm, width_mm, \
                height_mm, delivery_date \
         FROM scenery_products ORDER BY id",
    )
    .fetch_all(pool)
    .await
    .map_err(db_error)?;

    let mut products: Vec<Value> = Vec::with_capacity(product_rows.len());
    for row in &product_rows {
        let id: String = row.try_get("id").map_err(db_error)?;
        let translation_rows = sqlx::query(
            "SELECT language_code, description, details \
             FROM scenery_product_translations WHERE scenery_id = ?",
        )
        .bind(&id)
        .fetch_all(pool)
        .await
        .map_err(db_error)?;
        let (description, details) = localized_texts(&translation_rows);
        products.push(strip_null_fields(json!({
            "id": id,
            "manufacturerId": row.try_get::<String, _>("manufacturer_id").map_err(db_error)?,
            "productCode": row.try_get::<String, _>("product_code").map_err(db_error)?,
            "description": description,
            "details": if details.is_empty() { Value::Null } else { Value::Object(details) },
            "category": row.try_get::<Option<String>, _>("category").map_err(db_error)?,
            "scale": row.try_get::<String, _>("scale").map_err(db_error)?,
            "lengthMm": row.try_get::<Option<i64>, _>("length_mm").map_err(db_error)?,
            "widthMm": row.try_get::<Option<i64>, _>("width_mm").map_err(db_error)?,
            "heightMm": row.try_get::<Option<i64>, _>("height_mm").map_err(db_error)?,
            "deliveryDate": row.try_get::<Option<String>, _>("delivery_date").map_err(db_error)?,
            "image": probe_image(media_root, ImageFolder::Accessories, &id),
        })));
    }
    data["sceneryProducts"] = json!(products);

    let inventory_rows: Vec<(String, String, Option<String>)> =
        sqlx::query_as("SELECT id, name, description FROM scenery_inventories ORDER BY id")
            .fetch_all(pool)
            .await
            .map_err(db_error)?;

    let mut referenced_seller_ids = std::collections::HashSet::new();
    let mut inventories: Vec<Value> = Vec::with_capacity(inventory_rows.len());
    for (id, name, description) in inventory_rows {
        let items: Vec<Value> = sqlx::query_as::<_, (String, i64)>(
            "SELECT scenery_id, quantity \
             FROM scenery_inventory_items WHERE inventory_id = ? ORDER BY scenery_id",
        )
        .bind(&id)
        .fetch_all(pool)
        .await
        .map_err(db_error)?
        .into_iter()
        .map(|(scenery_id, quantity)| json!({ "sceneryId": scenery_id, "quantity": quantity }))
        .collect();

        let purchase_rows = sqlx::query(
            "SELECT id, scenery_id, quantity, price_amount, price_currency, seller_id, \
                    purchase_date \
             FROM scenery_purchases WHERE inventory_id = ? ORDER BY purchase_date, rowid",
        )
        .bind(&id)
        .fetch_all(pool)
        .await
        .map_err(db_error)?;
        let mut purchases: Vec<Value> = Vec::with_capacity(purchase_rows.len());
        for row in &purchase_rows {
            let seller_id: Option<String> = row.try_get("seller_id").map_err(db_error)?;
            referenced_seller_ids.extend(seller_id.clone());
            purchases.push(strip_null_fields(json!({
                "id": row.try_get::<String, _>("id").map_err(db_error)?,
                "sceneryId": row.try_get::<String, _>("scenery_id").map_err(db_error)?,
                "quantity": row.try_get::<i64, _>("quantity").map_err(db_error)?,
                "price": {
                    "amount": row.try_get::<i64, _>("price_amount").map_err(db_error)?,
                    "currency": row.try_get::<String, _>("price_currency").map_err(db_error)?,
                },
                "sellerId": seller_id,
                "purchaseDate": row.try_get::<String, _>("purchase_date").map_err(db_error)?,
            })));
        }

        inventories.push(strip_null_fields(json!({
            "id": id,
            "name": name,
            "description": description,
            "items": items,
            "purchases": purchases,
        })));
    }
    data["sceneryInventories"] = json!(inventories);

    add_referenced_sellers(data, pool, &referenced_seller_ids).await
}

async fn export_publications_if_needed(
    data: &mut Value,
    pool: &SqlitePool,
    media_root: &Path,
    should_export: bool,
) -> Result<(), ExportError> {
    if !should_export {
        return Ok(());
    }
    let mut connection = pool
        .acquire()
        .await
        .map_err(|e| ExportError::DatabaseError(e.to_string()))?;
    let (series, mut publications) = export_publications(&mut connection)
        .await
        .map_err(|e| ExportError::DatabaseError(e.to_string()))?;
    for publication in &mut publications {
        publication.image = probe_image(media_root, ImageFolder::Publications, &publication.id);
    }
    data["magazineSeries"] = json!(series);
    let referenced_seller_ids = publications
        .iter()
        .filter_map(|publication| publication.purchase.as_ref()?.seller_id.clone())
        .collect();
    data["publications"] = strip_null_fields(json!(publications));
    // The pool may have no other connection to give
    drop(connection);
    add_referenced_sellers(data, pool, &referenced_seller_ids).await
}

/// Adds the prototypes and liveries that are custom, or that the exported records refer to.
async fn export_prototypes_and_liveries_if_needed(
    data: &mut Value,
    pool: &SqlitePool,
    include_railway_models: bool,
    include_train_formations: bool,
) -> Result<(), ExportError> {
    if !include_railway_models && !include_train_formations {
        return Ok(());
    }

    let prototype_rows = sqlx::query(
        "SELECT p.* FROM prototypes p \
         WHERE p.is_custom = 1 \
            OR (?1 AND p.id IN (SELECT prototype_id FROM rolling_stocks)) \
            OR (?2 AND p.id IN (SELECT prototype_id FROM formation_elements)) \
         ORDER BY p.id",
    )
    .bind(include_railway_models)
    .bind(include_train_formations)
    .fetch_all(pool)
    .await
    .map_err(|e| ExportError::DatabaseError(e.to_string()))?;
    let text_rows = sqlx::query(
        "SELECT prototype_id, language_code, series_label, friendly_name, notes \
         FROM prototype_translations",
    )
    .fetch_all(pool)
    .await
    .map_err(|e| ExportError::DatabaseError(e.to_string()))?;
    let mut labels = TextsById::default();
    let mut nicknames = TextsById::default();
    let mut notes = TextsById::default();
    for row in &text_rows {
        let text = |column: &str| row.try_get::<Option<String>, _>(column).ok().flatten();
        if let (Some(id), Some(language)) = (text("prototype_id"), text("language_code")) {
            labels.add(&id, &language, text("series_label"));
            nicknames.add(&id, &language, text("friendly_name"));
            notes.add(&id, &language, text("notes"));
        }
    }

    let prototypes: Vec<Value> = prototype_rows
        .iter()
        .map(|row| {
            let id: String = row
                .try_get("id")
                .map_err(|e| ExportError::DatabaseError(e.to_string()))?;
            let text = |column: &str| row.try_get::<Option<String>, _>(column).ok().flatten();
            let flag = |column: &str| row.try_get::<Option<bool>, _>(column).ok().flatten();
            Ok(strip_null_fields(json!({
                "railwayCompanyId": text("railway_company_id"),
                "seriesCode": text("series_code"),
                "variantCode": text("variant_code"),
                "familyCode": text("family_code"),
                "seriesLabel": labels.take(&id),
                "friendlyName": nicknames.take(&id),
                "notes": notes.take(&id),
                "specificationType": text("specification_type"),
                "locomotiveType": text("locomotive_type"),
                "serviceLevel": text("service_level"),
                "passengerCarType": text("passenger_car_type"),
                "freightCarType": text("freight_car_type"),
                "railcarType": text("railcar_type"),
                "electricMultipleUnitType": text("electric_multiple_unit_type"),
                "elementsCount": row.try_get::<Option<i64>, _>("elements_count").ok().flatten(),
                "isPermanentlyCoupled": flag("is_permanently_coupled"),
                "isMotorized": flag("is_motorized").unwrap_or_default(),
                "defaultIsDummy": flag("default_is_dummy").unwrap_or_default(),
                "isCustom": flag("is_custom").unwrap_or_default(),
                "id": id,
            })))
        })
        .collect::<Result<_, ExportError>>()?;
    data["prototypes"] = json!(prototypes);

    let livery_rows: Vec<(String, String, String, bool)> = sqlx::query_as(
        "SELECT l.id, l.railway_company_id, l.code, l.is_custom FROM liveries l \
         WHERE l.is_custom = 1 \
            OR (?1 AND l.id IN (SELECT livery_id FROM rolling_stocks)) \
            OR (?2 AND l.id IN (SELECT livery_id FROM formation_elements)) \
         ORDER BY l.id",
    )
    .bind(include_railway_models)
    .bind(include_train_formations)
    .fetch_all(pool)
    .await
    .map_err(|e| ExportError::DatabaseError(e.to_string()))?;
    let texts: Vec<(String, String, Option<String>)> =
        sqlx::query_as("SELECT livery_id, language_code, name FROM livery_translations")
            .fetch_all(pool)
            .await
            .map_err(|e| ExportError::DatabaseError(e.to_string()))?;
    let mut names = TextsById::default();
    for (id, language, name) in texts {
        names.add(&id, &language, name);
    }
    let liveries: Vec<Value> = livery_rows
        .into_iter()
        .map(|(id, railway_company_id, code, is_custom)| {
            json!({
                "railwayCompanyId": railway_company_id,
                "code": code,
                "name": names.take(&id).unwrap_or_else(|| json!({})),
                "isCustom": is_custom,
                "id": id,
            })
        })
        .collect();
    data["liveries"] = json!(liveries);
    Ok(())
}

/// The texts of many records, by record and then by language.
#[derive(Default)]
struct TextsById(HashMap<String, Map<String, Value>>);

impl TextsById {
    fn add(&mut self, id: &str, language: &str, text: Option<String>) {
        if let Some(text) = text.filter(|text| !text.trim().is_empty()) {
            let texts = self.0.entry(id.to_string()).or_default();
            texts.insert(language.to_string(), json!(text));
        }
    }

    fn take(&mut self, id: &str) -> Option<Value> {
        self.0.remove(id).map(Value::Object)
    }
}

async fn export_train_formations_if_needed(
    data: &mut Value,
    pool: &SqlitePool,
    should_export: bool,
) -> Result<(), ExportError> {
    if !should_export {
        return Ok(());
    }

    let cat_rows =
        sqlx::query("SELECT id, name, is_custom FROM formation_categories ORDER BY name")
            .fetch_all(pool)
            .await
            .map_err(|e| ExportError::DatabaseError(e.to_string()))?;

    let formation_categories: Vec<Value> = cat_rows
        .iter()
        .map(|row| {
            json!({
                "id": row.try_get::<String, _>("id").ok(),
                "name": row.try_get::<String, _>("name").ok(),
                "isCustom": row.try_get::<i64, _>("is_custom").ok().map(|v| v != 0).unwrap_or(false),
            })
        })
        .collect();
    data["formationCategories"] = json!(formation_categories);

    if data["railwayCompanies"].is_null() || data["railwayCompanies"] == json!(null) {
        let rc_rows = sqlx::query(
            "SELECT id, name, country_code, status, operating_since, operating_until, is_favourite, is_custom \
             FROM railway_companies ORDER BY name",
        )
        .fetch_all(pool)
        .await
        .map_err(|e| ExportError::DatabaseError(e.to_string()))?;

        let railway_companies: Vec<Value> = rc_rows
            .iter()
            .map(|row| {
                strip_null_fields(json!({
                    "id": row.try_get::<String, _>("id").ok(),
                    "name": row.try_get::<String, _>("name").ok(),
                    "countryCode": row.try_get::<Option<String>, _>("country_code").ok().flatten(),
                    "status": enum_value(row.try_get::<Option<String>, _>("status").ok().flatten(), db_railway_company_status_to_schema),
                    "operatingSince": row.try_get::<Option<String>, _>("operating_since").ok().flatten(),
                    "operatingUntil": row.try_get::<Option<String>, _>("operating_until").ok().flatten(),
                    "isFavourite": row.try_get::<bool, _>("is_favourite").ok().filter(|favourite| *favourite),
                    "isCustom": row.try_get::<bool, _>("is_custom").ok().filter(|custom| *custom),
                }))
            })
            .collect();
        data["railwayCompanies"] = json!(railway_companies);
    }

    let tf_rows = sqlx::query(
        "SELECT id, name, category_id, start_year, end_year, epoch, notes, \
                origin, destination, train_number \
         FROM train_formations ORDER BY name",
    )
    .fetch_all(pool)
    .await
    .map_err(|e| ExportError::DatabaseError(e.to_string()))?;

    let mut train_formations: Vec<Value> = Vec::new();
    for tf_row in &tf_rows {
        let tf_id: String = tf_row
            .try_get("id")
            .map_err(|e| ExportError::DatabaseError(e.to_string()))?;

        let elem_rows = sqlx::query(
            "SELECT id, prototype_id, owned_rolling_stock_id, snapshot_series_code, \
                    snapshot_company_name, position_order, traction_override, \
                    NULLIF(match_rule, 'PROTOTYPE') AS match_rule, \
                    service_level, livery_id, road_number, note, evidence \
             FROM formation_elements \
             WHERE formation_id = ? ORDER BY position_order",
        )
        .bind(&tf_id)
        .fetch_all(pool)
        .await
        .map_err(|e| ExportError::DatabaseError(e.to_string()))?;

        let mut elements: Vec<Value> = Vec::with_capacity(elem_rows.len());
        for row in &elem_rows {
            let element_id: String = row
                .try_get("id")
                .map_err(|e| ExportError::DatabaseError(e.to_string()))?;
            let optional_text = |column: &str| {
                row.try_get::<Option<String>, _>(column)
                    .map_err(|e| ExportError::DatabaseError(e.to_string()))
            };

            let loads: Vec<(String, Option<String>, i64)> = sqlx::query_as(
                "SELECT size, livery, quantity FROM formation_element_loads \
                 WHERE element_id = ? ORDER BY position",
            )
            .bind(&element_id)
            .fetch_all(pool)
            .await
            .map_err(|e| ExportError::DatabaseError(e.to_string()))?;
            let loads: Vec<Value> = loads
                .into_iter()
                .map(|(size, livery, quantity)| {
                    json!({ "size": size, "livery": livery, "quantity": quantity })
                })
                .collect();

            elements.push(strip_null_fields(json!({
                "id": element_id,
                "prototypeId": row.try_get::<String, _>("prototype_id").ok(),
                "ownedRollingStockId": optional_text("owned_rolling_stock_id")?,
                "snapshotSeriesCode": optional_text("snapshot_series_code")?,
                "snapshotCompanyName": optional_text("snapshot_company_name")?,
                "positionOrder": row.try_get::<i64, _>("position_order").ok(),
                "tractionOverride": row.try_get::<i64, _>("traction_override").ok().unwrap_or(0),
                "matchRule": optional_text("match_rule")?,
                "serviceLevel": optional_text("service_level")?,
                "liveryId": optional_text("livery_id")?,
                "roadNumber": optional_text("road_number")?,
                "note": optional_text("note")?,
                "evidence": optional_text("evidence")?,
                "loads": (!loads.is_empty()).then_some(loads),
            })));
        }

        let source_rows: Vec<(String, String, Option<String>, Option<String>)> = sqlx::query_as(
            "SELECT id, title, link, note FROM formation_sources \
             WHERE formation_id = ? ORDER BY position",
        )
        .bind(&tf_id)
        .fetch_all(pool)
        .await
        .map_err(|e| ExportError::DatabaseError(e.to_string()))?;
        // Left out when empty, so that older versions can still read the archive
        let sources = (!source_rows.is_empty()).then(|| {
            source_rows
                .into_iter()
                .map(|(id, title, link, note)| {
                    strip_null_fields(
                        json!({ "id": id, "title": title, "link": link, "note": note }),
                    )
                })
                .collect::<Vec<_>>()
        });

        let optional_text = |column: &str| {
            tf_row
                .try_get::<Option<String>, _>(column)
                .map_err(|e| ExportError::DatabaseError(e.to_string()))
        };
        train_formations.push(strip_null_fields(json!({
            "id": tf_id,
            "name": tf_row.try_get::<String, _>("name").ok(),
            "categoryId": tf_row.try_get::<Option<String>, _>("category_id").ok().flatten(),
            "startYear": tf_row.try_get::<Option<i64>, _>("start_year").ok().flatten(),
            "endYear": tf_row.try_get::<Option<i64>, _>("end_year").ok().flatten(),
            "epoch": tf_row.try_get::<Option<String>, _>("epoch").ok().flatten(),
            "notes": tf_row.try_get::<Option<String>, _>("notes").ok().flatten(),
            "origin": optional_text("origin")?,
            "destination": optional_text("destination")?,
            "trainNumber": optional_text("train_number")?,
            "sources": sources,
            "elements": elements,
        })));
    }
    data["trainFormations"] = json!(train_formations);

    Ok(())
}

async fn export_wishlists_if_needed(
    data: &mut Value,
    pool: &SqlitePool,
    should_export: bool,
) -> Result<(), ExportError> {
    if !should_export {
        return Ok(());
    }

    let wl_rows = sqlx::query("SELECT id, name, notes, is_default FROM wishlists ORDER BY name")
        .fetch_all(pool)
        .await
        .map_err(|e| ExportError::DatabaseError(e.to_string()))?;

    let mut referenced_seller_ids = std::collections::HashSet::new();
    let mut tracked_prices = export_tracked_prices(pool, &mut referenced_seller_ids).await?;
    let mut wishlists: Vec<Value> = Vec::new();
    for wl_row in &wl_rows {
        let wl_id: String = wl_row
            .try_get("id")
            .map_err(|e| ExportError::DatabaseError(e.to_string()))?;

        let item_rows = sqlx::query(
            "SELECT id, railway_model_id, priority, status, added_date, removed_date, \
                    notes, desired_price_amount, desired_price_currency, \
                    purchased_price_amount, purchased_price_currency \
             FROM wishlist_items WHERE wishlist_id = ? ORDER BY added_date",
        )
        .bind(&wl_id)
        .fetch_all(pool)
        .await
        .map_err(|e| ExportError::DatabaseError(e.to_string()))?;

        let items: Vec<Value> = item_rows
            .iter()
            .map(|row| {
                let desired_price = match (
                    row.try_get::<Option<i64>, _>("desired_price_amount")
                        .ok()
                        .flatten(),
                    row.try_get::<Option<String>, _>("desired_price_currency")
                        .ok()
                        .flatten(),
                ) {
                    (Some(amount), Some(currency)) => {
                        json!({ "amount": amount, "currency": currency })
                    }
                    _ => Value::Null,
                };
                let purchased_price = match (
                    row.try_get::<Option<i64>, _>("purchased_price_amount")
                        .ok()
                        .flatten(),
                    row.try_get::<Option<String>, _>("purchased_price_currency")
                        .ok()
                        .flatten(),
                ) {
                    (Some(amount), Some(currency)) => {
                        json!({ "amount": amount, "currency": currency })
                    }
                    _ => Value::Null,
                };
                let id = row.try_get::<String, _>("id").ok();
                let mut item = strip_null_fields(json!({
                    "id": id,
                    "railwayModelId": row.try_get::<String, _>("railway_model_id").ok(),
                    "priority": row.try_get::<String, _>("priority").ok(),
                    "status": row.try_get::<String, _>("status").ok(),
                    "addedDate": row.try_get::<String, _>("added_date").ok(),
                    "removedDate": row.try_get::<Option<String>, _>("removed_date").ok().flatten(),
                    "notes": row.try_get::<Option<String>, _>("notes").ok().flatten(),
                    "desiredPrice": desired_price,
                    "purchasedPrice": purchased_price,
                }));
                if let Some(prices) = id.and_then(|id| tracked_prices.remove(&id)) {
                    item["trackedPrices"] = json!(prices);
                }
                item
            })
            .collect();

        wishlists.push(strip_null_fields(json!({
            "id": wl_id,
            "name": wl_row.try_get::<String, _>("name").ok(),
            "notes": wl_row.try_get::<Option<String>, _>("notes").ok().flatten(),
            "isDefault": wl_row.try_get::<i64, _>("is_default").ok().map(|v| v != 0).unwrap_or(false),
            "items": items,
        })));
    }
    data["wishlists"] = json!(wishlists);

    add_referenced_sellers(data, pool, &referenced_seller_ids).await
}

/// The prices tracked on wishlist items, by item, noting the sellers they refer to.
async fn export_tracked_prices(
    pool: &SqlitePool,
    referenced_seller_ids: &mut std::collections::HashSet<String>,
) -> Result<std::collections::HashMap<String, Vec<Value>>, ExportError> {
    let rows: Vec<(String, String, String, i64, String, String)> = sqlx::query_as(
        "SELECT wishlist_item_id, id, seller_id, price_amount, price_currency, observed_on \
         FROM wishlist_item_prices ORDER BY observed_on, rowid",
    )
    .fetch_all(pool)
    .await
    .map_err(|e| ExportError::DatabaseError(e.to_string()))?;

    let mut prices: std::collections::HashMap<String, Vec<Value>> =
        std::collections::HashMap::new();
    for (item_id, id, seller_id, amount, currency, observed_on) in rows {
        prices.entry(item_id).or_default().push(json!({
            "id": id,
            "sellerId": seller_id,
            "price": { "amount": amount, "currency": currency },
            "observedOn": observed_on,
        }));
        referenced_seller_ids.insert(seller_id);
    }
    Ok(prices)
}

/// True when the decoder of the vehicle was taken from the stock, otherwise left out.
fn decoder_from_stock(row: &sqlx::sqlite::SqliteRow) -> Option<bool> {
    row.try_get("decoder_from_stock")
        .ok()
        .filter(|from_stock| *from_stock)
}

async fn export_decoder_purchases(data: &mut Value, pool: &SqlitePool) -> Result<(), ExportError> {
    let db_error = |e: sqlx::Error| ExportError::DatabaseError(e.to_string());
    let rows = sqlx::query(
        "SELECT id, decoder_id, quantity, unit_price_amount, price_currency, seller_id, \
                purchase_date \
         FROM decoder_purchases ORDER BY purchase_date, rowid",
    )
    .fetch_all(pool)
    .await
    .map_err(db_error)?;

    let mut referenced_seller_ids = std::collections::HashSet::new();
    let mut purchases: Vec<Value> = Vec::with_capacity(rows.len());
    for row in &rows {
        let seller_id: Option<String> = row.try_get("seller_id").map_err(db_error)?;
        referenced_seller_ids.extend(seller_id.clone());
        purchases.push(strip_null_fields(json!({
            "id": row.try_get::<String, _>("id").map_err(db_error)?,
            "decoderId": row.try_get::<String, _>("decoder_id").map_err(db_error)?,
            "quantity": row.try_get::<i64, _>("quantity").map_err(db_error)?,
            "unitPrice": {
                "amount": row.try_get::<i64, _>("unit_price_amount").map_err(db_error)?,
                "currency": row.try_get::<String, _>("price_currency").map_err(db_error)?,
            },
            "sellerId": seller_id,
            "purchaseDate": row.try_get::<String, _>("purchase_date").map_err(db_error)?,
        })));
    }
    data["decoderPurchases"] = json!(purchases);

    add_referenced_sellers(data, pool, &referenced_seller_ids).await
}

async fn export_dcc_roster_if_needed(
    data: &mut Value,
    pool: &SqlitePool,
    should_export: bool,
) -> Result<(), ExportError> {
    if !should_export {
        return Ok(());
    }

    let decoder_rows = sqlx::query(
        "SELECT id, manufacturer_id, product_code, decoder_type, protocol, decoder_interface \
         FROM decoders ORDER BY id",
    )
    .fetch_all(pool)
    .await
    .map_err(|e| ExportError::DatabaseError(e.to_string()))?;

    let decoders: Vec<Value> = decoder_rows
        .iter()
        .map(|row| {
            json!({
                "id": row.try_get::<String, _>("id").ok(),
                "manufacturerId": row.try_get::<String, _>("manufacturer_id").ok(),
                "productCode": row.try_get::<String, _>("product_code").ok(),
                "decoderType": row.try_get::<String, _>("decoder_type").ok(),
                "protocol": row.try_get::<String, _>("protocol").ok(),
                "decoderInterface": row.try_get::<String, _>("decoder_interface").ok(),
            })
        })
        .collect();
    data["decoders"] = json!(decoders);
    export_decoder_purchases(data, pool).await?;

    // An entry needs an address: without one, the decoder is only in the owned rolling stock
    let roster_rows = sqlx::query(
        "SELECT \
            REPLACE(id, 'trn:owned-rolling-stock:', 'trn:digital-rolling-stock:') AS id, \
            id AS owned_rolling_stock_id, \
            dcc_address, \
            installed_decoder_id, \
            decoder_from_stock \
         FROM owned_rolling_stocks \
         WHERE dcc_address IS NOT NULL \
         ORDER BY id",
    )
    .fetch_all(pool)
    .await
    .map_err(|e| ExportError::DatabaseError(e.to_string()))?;

    let digital_rolling_stocks: Vec<Value> = roster_rows
        .iter()
        .map(|row| {
            strip_null_fields(json!({
                "id": row.try_get::<String, _>("id").ok(),
                "ownedRollingStockId": row.try_get::<String, _>("owned_rolling_stock_id").ok(),
                "dccAddress": row.try_get::<i64, _>("dcc_address").ok(),
                "decoderId": row.try_get::<Option<String>, _>("installed_decoder_id").ok().flatten(),
                "decoderFromStock": decoder_from_stock(row),
            }))
        })
        .collect();
    data["digitalRollingStocks"] = json!(digital_rolling_stocks);

    Ok(())
}

async fn export_budget_if_needed(
    data: &mut Value,
    pool: &SqlitePool,
    should_export: bool,
) -> Result<(), ExportError> {
    if !should_export {
        return Ok(());
    }
    let db_error = |e: sqlx::Error| ExportError::DatabaseError(e.to_string());

    let budget: Option<(String, i64, String, i32)> =
        sqlx::query_as("SELECT mode, base_amount, currency, last_reset_year FROM budget_config")
            .fetch_optional(pool)
            .await
            .map_err(db_error)?;
    if let Some((mode, amount, currency, last_reset_year)) = budget {
        let years: Vec<(i32, String, i64, String)> = sqlx::query_as(
            "SELECT first_year, mode, base_amount, currency FROM budget_years ORDER BY first_year",
        )
        .fetch_all(pool)
        .await
        .map_err(db_error)?;
        let years: Vec<Value> = years
            .into_iter()
            .map(|(first_year, mode, amount, currency)| {
                json!({
                    "firstYear": first_year,
                    "mode": mode,
                    "baseAmount": { "amount": amount, "currency": currency },
                })
            })
            .collect();
        data["budget"] = json!({
            "mode": mode,
            "baseAmount": { "amount": amount, "currency": currency },
            "lastResetYear": last_reset_year,
            "years": years,
        });
    }

    let extra_budgets: Vec<(String, i32, u32, i64, String, Option<String>)> = sqlx::query_as(
        "SELECT id, year, month, amount, currency, reason \
         FROM extra_budgets ORDER BY year, month, id",
    )
    .fetch_all(pool)
    .await
    .map_err(db_error)?;
    data["extraBudgets"] = extra_budgets
        .into_iter()
        .map(|(id, year, month, amount, currency, reason)| {
            strip_null_fields(json!({
                "id": id,
                "year": year,
                "month": month,
                "amount": { "amount": amount, "currency": currency },
                "reason": reason,
            }))
        })
        .collect();

    Ok(())
}

// ─── Main builder ────────────────────────────────────────────────────────────

/// Build export manifest from selected entities.
///
/// Produces a manifest.json compatible with the import feature (spec 010).
/// The top-level key is `"data"` matching `ManifestDto.data` in the import DTO.
///
/// # Arguments
/// * `pool` - Database connection pool
/// * `selection` - Selected entity types to export
///
/// # Returns
/// A JSON manifest ready for archiving
pub async fn build_manifest(
    pool: &SqlitePool,
    selection: &ExportEntitySelection,
    media_root: &Path,
) -> Result<Value, ExportError> {
    let mut data = json!({});

    // Resolve FK dependencies so the exported manifest is always self-consistent.
    // Each entity must be present whenever something that references it is exported.
    let inclusions = resolve_export_inclusions(selection);

    export_manufacturers_if_needed(
        &mut data,
        pool,
        inclusions.include_railway_models
            || inclusions.include_track_inventory
            || inclusions.include_scenery_inventory
            || inclusions.include_spare_parts
            || inclusions.include_dcc_roster,
    )
    .await?;

    export_railway_models_if_needed(
        &mut data,
        pool,
        media_root,
        inclusions.include_railway_models,
    )
    .await?;

    export_collection_items_if_needed(&mut data, pool, inclusions.include_collection_items).await?;

    export_sellers_if_needed(&mut data, pool, inclusions.include_sellers).await?;

    export_maintenance_logs_if_needed(&mut data, pool, inclusions.include_maintenance_logs).await?;

    export_track_inventory_if_needed(
        &mut data,
        pool,
        media_root,
        inclusions.include_track_inventory,
    )
    .await?;

    export_scenery_inventory_if_needed(
        &mut data,
        pool,
        media_root,
        inclusions.include_scenery_inventory,
    )
    .await?;

    export_spare_parts_if_needed(
        &mut data,
        pool,
        inclusions.include_spare_parts,
        inclusions.include_maintenance_logs,
    )
    .await?;

    export_publications_if_needed(&mut data, pool, media_root, inclusions.include_publications)
        .await?;

    export_train_formations_if_needed(&mut data, pool, selection.include_train_formations).await?;

    export_prototypes_and_liveries_if_needed(
        &mut data,
        pool,
        inclusions.include_railway_models,
        selection.include_train_formations,
    )
    .await?;

    export_wishlists_if_needed(&mut data, pool, inclusions.include_wishlists).await?;

    export_dcc_roster_if_needed(&mut data, pool, inclusions.include_dcc_roster).await?;

    export_budget_if_needed(&mut data, pool, selection.include_budget).await?;

    let db_error = |e: sqlx::Error| ExportError::DatabaseError(e.to_string());
    let mut connection = pool.acquire().await.map_err(db_error)?;
    export_conversions(&mut data, &mut connection)
        .await
        .map_err(db_error)?;

    // Build final manifest — "data" key matches ManifestDto.data in the import feature
    let manifest = json!({
        "$schema": "https://rusty-shed.app/schemas/manifest/v2.json",
        "version": MANIFEST_VERSION,
        "exportedAt": chrono::Utc::now().to_rfc3339(),
        "source": "rusty-shed",
        "data": data
    });

    Ok(manifest)
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;
    use serde_json::json;
    use sqlx::SqlitePool;

    // ─── strip_null_fields ────────────────────────────────────────────────────

    #[test]
    fn it_should_strip_null_fields() {
        let input = json!({ "a": "hello", "b": null, "c": 42 });
        let result = strip_null_fields(input);
        assert_eq!(result, json!({ "a": "hello", "c": 42 }));
    }

    #[test]
    fn it_should_strip_null_fields_of_nested_objects() {
        let input = json!({ "outer": { "keep": "yes", "drop": null } });
        let result = strip_null_fields(input);
        assert_eq!(result, json!({ "outer": { "keep": "yes" } }));
    }

    #[test]
    fn it_should_strip_null_fields_of_array_items() {
        let input = json!([{ "x": 1, "y": null }, { "x": 2, "y": null }]);
        let result = strip_null_fields(input);
        assert_eq!(result, json!([{ "x": 1 }, { "x": 2 }]));
    }

    #[test]
    fn it_should_preserve_non_object_scalars_when_stripping_nulls() {
        let input = json!("hello");
        let result = strip_null_fields(input);
        assert_eq!(result, json!("hello"));

        let input2 = json!(123);
        let result2 = strip_null_fields(input2);
        assert_eq!(result2, json!(123));
    }

    // ─── enum_value ───────────────────────────────────────────────────────────

    #[test]
    fn it_should_convert_a_known_enum_value() {
        let result = enum_value(Some("ACTIVE".to_string()), db_manufacturer_status_to_schema);
        assert_eq!(result, Value::String("ACTIVE".to_string()));
    }

    #[test]
    fn it_should_return_null_for_an_unknown_enum_value() {
        let result = enum_value(
            Some("UNKNOWN".to_string()),
            db_manufacturer_status_to_schema,
        );
        assert_eq!(result, Value::Null);
    }

    #[test]
    fn it_should_return_null_for_a_missing_enum_value() {
        let result = enum_value(None, db_manufacturer_status_to_schema);
        assert_eq!(result, Value::Null);
    }

    // ─── db_category_to_schema ────────────────────────────────────────────────

    #[test]
    fn it_should_convert_every_category_to_the_schema() {
        assert_eq!(db_category_to_schema("LOCOMOTIVES"), "LOCOMOTIVES");
        assert_eq!(db_category_to_schema("PASSENGER_CARS"), "PASSENGER_CARS");
        assert_eq!(db_category_to_schema("FREIGHT_CARS"), "FREIGHT_CARS");
        assert_eq!(
            db_category_to_schema("ELECTRIC_MULTIPLE_UNITS"),
            "ELECTRIC_MULTIPLE_UNITS"
        );
        assert_eq!(db_category_to_schema("RAILCARS"), "RAILCARS");
        assert_eq!(db_category_to_schema("TRAIN_SETS"), "TRAIN_SETS");
        assert_eq!(db_category_to_schema("STARTER_SETS"), "STARTER_SETS");
        assert_eq!(db_category_to_schema("UNKNOWN"), "LOCOMOTIVES");
    }

    // ─── db_power_method_to_schema ────────────────────────────────────────────

    #[test]
    fn it_should_convert_every_power_method_to_the_schema() {
        assert_eq!(db_power_method_to_schema("AC"), "AC");
        assert_eq!(db_power_method_to_schema("TRIX_EXPRESS"), "TRIX_EXPRESS");
        assert_eq!(db_power_method_to_schema("DC"), "DC");
        assert_eq!(db_power_method_to_schema("UNKNOWN"), "DC");
    }

    // ─── db_seller_type_to_schema ─────────────────────────────────────────────

    #[test]
    fn it_should_convert_every_seller_type_to_the_schema() {
        assert_eq!(db_seller_type_to_schema("SHOP"), Some("SHOP"));
        assert_eq!(db_seller_type_to_schema("PRIVATE"), Some("PRIVATE"));
        assert_eq!(db_seller_type_to_schema("MARKETPLACE"), Some("MARKETPLACE"));
        assert_eq!(db_seller_type_to_schema("DISTRIBUTOR"), Some("DISTRIBUTOR"));
        assert_eq!(db_seller_type_to_schema("UNKNOWN"), None);
    }

    // ─── db_maintenance_type_to_schema ───────────────────────────────────────

    #[test]
    fn it_should_convert_every_maintenance_type_to_the_schema() {
        assert_eq!(
            db_maintenance_type_to_schema("WHEEL_CLEANING"),
            Some("cleaning")
        );
        assert_eq!(
            db_maintenance_type_to_schema("TRACK_CLEANING"),
            Some("cleaning")
        );
        assert_eq!(
            db_maintenance_type_to_schema("CONTACT_CLEANING"),
            Some("cleaning")
        );
        assert_eq!(
            db_maintenance_type_to_schema("LUBRICATION"),
            Some("lubrication")
        );
        assert_eq!(
            db_maintenance_type_to_schema("GEAR_GREASE"),
            Some("lubrication")
        );
        assert_eq!(
            db_maintenance_type_to_schema("MOTOR_BRUSH_REPLACEMENT"),
            Some("repair")
        );
        assert_eq!(
            db_maintenance_type_to_schema("TRACTION_TIRE_REPLACEMENT"),
            Some("repair")
        );
        assert_eq!(
            db_maintenance_type_to_schema("SPEAKER_REPAIR"),
            Some("repair")
        );
        assert_eq!(
            db_maintenance_type_to_schema("COUPLER_ADJUSTMENT"),
            Some("repair")
        );
        assert_eq!(
            db_maintenance_type_to_schema("DETAIL_REPAIR"),
            Some("repair")
        );
        assert_eq!(
            db_maintenance_type_to_schema("DECODER_INSTALL"),
            Some("repair")
        );
        assert_eq!(
            db_maintenance_type_to_schema("FIRMWARE_UPDATE"),
            Some("repair")
        );
        assert_eq!(
            db_maintenance_type_to_schema("STAY_ALIVE_INSTALL"),
            Some("repair")
        );
        assert_eq!(db_maintenance_type_to_schema("OTHER"), Some("repair"));
        assert_eq!(
            db_maintenance_type_to_schema("WEATHERING"),
            Some("modification")
        );
        assert_eq!(
            db_maintenance_type_to_schema("GENERAL_INSPECTION"),
            Some("inspection")
        );
        // unknown / future variants return None; caller provides fallback
        assert_eq!(db_maintenance_type_to_schema("UNKNOWN"), None);
    }

    // ─── db_model_condition_to_schema ─────────────────────────────────────────

    #[test]
    fn it_should_convert_every_model_condition_to_the_schema() {
        assert_eq!(db_model_condition_to_schema("MINT"), Some("MINT"));
        assert_eq!(db_model_condition_to_schema("NEAR_MINT"), Some("NEAR_MINT"));
        assert_eq!(db_model_condition_to_schema("EXCELLENT"), Some("EXCELLENT"));
        assert_eq!(db_model_condition_to_schema("VERY_GOOD"), Some("VERY_GOOD"));
        assert_eq!(db_model_condition_to_schema("GOOD"), Some("GOOD"));
        assert_eq!(db_model_condition_to_schema("FAIR"), Some("FAIR"));
        assert_eq!(db_model_condition_to_schema("POOR"), Some("POOR"));
        assert_eq!(db_model_condition_to_schema("FOR_PARTS"), Some("FOR_PARTS"));
        assert_eq!(db_model_condition_to_schema("UNKNOWN"), None);
    }

    // ─── db_purchase_condition_to_schema ──────────────────────────────────────

    #[test]
    fn it_should_convert_every_purchase_condition_to_the_schema() {
        assert_eq!(db_purchase_condition_to_schema("NEW"), Some("NEW"));
        assert_eq!(
            db_purchase_condition_to_schema("PRE_OWNED"),
            Some("PRE_OWNED")
        );
        assert_eq!(db_purchase_condition_to_schema("USED"), Some("PRE_OWNED"));
        assert_eq!(db_purchase_condition_to_schema("UNKNOWN"), None);
    }

    #[test]
    fn it_should_convert_every_availability_status_to_the_schema() {
        assert_eq!(
            db_availability_status_to_schema("AVAILABLE"),
            Some("AVAILABLE")
        );
        assert_eq!(
            db_availability_status_to_schema("ANNOUNCED"),
            Some("ANNOUNCED")
        );
        assert_eq!(
            db_availability_status_to_schema("CANCELLED"),
            Some("CANCELLED")
        );
        assert_eq!(
            db_availability_status_to_schema("DISCONTINUED"),
            Some("DISCONTINUED")
        );
        assert_eq!(db_availability_status_to_schema("UNKNOWN"), None);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_not_export_track_inventory_when_disabled(pool: SqlitePool) {
        let mut data = json!({});

        export_track_inventory_if_needed(&mut data, &pool, Path::new("unused"), false)
            .await
            .expect("export should no-op when disabled");

        assert!(data["trackProducts"].is_null());
        assert!(data["trackInventories"].is_null());
        assert!(data["sellers"].is_null());
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_export_track_inventory_and_merge_seller_references(pool: SqlitePool) {
        sqlx::query("INSERT INTO manufacturers (id, name, status) VALUES (?, ?, ?)")
            .bind("manufacturer-1")
            .bind("Manufacturer")
            .bind("ACTIVE")
            .execute(&pool)
            .await
            .expect("manufacturer insert should succeed");

        sqlx::query(
            "INSERT INTO sellers (id, name, type, email, phone, website_url, street_address, city, state_region, postal_code, country_code) \
             VALUES (?, ?, ?, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL)",
        )
        .bind("seller-existing")
        .bind("Existing Seller")
        .bind("SHOP")
        .execute(&pool)
        .await
        .expect("existing seller insert should succeed");

        sqlx::query(
            "INSERT INTO sellers (id, name, type, email, phone, website_url, street_address, city, state_region, postal_code, country_code) \
             VALUES (?, ?, ?, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL)",
        )
        .bind("seller-from-purchase")
        .bind("Purchase Seller")
        .bind("SHOP")
        .execute(&pool)
        .await
        .expect("purchase seller insert should succeed");

        sqlx::query(
            "INSERT INTO track_products \
               (id, track_id, manufacturer_id, product_code, track_type, track_code, with_roadbed, length_mm, radius_mm, created_at, updated_at, version) \
               VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, 0)",
        )
        .bind("track-product-1")
        .bind("track-1")
        .bind("manufacturer-1")
        .bind("TR-1")
        .bind("STRAIGHT")
        .bind("ST")
        .bind(1_i64)
        .bind(Some(231_i64))
        .bind(Option::<i64>::None)
        .execute(&pool)
        .await
        .expect("track product insert should succeed");

        sqlx::query(
            "INSERT INTO track_product_translations \
             (track_id, language_code, description, details, created_at, updated_at) \
             VALUES (?, 'en', ?, NULL, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)",
        )
        .bind("track-1")
        .bind("Straight")
        .execute(&pool)
        .await
        .expect("track product translation insert should succeed");

        sqlx::query(
            "INSERT INTO track_inventories (id, name, description, created_at, updated_at, version) \
             VALUES (?, ?, ?, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, 0)",
        )
        .bind("inventory-1")
        .bind("Layout A")
        .bind(Some("Main inventory"))
        .execute(&pool)
        .await
        .expect("track inventory insert should succeed");

        sqlx::query(
            "INSERT INTO track_inventory_items (inventory_id, track_id, quantity, required) \
             VALUES (?, ?, ?, ?)",
        )
        .bind("inventory-1")
        .bind("track-1")
        .bind(4_i64)
        .bind(2_i64)
        .execute(&pool)
        .await
        .expect("track inventory item insert should succeed");

        sqlx::query(
            "INSERT INTO track_purchases \
             (id, inventory_id, track_id, quantity, price_amount, price_currency, seller_id, purchase_date, created_at) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, CURRENT_TIMESTAMP)",
        )
        .bind("purchase-1")
        .bind("inventory-1")
        .bind("track-1")
        .bind(1_i64)
        .bind(1299_i64)
        .bind("EUR")
        .bind(Some("seller-from-purchase"))
        .bind("2025-01-10")
        .execute(&pool)
        .await
        .expect("track purchase insert should succeed");

        let mut data = json!({
            "sellers": [
                {
                    "id": "seller-existing",
                    "name": "Existing Seller",
                    "sellerType": "SHOP"
                }
            ]
        });

        export_track_inventory_if_needed(&mut data, &pool, Path::new("unused"), true)
            .await
            .expect("track inventory export should succeed");

        assert_eq!(
            data["trackProducts"]
                .as_array()
                .expect("track products should be an array")
                .len(),
            1
        );
        // Still an integer, for the versions that know no decimals
        assert_eq!(data["trackProducts"][0]["length"], json!(231));
        assert_eq!(
            data["trackInventories"]
                .as_array()
                .expect("track inventories should be an array")
                .len(),
            1
        );

        let exported_sellers = data["sellers"]
            .as_array()
            .expect("sellers should be an array after merge");
        let mut exported_ids: Vec<String> = exported_sellers
            .iter()
            .filter_map(|seller| seller["id"].as_str().map(ToOwned::to_owned))
            .collect();
        exported_ids.sort();
        assert_eq!(
            exported_ids,
            vec![
                "seller-existing".to_string(),
                "seller-from-purchase".to_string()
            ]
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_not_export_wishlists_when_disabled(pool: SqlitePool) {
        let mut data = json!({});

        export_wishlists_if_needed(&mut data, &pool, false)
            .await
            .expect("export should no-op when disabled");

        assert!(data["wishlists"].is_null());
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_export_wishlists_and_their_items(pool: SqlitePool) {
        sqlx::query("INSERT INTO manufacturers (id, name, status) VALUES (?, ?, ?)")
            .bind("manufacturer-1")
            .bind("Manufacturer")
            .bind("ACTIVE")
            .execute(&pool)
            .await
            .expect("manufacturer insert should succeed");

        sqlx::query(
            "INSERT INTO railway_models \
             (id, manufacturer_id, product_code, power_method, scale, epoch, category) \
             VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind("trn:railway-model:test-manufacturer:test-001")
        .bind("manufacturer-1")
        .bind("RM-1")
        .bind("DC")
        .bind("H0")
        .bind("VI")
        .bind("LOCOMOTIVES")
        .execute(&pool)
        .await
        .expect("railway model insert should succeed");

        sqlx::query(
            "INSERT INTO wishlists (id, name, notes, is_default, version) VALUES (?, ?, ?, ?, ?)",
        )
        .bind("wishlist-1")
        .bind("Favorites")
        .bind("Wishlist notes")
        .bind(1_i64)
        .bind(0_i64)
        .execute(&pool)
        .await
        .expect("wishlist insert should succeed");

        sqlx::query(
            "INSERT INTO wishlist_items \
             (id, wishlist_id, railway_model_id, priority, status, added_date, removed_date, notes, desired_price_amount, desired_price_currency, purchased_price_amount, purchased_price_currency) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind("wishlist-item-1")
        .bind("wishlist-1")
        .bind("trn:railway-model:test-manufacturer:test-001")
        .bind("HIGH")
        .bind("WANTED")
        .bind("2026-01-10")
        .bind(Option::<String>::None)
        .bind(Some("Looking for this model"))
        .bind(12500_i64)
        .bind("EUR")
        .bind(Option::<i64>::None)
        .bind(Option::<String>::None)
        .execute(&pool)
        .await
        .expect("wishlist item insert should succeed");

        let mut data = json!({});

        export_wishlists_if_needed(&mut data, &pool, true)
            .await
            .expect("wishlist export should succeed");

        let wishlists = data["wishlists"]
            .as_array()
            .expect("wishlists should be exported as an array");
        assert_eq!(wishlists.len(), 1);
        assert_eq!(wishlists[0]["id"], "wishlist-1");
        assert_eq!(wishlists[0]["isDefault"], true);

        let items = wishlists[0]["items"]
            .as_array()
            .expect("wishlist items should be exported as an array");
        assert_eq!(items.len(), 1);
        assert_eq!(items[0]["desiredPrice"]["amount"], 12500);
        assert_eq!(items[0]["status"], "WANTED");
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_not_export_the_dcc_roster_when_disabled(pool: SqlitePool) {
        let mut data = json!({});

        export_dcc_roster_if_needed(&mut data, &pool, false)
            .await
            .expect("export should no-op when disabled");

        assert!(data["decoders"].is_null());
        assert!(data["digitalRollingStocks"].is_null());
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_export_decoders_and_digital_rolling_stocks(pool: SqlitePool) {
        sqlx::query("INSERT INTO manufacturers (id, name, status) VALUES (?, ?, ?)")
            .bind("manufacturer-1")
            .bind("Manufacturer")
            .bind("ACTIVE")
            .execute(&pool)
            .await
            .expect("manufacturer insert should succeed");

        sqlx::query(
            "INSERT INTO railway_models \
             (id, manufacturer_id, product_code, power_method, scale, epoch, category) \
             VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind("railway-model-1")
        .bind("manufacturer-1")
        .bind("RM-1")
        .bind("DC")
        .bind("H0")
        .bind("VI")
        .bind("LOCOMOTIVES")
        .execute(&pool)
        .await
        .expect("railway model insert should succeed");

        sqlx::query("INSERT INTO railway_companies (id, name, status) VALUES (?, ?, ?)")
            .bind("railway-company-1")
            .bind("Railway Company")
            .bind("ACTIVE")
            .execute(&pool)
            .await
            .expect("railway company insert should succeed");

        sqlx::query(
            "INSERT INTO prototypes (id, railway_company_id, series_code, specification_type) \
             VALUES ('prototype-1', 'railway-company-1', 'RS-1', 'LOCOMOTIVE')",
        )
        .execute(&pool)
        .await
        .expect("prototype insert should succeed");

        sqlx::query(
            "INSERT INTO rolling_stocks \
             (id, railway_model_id, prototype_id, length_inches, length_millimeters, technical_minimum_radius_mm, technical_coupling_socket, control, is_dummy) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind("rolling-stock-1")
        .bind("railway-model-1")
        .bind("prototype-1")
        .bind(Option::<String>::None)
        .bind(Option::<i64>::None)
        .bind(Option::<i64>::None)
        .bind(Option::<String>::None)
        .bind("DCC_READY")
        .bind(0_i64)
        .execute(&pool)
        .await
        .expect("rolling stock insert should succeed");

        sqlx::query("INSERT INTO collections (id, name) VALUES (?, ?)")
            .bind("collection-1")
            .bind("Collection")
            .execute(&pool)
            .await
            .expect("collection insert should succeed");

        sqlx::query(
            "INSERT INTO collection_items \
             (id, collection_id, railway_model_id, added_date, purchase_condition, model_condition, box_condition) \
             VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind("collection-item-1")
        .bind("collection-1")
        .bind("railway-model-1")
        .bind("2026-01-10")
        .bind("NEW")
        .bind("MINT")
        .bind("ORIGINAL_MINT")
        .execute(&pool)
        .await
        .expect("collection item insert should succeed");

        sqlx::query(
            "INSERT INTO decoders (id, manufacturer_id, product_code, decoder_type, protocol, decoder_interface) VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind("decoder-1")
        .bind("manufacturer-1")
        .bind("D-1")
        .bind("PLAIN")
        .bind("DCC")
        .bind("NEM651")
        .execute(&pool)
        .await
        .expect("decoder insert should succeed");

        sqlx::query(
            "INSERT INTO owned_rolling_stocks (id, collection_item_id, rolling_stock_id, dcc_address, installed_decoder_id) VALUES (?, ?, ?, ?, ?)",
        )
        .bind("owned-rolling-stock-1")
        .bind("collection-item-1")
        .bind("rolling-stock-1")
        .bind(7_i64)
        .bind("decoder-1")
        .execute(&pool)
        .await
        .expect("owned rolling stock insert should succeed");

        let mut data = json!({});

        export_dcc_roster_if_needed(&mut data, &pool, true)
            .await
            .expect("dcc roster export should succeed");

        let decoders = data["decoders"]
            .as_array()
            .expect("decoders should be exported as an array");
        assert_eq!(decoders.len(), 1);
        assert_eq!(decoders[0]["id"], "decoder-1");

        let roster = data["digitalRollingStocks"]
            .as_array()
            .expect("digital roster should be exported as an array");
        assert_eq!(roster.len(), 1);
        assert_eq!(roster[0]["id"], "owned-rolling-stock-1");
        assert_eq!(roster[0]["dccAddress"], 7);
        assert_eq!(roster[0]["decoderId"], "decoder-1");
    }

    #[test]
    fn it_should_promote_dependency_flags() {
        let selection = ExportEntitySelection {
            include_railway_models: false,
            include_collection_items: false,
            include_sellers: false,
            include_maintenance_logs: true,
            include_dcc_roster: false,
            include_orphaned_images: false,
            include_track_inventory: false,
            include_scenery_inventory: false,
            include_spare_parts: false,
            include_publications: false,
            include_train_formations: false,
            include_wishlists: true,
            include_budget: false,
        };

        let inclusions = resolve_export_inclusions(&selection);

        assert!(inclusions.include_maintenance_logs);
        assert!(inclusions.include_collection_items);
        assert!(inclusions.include_wishlists);
        assert!(inclusions.include_railway_models);
        assert!(!inclusions.include_track_inventory);
        assert!(!inclusions.include_sellers);
        assert!(!inclusions.include_dcc_roster);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_build_empty_sections_for_selected_entities(pool: SqlitePool) {
        let selection = ExportEntitySelection {
            include_railway_models: true,
            include_collection_items: true,
            include_sellers: true,
            include_maintenance_logs: true,
            include_dcc_roster: true,
            include_orphaned_images: false,
            include_track_inventory: true,
            include_scenery_inventory: true,
            include_spare_parts: true,
            include_publications: true,
            include_train_formations: true,
            include_wishlists: true,
            include_budget: false,
        };

        let manifest = build_manifest(&pool, &selection, Path::new("."))
            .await
            .expect("manifest build should succeed for an empty database");

        assert_eq!(manifest["version"], "2.0");
        assert_eq!(manifest["source"], "rusty-shed");
        assert!(manifest["exportedAt"].is_string());

        let data = manifest["data"]
            .as_object()
            .expect("data should be an object");
        assert_eq!(data["manufacturers"].as_array().map(|v| v.len()), Some(0));
        assert_eq!(data["railwayModels"].as_array().map(|v| v.len()), Some(0));
        assert_eq!(data["collectionItems"].as_array().map(|v| v.len()), Some(0));
        assert_eq!(data["sellers"].as_array().map(|v| v.len()), Some(0));
        assert_eq!(
            data["maintenanceCards"].as_array().map(|v| v.len()),
            Some(0)
        );
        assert_eq!(data["trackProducts"].as_array().map(|v| v.len()), Some(0));
        assert_eq!(
            data["trackInventories"].as_array().map(|v| v.len()),
            Some(0)
        );
        assert_eq!(
            data["formationCategories"].as_array().map(|v| v.len()),
            Some(0)
        );
        assert_eq!(data["trainFormations"].as_array().map(|v| v.len()), Some(0));
        assert_eq!(data["wishlists"].as_array().map(|v| v.len()), Some(0));
        assert_eq!(data["publications"].as_array().map(|v| v.len()), Some(0));
        assert_eq!(data["decoders"].as_array().map(|v| v.len()), Some(0));
        assert_eq!(
            data["digitalRollingStocks"].as_array().map(|v| v.len()),
            Some(0)
        );
        assert_eq!(
            data["railwayCompanies"].as_array().map(|v| v.len()),
            Some(0)
        );
    }
}
