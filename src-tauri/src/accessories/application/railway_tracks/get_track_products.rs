use crate::accessories::domain::railway_tracks::TrackProductUowExt;
use crate::accessories::domain::railway_tracks::views::TrackProductView;
use crate::core::domain::Language;
use crate::core::domain::domain_error::DomainError;

/// Query to fetch all track products.
pub struct GetTrackProductsQuery;

impl GetTrackProductsQuery {
    /// Execute the query to get all track products.
    ///
    /// # Arguments
    /// - `unit_of_work`: Transactional unit providing repository access.
    ///
    /// # Returns
    /// * `Vec<TrackProductView>` - List of all track products.
    /// * `DomainError` - On database error.
    ///
    /// # Type Parameters
    /// - `U`: Unit of work type implementing `TrackProductUowExt`.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        lang: Language,
    ) -> Result<Vec<TrackProductView>, DomainError>
    where
        U: TrackProductUowExt,
    {
        unit_of_work
            .track_products_repo()
            .find_all_views(lang)
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::accessories::domain::railway_tracks::views::TrackProductView;
    use crate::accessories::domain::railway_tracks::{
        MockTrackProductRepository, TrackCode, TrackId, TrackType,
    };
    use crate::app_uow::testing::{MockAppUow, OneShotFactory};
    use crate::app_uow::{AppUnitOfWork, AppUowFactory};
    use crate::catalog::domain::manufacturer::ManufacturerId;
    use crate::core::domain::Language;
    use crate::core::domain::identifiers::Identifier;
    use pretty_assertions::assert_eq;

    fn make_product_view(id: TrackId) -> TrackProductView {
        TrackProductView {
            track_id: id,
            manufacturer_id: ManufacturerId::new_from_parts(&["acme"]),
            manufacturer_name: "ACME".to_string(),
            product_code: "R1".to_string(),
            description: "Straight track".to_string(),
            details: None,
            details_language: None,
            track_type: TrackType::Straight,
            track_code: TrackCode::Code100,
            with_roadbed: false,
            length: None,
            radius: None,
            scale: None,
            power_method: None,
        }
    }

    #[tokio::test]
    async fn it_should_return_all_track_products() {
        let track_id = TrackId::try_from("trn:track:acme:r1").unwrap();
        let view = make_product_view(track_id);
        let view_clone = view.clone();

        let mut repo = MockTrackProductRepository::new();
        repo.expect_find_all_views()
            .times(1)
            .returning(move |_| Ok(vec![view_clone.clone()]));

        let uow = MockAppUow::new().with_track_product(repo);
        let factory = OneShotFactory::new(uow);
        let mut uow_box: Box<dyn AppUnitOfWork> = factory.create_uow().await.unwrap();

        let result = GetTrackProductsQuery::execute(&mut uow_box, Language::English).await;

        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 1);
    }

    #[tokio::test]
    async fn it_should_return_an_empty_list_when_there_are_no_products() {
        let mut repo = MockTrackProductRepository::new();
        repo.expect_find_all_views()
            .times(1)
            .returning(|_| Ok(vec![]));

        let uow = MockAppUow::new().with_track_product(repo);
        let factory = OneShotFactory::new(uow);
        let mut uow_box: Box<dyn AppUnitOfWork> = factory.create_uow().await.unwrap();

        let result = GetTrackProductsQuery::execute(&mut uow_box, Language::English).await;

        assert!(result.is_ok());
        assert!(result.unwrap().is_empty());
    }
}
