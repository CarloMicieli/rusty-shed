use crate::core::domain::IdProvider;
use crate::core::domain::domain_error::DomainError;
use crate::core::domain::metadata::Metadata;
use crate::wishlists::application::inputs::CreateWishlistInput;
use crate::wishlists::domain::repository::WishlistUowExt;
use crate::wishlists::domain::wishlist::Wishlist;
use crate::wishlists::domain::wishlist_id::WishlistId;
use crate::wishlists::domain::wishlist_preview::WishlistPreview;

/// Use case responsible for creating a new wishlist aggregate.
///
/// This use case constructs a `Wishlist` from the provided command,
/// persists it via the repository exposed by the `unit_of_work`, and
/// returns a lightweight `WishlistPreview` representing the created
/// resource.
pub struct CreateWishlistUseCase;

impl CreateWishlistUseCase {
    /// Execute the wishlist creation use case.
    ///
    /// # Arguments
    /// - `unit_of_work`: transactional unit providing repository access.
    /// - `id_provider`: identifier provider for generating new `WishlistId`s.
    /// - `create_wishlist`: validated domain command describing the wishlist to create.
    ///
    /// # Returns
    /// * `WishlistPreview` on success.
    /// * `DomainError::Conflict` when another wishlist has the same name. The new one is already
    ///   written by then, so the caller must not commit the unit of work.
    /// * `DomainError` on failure.
    ///
    /// # Type Parameters
    /// - `U`: Unit of work type implementing `WishlistUowExt` and `Send`.
    /// - `P`: Identifier provider type for `WishlistItemId`.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U, P>(
        unit_of_work: &mut U,
        id_provider: P,
        create_wishlist: CreateWishlistInput,
    ) -> Result<WishlistPreview, DomainError>
    where
        U: WishlistUowExt + Send,
        P: IdProvider<WishlistId>,
    {
        let mut repo = unit_of_work.wishlist_repository();

        let wishlist = Wishlist {
            id: id_provider.next_id(),
            name: create_wishlist.name,
            notes: create_wishlist.notes,
            is_default: create_wishlist.is_default,
            metadata: Metadata::default(),
            items: Vec::new(),
            pending_events: Vec::new(),
        };

        repo.create_wishlist(&wishlist).await?;

        // Return the freshly created preview by listing previews and finding by id
        let previews = repo.find_wishlists().await?;
        WishlistPreview::ensure_unique_name(&previews, &wishlist.id, &wishlist.name)?;
        let maybe = previews
            .into_iter()
            .find(|p| p.id.to_string() == wishlist.id.to_string());

        match maybe {
            Some(p) => Ok(p),
            None => Err(DomainError::NotFound {
                id: crate::core::domain::ErrorId::generate(),
                resource: "WishlistPreview".to_string(),
                identifier: wishlist.id.to_string(),
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::domain::test_utils::MockIdProvider;
    use crate::wishlists::application::testing::FakeUow;
    use crate::wishlists::domain::MockWishlistRepository;
    use chrono::NaiveDate;
    use pretty_assertions::assert_eq;

    #[tokio::test]
    async fn it_should_create_wishlists() {
        let mut mock = MockWishlistRepository::new();

        let id = WishlistId::default();
        let test_id_provider = MockIdProvider::new(id.clone());

        mock.expect_create_wishlist().times(1).returning(|_| Ok(()));

        mock.expect_find_wishlists().times(1).returning(move || {
            let wishlist = WishlistPreview {
                id: id.clone(),
                name: "New Wishlist".to_string(),
                is_default: false,
                count: 0,
                open_count: 0,
                notes: None,
                total_value: std::collections::HashMap::new(),
                updated_at: NaiveDate::from_ymd_opt(2016, 7, 8)
                    .unwrap()
                    .and_hms_opt(9, 10, 11)
                    .unwrap(),
            };

            Ok(vec![wishlist.clone()])
        });

        let mut unit_of_work = FakeUow::new(mock);

        let cmd = CreateWishlistInput {
            name: "New Wishlist".to_string(),
            notes: Some("Some notes".to_string()),
            is_default: false,
        };

        let preview = CreateWishlistUseCase::execute(&mut unit_of_work, test_id_provider, cmd)
            .await
            .expect("Failed to create wishlist");

        assert_eq!(preview.name, "New Wishlist");
    }
}
