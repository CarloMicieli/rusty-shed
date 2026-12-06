use crate::data_management::application::ports::DatabaseExportAccessPort;
use crate::data_management::domain::{ExportEntitySelection, ExportError, ExportPreview};

/// Get export preview for given entity selection using a database access port.
pub async fn get_export_preview(
    access_port: &dyn DatabaseExportAccessPort,
    selection: &ExportEntitySelection,
) -> Result<ExportPreview, ExportError> {
    access_port
        .get_export_preview(selection)
        .await
        .map_err(|e| ExportError::DatabaseError(e.to_string()))
}
