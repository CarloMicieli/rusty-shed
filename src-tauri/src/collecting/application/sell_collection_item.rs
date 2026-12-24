use crate::collecting::domain::{CollectionItemId, CollectionUowExt};
use crate::core::domain::{MonetaryAmount, domain_error::DomainError};
use chrono::NaiveDate;

/// Use case to mark a collection item as sold.
pub struct SellCollectionItem;

impl SellCollectionItem {
    /// Execute the sell collection item use case.
    ///
    /// The sale is refused when it is dated before the purchase.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        input: SellCollectionItemInput,
    ) -> Result<(), DomainError>
    where
        U: CollectionUowExt + Send,
    {
        let mut repo = unit_of_work.collections_repository();
        let dates = repo.find_purchase_dates(&input.collection_item_id).await?;
        if let Some(dates) = dates {
            dates.check_sale_date(input.sale_date)?;
        }
        repo.sell_item(
            &input.collection_item_id,
            input.sale_date,
            input.sale_price,
            input.buyer_id,
        )
        .await
    }
}

/// Input payload for selling a collection item.
#[derive(Debug, Clone)]
pub struct SellCollectionItemInput {
    /// Collection item identifier.
    pub collection_item_id: CollectionItemId,
    /// Sale date.
    pub sale_date: NaiveDate,
    /// Sale price in minor units with currency.
    pub sale_price: MonetaryAmount,
    /// Optional buyer identifier.
    pub buyer_id: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::domain::railway_model::MockRailwayModelRepository;
    use crate::collecting::application::testing::FakeUow;
    use crate::collecting::domain::{CollectionItemId, MockCollectionRepository, PurchaseDates};
    use crate::core::domain::identifiers::Identifier;
    use crate::core::domain::{Currency, MonetaryAmount, domain_error::DomainError};

    fn make_input() -> SellCollectionItemInput {
        SellCollectionItemInput {
            collection_item_id: CollectionItemId::new_from_parts(&["item-1"]),
            sale_date: chrono::NaiveDate::from_ymd_opt(2025, 6, 1).unwrap(),
            sale_price: MonetaryAmount::new(5000, Currency::EUR),
            buyer_id: None,
        }
    }

    #[tokio::test]
    async fn it_should_sell_an_item() {
        let mut collection_repo = MockCollectionRepository::new();
        collection_repo
            .expect_find_purchase_dates()
            .returning(|_| Ok(None));
        collection_repo
            .expect_sell_item()
            .times(1)
            .returning(|_, _, _, _| Ok(()));

        let railway_repo = MockRailwayModelRepository::new();
        let mut uow = FakeUow::new(collection_repo, railway_repo);
        let result = SellCollectionItem::execute(&mut uow, make_input()).await;

        assert!(result.is_ok(), "{result:?}");
    }

    #[tokio::test]
    async fn it_should_propagate_a_repository_error() {
        let mut collection_repo = MockCollectionRepository::new();
        collection_repo
            .expect_find_purchase_dates()
            .returning(|_| Ok(None));
        collection_repo
            .expect_sell_item()
            .times(1)
            .returning(|_, _, _, _| Err(DomainError::infrastructure("write failed")));

        let railway_repo = MockRailwayModelRepository::new();
        let mut uow = FakeUow::new(collection_repo, railway_repo);
        let result = SellCollectionItem::execute(&mut uow, make_input()).await;

        assert!(matches!(result, Err(DomainError::Infrastructure { .. })));
    }

    #[tokio::test]
    async fn it_should_not_sell_an_item_before_it_was_bought() {
        let mut collection_repo = MockCollectionRepository::new();
        collection_repo.expect_find_purchase_dates().returning(|_| {
            Ok(Some(PurchaseDates {
                purchase_date: chrono::NaiveDate::from_ymd_opt(2025, 6, 2).unwrap(),
                sale_date: None,
            }))
        });
        collection_repo.expect_sell_item().never();

        let mut uow = FakeUow::new(collection_repo, MockRailwayModelRepository::new());
        let result = SellCollectionItem::execute(&mut uow, make_input()).await;

        assert!(
            matches!(result, Err(DomainError::ValidationError { .. })),
            "{result:?}"
        );
    }
}
