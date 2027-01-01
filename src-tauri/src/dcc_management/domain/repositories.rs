use crate::collecting::domain::OwnedRollingStockId;
use crate::core::domain::Language;
use crate::core::domain::domain_error::DomainError;

use crate::dcc_management::domain::{
    CheckDuplicateAddressResult, DccAddress, Decoder, DecoderId, DecoderPurchase,
    DecoderPurchaseId, DecoderPurchaseView, DecoderSlot, DecoderStock, DecoderStockView,
    DigitalRollingStock, DigitalRollingStockId, DigitalRollingStockView, DigitalSummary,
    InstallableRollingStockView,
};

/// Repository trait for accessing and persisting `DigitalRollingStock` aggregates
/// and related decoder master-data.
#[cfg_attr(test, mockall::automock)]
#[async_trait::async_trait]
pub trait DigitalRollingStockRepository: Send + Sync {
    /// Find a `DigitalRollingStock` aggregate by its id.
    ///
    /// # Parameters
    /// - `id`: The `DigitalRollingStockId` of the target aggregate.
    ///
    /// # Returns
    /// - `Ok(Some(DigitalRollingStock))` if found.
    /// - `Ok(None)` if not found.
    /// - `Err(DomainError)` on repository errors.
    async fn find_by_id(
        &mut self,
        id: &DigitalRollingStockId,
    ) -> Result<Option<DigitalRollingStock>, DomainError>;

    /// Persist a `DigitalRollingStock` aggregate.
    ///
    /// # Parameters
    /// - `digital_rolling_stock`: The `DigitalRollingStock` aggregate to persist.
    ///
    /// # Returns
    /// - `Ok(())` on successful persistence.
    /// - `Err(DomainError)` on repository errors.
    async fn save(&mut self, digital_rolling_stock: DigitalRollingStock)
    -> Result<(), DomainError>;

    /// Return all known `Decoder` master records.
    async fn find_all_decoders(&mut self) -> Result<Vec<Decoder>, DomainError>;

    /// Whether there is a decoder with the same id, or with the same manufacturer and code.
    async fn has_decoder(&mut self, decoder: &Decoder) -> Result<bool, DomainError>;

    /// Add a `Decoder` master record.
    async fn insert_decoder(&mut self, decoder: &Decoder) -> Result<(), DomainError>;

    /// Return all digitalized rolling stocks as views.
    ///
    /// # Returns
    /// - `Ok(Vec<DigitalRollingStockView>)` containing all digital rolling stock views.
    /// - `Err(DomainError)` on repository errors.
    async fn find_all_digital_rolling_stocks(
        &mut self,
        lang: Language,
    ) -> Result<Vec<DigitalRollingStockView>, DomainError>;

    /// Get summary statistics for the digital rolling stock inventory.
    ///
    /// # Returns
    /// - `Ok(DigitalSummary)` containing summary statistics.
    /// - `Err(DomainError)` on repository errors.
    async fn get_digital_summary(&mut self) -> Result<DigitalSummary, DomainError>;

    /// Check if a DCC address is already in use.
    ///
    /// # Parameters
    /// - `address`: The DCC address to check.
    /// - `exclude_id`: Optional ID to exclude from the check (for edit scenarios).
    ///
    /// # Returns
    /// - `Ok(CheckDuplicateAddressResult)` with duplicate information.
    /// - `Err(DomainError)` on repository errors.
    async fn check_address_exists(
        &mut self,
        address: DccAddress,
        exclude_id: Option<DigitalRollingStockId>,
    ) -> Result<CheckDuplicateAddressResult, DomainError>;

    /// Find all rolling stocks that can have a decoder installed (non-dummies).
    ///
    /// # Returns
    /// - `Ok(Vec<InstallableRollingStockView>)` containing installable rolling stock views.
    /// - `Err(DomainError)` on repository errors.
    async fn find_installable_rolling_stocks(
        &mut self,
        lang: Language,
    ) -> Result<Vec<InstallableRollingStockView>, DomainError>;
}

/// Stores the purchases of decoders, and derives the stock from them.
#[cfg_attr(test, mockall::automock)]
#[async_trait::async_trait]
pub trait DecoderStockRepository: Send + Sync {
    /// What an owned vehicle has where the decoder goes, or `None` for an unknown vehicle.
    async fn find_slot(
        &mut self,
        id: &OwnedRollingStockId,
    ) -> Result<Option<DecoderSlot>, DomainError>;

    /// The units bought and used of a decoder, or `None` for an unknown decoder.
    async fn find_stock(&mut self, id: &DecoderId) -> Result<Option<DecoderStock>, DomainError>;

    async fn find_purchase(
        &mut self,
        id: &DecoderPurchaseId,
    ) -> Result<Option<DecoderPurchase>, DomainError>;

    async fn insert_purchase(&mut self, purchase: &DecoderPurchase) -> Result<(), DomainError>;

    async fn update_purchase(&mut self, purchase: &DecoderPurchase) -> Result<(), DomainError>;

    async fn delete_purchase(&mut self, id: &DecoderPurchaseId) -> Result<(), DomainError>;

    /// The stock of every decoder that was ever bought.
    async fn find_all_stock(&mut self) -> Result<Vec<DecoderStockView>, DomainError>;

    /// Every purchase, most recent first.
    async fn find_all_purchases(&mut self) -> Result<Vec<DecoderPurchaseView>, DomainError>;
}

/// Unit of Work extension providing access to the DCC management repositories.
pub trait DccManagementUowExt: Send {
    /// Returns a repository for digital rolling stock bound to the UoW lifetime.
    fn digital_rolling_stocks_repository(&mut self) -> Box<dyn DigitalRollingStockRepository + '_>;

    /// Returns a repository for the decoder stock bound to the UoW lifetime.
    fn decoder_stock_repository(&mut self) -> Box<dyn DecoderStockRepository + '_>;
}
