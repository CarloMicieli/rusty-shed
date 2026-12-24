use crate::core::domain::Language;
use crate::core::domain::domain_error::DomainError;
use crate::trains::domain::{FormationElementView, TrainsUowExt};

pub struct SetTractionOverrideUseCase;

impl SetTractionOverrideUseCase {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U: TrainsUowExt + Send>(
        uow: &mut U,
        element_id: String,
        traction_override: i32,
        lang: Language,
    ) -> Result<FormationElementView, DomainError> {
        uow.trains_repo()
            .set_element_traction_override(&element_id, traction_override, lang)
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
    use crate::trains::domain::repository::MockTrainsRepository;
    use crate::trains::domain::views::FormationElementView;
    use pretty_assertions::assert_eq;

    fn make_element_view(id: &str, traction_override: i32) -> FormationElementView {
        FormationElementView {
            id: id.into(),
            position_order: 0,
            prototype: PrototypeView::new(
                Prototype::for_test("e444", RollingStockCategory::Locomotive, "E.444"),
                "FS".into(),
                0,
                Language::English,
            ),
            owned_rolling_stock_id: None,
            snapshot_series_code: None,
            snapshot_company_name: None,
            assigned_vehicle: None,
            stock_not_found: false,
            traction_override,
            is_traction_slot: traction_override >= 0,
        }
    }

    #[tokio::test]
    async fn it_should_set_the_override_and_return_the_view() {
        let mut repo = MockTrainsRepository::new();
        repo.expect_set_element_traction_override()
            .times(1)
            .returning(|_, value, _| Ok(make_element_view("el-1", value)));

        let mut uow = MockAppUow::new().with_trains_repo(repo);
        let result =
            SetTractionOverrideUseCase::execute(&mut uow, "el-1".into(), -1, Language::English)
                .await;

        assert!(result.is_ok(), "{result:?}");
        assert_eq!(result.unwrap().traction_override, -1);
    }

    #[tokio::test]
    async fn it_should_propagate_a_repository_error() {
        let mut repo = MockTrainsRepository::new();
        repo.expect_set_element_traction_override()
            .times(1)
            .returning(|_, _, _| Err(DomainError::infrastructure("write failed")));

        let mut uow = MockAppUow::new().with_trains_repo(repo);
        let result =
            SetTractionOverrideUseCase::execute(&mut uow, "el-1".into(), 1, Language::English)
                .await;

        assert!(matches!(result, Err(DomainError::Infrastructure { .. })));
    }
}
