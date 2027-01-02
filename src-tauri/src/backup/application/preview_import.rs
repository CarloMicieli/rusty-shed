use crate::backup::application::ports::{ImportRepository, PackageManipulationPort};
use crate::backup::domain::{ImportPreview, ImportWarning, RecordCounts};
use serde_json::Value;
use std::collections::HashSet;
use std::path::Path;
use std::sync::Arc;

/// Use case for generating an import preview without writing to the database.
///
/// This shows users what will be imported, identifies duplicates, and reports validation issues.
pub struct PreviewImportUseCase {
    repo: Arc<dyn ImportRepository>,
    /// Port for package manipulation operations (archive I/O, schema validation).
    pkg_port: Arc<dyn PackageManipulationPort>,
}

impl PreviewImportUseCase {
    /// Create a new preview import use case.
    pub fn new(
        repo: Arc<dyn ImportRepository>,
        pkg_port: Arc<dyn PackageManipulationPort>,
    ) -> Result<Self, PreviewImportError> {
        Ok(Self { repo, pkg_port })
    }

    /// Generate a preview of what would be imported from the manifest.
    ///
    /// # Arguments
    /// * `manifest_json` - The parsed manifest JSON
    /// * `archive_path` - Optional path to the archive for image validation
    ///
    /// # Returns
    /// An `ImportPreview` showing record counts, duplicates, and validation errors
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute(
        &self,
        manifest_json: Value,
        archive_path: Option<&Path>,
    ) -> Result<ImportPreview, PreviewImportError> {
        // Validate against schema
        self.pkg_port
            .validate_manifest(&manifest_json)
            .await
            .map_err(|e| PreviewImportError::SchemaValidation(e.to_string()))?;

        // Deserialize manifest
        let manifest: crate::backup::domain::ManifestDto = serde_json::from_value(manifest_json)
            .map_err(|e| PreviewImportError::Deserialization(e.to_string()))?;

        // Count records from manifest
        let total_counts = manifest.data.record_counts();

        // Check for duplicates via repository port
        let duplicates = self
            .repo
            .check_duplicates(&manifest.data)
            .await
            .map_err(|e| PreviewImportError::Database(e.to_string()))?;

        // Calculate duplicate counts
        let duplicate_counts = RecordCounts {
            manufacturers: duplicates.manufacturer_dupes.duplicate_count() as u32,
            railway_companies: duplicates.railway_company_dupes.duplicate_count() as u32,
            railway_models: duplicates.railway_model_dupes.duplicate_count() as u32,
            collection_items: duplicates.collection_item_dupes.duplicate_count() as u32,
            owned_rolling_stocks: duplicates.owned_rolling_stock_dupes.duplicate_count() as u32,
            sellers: duplicates.seller_dupes.duplicate_count() as u32,
            maintenance_cards: duplicates.maintenance_card_dupes.duplicate_count() as u32,
            track_products: duplicates.track_product_dupes.duplicate_count() as u32,
            track_inventories: duplicates.track_inventory_dupes.duplicate_count() as u32,
            scenery_products: duplicates.scenery_product_dupes.duplicate_count() as u32,
            scenery_inventories: duplicates.scenery_inventory_dupes.duplicate_count() as u32,
            inventory_items: duplicates.inventory_item_dupes.duplicate_count() as u32,
            inventory_purchases: duplicates.inventory_purchase_dupes.duplicate_count() as u32,
            spare_products: duplicates.spare_product_dupes.duplicate_count() as u32,
            publications: duplicates.publication_dupes.duplicate_count() as u32,
            prototypes: duplicates.prototype_dupes.duplicate_count() as u32,
            liveries: duplicates.livery_dupes.duplicate_count() as u32,
            formation_categories: duplicates.formation_category_dupes.duplicate_count() as u32,
            train_formations: duplicates.train_formation_dupes.duplicate_count() as u32,
            wishlists: duplicates.wishlist_dupes.duplicate_count() as u32,
            wishlist_items: duplicates.wishlist_item_dupes.duplicate_count() as u32,
            decoders: duplicates.decoder_dupes.duplicate_count() as u32,
            decoder_purchases: duplicates.decoder_purchase_dupes.duplicate_count() as u32,
            digital_rolling_stocks: duplicates.digital_roster_dupes.duplicate_count() as u32,
            budget: duplicates.budget_dupes.duplicate_count() as u32,
            extra_budgets: duplicates.extra_budget_dupes.duplicate_count() as u32,
        };

        // Calculate new records
        let new_records = RecordCounts {
            manufacturers: duplicates.manufacturer_dupes.new_count() as u32,
            railway_companies: duplicates.railway_company_dupes.new_count() as u32,
            railway_models: duplicates.railway_model_dupes.new_count() as u32,
            collection_items: duplicates.collection_item_dupes.new_count() as u32,
            owned_rolling_stocks: duplicates.owned_rolling_stock_dupes.new_count() as u32,
            sellers: duplicates.seller_dupes.new_count() as u32,
            maintenance_cards: duplicates.maintenance_card_dupes.new_count() as u32,
            track_products: duplicates.track_product_dupes.new_count() as u32,
            track_inventories: duplicates.track_inventory_dupes.new_count() as u32,
            scenery_products: duplicates.scenery_product_dupes.new_count() as u32,
            scenery_inventories: duplicates.scenery_inventory_dupes.new_count() as u32,
            inventory_items: duplicates.inventory_item_dupes.new_count() as u32,
            inventory_purchases: duplicates.inventory_purchase_dupes.new_count() as u32,
            spare_products: duplicates.spare_product_dupes.new_count() as u32,
            publications: duplicates.publication_dupes.new_count() as u32,
            prototypes: duplicates.prototype_dupes.new_count() as u32,
            liveries: duplicates.livery_dupes.new_count() as u32,
            formation_categories: duplicates.formation_category_dupes.new_count() as u32,
            train_formations: duplicates.train_formation_dupes.new_count() as u32,
            wishlists: duplicates.wishlist_dupes.new_count() as u32,
            wishlist_items: duplicates.wishlist_item_dupes.new_count() as u32,
            decoders: duplicates.decoder_dupes.new_count() as u32,
            decoder_purchases: duplicates.decoder_purchase_dupes.new_count() as u32,
            digital_rolling_stocks: duplicates.digital_roster_dupes.new_count() as u32,
            budget: duplicates.budget_dupes.new_count() as u32,
            extra_budgets: duplicates.extra_budget_dupes.new_count() as u32,
        };

        let current_records = self
            .repo
            .count_user_records()
            .await
            .map_err(|e| PreviewImportError::Database(e.to_string()))?;

        // Create preview
        let mut preview = ImportPreview::new();
        preview.current_records = current_records;
        preview.total_records = total_counts;
        preview.new_records = new_records;
        preview.duplicate_records = duplicate_counts;
        preview.duplicate_details.manufacturers = duplicates.manufacturer_dupes.duplicate_ids;
        preview.duplicate_details.railway_models = duplicates.railway_model_dupes.duplicate_ids;
        preview.duplicate_details.collection_items = duplicates.collection_item_dupes.duplicate_ids;
        preview.duplicate_details.sellers = duplicates.seller_dupes.duplicate_ids;
        preview.duplicate_details.track_products = duplicates.track_product_dupes.duplicate_ids;
        preview.duplicate_details.track_inventories =
            duplicates.track_inventory_dupes.duplicate_ids;
        preview.duplicate_details.scenery_products = duplicates.scenery_product_dupes.duplicate_ids;
        preview.duplicate_details.scenery_inventories =
            duplicates.scenery_inventory_dupes.duplicate_ids;
        preview.duplicate_details.spare_products = duplicates.spare_product_dupes.duplicate_ids;
        preview.duplicate_details.publications = duplicates.publication_dupes.duplicate_ids;
        preview.duplicate_details.train_formations = duplicates.train_formation_dupes.duplicate_ids;
        preview.duplicate_details.wishlists = duplicates.wishlist_dupes.duplicate_ids;
        preview.duplicate_details.decoders = duplicates.decoder_dupes.duplicate_ids;
        preview.duplicate_details.decoder_purchases =
            duplicates.decoder_purchase_dupes.duplicate_ids;
        preview.duplicate_details.digital_rolling_stocks =
            duplicates.digital_roster_dupes.duplicate_ids;

        preview.warnings.extend(duplicates.model_warnings);

        // Check for missing images if archive path is provided
        if let Some(path) = archive_path {
            let image_warnings = self.check_missing_images(path, &manifest).await?;
            preview.warnings.extend(image_warnings);
        }

        Ok(preview)
    }

