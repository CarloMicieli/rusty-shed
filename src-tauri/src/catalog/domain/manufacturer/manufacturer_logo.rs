use crate::catalog::domain::manufacturer::ManufacturerId;
use serde::{Deserialize, Serialize};

/// The logo of a manufacturer. It is read apart from the manufacturers, which are needed more
/// often than their logos.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct ManufacturerLogo {
    pub manufacturer_id: ManufacturerId,
    /// An SVG `<symbol>` with the id `logo-{slug}`, where the slug is the last part of the id of
    /// the manufacturer.
    pub symbol: String,
}
