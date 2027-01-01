use crate::core::domain::Language;
use crate::core::domain::domain_error::DomainError;
use crate::dcc_management::application::DigitalRollingStockView;
use crate::dcc_management::domain::DccManagementUowExt;

/// Use case to fetch all digital rolling stocks as views.
pub struct GetDigitalRollingStocksUseCase;

impl GetDigitalRollingStocksUseCase {
    /// Execute the use case to fetch all digital rolling stocks as view objects.
    ///
    /// # Parameters
    /// - `unit_of_work`: Unit of work providing repository access required by the query.
    ///
    /// # Returns
    /// - `Ok(Vec<DigitalRollingStockView>)` containing the views on success.
    /// - `Err(DomainError)` when the repository query fails.
    ///
    /// # Type Parameters
    /// - `U`: Unit-of-work type that implements `DccManagementUowExt` and `Send`.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        lang: Language,
    ) -> Result<Vec<DigitalRollingStockView>, DomainError>
    where
        U: DccManagementUowExt + Send,
    {
        let mut repo = unit_of_work.digital_rolling_stocks_repository();
        repo.find_all_digital_rolling_stocks(lang).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::domain::railway_model::{DccInterface, PowerMethod, RailwayModelId};
    use crate::catalog::domain::scale::Scale;
    use crate::collecting::domain::{CollectionItemId, OwnedRollingStockId};
    use crate::dcc_management::application::DigitalRollingStockView;
    use crate::dcc_management::domain::DigitalRollingStockId;
    use crate::dcc_management::domain::MockDigitalRollingStockRepository;
    use crate::dcc_management::domain::{DccAddress, DecoderId};
    use crate::prototypes::domain::classification::RollingStockCategory;
    use pretty_assertions::assert_eq;
    use uuid::Uuid;

    use crate::dcc_management::application::testing::FakeUow;

    #[tokio::test]
    async fn it_should_return_all_digital_rolling_stocks_views() {
        let mut mock = MockDigitalRollingStockRepository::new();

        let view = DigitalRollingStockView {
            id: DigitalRollingStockId::from_uuid(Uuid::new_v4()),
            owned_rolling_stock_id: OwnedRollingStockId::from(Uuid::new_v4()),
            dcc_address: Some(DccAddress::new(1).unwrap()),
            decoder: Some(crate::dcc_management::application::DecoderView {
                id: DecoderId::try_from("trn:decoder:acme:d-100").unwrap(),
                manufacturer: "ACME".to_string(),
                product_code: "d-100".to_string(),
                decoder_type: crate::dcc_management::domain::DecoderType::Plain,
                protocol: crate::dcc_management::domain::DigitalProtocol::Dcc,
                decoder_interface: DccInterface::Nem651,
            }),
            decoder_from_stock: false,
            category: RollingStockCategory::Locomotive,
            railway_company_name: Some("Test Railway".to_string()),
            scale: Some(Scale::H0),
            epoch: None,
            power_method: Some(PowerMethod::AC),
            road_number: Some("E.428.001".to_string()),
            series_code: Some("E.428".to_string()),
            description: Some("Test locomotive".to_string()),
            collection_item_id: CollectionItemId::from(Uuid::new_v4()),
            railway_model_id: RailwayModelId::try_from("trn:railway-model:acme:1").unwrap(),
        };

        mock.expect_find_all_digital_rolling_stocks()
            .times(1)
            .returning(move |_| Ok(vec![view.clone()]));

        let mut uow = FakeUow::new(mock);

        let result = GetDigitalRollingStocksUseCase::execute(&mut uow, Language::English)
            .await
            .expect("query should succeed");

        assert_eq!(result.len(), 1);
    }
}