    /// Check for missing images referenced in the manifest.
    async fn check_missing_images(
        &self,
        archive_path: &Path,
        manifest: &crate::backup::domain::ManifestDto,
    ) -> Result<Vec<ImportWarning>, PreviewImportError> {
        // List all files in the archive
        let archive_files = self
            .pkg_port
            .list_archive_files(archive_path)
            .await
            .map_err(|e| {
                PreviewImportError::Archive(format!("Failed to list archive files: {}", e))
            })?;

        let referenced_images = collect_referenced_images(manifest);

        // Build a set of archive file paths for O(1) lookup
        let archive_file_set: HashSet<String> = archive_files.into_iter().collect();

        Ok(build_image_warnings(
            self.pkg_port.as_ref(),
            &archive_file_set,
            referenced_images,
        ))
    }
}

fn collect_referenced_images(manifest: &crate::backup::domain::ManifestDto) -> HashSet<String> {
    let data = &manifest.data;
    let models = data.railway_models.iter().map(|model| &model.image);
    let galleries = data.railway_models.iter().flat_map(|model| &model.images);
    let items = data.collection_items.iter().map(|item| &item.image);
    let tracks = data.track_products.iter().map(|product| &product.image);
    let scenery = data.scenery_products.iter().map(|product| &product.image);
    let publications = data
        .publications
        .iter()
        .map(|publication| &publication.image);
    models
        .chain(items)
        .chain(tracks)
        .chain(scenery)
        .chain(publications)
        .flatten()
        .chain(galleries)
        .filter(|image| !image.is_empty())
        .cloned()
        .collect()
}

