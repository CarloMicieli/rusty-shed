use crate::core::domain::Language;
use crate::core::domain::domain_error::DomainError;
use crate::wishlists::application::queries::WishlistView;
use crate::wishlists::domain::repository::WishlistUowExt;
use crate::wishlists::domain::wishlist_id::WishlistId;

/// Query to fetch a wishlist by its identifier.
pub struct GetWishlistByIdQuery;

impl GetWishlistByIdQuery {
    /// Execute the get wishlist by id query.
    ///
    /// # Arguments
    /// - `unit_of_work`: transactional unit providing repository access.
    /// - `id`: identifier of the wishlist to retrieve.
    /// - `lang`: the language of the descriptions of the models.
    ///
    /// # Returns
    /// * `Ok(Some(WishlistView))` if the wishlist is found.
    /// * `Ok(None)` if not found.
    /// * `DomainError` on failure.
    ///
    /// # Type Parameters
    /// - `U`: Unit of work type implementing `WishlistUowExt` and `Send`.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        id: &WishlistId,
        lang: Language,
    ) -> Result<Option<WishlistView>, DomainError>
    where
        U: WishlistUowExt + Send,
    {
        let mut repository = unit_of_work.wishlist_repository();
        let Some(wishlist) = repository.find_by_id(id).await? else {
            return Ok(None);
        };
        let models = repository.find_railway_models(id, lang).await?;

        WishlistView::with_items(wishlist, models).map(Some)
    }
}

#[cfg(test)]
mod tests {
    use super::GetWishlistByIdQuery;
    use crate::core::domain::Language;
    use crate::core::domain::metadata::Metadata;
    use crate::wishlists::application::testing::FakeUow;
    use crate::wishlists::domain::MockWishlistRepository;
    use crate::wishlists::domain::wishlist::Wishlist;
    use crate::wishlists::domain::wishlist_id::WishlistId;
    use mockall::predicate::eq;
    use pretty_assertions::assert_eq;

    #[tokio::test]
    async fn it_should_return_no_wishlist() {
        let mut mock = MockWishlistRepository::new();
        let id = WishlistId::default();
        let id_clone = id.clone();
        mock.expect_find_by_id()
            .times(1)
            .returning(move |_| Ok(None));

        let mut uow = FakeUow::new(mock);
        let res = GetWishlistByIdQuery::execute(&mut uow, &id_clone, Language::English)
            .await
            .unwrap();

        assert!(res.is_none());
    }

    #[tokio::test]
    async fn it_should_return_the_wishlist() {
        let id = WishlistId::default();
        let id_for_mock = id.clone();

        let mut mock = MockWishlistRepository::new();
        mock.expect_find_by_id().times(1).returning(move |_| {
            Ok(Some(Wishlist {
                id: id_for_mock.clone(),
                name: "My Wishlist".to_string(),
                notes: None,
                is_default: false,
                items: vec![],
                pending_events: vec![],
                metadata: Metadata::default(),
            }))
        });

        mock.expect_find_railway_models()
            .with(eq(id.clone()), eq(Language::Italian))
            .times(1)
            .returning(|_, _| Ok(vec![]));

        let mut uow = FakeUow::new(mock);
        let res = GetWishlistByIdQuery::execute(&mut uow, &id, Language::Italian)
            .await
            .unwrap();

        assert!(res.is_some());
        let view = res.unwrap();
        assert_eq!(view.id, id);
        assert_eq!(view.name, "My Wishlist");
    }
}
