use crate::backup::domain::{MANIFEST_VERSION, ValidationError};
use serde_json::Value;
use std::collections::HashSet;

/// Error type for schema validation operations.
#[derive(Debug, Clone, thiserror::Error)]
pub enum SchemaValidationError {
    /// The archive was made with another version of the format
    #[error("Unsupported manifest version: {0}")]
    UnsupportedVersion(String),
    /// Schema validation failed with details
    #[error("Schema validation failed: {0}")]
    Invalid(String),
    /// Schema loading/parsing error
    #[error("Schema load error: {0}")]
    LoadError(String),
}

/// Validates manifest JSON against the embedded schema.
#[derive(Debug, Clone)]
pub struct SchemaValidator {
    schema: Value,
}

impl SchemaValidator {
    /// Create a new schema validator with the embedded manifest schema.
    ///
    /// # Errors
    /// Returns `SchemaValidationError::LoadError` if the embedded schema is invalid.
    pub fn new() -> Result<Self, SchemaValidationError> {
        let schema = Self::load_embedded_schema()?;
        Ok(Self { schema })
    }

    /// Validate a manifest document against the schema.
    ///
    /// # Errors
    /// Returns `SchemaValidationError::Invalid` with the first failing constraint's path and
    /// kind, so callers can log actionable diagnostic information.
    pub fn validate(&self, manifest: &Value) -> Result<(), SchemaValidationError> {
        if let Some(version) = manifest.get("version").and_then(Value::as_str)
            && version != MANIFEST_VERSION
        {
            return Err(SchemaValidationError::UnsupportedVersion(
                version.to_string(),
            ));
        }
        match jsonschema::validate(&self.schema, manifest) {
            Ok(()) => Ok(()),
            Err(error) => {
                let msg = format!(
                    "at '{}' (schema: '{}'): {:?}",
                    error.instance_path(),
                    error.schema_path(),
                    error.kind()
                );
                Err(SchemaValidationError::Invalid(msg))
            }
        }
    }

    /// Validate and extract structured validation errors.
    ///
    /// Returns a vector of `ValidationError` structs with path information.
    pub fn validate_detailed(&self, manifest: &Value) -> Result<(), Vec<ValidationError>> {
        let mut errors = Vec::new();

        // First check schema conformance
        if !jsonschema::is_valid(&self.schema, manifest) {
            if let Err(error) = jsonschema::validate(&self.schema, manifest) {
                let validation_error = ValidationError::new(
                    error.instance_path().to_string(),
                    "schema_validation",
                    format!("{:?}", error.kind()),
                );
                errors.push(validation_error);
            } else {
                errors.push(ValidationError::new(
                    "",
                    "schema_validation",
                    "Validation failed".to_string(),
                ));
            }
        }

        // Then check referential integrity
        if let Err(mut ref_errors) = Self::validate_referential_integrity(manifest) {
            errors.append(&mut ref_errors);
        }

        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }

    /// Validate referential integrity between entities.
    ///
    /// Checks that all foreign keys reference existing entities.
    fn validate_referential_integrity(manifest: &Value) -> Result<(), Vec<ValidationError>> {
        let mut errors = Vec::new();

        let data = match manifest.get("data") {
            Some(d) => d,
            None => return Ok(()), // Schema validation will catch this
        };

        // Build lookup sets for all entity IDs
        let manufacturer_ids = Self::extract_ids(data, "manufacturers");
        let railway_company_ids = Self::extract_ids(data, "railwayCompanies");
        let railway_model_ids = Self::extract_ids(data, "railwayModels");
        let collection_item_ids = Self::extract_ids(data, "collectionItems");
        let owned_rolling_stock_ids = Self::extract_ids(data, "ownedRollingStocks");
        let seller_ids = Self::extract_ids(data, "sellers");

        Self::validate_railway_model_references(data, &manufacturer_ids, &mut errors);
        for field in ["prototypes", "liveries"] {
            Self::validate_company_references(data, field, &railway_company_ids, &mut errors);
        }
        Self::validate_collection_item_references(
            data,
            &railway_model_ids,
            &seller_ids,
            &mut errors,
        );
        Self::validate_maintenance_card_references(
            data,
            &collection_item_ids,
            &owned_rolling_stock_ids,
            &mut errors,
        );
        Self::validate_digital_rolling_stock_references(
            data,
            &owned_rolling_stock_ids,
            &mut errors,
        );
        Self::validate_formation_element_references(data, &owned_rolling_stock_ids, &mut errors);
        Self::validate_scenery_and_spare_part_references(
            data,
            &manufacturer_ids,
            &seller_ids,
            &mut errors,
        );
        Self::validate_wishlist_references(data, &seller_ids, &mut errors);
        Self::validate_decoder_purchase_references(data, &seller_ids, &mut errors);
        Self::validate_publication_references(data, &seller_ids, &mut errors);

        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }

