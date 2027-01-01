use crate::core::domain::Language;
use crate::core::domain::domain_error::DomainError;
use crate::dcc_management::application::InstallableRollingStockView;
use crate::dcc_management::domain::DccManagementUowExt;

/// Use case to fetch all rolling stocks that can have a decoder installed.
pub struct GetInstallableRollingStocksUseCase;

impl GetInstallableRollingStocksUseCase {
    /// Execute the use case to fetch installable rolling stocks.
    ///
    /// # Parameters
    /// - `unit_of_work`: Unit of work providing repository access required by the query.
    ///
    /// # Returns
    /// - `Ok(Vec<InstallableRollingStockView>)` containing installable rolling stocks on success.
    /// - `Err(DomainError)` when the repository query fails.
    ///
    /// # Type Parameters
    /// - `U`: Unit-of-work type that implements `DccManagementUowExt` and `Send`.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        lang: Language,
    ) -> Result<Vec<InstallableRollingStockView>, DomainError>
    where
        U: DccManagementUowExt + Send,
    {
        let mut repo = unit_of_work.digital_rolling_stocks_repository();
        repo.find_installable_rolling_stocks(lang).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::domain::railway_model::RailwayModelId;
    use crate::collecting::domain::{CollectionItemId, OwnedRollingStockId};
    use crate::dcc_management::application::InstallableRollingStockView;
    use crate::dcc_management::application::testing::FakeUow;
    use crate::dcc_management::domain::MockDigitalRollingStockRepository;
    use crate::prototypes::domain::classification::RollingStockCategory;
    use pretty_assertions::assert_eq;
    use uuid::Uuid;

    #[tokio::test]
    async fn it_should_return_installable_rolling_stocks() {
        let mut mock = MockDigitalRollingStockRepository::new();

        let view = InstallableRollingStockView {
            owned_rolling_stock_id: OwnedRollingStockId::from(Uuid::new_v4()),
            category: RollingStockCategory::Locomotive,
            railway_company_name: Some("Test Railway".to_string()),
            road_number: Some("1001".to_string()),
            series_code: Some("E.656".to_string()),
            scale: None,
            epoch: None,
            has_decoder: false,
            dcc_interface: None,
            control: None,
            description: None,
            collection_item_id: CollectionItemId::from(Uuid::new_v4()),
            railway_model_id: RailwayModelId::try_from("trn:railway-model:acme:1").unwrap(),
        };

        mock.expect_find_installable_rolling_stocks()
            .times(1)
            .returning(move |_| Ok(vec![view.clone()]));

        let mut uow = FakeUow::new(mock);

        let result = GetInstallableRollingStocksUseCase::execute(&mut uow, Language::English)
            .await
            .expect("query should succeed");

        assert_eq!(result.len(), 1);
        assert!(!result[0].has_decoder);
    }
}
