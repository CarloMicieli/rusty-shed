use crate::data_management::application::ports::{
    DatabaseExportAccessPort, DatabaseImportAccessPort,
};
use crate::data_management::domain::{DataManagementError, ExportEntitySelection, ExportPreview};
use async_trait::async_trait;
use sqlx::SqlitePool;
use std::path::Path;
/// SQLite implementation of database export operations.
pub struct SqliteDatabaseExportAccess {
    pool: SqlitePool,
}

impl SqliteDatabaseExportAccess {
    /// Create a new SQLite export access implementation.
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl DatabaseExportAccessPort for SqliteDatabaseExportAccess {
    async fn get_export_preview(
        &self,
        selection: &ExportEntitySelection,
    ) -> Result<ExportPreview, DataManagementError> {
        let mut preview = ExportPreview::new();

        // Count railway models if selected
        if selection.include_railway_models {
            let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM railway_models")
                .fetch_one(&self.pool)
                .await
                .map_err(|e| DataManagementError::Unknown(e.to_string()))?;
            preview.railway_model_count = count.0 as u32;
        }

        // Count collection items if selected
        if selection.include_collection_items {
            let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM collection_items")
                .fetch_one(&self.pool)
                .await
                .map_err(|e| DataManagementError::Unknown(e.to_string()))?;
            preview.collection_item_count = count.0 as u32;
        }

        // Count sellers if selected
        if selection.include_sellers {
            let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM sellers")
                .fetch_one(&self.pool)
                .await
                .map_err(|e| DataManagementError::Unknown(e.to_string()))?;
            preview.seller_count = count.0 as u32;
        }

        // Count maintenance logs if selected
        if selection.include_maintenance_logs {
            let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM maintenance_events")
                .fetch_one(&self.pool)
                .await
                .map_err(|e| DataManagementError::Unknown(e.to_string()))?;
            preview.maintenance_log_count = count.0 as u32;
        }

        // Count DCC roster entries if selected
        if selection.include_dcc_roster {
            let count: (i64,) = sqlx::query_as(
                "SELECT COUNT(*) FROM owned_rolling_stocks WHERE dcc_address IS NOT NULL OR installed_decoder_id IS NOT NULL",
            )
                .fetch_one(&self.pool)
                .await
                .map_err(|e| DataManagementError::Unknown(e.to_string()))?;
            preview.dcc_roster_count = count.0 as u32;
        }

        // Count train formations if selected
        if selection.include_train_formations {
            let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM train_formations")
                .fetch_one(&self.pool)
                .await
                .map_err(|e| DataManagementError::Unknown(e.to_string()))?;
            preview.train_formation_count = count.0 as u32;
        }

        // Estimate total data size (rough calculation: 1KB per record + images)
        let total_records = preview.railway_model_count
            + preview.collection_item_count
            + preview.seller_count
            + preview.maintenance_log_count
            + preview.dcc_roster_count
            + preview.train_formation_count;

        preview.estimated_size_bytes =
            (total_records as u64 * 1024) + (preview.image_count as u64 * 500 * 1024);

        // Check if there's data to export
        if total_records == 0 {
            preview
                .warnings
                .push("No data selected for export".to_string());
        }

        Ok(preview)
    }

    async fn export_database(
        &self,
        destination_path: &Path,
    ) -> Result<(String, u64, u64), DataManagementError> {
        let start = std::time::Instant::now();

        // Validate destination
        crate::data_management::domain::backup_validation::validate_export_destination(
            destination_path,
        )
        .map_err(|e| DataManagementError::Unknown(e.to_string()))?;

        let dest_str = destination_path.to_str().ok_or_else(|| {
            DataManagementError::Unknown("Invalid destination path encoding".to_string())
        })?;

        // Use VACUUM INTO to create a clean copy of the database
        let vacuum_sql =
            sqlx::AssertSqlSafe(format!("VACUUM INTO '{}'", dest_str.replace('\'', "''")));
        sqlx::query(vacuum_sql)
            .execute(&self.pool)
            .await
            .map_err(|e| DataManagementError::Unknown(e.to_string()))?;

        // Verify the exported file exists and get its size
        let metadata = tokio::fs::metadata(destination_path)
            .await
            .map_err(|e| DataManagementError::Unknown(e.to_string()))?;

        let duration_ms = start.elapsed().as_millis() as u64;

        Ok((
            destination_path.to_string_lossy().to_string(),
            metadata.len(),
            duration_ms,
        ))
    }
}

/// SQLite implementation of database import operations.
pub struct SqliteDatabaseImportAccess;

#[async_trait]
impl DatabaseImportAccessPort for SqliteDatabaseImportAccess {
    async fn import_database(
        &self,
        source_path: &Path,
        destination_path: &Path,
        confirmation: &str,
    ) -> Result<(String, u64, u64, bool), DataManagementError> {
        let start = std::time::Instant::now();

        // Validate confirmation first
        crate::data_management::domain::backup_validation::validate_confirmation(confirmation)
            .map_err(|e| DataManagementError::Unknown(e.to_string()))?;

        // Validate source file is a valid SQLite database
        crate::data_management::domain::backup_validation::validate_sqlite_file(source_path)
            .await
            .map_err(|e| DataManagementError::Unknown(e.to_string()))?;

        let file_size_bytes =
            crate::data_management::infrastructure::backup_file_operations::get_file_size(
                source_path,
            )
            .await
            .map_err(|e| DataManagementError::Unknown(e.to_string()))?;

        // Copy backup file over the current database
        crate::data_management::infrastructure::backup_file_operations::copy_file(
            source_path,
            destination_path,
        )
        .await
        .map_err(|e| DataManagementError::Unknown(e.to_string()))?;

        let duration_ms = start.elapsed().as_millis() as u64;

        Ok((
            source_path.to_string_lossy().to_string(),
            file_size_bytes,
            duration_ms,
            true,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn sqlite_export_preview_empty_database() {
        let pool = SqlitePool::connect("sqlite::memory:")
            .await
            .expect("in-memory pool");
        sqlx::query("PRAGMA foreign_keys = ON")
            .execute(&pool)
            .await
            .expect("enable foreign keys");

        // Create minimal schema
        sqlx::query(
            "CREATE TABLE railway_models (
                id TEXT PRIMARY KEY,
                manufacturer_id TEXT NOT NULL,
                product_code TEXT NOT NULL,
                power_method TEXT NOT NULL,
                scale TEXT NOT NULL,
                epoch TEXT NOT NULL,
                category TEXT NOT NULL
            )",
        )
        .execute(&pool)
        .await
        .expect("create railway_models");

        sqlx::query(
            "CREATE TABLE collection_items (
                id TEXT PRIMARY KEY,
                railway_model_id TEXT NOT NULL,
                added_date TEXT NOT NULL
            )",
        )
        .execute(&pool)
        .await
        .expect("create collection_items");

        sqlx::query(
            "CREATE TABLE sellers (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                type TEXT NOT NULL
            )",
        )
        .execute(&pool)
        .await
        .expect("create sellers");

        sqlx::query(
            "CREATE TABLE maintenance_events (
                id TEXT PRIMARY KEY,
                maintenance_card_id TEXT NOT NULL,
                date_performed TEXT NOT NULL,
                maintenance_type TEXT
            )",
        )
        .execute(&pool)
        .await
        .expect("create maintenance_events");

        sqlx::query(
            "CREATE TABLE owned_rolling_stocks (
                id TEXT PRIMARY KEY,
                dcc_address INTEGER,
                installed_decoder_id TEXT
            )",
        )
        .execute(&pool)
        .await
        .expect("create owned_rolling_stocks");

        sqlx::query(
            "CREATE TABLE train_formations (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL UNIQUE
            )",
        )
        .execute(&pool)
        .await
        .expect("create train_formations");

        let access = SqliteDatabaseExportAccess::new(pool);
        let selection = ExportEntitySelection {
            include_railway_models: true,
            include_collection_items: true,
            include_sellers: true,
            include_maintenance_logs: true,
            include_dcc_roster: true,
            include_orphaned_images: false,
            include_track_inventory: false,
            include_scenery_inventory: false,
            include_spare_parts: false,
            include_publications: false,
            include_train_formations: true,
            include_wishlists: false,
            include_budget: false,
        };

        let preview = access
            .get_export_preview(&selection)
            .await
            .expect("preview");

        assert_eq!(preview.railway_model_count, 0);
        assert_eq!(preview.collection_item_count, 0);
        assert_eq!(preview.seller_count, 0);
        assert!(!preview.warnings.is_empty());
    }
}
