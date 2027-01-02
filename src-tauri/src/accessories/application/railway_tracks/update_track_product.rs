use super::create_track_product::duplicate_code;
use crate::accessories::application::railway_tracks::UpdateTrackProductInput;
use crate::accessories::domain::railway_tracks::{TrackProduct, TrackProductUowExt};
use crate::core::domain::domain_error::DomainError;

/// Use case for changing a track product of the catalog.
pub struct UpdateTrackProductUseCase;

impl UpdateTrackProductUseCase {
    /// Changes the product and, when there are new ones, its texts in one language.
    ///
    /// The product keeps its `TrackId`, as inventories and purchases refer to it. A new code is
    /// refused when the manufacturer already uses it. The present one is not checked: merging
    /// manufacturers can leave two products with the same code, which must stay editable.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute(
        uow: &mut impl TrackProductUowExt,
        input: UpdateTrackProductInput,
    ) -> Result<(), DomainError> {
        TrackProduct::check_measures(input.length, input.radius)?;

        let mut repo = uow.track_products_repo();
        let current = repo
            .find_by_id(&input.track_id)
            .await?
            .ok_or_else(|| DomainError::not_found("Track product", input.track_id.to_string()))?;

        let has_new_code = current.manufacturer_id != input.manufacturer_id
            || current.product_code != input.product_code;
        if has_new_code
            && repo
                .find_by_product_code(&input.manufacturer_id, &input.product_code)
                .await?
                .is_some()
        {
            return Err(duplicate_code(&input.product_code));
        }

        let product = TrackProduct {
            track_id: current.track_id,
            product_code: input.product_code,
            manufacturer_id: input.manufacturer_id,
            with_roadbed: input.with_roadbed,
            length: input.length,
            radius: input.radius,
            track_type: input.track_type,
            track_code: input.track_code,
            scale: input.scale,
            power_method: input.power_method,
            metadata: current.metadata,
        };
        repo.update_track(&product).await?;
        if let Some(description) = input.description {
            repo.update_description(&product.track_id, input.lang, &description)
                .await?;
        }
        if let Some(details) = input.details {
            let details = Some(details.trim().to_string()).filter(|text| !text.is_empty());
            repo.update_details(&product.track_id, input.lang, details)
                .await?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::accessories::domain::railway_tracks::{
        MockTrackProductRepository, TrackCode, TrackId, TrackType,
    };
    use crate::app_uow::testing::MockAppUow;
    use crate::catalog::domain::manufacturer::ManufacturerId;
    use crate::core::domain::Language;
    use crate::core::domain::identifiers::Identifier;
    use crate::core::domain::length::Length;
    use crate::core::domain::metadata::Metadata;
    use rust_decimal_macros::dec;

    const ID: &str = "trn:track:acme:r1";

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

    fn input(product_code: &str) -> UpdateTrackProductInput {
        UpdateTrackProductInput {
            track_id: TrackId(ID.to_string()),
            lang: Language::English,
            manufacturer_id: ManufacturerId::new_from_parts(&["acme"]),
            product_code: product_code.to_string(),
            description: None,
            details: None,
            track_type: TrackType::Straight,
            track_code: TrackCode::Code100,
            with_roadbed: false,
            length: Some(Length::Millimeters(dec!(111.06))),
            radius: None,
            scale: None,
            power_method: None,
        }
    }

    fn repo_with_product() -> MockTrackProductRepository {
        let mut repo = MockTrackProductRepository::new();
        repo.expect_find_by_id()
            .returning(|_| Ok(Some(product(ID, "R1"))));
        repo
    }

    async fn execute(
        repo: MockTrackProductRepository,
        input: UpdateTrackProductInput,
    ) -> Result<(), DomainError> {
        let mut uow = MockAppUow::new().with_track_product(repo);
        UpdateTrackProductUseCase::execute(&mut uow, input).await
    }

    #[tokio::test]
    async fn it_should_keep_the_id_of_a_product_with_a_new_code() {
        let mut repo = repo_with_product();
        repo.expect_find_by_product_code()
            .times(1)
            .returning(|_, _| Ok(None));
        repo.expect_update_track()
            .withf(|track| {
                track.track_id.as_ref() == ID
                    && track.product_code == "R2"
                    && track.length == Some(Length::Millimeters(dec!(111.06)))
            })
            .times(1)
            .returning(|_| Ok(()));
        repo.expect_update_description()
            .withf(|id, lang, text| {
                id.as_ref() == ID && *lang == Language::English && text == "Curve"
            })
            .times(1)
            .returning(|_, _, _| Ok(()));
        let input = UpdateTrackProductInput {
            description: Some("Curve".to_string()),
            ..input("R2")
        };

        execute(repo, input).await.expect("an update");
    }

    /// Without a description nothing is expected of the texts, and the mock refuses a call.
    #[tokio::test]
    async fn it_should_accept_the_present_code_even_when_shared() {
        let mut repo = repo_with_product();
        repo.expect_find_by_product_code()
            .returning(|_, _| Ok(Some(product("trn:track:other:r1", "R1"))));
        repo.expect_update_track().times(1).returning(|_| Ok(()));

        execute(repo, input("R1")).await.expect("an update");
    }

    #[tokio::test]
    async fn it_should_refuse_a_code_in_use() {
        let mut repo = repo_with_product();
        repo.expect_find_by_product_code()
            .returning(|_, _| Ok(Some(product("trn:track:acme:r2", "R2"))));

        let result = execute(repo, input("R2")).await;

        assert!(matches!(result, Err(DomainError::Conflict { .. })));
    }

    #[tokio::test]
    async fn it_should_not_find_an_unknown_product() {
        let mut repo = MockTrackProductRepository::new();
        repo.expect_find_by_id().returning(|_| Ok(None));

        let result = execute(repo, input("R1")).await;

        assert!(matches!(result, Err(DomainError::NotFound { .. })));
    }

    #[tokio::test]
    async fn it_should_refuse_a_measure_of_zero() {
        let input = UpdateTrackProductInput {
            radius: Some(Length::Millimeters(dec!(0))),
            ..input("R1")
        };

        let result = execute(MockTrackProductRepository::new(), input).await;

        assert!(matches!(result, Err(DomainError::ValidationError { .. })));
    }
}