    fn validate_railway_model_references(
        data: &Value,
        manufacturer_ids: &HashSet<String>,
        errors: &mut Vec<ValidationError>,
    ) {
        let Some(models) = data.get("railwayModels").and_then(|v| v.as_array()) else {
            return;
        };
        let prototype_ids = Self::extract_ids(data, "prototypes");
        let livery_ids = Self::extract_ids(data, "liveries");

        for (model_idx, model) in models.iter().enumerate() {
            if let Some(manufacturer_id) = model.get("manufacturerId").and_then(|v| v.as_str())
                && !manufacturer_ids.contains(manufacturer_id)
            {
                errors.push(ValidationError::new(
                    format!("data.railwayModels[{}].manufacturerId", model_idx),
                    "referential_integrity",
                    format!(
                        "Manufacturer '{}' not found in manufacturers list",
                        manufacturer_id
                    ),
                ));
            }

            let Some(rolling_stocks) = model.get("rollingStocks").and_then(|v| v.as_array()) else {
                continue;
            };

            for (rs_idx, rs) in rolling_stocks.iter().enumerate() {
                for (key, known) in [("prototypeId", &prototype_ids), ("liveryId", &livery_ids)] {
                    if let Some(id) = rs.get(key).and_then(|v| v.as_str())
                        && !known.contains(id)
                    {
                        errors.push(ValidationError::new(
                            format!(
                                "data.railwayModels[{model_idx}].rollingStocks[{rs_idx}].{key}"
                            ),
                            "referential_integrity",
                            format!("'{id}' not found in the package"),
                        ));
                    }
                }
            }
        }
    }

    /// The railway companies of the prototypes and of the liveries.
    fn validate_company_references(
        data: &Value,
        field: &str,
        railway_company_ids: &HashSet<String>,
        errors: &mut Vec<ValidationError>,
    ) {
        let records = data.get(field).and_then(|v| v.as_array());
        for (idx, record) in records.into_iter().flatten().enumerate() {
            if let Some(id) = record.get("railwayCompanyId").and_then(|v| v.as_str())
                && !railway_company_ids.contains(id)
            {
                errors.push(ValidationError::new(
                    format!("data.{field}[{idx}].railwayCompanyId"),
                    "referential_integrity",
                    format!("Railway company '{id}' not found in railwayCompanies list"),
                ));
            }
        }
    }

    fn validate_collection_item_references(
        data: &Value,
        railway_model_ids: &HashSet<String>,
        seller_ids: &HashSet<String>,
        errors: &mut Vec<ValidationError>,
    ) {
        let Some(items) = data.get("collectionItems").and_then(|v| v.as_array()) else {
            return;
        };

        for (idx, item) in items.iter().enumerate() {
            if let Some(model_id) = item.get("railwayModelId").and_then(|v| v.as_str())
                && !railway_model_ids.contains(model_id)
            {
                errors.push(ValidationError::new(
                    format!("data.collectionItems[{}].railwayModelId", idx),
                    "referential_integrity",
                    format!(
                        "Railway model '{}' not found in railwayModels list",
                        model_id
                    ),
                ));
            }

            for key in ["sellerId", "buyerId"] {
                if let Some(seller_id) = item
                    .get("purchase")
                    .and_then(|p| p.get(key))
                    .and_then(|v| v.as_str())
                    && !seller_ids.contains(seller_id)
                {
                    errors.push(ValidationError::new(
                        format!("data.collectionItems[{idx}].purchase.{key}"),
                        "referential_integrity",
                        format!("Seller '{seller_id}' not found in sellers list"),
                    ));
                }
            }
        }
    }

