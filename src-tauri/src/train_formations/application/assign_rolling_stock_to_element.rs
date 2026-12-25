use crate::core::domain::Language;
use crate::core::domain::domain_error::DomainError;
use crate::train_formations::domain::{FormationElementView, TrainFormationsUowExt};

pub struct AssignRollingStockToElementUseCase;

impl AssignRollingStockToElementUseCase {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U: TrainFormationsUowExt + Send>(
        uow: &mut U,
        element_id: String,
        owned_rolling_stock_id: Option<String>,
        lang: Language,
    ) -> Result<FormationElementView, DomainError> {
        uow.train_formations_repo()
            .assign_rolling_stock_to_element(&element_id, owned_rolling_stock_id, lang)
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app_uow::testing::MockAppUow;
    use crate::core::domain::domain_error::DomainError;
    use crate::prototypes::domain::classification::RollingStockCategory;
    use crate::prototypes::domain::prototype::{Prototype, PrototypeView};
    use crate::train_formations::domain::repository::MockTrainFormationsRepository;
    use crate::train_formations::domain::views::FormationElementView;
    use pretty_assertions::assert_eq;

    fn make_element_view(id: &str, owned_rolling_stock_id: Option<String>) -> FormationElementView {
        FormationElementView {
            id: id.into(),
            position_order: 0,
            prototype: PrototypeView::new(
                Prototype::for_test("e444", RollingStockCategory::Locomotive, "E.444"),
                "FS".into(),
                0,
                Language::English,
            ),
            owned_rolling_stock_id,
            snapshot_series_code: None,
            snapshot_company_name: None,
            assigned_vehicle: None,
            stock_not_found: false,
            traction_override: 0,
            is_traction_slot: true,
        }
    }

    #[tokio::test]
    async fn it_should_assign_the_stock_and_return_the_view() {
        let mut repo = MockTrainFormationsRepository::new();
        repo.expect_assign_rolling_stock_to_element()
            .times(1)
            .returning(|_, _, _| Ok(make_element_view("el-1", Some("ors-1".into()))));

        let mut uow = MockAppUow::new().with_train_formations_repo(repo);
        let result = AssignRollingStockToElementUseCase::execute(
            &mut uow,
            "el-1".into(),
            Some("ors-1".into()),
            Language::English,
        )
        .await;

        assert!(result.is_ok(), "{result:?}");
        assert_eq!(
            result.unwrap().owned_rolling_stock_id.as_deref(),
            Some("ors-1")
        );
    }

    #[tokio::test]
    async fn it_should_propagate_a_repository_error() {
        let mut repo = MockTrainFormationsRepository::new();
        repo.expect_assign_rolling_stock_to_element()
            .times(1)
            .returning(|_, _, _| Err(DomainError::infrastructure("db down")));

        let mut uow = MockAppUow::new().with_train_formations_repo(repo);
        let result = AssignRollingStockToElementUseCase::execute(
            &mut uow,
            "el-1".into(),
            None,
            Language::English,
        )
        .await;

        assert!(matches!(result, Err(DomainError::Infrastructure { .. })));
    }
}
