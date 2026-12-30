//! Domain type representing a railway company.
//!
//! This module defines the `RailwayCompany` struct used across the catalog
//! domain to represent operating or owning railway companies. Fields are kept
//! minimal and optional where the underlying database allows null values.

use crate::catalog::domain::railway_company::{PeriodOfActivity, RailwayCompanyId};
use crate::core::domain::metadata::Metadata;
use serde::{Deserialize, Serialize};

/// A railway company (operator or owner).
///
/// This struct models a real-world railway company. Some fields are optional
/// because the corresponding database columns may be nullable.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct RailwayCompany {
    /// Unique identifier for the railway company.
    pub id: RailwayCompanyId,

    /// The common name of the railway company (not null).
    pub name: String,

    /// The legally registered company name (nullable).
    pub registered_company_name: Option<String>,

    /// The ISO 3166-1 alpha-2 country code where the company is registered
    /// (nullable). Example: `"IT"` for Italy.
    pub country_code: Option<String>,

    /// The period of activity of the railway company (nullable).
    pub period_of_activity: Option<PeriodOfActivity>,

    /// Whether the user chose this railway company as a favourite.
    pub is_favourite: bool,

    /// Whether the user added it. The others come with the application, and can't be changed.
    pub is_custom: bool,

    /// How many prototypes and liveries it has.
    pub usage_count: i64,

    /// Metadata about the railway company (creation date, version, last updated).
    #[serde(skip)]
    pub metadata: Metadata,
}