    fn validate_maintenance_card_references(
        data: &Value,
        collection_item_ids: &HashSet<String>,
        owned_rolling_stock_ids: &HashSet<String>,
        errors: &mut Vec<ValidationError>,
    ) {
        let Some(cards) = data.get("maintenanceCards").and_then(|v| v.as_array()) else {
            return;
        };

        for (idx, card) in cards.iter().enumerate() {
            if let Some(item_id) = card.get("collectionItemId").and_then(|v| v.as_str())
                && !collection_item_ids.contains(item_id)
            {
                errors.push(ValidationError::new(
                    format!("data.maintenanceCards[{}].collectionItemId", idx),
                    "referential_integrity",
                    format!(
                        "Collection item '{}' not found in collectionItems list",
                        item_id
                    ),
                ));
            }

            if let Some(owned_id) = card.get("ownedRollingStockId").and_then(|v| v.as_str())
                && !owned_rolling_stock_ids.contains(owned_id)
            {
                errors.push(ValidationError::new(
                    format!("data.maintenanceCards[{}].ownedRollingStockId", idx),
                    "referential_integrity",
                    format!(
                        "Owned rolling stock '{}' not found in ownedRollingStocks list",
                        owned_id
                    ),
                ));
            }
        }
    }

    fn validate_digital_rolling_stock_references(
        data: &Value,
        owned_rolling_stock_ids: &HashSet<String>,
        errors: &mut Vec<ValidationError>,
    ) {
        let Some(roster) = data.get("digitalRollingStocks").and_then(|v| v.as_array()) else {
            return;
        };

        for (idx, item) in roster.iter().enumerate() {
            if let Some(owned_id) = item.get("ownedRollingStockId").and_then(|v| v.as_str())
                && !owned_rolling_stock_ids.contains(owned_id)
            {
                errors.push(ValidationError::new(
                    format!("data.digitalRollingStocks[{}].ownedRollingStockId", idx),
                    "referential_integrity",
                    format!(
                        "Owned rolling stock '{}' not found in ownedRollingStocks list",
                        owned_id
                    ),
                ));
            }
        }
    }

    fn validate_formation_element_references(
        data: &Value,
        owned_rolling_stock_ids: &HashSet<String>,
        errors: &mut Vec<ValidationError>,
    ) {
        let Some(formations) = data.get("trainFormations").and_then(|v| v.as_array()) else {
            return;
        };

        for (formation_idx, formation) in formations.iter().enumerate() {
            let Some(elements) = formation.get("elements").and_then(|v| v.as_array()) else {
                continue;
            };

            for (element_idx, element) in elements.iter().enumerate() {
                if let Some(owned_id) = element.get("ownedRollingStockId").and_then(|v| v.as_str())
                    && !owned_rolling_stock_ids.contains(owned_id)
                {
                    errors.push(ValidationError::new(
                        format!(
                            "data.trainFormations[{}].elements[{}].ownedRollingStockId",
                            formation_idx, element_idx
                        ),
                        "referential_integrity",
                        format!(
                            "Owned rolling stock '{}' not found in ownedRollingStocks list",
                            owned_id
                        ),
                    ));
                }
            }
        }
    }