fn build_image_warnings(
    pkg_port: &dyn PackageManipulationPort,
    archive_file_set: &HashSet<String>,
    referenced_images: HashSet<String>,
) -> Vec<ImportWarning> {
    referenced_images
        .into_iter()
        .filter_map(|image_filename| {
            let expected_path = format!("images/{image_filename}");
            let found = archive_file_set.contains(&expected_path)
                || archive_file_set.contains(&image_filename);

            if !found {
                Some(ImportWarning::missing_image(&image_filename))
            } else if !pkg_port.is_valid_image_extension(&image_filename) {
                Some(ImportWarning {
                    code: "invalid_image_extension".to_string(),
                    message: format!(
                        "Image has invalid extension (only .png, .jpg, .jpeg, .webp, .avif allowed): {image_filename}"
                    ),
                    context: Some(image_filename),
                })
            } else {
                None
            }
        })
        .collect()
}

/// Errors that can occur during preview generation
#[derive(Debug, thiserror::Error)]
pub enum PreviewImportError {
    #[error("Schema validation failed: {0}")]
    SchemaValidation(String),

    #[error("Manifest deserialization failed: {0}")]
    Deserialization(String),

    #[error("Database error: {0}")]
    Database(String),

    #[error("Archive error: {0}")]
    Archive(String),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backup::application::ports::{
        AllDuplicates, ImportRepository, ImportedRecords, PersistResult,
    };
    use crate::backup::domain::BackupError;
    use crate::backup::domain::DuplicateCheckResult;
    use crate::backup::domain::{
        CollectionItemRecord, DataContainerDto, LocalizedTextRecord, ManifestDto,
        RailwayModelRecord,
    };
    use crate::backup::infrastructure::InfrastructurePackageManipulation;
    use pretty_assertions::assert_eq;
    use std::io::Write;
    use std::path::Path;
    use tempfile::{Builder, NamedTempFile};
    use zip::write::SimpleFileOptions;

