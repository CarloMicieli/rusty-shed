use crate::accessories::application::railway_tracks::CreateTrackProductInput;
use crate::accessories::domain::railway_tracks::{TrackId, TrackProduct, TrackProductUowExt};
use crate::core::domain::domain_error::{DomainError, RefusalReason};
use crate::core::domain::metadata::Metadata;

/// Use case for creating a new track product in the catalog.
pub struct CreateTrackProductUseCase;

impl CreateTrackProductUseCase {
    /// Executes the use case to create a new track product.
    ///
    /// # Arguments
    /// - `uow`: The unit of work providing access to the track product repository.
    /// - `input`: The input data required to create the track product.
    ///
    /// # Returns
    /// The `TrackId` of the newly created track product, built from the manufacturer and the
    /// product code, or a domain error on failure: a conflict when the manufacturer already has
    /// a product with this code.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute(
        uow: &mut impl TrackProductUowExt,
        input: CreateTrackProductInput,
    ) -> Result<TrackId, DomainError> {
        TrackProduct::check_measures(input.length, input.radius)?;

        let mut repo = uow.track_products_repo();

        if repo
            .find_by_product_code(&input.manufacturer_id, &input.product_code)
            .await?
            .is_some()
        {
            return Err(duplicate_code(&input.product_code));
        }

        let mut attempt = 0;
        let track_id = loop {
            let id = TrackProduct::id_for(&input.manufacturer_id, &input.product_code, attempt);
            if repo.find_by_id(&id).await?.is_none() {
                break id;
            }
            attempt += 1;
        };

        let track_product = TrackProduct {
            track_id: track_id.clone(),
            product_code: input.product_code,
            manufacturer_id: input.manufacturer_id,
            with_roadbed: input.with_roadbed,
            length: input.length,
            radius: input.radius,
            track_type: input.track_type,
            track_code: input.track_code,
            scale: input.scale,
            power_method: input.power_method,
            metadata: Metadata::default(),
        };

        repo.insert_track(&track_product).await?;
        repo.upsert_translation(&track_id, input.lang, input.description, input.details)
            .await?;

        Ok(track_id)
    }
}

/// The refusal of a product code that the manufacturer already uses.
pub(super) fn duplicate_code(product_code: &str) -> DomainError {
    DomainError::conflict(
        RefusalReason::DuplicateCode,
        format!("Product code '{product_code}' already exists for this manufacturer"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::accessories::domain::railway_tracks::{
        MockTrackProductRepository, TrackCode, TrackType,
    };
    use crate::app_uow::testing::{MockAppUow, OneShotFactory};
    use crate::app_uow::{AppUnitOfWork, AppUowFactory};
    use crate::catalog::domain::manufacturer::ManufacturerId;
    use crate::core::domain::identifiers::Identifier;
    use pretty_assertions::assert_eq;

    fn input() -> CreateTrackProductInput {
        CreateTrackProductInput {
            manufacturer_id: ManufacturerId::new_from_parts(&["acme"]),
            lang: crate::core::domain::Language::English,
            product_code: "R1".to_string(),
            description: Some("Standard straight track".to_string()),
            details: None,
            track_type: TrackType::Straight,
            track_code: TrackCode::Code100,
            with_roadbed: false,
            length: None,
            radius: None,
            scale: None,
            power_method: None,
        }
    }

    fn product(track_id: &str, product_code: &str) -> TrackProduct {
        TrackProduct {
            track_id: TrackId(track_id.to_string()),
            product_code: product_code.to_string(),
            manufacturer_id: ManufacturerId::new_from_parts(&["acme"]),
            with_roadbed: false,
            length: None,
            radius: None,
            scale: None,
            power_method: None,
            track_type: TrackType::Straight,
            track_code: TrackCode::Code100,
            metadata: Metadata::default(),
        }
    }

    async fn execute(repo: MockTrackProductRepository) -> Result<TrackId, DomainError> {
        let uow = MockAppUow::new().with_track_product(repo);
        let factory = OneShotFactory::new(uow);
        let mut uow_box: Box<dyn AppUnitOfWork> = factory.create_uow().await.unwrap();
        CreateTrackProductUseCase::execute(&mut uow_box, input()).await
    }

    #[tokio::test]
    async fn it_should_create_a_track_product_and_return_its_id() {
        let mut repo = MockTrackProductRepository::new();
        repo.expect_find_by_product_code()
            .returning(|_, _| Ok(None));
        repo.expect_find_by_id().returning(|_| Ok(None));
        repo.expect_insert_track()
            .withf(|track| track.track_id.as_ref() == "trn:track:acme:r1")
            .times(1)
            .returning(|_| Ok(()));
        repo.expect_upsert_translation()
            .withf(|id, _, _, _| id.as_ref() == "trn:track:acme:r1")
            .times(1)
            .returning(|_, _, _, _| Ok(()));

        let id = execute(repo).await.unwrap();

        assert_eq!(id.as_ref(), "trn:track:acme:r1");
    }

    #[tokio::test]
    async fn it_should_add_a_number_when_the_id_is_in_use() {
        let mut repo = MockTrackProductRepository::new();
        repo.expect_find_by_product_code()
            .returning(|_, _| Ok(None));
        repo.expect_find_by_id().returning(|id| {
            Ok((id.as_ref() == "trn:track:acme:r1").then(|| product("trn:track:acme:r1", "R.1")))
        });
        repo.expect_insert_track().times(1).returning(|_| Ok(()));
        repo.expect_upsert_translation()
            .times(1)
            .returning(|_, _, _, _| Ok(()));

        let id = execute(repo).await.unwrap();

        assert_eq!(id.as_ref(), "trn:track:acme:r1-2");
    }

    #[tokio::test]
    async fn it_should_reject_a_product_code_already_in_use() {
        let mut repo = MockTrackProductRepository::new();
        repo.expect_find_by_product_code()
            .returning(|_, _| Ok(Some(product("trn:track:acme:r1", "R1"))));
        repo.expect_insert_track().never();

        let result = execute(repo).await;

        assert!(matches!(result, Err(DomainError::Conflict { .. })));
    }
}
