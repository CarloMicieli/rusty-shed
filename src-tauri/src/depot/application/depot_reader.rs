use crate::core::domain::Language;
use crate::core::domain::domain_error::DomainError;
use crate::depot::application::DepotRollingStockView;

/// The queries the depot needs. There are no writes: they belong to the collection.
#[cfg_attr(test, mockall::automock)]
#[async_trait::async_trait]
pub trait DepotReader: Send + Sync {
    /// Finds every vehicle the user has at home, with its texts in `lang`.
    ///
    /// Sold or removed models, and preorders that have not arrived, are left out.
    async fn find_rolling_stocks(
        &mut self,
        lang: Language,
    ) -> Result<Vec<DepotRollingStockView>, DomainError>;
}

/// An extension trait that provides access to the `DepotReader`.
pub trait DepotUowExt: Send {
    /// Returns the reader, bound to the lifetime of the session it queries.
    fn depot_reader(&mut self) -> Box<dyn DepotReader + '_>;
}