    fn validate_scenery_and_spare_part_references(
        data: &Value,
        manufacturer_ids: &HashSet<String>,
        seller_ids: &HashSet<String>,
        errors: &mut Vec<ValidationError>,
    ) {
        fn records<'a>(parent: &'a Value, field: &str) -> impl Iterator<Item = (usize, &'a Value)> {
            let array = parent.get(field).and_then(|v| v.as_array());
            array.into_iter().flatten().enumerate()
        }
        let mut check = |record: &Value, path: String, field: &str, known: &HashSet<String>| {
            if let Some(id) = record.get(field).and_then(|v| v.as_str())
                && !known.contains(id)
            {
                errors.push(ValidationError::new(
                    format!("{path}.{field}"),
                    "referential_integrity",
                    format!("'{id}' not found in the package"),
                ));
            }
        };

        let scenery_ids = Self::extract_ids(data, "sceneryProducts");
        for (idx, product) in records(data, "sceneryProducts") {
            let path = format!("data.sceneryProducts[{idx}]");
            check(product, path, "manufacturerId", manufacturer_ids);
        }
        for (inventory_idx, inventory) in records(data, "sceneryInventories") {
            let path = format!("data.sceneryInventories[{inventory_idx}]");
            for (idx, item) in records(inventory, "items") {
                let path = format!("{path}.items[{idx}]");
                check(item, path, "sceneryId", &scenery_ids);
            }
            for (idx, purchase) in records(inventory, "purchases") {
                let path = format!("{path}.purchases[{idx}]");
                check(purchase, path.clone(), "sceneryId", &scenery_ids);
                check(purchase, path, "sellerId", seller_ids);
            }
        }

        let event_ids: HashSet<String> = records(data, "maintenanceCards")
            .flat_map(|(_, card)| Self::extract_ids(card, "events"))
            .collect();
        for (product_idx, product) in records(data, "spareProducts") {
            let path = format!("data.spareProducts[{product_idx}]");
            check(product, path.clone(), "manufacturerId", manufacturer_ids);
            for (idx, purchase) in records(product, "purchases") {
                let path = format!("{path}.purchases[{idx}]");
                check(purchase, path, "sellerId", seller_ids);
            }
            for (idx, consumption) in records(product, "consumptions") {
                let path = format!("{path}.consumptions[{idx}]");
                check(consumption, path, "maintenanceEventId", &event_ids);
            }
        }
    }

    /// The sellers of the prices tracked on wishlist items.
    fn validate_wishlist_references(
        data: &Value,
        seller_ids: &HashSet<String>,
        errors: &mut Vec<ValidationError>,
    ) {
        fn records<'a>(parent: &'a Value, field: &str) -> impl Iterator<Item = (usize, &'a Value)> {
            let array = parent.get(field).and_then(|v| v.as_array());
            array.into_iter().flatten().enumerate()
        }
        for (list_idx, wishlist) in records(data, "wishlists") {
            for (item_idx, item) in records(wishlist, "items") {
                for (idx, tracked) in records(item, "trackedPrices") {
                    if let Some(id) = tracked.get("sellerId").and_then(|v| v.as_str())
                        && !seller_ids.contains(id)
                    {
                        errors.push(ValidationError::new(
                            format!(
                                "data.wishlists[{list_idx}].items[{item_idx}].trackedPrices[{idx}].sellerId"
                            ),
                            "referential_integrity",
                            format!("'{id}' not found in the package"),
                        ));
                    }
                }
            }
        }
    }

    fn validate_decoder_purchase_references(
        data: &Value,
        seller_ids: &HashSet<String>,
        errors: &mut Vec<ValidationError>,
    ) {
        let Some(purchases) = data.get("decoderPurchases").and_then(|v| v.as_array()) else {
            return;
        };
        let decoder_ids = Self::extract_ids(data, "decoders");
        for (idx, purchase) in purchases.iter().enumerate() {
            for (field, known) in [("decoderId", &decoder_ids), ("sellerId", seller_ids)] {
                if let Some(id) = purchase.get(field).and_then(|v| v.as_str())
                    && !known.contains(id)
                {
                    errors.push(ValidationError::new(
                        format!("data.decoderPurchases[{idx}].{field}"),
                        "referential_integrity",
                        format!("'{id}' not found in the package"),
                    ));
                }
            }
        }
    }

    fn validate_publication_references(
        data: &Value,
        seller_ids: &HashSet<String>,
        errors: &mut Vec<ValidationError>,
    ) {
        let series_ids = Self::extract_ids(data, "magazineSeries");
        let publications = data.get("publications").and_then(|v| v.as_array());
        for (idx, publication) in publications.into_iter().flatten().enumerate() {
            if let Some(id) = publication["issue"]["seriesId"].as_str()
                && !series_ids.contains(id)
            {
                errors.push(ValidationError::new(
                    format!("data.publications[{idx}].issue.seriesId"),
                    "referential_integrity",
                    format!("'{id}' not found in the package"),
                ));
            }
            if let Some(id) = publication["purchase"]["sellerId"].as_str()
                && !seller_ids.contains(id)
            {
                errors.push(ValidationError::new(
                    format!("data.publications[{idx}].purchase.sellerId"),
                    "referential_integrity",
                    format!("'{id}' not found in the package"),
                ));
            }
        }
    }

    /// Extract all IDs from an entity array.
    fn extract_ids(data: &Value, field: &str) -> HashSet<String> {
        data.get(field)
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|item| item.get("id").and_then(|id| id.as_str()))
                    .map(String::from)
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Load the embedded manifest schema.
    fn load_embedded_schema() -> Result<Value, SchemaValidationError> {
        let schema_str = include_str!("../../../schemas/manifest_schema.json");
        serde_json::from_str(schema_str)
            .map_err(|e| SchemaValidationError::LoadError(format!("Failed to parse schema: {}", e)))
    }
}

