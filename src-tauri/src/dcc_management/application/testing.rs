use crate::catalog::domain::railway_model::DccInterface;
use crate::dcc_management::domain::{
    DccManagementUowExt, DecoderSlot, DecoderStock, DecoderStockRepository,
    DigitalRollingStockRepository, MockDecoderStockRepository, MockDigitalRollingStockRepository,
};

/// Test helper unit-of-work that returns mock repositories.
pub struct FakeUow {
    pub repo: Option<MockDigitalRollingStockRepository>,
    pub stock: Option<MockDecoderStockRepository>,
}

impl FakeUow {
    pub fn new(repo: MockDigitalRollingStockRepository) -> Self {
        Self {
            repo: Some(repo),
            stock: None,
        }
    }

    pub fn with_stock(mut self, stock: MockDecoderStockRepository) -> Self {
        self.stock = Some(stock);
        self
    }
}

impl DccManagementUowExt for FakeUow {
    fn digital_rolling_stocks_repository(&mut self) -> Box<dyn DigitalRollingStockRepository + '_> {
        Box::new(self.repo.take().expect("repo already taken"))
    }

    fn decoder_stock_repository(&mut self) -> Box<dyn DecoderStockRepository + '_> {
        Box::new(self.stock.take().expect("stock already taken"))
    }
}

/// A stock with this many units of any decoder, and only vehicles without one.
pub fn stock_of(units: i64) -> MockDecoderStockRepository {
    let mut mock = MockDecoderStockRepository::new();
    mock.expect_find_slot().returning(|_| {
        Ok(Some(DecoderSlot {
            control: None,
            dcc_interface: None,
            decoder_id: None,
            from_stock: false,
        }))
    });
    mock.expect_find_stock().returning(move |id| {
        Ok(Some(DecoderStock {
            decoder_id: id.clone(),
            decoder_interface: DccInterface::Plux22,
            purchased: units,
            used: 0,
        }))
    });
    mock
}
