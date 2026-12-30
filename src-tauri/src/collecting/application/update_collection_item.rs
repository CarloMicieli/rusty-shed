use crate::collecting::domain::{
    CollectionItemUpdate, CollectionUowExt, PreOrderInfo, UpdateCollectionItemInput,
};
use crate::core::domain::domain_error::DomainError;

/// Use case to update mutable fields on a collection item.
pub struct UpdateCollectionItem;

impl UpdateCollectionItem {
    /// Execute a single-field update for an existing collection item.
    ///
    /// The purchase date of a sold item can't be after its sale, and the deposit of a pre-order
    /// can't be higher than its total price.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        input: UpdateCollectionItemInput,
    ) -> Result<(), DomainError>
    where
        U: CollectionUowExt + Send,
    {
        let mut repo = unit_of_work.collections_repository();
        match &input.update {
            CollectionItemUpdate::PurchaseDate(Some(purchase_date)) => {
                let dates = repo.find_purchase_dates(&input.collection_item_id).await?;
                if let Some(dates) = dates {
                    dates.check_purchase_date(*purchase_date)?;
                }
            }
            CollectionItemUpdate::Sale(Some(sale)) => {
                let dates = repo.find_purchase_dates(&input.collection_item_id).await?;
                if let Some(dates) = dates {
                    dates.check_sale_date(sale.sale_date)?;
                }
            }
            CollectionItemUpdate::Preorder {
                deposit,
                total_price,
                ..
            } => PreOrderInfo::validate_deposit(deposit, total_price)?,
            _ => {}
        }
        repo.update_item(&input).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::domain::railway_model::MockRailwayModelRepository;
    use crate::collecting::application::testing::FakeUow;
    use crate::collecting::domain::{
        CollectionItemId, CollectionItemUpdate, MockCollectionRepository,
    };
    use crate::core::domain::domain_error::DomainError;
    use crate::core::domain::identifiers::Identifier;

    fn make_input() -> UpdateCollectionItemInput {
        UpdateCollectionItemInput {
            collection_item_id: CollectionItemId::new_from_parts(&["item-1"]),
            update: CollectionItemUpdate::Notes(Some("updated notes".into())),
        }
    }

    #[tokio::test]
    async fn it_should_update_an_item() {
        let mut collection_repo = MockCollectionRepository::new();
        collection_repo
            .expect_update_item()
            .times(1)
            .returning(|_| Ok(()));

        let railway_repo = MockRailwayModelRepository::new();
        let mut uow = FakeUow::new(collection_repo, railway_repo);
        let result = UpdateCollectionItem::execute(&mut uow, make_input()).await;

        assert!(result.is_ok(), "{result:?}");
    }

    #[tokio::test]
    async fn it_should_propagate_a_repository_error() {
        let mut collection_repo = MockCollectionRepository::new();
        collection_repo
            .expect_update_item()
            .times(1)
            .returning(|_| Err(DomainError::infrastructure("write failed")));

        let railway_repo = MockRailwayModelRepository::new();
        let mut uow = FakeUow::new(collection_repo, railway_repo);
        let result = UpdateCollectionItem::execute(&mut uow, make_input()).await;

        assert!(matches!(result, Err(DomainError::Infrastructure { .. })));
    }
}
