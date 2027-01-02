/// Entity selection for export.
///
/// Specifies which entity types to include in the export
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ExportEntitySelection {
    /// Include railway models
    pub include_railway_models: bool,
    /// Include collection items
    pub include_collection_items: bool,
    /// Include sellers
    pub include_sellers: bool,
    /// Include maintenance logs
    pub include_maintenance_logs: bool,
    /// Include DCC roster
    pub include_dcc_roster: bool,
    /// Include orphaned images
    pub include_orphaned_images: bool,
    /// Include track inventory (products, inventories, purchases)
    pub include_track_inventory: bool,
    /// Include scenery inventory (products, inventories, purchases)
    pub include_scenery_inventory: bool,
    /// Include spare parts (products, purchases, pieces used)
    pub include_spare_parts: bool,
    /// Include books and magazine issues, with their ownership
    pub include_publications: bool,
    /// Include train formations (formations, elements, prototypes, categories)
    pub include_train_formations: bool,
    /// Include wishlists and their items
    pub include_wishlists: bool,
    /// Include the budget and the amounts added to it
    pub include_budget: bool,
}

impl ExportEntitySelection {
    /// Everything the user has.
    pub const fn everything() -> Self {
        Self {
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
            include_budget: true,
        }
    }

    /// Check if at least one entity type is selected
    pub fn is_valid(&self) -> bool {
        self.include_railway_models
            || self.include_collection_items
            || self.include_sellers
            || self.include_maintenance_logs
            || self.include_dcc_roster
            || self.include_track_inventory
            || self.include_scenery_inventory
            || self.include_spare_parts
            || self.include_publications
            || self.include_train_formations
            || self.include_wishlists
            || self.include_budget
    }

    /// Get count of entity types selected
    pub fn get_entity_count(&self) -> u32 {
        let mut count = 0;
        if self.include_railway_models {
            count += 1;
        }
        if self.include_collection_items {
            count += 1;
        }
        if self.include_sellers {
            count += 1;
        }
        if self.include_maintenance_logs {
            count += 1;
        }
        if self.include_dcc_roster {
            count += 1;
        }
        if self.include_track_inventory {
            count += 1;
        }
        if self.include_scenery_inventory {
            count += 1;
        }
        if self.include_spare_parts {
            count += 1;
        }
        if self.include_publications {
            count += 1;
        }
        if self.include_train_formations {
            count += 1;
        }
        if self.include_wishlists {
            count += 1;
        }
        if self.include_budget {
            count += 1;
        }
        count
    }
}

/// Export-specific errors
#[derive(thiserror::Error, Debug)]
pub enum ExportError {
    #[error("No data to export")]
    NoDataToExport,

    #[error("Insufficient disk space")]
    DiskSpaceError,

    #[error("Permission denied: {0}")]
    PermissionDenied(String),

    #[error("Invalid path: {0}")]
    InvalidPath(String),

    #[error("Database error: {0}")]
    DatabaseError(String),

    #[error("Archive creation failed: {0}")]
    ArchiveError(String),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("ZIP error: {0}")]
    ZipError(String),
}

impl From<zip::result::ZipError> for ExportError {
    fn from(err: zip::result::ZipError) -> Self {
        ExportError::ZipError(err.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn it_should_reject_an_empty_selection() {
        let selection = ExportEntitySelection {
            include_railway_models: false,
            include_collection_items: false,
            include_sellers: false,
            include_maintenance_logs: false,
            include_dcc_roster: false,
            include_orphaned_images: false,
            include_track_inventory: false,
            include_scenery_inventory: false,
            include_spare_parts: false,
            include_publications: false,
            include_train_formations: false,
            include_wishlists: false,
            include_budget: false,
        };
        assert!(!selection.is_valid());
    }

    #[test]
    fn it_should_accept_a_non_empty_selection() {
        let selection = ExportEntitySelection {
            include_railway_models: true,
            include_collection_items: false,
            include_sellers: false,
            include_maintenance_logs: false,
            include_dcc_roster: false,
            include_orphaned_images: false,
            include_track_inventory: false,
            include_scenery_inventory: false,
            include_spare_parts: false,
            include_publications: false,
            include_train_formations: false,
            include_wishlists: false,
            include_budget: false,
        };
        assert!(selection.is_valid());
    }

    fn empty_selection() -> ExportEntitySelection {
        ExportEntitySelection {
            include_railway_models: false,
            include_collection_items: false,
            include_sellers: false,
            include_maintenance_logs: false,
            include_dcc_roster: false,
            include_orphaned_images: false,
            include_track_inventory: false,
            include_scenery_inventory: false,
            include_spare_parts: false,
            include_publications: false,
            include_train_formations: false,
            include_wishlists: false,
            include_budget: false,
        }
    }

    // ─── ExportEntitySelection::get_entity_count ──────────────────────────────

    #[test]
    fn it_should_count_entities_when_all_are_selected() {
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
            include_train_formations: false,
            include_wishlists: false,
            include_budget: false,
        };
        assert_eq!(selection.get_entity_count(), 9);
    }

    #[test]
    fn it_should_count_no_entities_when_none_are_selected() {
        assert_eq!(empty_selection().get_entity_count(), 0);
    }
}