impl Default for SchemaValidator {
    fn default() -> Self {
        match Self::new() {
            Ok(validator) => validator,
            Err(_) => Self {
                schema: Value::Null,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;
    use serde_json::json;

    #[test]
    fn it_should_load_the_schema() {
        let result = SchemaValidator::new();
        assert!(result.is_ok(), "Embedded schema should load successfully");
    }

    #[test]
    fn it_should_accept_a_minimal_manifest() {
        let validator = SchemaValidator::new().expect("Schema should load");
        let manifest = json!({
            "version": "2.0",
            "data": {}
        });
        assert!(validator.validate(&manifest).is_ok());
    }

    #[test]
    fn it_should_reject_a_manifest_without_a_version() {
        let validator = SchemaValidator::new().expect("Schema should load");
        let manifest = json!({
            "data": {}
        });
        assert!(validator.validate(&manifest).is_err());
    }

    #[test]
    fn it_should_reject_a_manifest_without_data() {
        let validator = SchemaValidator::new().expect("Schema should load");
        let manifest = json!({
            "version": "2.0"
        });
        assert!(validator.validate(&manifest).is_err());
    }

    #[test]
    fn it_should_reject_an_invalid_version_value() {
        let validator = SchemaValidator::new().expect("Schema should load");
        let manifest = json!({
            "version": "3.0",
            "data": {}
        });
        assert!(validator.validate(&manifest).is_err());
    }

    #[test]
    fn it_should_accept_a_manifest_with_manufacturers() {
        let validator = SchemaValidator::new().expect("Schema should load");
        let manifest = json!({
            "version": "2.0",
            "data": {
                "manufacturers": [
                    {
                        "id": "trn:manufacturer:marklin",
                        "name": "Märklin"
                    }
                ]
            }
        });
        assert!(validator.validate(&manifest).is_ok());
    }

    #[test]
    fn it_should_accept_a_manifest_with_railway_companies() {
        let validator = SchemaValidator::new().expect("Schema should load");
        let manifest = json!({
            "version": "2.0",
            "data": {
                "railwayCompanies": [
                    {
                        "id": "trn:railway-company:deutsche-bahn",
                        "name": "Deutsche Bahn",
                        "countryCode": "DE"
                    }
                ]
            }
        });
        assert!(validator.validate(&manifest).is_ok());
    }

    #[test]
    fn it_should_accept_every_track_measure_that_was_ever_exported() {
        let validator = SchemaValidator::new().expect("the schema should load");
        for measure in [json!(231), json!(111.06), json!(0), json!(-5)] {
            let manifest = json!({
                "version": "2.0",
                "exportDate": "2026-01-15T10:00:00Z",
                "data": {
                    "manufacturers": [{ "id": "trn:manufacturer:acme", "name": "ACME" }],
                    "trackProducts": [{
                        "trackId": "trn:track:acme:1", "manufacturerId": "trn:manufacturer:acme",
                        "productCode": "1", "withRoadbed": false,
                        "length": measure, "radius": measure
                    }]
                }
            });
            assert_eq!(
                validator.validate(&manifest).map_err(|e| e.to_string()),
                Ok(())
            );
        }
    }

    #[test]
    fn it_should_return_detailed_validation_errors() {
        let validator = SchemaValidator::new().expect("Schema should load");
        let manifest = json!({
            "data": {}
        });
        let result = validator.validate_detailed(&manifest);
        assert!(result.is_err());
        let errors = result.unwrap_err();
        assert!(!errors.is_empty());
    }

    #[test]
    fn it_should_pass_detailed_validation_for_a_valid_manifest() {
        let validator = SchemaValidator::new().expect("Schema should load");
        let manifest = json!({
            "version": "2.0",
            "data": {}
        });
        let result = validator.validate_detailed(&manifest);
        assert!(result.is_ok());
    }

    #[test]
    fn it_should_refuse_archives_in_the_old_format() {
        let validator = SchemaValidator::new().expect("Schema should load");
        let result = validator.validate(&json!({ "version": "1.0", "data": {} }));
        assert!(matches!(
            result,
            Err(SchemaValidationError::UnsupportedVersion(version)) if version == "1.0"
        ));
    }

    #[test]
    fn it_should_create_a_default_validator() {
        let validator = SchemaValidator::default();
        let manifest = json!({
            "version": "2.0",
            "data": {}
        });
        assert!(validator.validate(&manifest).is_ok());
    }

    #[test]
    fn it_should_pass_referential_integrity_when_links_exist() {
        let manifest = json!({
            "data": {
                "manufacturers": [{ "id": "trn:manufacturer:acme" }],
                "railwayCompanies": [{ "id": "trn:railway-company:fs" }],
                "railwayModels": [{
                    "id": "trn:railway-model:acme:100",
                    "manufacturerId": "trn:manufacturer:acme",
                    "rollingStocks": [{ "prototypeId": "trn:prototype:1", "liveryId": "trn:livery:1" }]
                }],
                "prototypes": [{ "id": "trn:prototype:1", "railwayCompanyId": "trn:railway-company:fs" }],
                "liveries": [{ "id": "trn:livery:1", "railwayCompanyId": "trn:railway-company:fs" }],
                "sellers": [{ "id": "trn:seller:shop" }],
                "collectionItems": [{
                    "id": "trn:collection-item:1",
                    "railwayModelId": "trn:railway-model:acme:100",
                    "purchase": { "sellerId": "trn:seller:shop" }
                }],
                "ownedRollingStocks": [{ "id": "trn:owned-rolling-stock:1" }],
                "maintenanceCards": [{
                    "collectionItemId": "trn:collection-item:1",
                    "ownedRollingStockId": "trn:owned-rolling-stock:1"
                }],
                "digitalRollingStocks": [{
                    "id": "trn:digital-rolling-stock:1",
                    "ownedRollingStockId": "trn:owned-rolling-stock:1",
                    "dccAddress": 3
                }],
                "trainFormations": [{
                    "id": "trn:train-formation:1",
                    "name": "Formation",
                    "elements": [{
                        "id": "trn:formation-element:1",
                        "prototypeId": "trn:prototype:1",
                        "ownedRollingStockId": "trn:owned-rolling-stock:1",
                        "positionOrder": 0,
                        "tractionOverride": 0
                    }]
                }]
            }
        });

        let result = SchemaValidator::validate_referential_integrity(&manifest);
        assert!(result.is_ok(), "expected no referential integrity errors");
    }

    #[test]
    fn it_should_collect_all_missing_references() {
        let manifest = json!({
            "data": {
                "manufacturers": [],
                "railwayCompanies": [],
                "railwayModels": [{
                    "id": "trn:railway-model:missing:1",
                    "manufacturerId": "trn:manufacturer:missing",
                    "rollingStocks": [{ "prototypeId": "trn:prototype:missing", "liveryId": "trn:livery:missing" }]
                }],
                "prototypes": [{ "id": "trn:prototype:1", "railwayCompanyId": "trn:railway-company:missing" }],
                "liveries": [{ "id": "trn:livery:1", "railwayCompanyId": "trn:railway-company:missing" }],
                "collectionItems": [{
                    "id": "trn:collection-item:missing",
                    "railwayModelId": "trn:railway-model:unknown",
                    "purchase": { "sellerId": "trn:seller:missing" }
                }],
                "maintenanceCards": [{
                    "collectionItemId": "trn:collection-item:unknown",
                    "ownedRollingStockId": "trn:owned-rolling-stock:unknown"
                }],
                "digitalRollingStocks": [{
                    "id": "trn:digital-rolling-stock:missing",
                    "ownedRollingStockId": "trn:owned-rolling-stock:unknown",
                    "dccAddress": 3
                }],
                "trainFormations": [{
                    "id": "trn:train-formation:missing",
                    "name": "Broken Formation",
                    "elements": [{
                        "id": "trn:formation-element:missing",
                        "prototypeId": "trn:prototype:missing",
                        "ownedRollingStockId": "trn:owned-rolling-stock:unknown",
                        "positionOrder": 0,
                        "tractionOverride": 0
                    }]
                }]
            }
        });

        let errors = SchemaValidator::validate_referential_integrity(&manifest)
            .expect_err("expected referential integrity errors");

        assert_eq!(errors.len(), 11);
        assert!(
            errors
                .iter()
                .any(|e| e.path == "data.railwayModels[0].manufacturerId")
        );
        for path in [
            "data.railwayModels[0].rollingStocks[0].prototypeId",
            "data.railwayModels[0].rollingStocks[0].liveryId",
            "data.prototypes[0].railwayCompanyId",
            "data.liveries[0].railwayCompanyId",
        ] {
            assert!(errors.iter().any(|e| e.path == path), "{path}");
        }
        assert!(
            errors
                .iter()
                .any(|e| e.path == "data.collectionItems[0].railwayModelId")
        );
        assert!(
            errors
                .iter()
                .any(|e| e.path == "data.collectionItems[0].purchase.sellerId")
        );
        assert!(
            errors
                .iter()
                .any(|e| e.path == "data.maintenanceCards[0].collectionItemId")
        );
        assert!(
            errors
                .iter()
                .any(|e| e.path == "data.maintenanceCards[0].ownedRollingStockId")
        );
        assert!(
            errors
                .iter()
                .any(|e| e.path == "data.digitalRollingStocks[0].ownedRollingStockId")
        );
        assert!(
            errors
                .iter()
                .any(|e| e.path == "data.trainFormations[0].elements[0].ownedRollingStockId")
        );
    }

    #[test]
    fn it_should_check_scenery_references() {
        let purchase =
            |scenery: &str, seller: &str| json!({ "sceneryId": scenery, "sellerId": seller });
        let manifest = json!({ "data": {
            "manufacturers": [{ "id": "m" }],
            "sellers": [{ "id": "s" }],
            "sceneryProducts": [
                { "id": "p", "manufacturerId": "m" },
                { "id": "q", "manufacturerId": "missing" },
            ],
            "sceneryInventories": [{
                "items": [{ "sceneryId": "p" }, { "sceneryId": "missing" }],
                "purchases": [purchase("p", "s"), purchase("missing", "missing")],
            }],
        }});

        let paths: Vec<String> = SchemaValidator::validate_referential_integrity(&manifest)
            .expect_err("expected referential integrity errors")
            .into_iter()
            .map(|error| error.path)
            .collect();
        assert_eq!(
            paths,
            [
                "data.sceneryProducts[1].manufacturerId",
                "data.sceneryInventories[0].items[1].sceneryId",
                "data.sceneryInventories[0].purchases[1].sceneryId",
                "data.sceneryInventories[0].purchases[1].sellerId",
            ]
        );
    }

    #[test]
    fn it_should_check_tracked_price_references() {
        let manifest = json!({ "data": {
            "sellers": [{ "id": "s" }],
            "wishlists": [{ "items": [
                { "id": "no-prices" },
                { "trackedPrices": [{ "sellerId": "s" }, { "sellerId": "missing" }] },
            ] }],
        }});

        let errors = SchemaValidator::validate_referential_integrity(&manifest)
            .expect_err("expected referential integrity errors");
        let paths: Vec<&str> = errors.iter().map(|error| error.path.as_str()).collect();
        assert_eq!(
            paths,
            ["data.wishlists[0].items[1].trackedPrices[1].sellerId"]
        );
    }

    #[test]
    fn it_should_check_decoder_purchase_references() {
        let manifest = json!({ "data": {
            "sellers": [{ "id": "s" }],
            "decoders": [{ "id": "d" }],
            "decoderPurchases": [
                { "decoderId": "d", "sellerId": "s" },
                { "decoderId": "missing", "sellerId": "missing" },
            ],
        }});

        let errors =
            SchemaValidator::validate_referential_integrity(&manifest).expect_err("missing links");
        let fields: Vec<_> = errors.iter().map(|error| error.path.as_str()).collect();
        assert_eq!(
            fields,
            [
                "data.decoderPurchases[1].decoderId",
                "data.decoderPurchases[1].sellerId",
            ]
        );
    }

    #[test]
    fn it_should_check_spare_part_references() {
        let manifest = json!({ "data": {
            "manufacturers": [{ "id": "m" }],
            "sellers": [{ "id": "s" }],
            "maintenanceCards": [{ "id": "c", "collectionItemId": "i", "events": [{ "id": "e" }] }],
            "collectionItems": [{ "id": "i", "railwayModelId": "r" }],
            "railwayModels": [{ "id": "r", "manufacturerId": "m" }],
            "spareProducts": [
                {
                    "manufacturerId": "m",
                    "purchases": [{ "sellerId": "s" }, {}, { "sellerId": "missing" }],
                    "consumptions": [
                        { "maintenanceEventId": "e" }, {}, { "maintenanceEventId": "missing" },
                    ],
                },
                { "manufacturerId": "missing" },
            ],
        }});

        let paths: Vec<String> = SchemaValidator::validate_referential_integrity(&manifest)
            .expect_err("expected referential integrity errors")
            .into_iter()
            .map(|error| error.path)
            .collect();
        assert_eq!(
            paths,
            [
                "data.spareProducts[0].purchases[2].sellerId",
                "data.spareProducts[0].consumptions[2].maintenanceEventId",
                "data.spareProducts[1].manufacturerId",
            ]
        );
    }

    #[test]
    fn it_should_check_publication_references() {
        let manifest = json!({ "data": {
            "sellers": [{ "id": "shop" }],
            "magazineSeries": [{ "id": "s" }],
            "publications": [
                { "book": {} },
                { "issue": { "seriesId": "s" } },
                { "issue": { "seriesId": "missing" } },
                { "book": {}, "purchase": { "sellerId": "shop" } },
                { "book": {}, "purchase": { "sellerId": "missing" } },
            ],
        }});

        let errors = SchemaValidator::validate_referential_integrity(&manifest)
            .expect_err("expected referential integrity errors");
        let paths: Vec<&str> = errors.iter().map(|error| error.path.as_str()).collect();
        assert_eq!(
            paths,
            [
                "data.publications[2].issue.seriesId",
                "data.publications[4].purchase.sellerId",
            ]
        );
    }

    #[test]
    fn it_should_skip_referential_integrity_without_a_data_section() {
        let manifest = json!({ "version": "2.0" });
        let result = SchemaValidator::validate_referential_integrity(&manifest);
        assert!(result.is_ok());
    }
}