    struct FakeImportRepository {
        duplicates: AllDuplicates,
        fail_duplicates: bool,
    }

    #[async_trait::async_trait]
    impl ImportRepository for FakeImportRepository {
        async fn check_duplicates(
            &self,
            _data: &DataContainerDto,
        ) -> Result<AllDuplicates, BackupError> {
            if self.fail_duplicates {
                return Err(BackupError::DatabaseError(
                    "forced duplicate check failure".to_string(),
                ));
            }

            Ok(self.duplicates.clone())
        }

        async fn persist(
            &self,
            _data: &DataContainerDto,
            _duplicates: &AllDuplicates,
            _archive_path: &Path,
            _media_dir: &Path,
        ) -> Result<PersistResult, BackupError> {
            unreachable!("persist is not used by PreviewImportUseCase")
        }

        async fn count_user_records(&self) -> Result<RecordCounts, BackupError> {
            Ok(RecordCounts {
                railway_models: 2,
                ..RecordCounts::default()
            })
        }

        async fn replace(
            &self,
            _data: &DataContainerDto,
            _archive_path: &Path,
            _media_dir: &Path,
        ) -> Result<ImportedRecords, BackupError> {
            unreachable!("replace is not used by PreviewImportUseCase")
        }
    }

    fn empty_duplicates() -> AllDuplicates {
        AllDuplicates::default()
    }

    fn make_manifest(
        railway_model_images: Vec<Option<&str>>,
        collection_item_images: Vec<Option<&str>>,
    ) -> ManifestDto {
        let railway_models = railway_model_images
            .into_iter()
            .enumerate()
            .map(|(idx, image)| RailwayModelRecord {
                id: format!("model-{idx}"),
                manufacturer_id: "man-1".to_string(),
                product_code: format!("P{idx}"),
                description: LocalizedTextRecord {
                    en: Some("desc".to_string()),
                    ..Default::default()
                },
                scale: "HO".to_string(),
                epoch: "IV".to_string(),
                category: "LOCOMOTIVES".to_string(),
                power_method: "DC".to_string(),
                image: image.map(ToString::to_string),
                ..RailwayModelRecord::default()
            })
            .collect::<Vec<_>>();

        let collection_items = collection_item_images
            .into_iter()
            .enumerate()
            .map(|(idx, image)| CollectionItemRecord {
                id: format!("item-{idx}"),
                railway_model_id: "model-0".to_string(),
                added_date: "2026-01-01".to_string(),
                removed_date: None,
                purchase_condition: None,
                model_condition: None,
                box_condition: None,
                notes: None,
                image: image.map(ToString::to_string),
                purchase: None,
            })
            .collect::<Vec<_>>();

        ManifestDto {
            schema: None,
            version: "1.0.0".to_string(),
            exported_at: None,
            source: None,
            data: DataContainerDto {
                railway_models,
                collection_items,
                ..DataContainerDto::default()
            },
        }
    }

    fn create_zip_archive(files: &[(&str, &[u8])]) -> NamedTempFile {
        let mut temp_file = Builder::new()
            .suffix(".zip")
            .tempfile()
            .expect("temp zip file should be created");
        {
            let writer = temp_file.as_file_mut();
            let mut zip = zip::ZipWriter::new(writer);
            let options = SimpleFileOptions::default();

            for (name, contents) in files {
                zip.start_file(name, options)
                    .expect("zip file entry should be created");
                zip.write_all(contents)
                    .expect("zip entry should be writable");
            }

            zip.finish().expect("zip archive should be finalized");
        }

        temp_file
    }

