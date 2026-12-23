pub mod change_dcc_address;
pub mod change_decoder;
pub mod check_duplicate_address;
pub mod decoder_purchases;
mod decoder_source;
pub mod get_decoders;
pub mod get_digital_rolling_stocks;
pub mod get_digital_summary;
pub mod get_installable_rolling_stocks;
pub mod new_digital_rolling_stock;
pub mod remove_decoder;
#[cfg(test)]
pub mod testing;
pub mod views;

pub use change_dcc_address::ChangeDccAddressUseCase;
pub use change_decoder::ChangeDecoderUseCase;
pub use check_duplicate_address::CheckDuplicateAddressUseCase;
pub use decoder_purchases::{
    AddDecoderPurchaseUseCase, DecoderPurchaseInput, DeleteDecoderPurchaseUseCase,
    GetDecoderInventoryQuery, GetDecoderPurchasesQuery, UpdateDecoderPurchaseUseCase,
};
pub use get_decoders::GetDecodersUseCase;
pub use get_digital_rolling_stocks::GetDigitalRollingStocksUseCase;
pub use get_digital_summary::GetDigitalSummaryUseCase;
pub use get_installable_rolling_stocks::GetInstallableRollingStocksUseCase;
pub use new_digital_rolling_stock::NewDigitalRollingStockUseCase;
pub use remove_decoder::RemoveDecoderUseCase;
pub use views::CheckDuplicateAddressResult;
pub use views::DigitalRollingStockView;
pub use views::DigitalSummary;
pub use views::InstallableRollingStockView;
pub use views::{DecoderPurchaseView, DecoderStockView, DecoderView};
