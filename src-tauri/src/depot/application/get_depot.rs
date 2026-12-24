use crate::core::domain::Language;
use crate::core::domain::domain_error::DomainError;
use crate::depot::application::{DepotUowExt, DepotView};

/// Query to retrieve the depot: the vehicles the user has at home.
pub struct GetDepot;

impl GetDepot {
    /// Execute the query to retrieve the depot view.
    ///
    /// # Arguments
    /// * `session` - The session the query runs in.
    /// * `lang` - The language of descriptions, liveries and series.
    ///
    /// # Errors
    /// Returns the `DomainError` of the reader when the query fails.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(session: &mut U, lang: Language) -> Result<DepotView, DomainError>
    where
        U: DepotUowExt + Send,
    {
        let rolling_stocks = session.depot_reader().find_rolling_stocks(lang).await?;

        Ok(DepotView { rolling_stocks })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::depot::application::{DepotReader, MockDepotReader};
    use mockall::predicate::eq;
    use pretty_assertions::assert_eq;

    struct FakeDepotUow(Option<MockDepotReader>);

    impl DepotUowExt for FakeDepotUow {
        fn depot_reader(&mut self) -> Box<dyn DepotReader + '_> {
            Box::new(self.0.take().expect("depot reader already taken"))
        }
    }

    #[tokio::test]
    async fn it_should_return_depot_view() {
        let mut mock = MockDepotReader::new();
        mock.expect_find_rolling_stocks()
            .with(eq(Language::Italian))
            .times(1)
            .returning(|_| Ok(vec![]));

        let result = GetDepot::execute(&mut FakeDepotUow(Some(mock)), Language::Italian)
            .await
            .expect("Failed to retrieve depot view");

        assert_eq!(result.rolling_stocks.len(), 0);
    }

    #[tokio::test]
    async fn it_should_propagate_reader_error() {
        let mut mock = MockDepotReader::new();
        mock.expect_find_rolling_stocks()
            .times(1)
            .returning(|_| Err(DomainError::infrastructure("db unavailable".to_string())));

        let result = GetDepot::execute(&mut FakeDepotUow(Some(mock)), Language::English).await;

        assert!(matches!(result, Err(DomainError::Infrastructure { .. })));
    }
}
