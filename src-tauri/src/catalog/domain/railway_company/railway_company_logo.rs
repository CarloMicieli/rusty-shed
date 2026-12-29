use crate::catalog::domain::railway_company::RailwayCompanyId;
use serde::{Deserialize, Serialize};

/// One of the logos of a railway company. The one without epochs is the fallback.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct RailwayCompanyLogo {
    pub railway_company_id: RailwayCompanyId,
    /// The first epoch that has this logo, from 1 to 6.
    pub first_epoch: Option<u8>,
    /// The last epoch that has this logo, from 1 to 6.
    pub last_epoch: Option<u8>,
    /// An SVG `<symbol>` with an id of its own.
    pub symbol: String,
}