    fn test_use_case() -> PreviewImportUseCase {
        let repo = Arc::new(FakeImportRepository {
            duplicates: empty_duplicates(),
            fail_duplicates: false,
        });
        let pkg_port = Arc::new(InfrastructurePackageManipulation);
        PreviewImportUseCase::new(repo, pkg_port).expect("use case should initialize")
    }

    #[test]
    fn it_should_display_a_preview_error() {
        let err = PreviewImportError::SchemaValidation("test error".to_string());
        assert_eq!(err.to_string(), "Schema validation failed: test error");

        let err = PreviewImportError::Deserialization("bad json".to_string());
        assert_eq!(err.to_string(), "Manifest deserialization failed: bad json");

        let err = PreviewImportError::Database("connection failed".to_string());
        assert_eq!(err.to_string(), "Database error: connection failed");
    }

    #[test]
    fn it_should_filter_empty_and_duplicate_referenced_images() {
        let manifest = make_manifest(
            vec![Some("same.png"), Some(""), None, Some("same.png")],
            vec![Some("other.jpg"), Some("same.png"), None],
        );

        let images = collect_referenced_images(&manifest);
        assert_eq!(images.len(), 2);
        assert!(images.contains("same.png"));
        assert!(images.contains("other.jpg"));
    }

    #[test]
    fn it_should_include_accessories_in_referenced_images() {
        let data = serde_json::json!({
            "trackProducts": [{
                "trackId": "trn:track:acme:1", "manufacturerId": "m", "productCode": "1",
                "description": {}, "withRoadbed": false, "image": "track.jpg"
            }],
            "sceneryProducts": [
                { "id": "trn:scenery:acme:1", "manufacturerId": "m", "productCode": "1",
                  "description": {}, "scale": "H0", "image": "station.png" },
                { "id": "trn:scenery:acme:2", "manufacturerId": "m", "productCode": "2",
                  "description": {}, "scale": "H0" }
            ]
        });
        let mut manifest = make_manifest(vec![], vec![]);
        manifest.data = serde_json::from_value(data).expect("valid data");

        let images = collect_referenced_images(&manifest);

        assert_eq!(
            images,
            HashSet::from(["track.jpg".to_string(), "station.png".to_string()])
        );
    }

    #[tokio::test]
    async fn it_should_warn_for_a_missing_image_file() {
        let archive = create_zip_archive(&[("manifest.json", b"{}")]);
        let manifest = make_manifest(vec![Some("missing.png")], vec![]);

        let warnings = test_use_case()
            .check_missing_images(archive.path(), &manifest)
            .await
            .expect("missing image check should complete");

        assert_eq!(warnings.len(), 1);
        assert_eq!(warnings[0].code, "missing_image");
        assert_eq!(warnings[0].context.as_deref(), Some("missing.png"));
    }

    #[tokio::test]
    async fn it_should_accept_images_in_the_images_folder_or_at_the_root() {
        let archive = create_zip_archive(&[
            ("images/found-in-folder.jpg", b"image"),
            ("found-at-root.png", b"image"),
        ]);
        let manifest = make_manifest(
            vec![Some("found-in-folder.jpg")],
            vec![Some("found-at-root.png")],
        );

        let warnings = test_use_case()
            .check_missing_images(archive.path(), &manifest)
            .await
            .expect("image check should succeed");

        assert!(warnings.is_empty());
    }

    #[tokio::test]
    async fn it_should_warn_for_an_invalid_image_extension() {
        let archive = create_zip_archive(&[("images/photo.gif", b"gif")]);
        let manifest = make_manifest(vec![Some("photo.gif")], vec![]);

        let warnings = test_use_case()
            .check_missing_images(archive.path(), &manifest)
            .await
            .expect("image check should succeed");

        assert_eq!(warnings.len(), 1);
        assert_eq!(warnings[0].code, "invalid_image_extension");
        assert_eq!(warnings[0].context.as_deref(), Some("photo.gif"));
    }

