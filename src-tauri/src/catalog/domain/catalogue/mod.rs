//! Online railway model catalogue: a read-only source of model descriptions,
//! used to fill in a new model before the user saves it.

mod catalogue_model;
mod error;
mod source;

pub use catalogue_model::{CatalogueCompany, CatalogueModel, CatalogueRollingStock, CatalogueText};
pub use error::CatalogueLookupError;
pub use source::CatalogueSource;

#[cfg(test)]
pub use source::MockCatalogueSource;