    #[tokio::test]
    async fn it_should_map_an_archive_listing_error() {
        let manifest = make_manifest(vec![Some("photo.png")], vec![]);
        let invalid_path = std::path::PathBuf::from("/tmp/not-an-archive.txt");

        let error = test_use_case()
            .check_missing_images(&invalid_path, &manifest)
            .await
            .expect_err("invalid archive should error");

        match error {
            PreviewImportError::Archive(msg) => assert!(msg.contains("Failed to list archive")),
            other => panic!("expected Archive error, got: {other:?}"),
        }
    }

    #[tokio::test]
    async fn it_should_return_a_schema_validation_error_without_calling_the_repository() {
        let repo = Arc::new(FakeImportRepository {
            duplicates: empty_duplicates(),
            fail_duplicates: true,
        });
        let pkg_port = Arc::new(InfrastructurePackageManipulation);
        let use_case =
            PreviewImportUseCase::new(repo, pkg_port).expect("use case should initialize");

        // Not a valid manifest schema payload, so execute must return early with errors.
        let error = use_case
            .execute(serde_json::json!({"invalid": true}), None)
            .await
            .expect_err("invalid manifest should fail schema validation");

        assert!(matches!(error, PreviewImportError::SchemaValidation(_)));
    }

    #[tokio::test]
    async fn it_should_return_counts_for_a_valid_manifest() {
        let one_known_two_new = DuplicateCheckResult {
            duplicate_ids: vec!["known".to_string()],
            new_ids: vec!["new-1".to_string(), "new-2".to_string()],
        };
        let repo = Arc::new(FakeImportRepository {
            duplicates: AllDuplicates {
                railway_company_dupes: one_known_two_new.clone(),
                owned_rolling_stock_dupes: one_known_two_new.clone(),
                maintenance_card_dupes: one_known_two_new,
                ..empty_duplicates()
            },
            fail_duplicates: false,
        });
        let pkg_port = Arc::new(InfrastructurePackageManipulation);
        let use_case =
            PreviewImportUseCase::new(repo, pkg_port).expect("use case should initialize");

        let mut manifest_json: serde_json::Value =
            serde_json::from_str(include_str!("../../../fixtures/test_import_manifest.json"))
                .expect("fixture manifest should parse");

        // Fixture uses legacy category payload shape; normalize to current schema.
        if let Some(models) = manifest_json
            .pointer_mut("/data/railwayModels")
            .and_then(|v| v.as_array_mut())
        {
            for model in models {
                if let Some(category_kind) = model
                    .get("category")
                    .and_then(|v| v.get("type"))
                    .and_then(|v| v.as_str())
                {
                    model["category"] = serde_json::Value::String(category_kind.to_string());
                }
            }
        }

        let preview = use_case
            .execute(manifest_json, None)
            .await
            .expect("execute should succeed");

        assert!(preview.errors.is_empty());
        assert!(preview.warnings.is_empty());
        assert!(preview.can_import());
        assert_eq!(preview.total_records.railway_models, 2);
        assert_eq!(preview.total_records.collection_items, 2);
        assert_eq!(preview.duplicate_records.railway_models, 0);
        assert_eq!(preview.duplicate_records.collection_items, 0);
        assert_eq!(preview.new_records.railway_models, 0);
        assert_eq!(preview.new_records.collection_items, 0);
        for (new, duplicate) in [
            (
                preview.new_records.railway_companies,
                preview.duplicate_records.railway_companies,
            ),
            (
                preview.new_records.owned_rolling_stocks,
                preview.duplicate_records.owned_rolling_stocks,
            ),
            (
                preview.new_records.maintenance_cards,
                preview.duplicate_records.maintenance_cards,
            ),
        ] {
            assert_eq!((new, duplicate), (2, 1));
        }
    }
}
