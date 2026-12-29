use crate::catalog::domain::manufacturer::{ManufacturerId, ManufacturerUowExt};
use crate::core::domain::domain_error::{DomainError, RefusalReason};

/// Use case that merges two manufacturers by relinking products and removing the source.
pub struct MergeManufacturers;

impl MergeManufacturers {
    /// Merges `source_id` into `target_id` and returns the number of relinked products.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        source_id: &ManufacturerId,
        target_id: &ManufacturerId,
    ) -> Result<i64, DomainError>
    where
        U: ManufacturerUowExt + Send,
    {
        if source_id == target_id {
            return Err(DomainError::business_rule(
                RefusalReason::Other,
                "Source and target must be different".to_string(),
            ));
        }

        let mut repository = unit_of_work.manufacturers_repo();

        let source =
            repository
                .find_by_id(source_id)
                .await?
                .ok_or_else(|| DomainError::NotFound {
                    id: crate::core::domain::ErrorId::generate(),
                    resource: "Manufacturer".to_string(),
                    identifier: source_id.to_string(),
                })?;

        let target =
            repository
                .find_by_id(target_id)
                .await?
                .ok_or_else(|| DomainError::NotFound {
                    id: crate::core::domain::ErrorId::generate(),
                    resource: "Manufacturer".to_string(),
                    identifier: target_id.to_string(),
                })?;

        if source.is_system_seeded || target.is_system_seeded {
            return Err(DomainError::business_rule(
                RefusalReason::Protected,
                "Protected entities cannot be merged".to_string(),
            ));
        }

        let relinked_count = repository.relink_products(source_id, target_id).await?;

        if source.is_favourite && !target.is_favourite {
            repository.set_favourite(target_id, true).await?;
        }

        let deleted = repository.delete_by_id(source_id).await?;

        if deleted == 0 {
            return Err(DomainError::NotFound {
                id: crate::core::domain::ErrorId::generate(),
                resource: "Manufacturer".to_string(),
                identifier: source_id.to_string(),
            });
        }

        Ok(relinked_count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::application::testing::FakeUow;
    use crate::catalog::domain::manufacturer::{
        Manufacturer, ManufacturerStatus, MockManufacturerRepository,
    };
    use crate::core::domain::identifiers::Identifier;
    use crate::core::domain::metadata::Metadata;
    use mockall::predicate::eq;
    use pretty_assertions::assert_eq;

    fn make_manufacturer(id: ManufacturerId, is_system_seeded: bool) -> Manufacturer {
        Manufacturer {
            id,
            name: "Test".to_string(),
            registered_company_name: None,
            country_code: None,
            status: ManufacturerStatus::Active,
            website_url: None,
            is_system_seeded,
            is_favourite: false,
            metadata: Metadata::default(),
        }
    }

    #[tokio::test]
    async fn it_should_return_the_relinked_count_after_merging_manufacturers()
    -> Result<(), DomainError> {
        let source_id = ManufacturerId::new_from_parts(&["source"]);
        let target_id = ManufacturerId::new_from_parts(&["target"]);
        let mut mock = MockManufacturerRepository::new();

        let source = make_manufacturer(source_id.clone(), false);
        mock.expect_find_by_id()
            .with(eq(source_id.clone()))
            .returning(move |_| Ok(Some(source.clone())));

        let target = make_manufacturer(target_id.clone(), false);
        mock.expect_find_by_id()
            .with(eq(target_id.clone()))
            .returning(move |_| Ok(Some(target.clone())));

        let source_id_for_relink = source_id.clone();
        let target_id_for_relink = target_id.clone();
        mock.expect_relink_products()
            .with(eq(source_id_for_relink), eq(target_id_for_relink))
            .returning(|_, _| Ok(3));

        let source_id_for_delete = source_id.clone();
        mock.expect_delete_by_id()
            .with(eq(source_id_for_delete))
            .returning(|_| Ok(1));

        let mut uow = FakeUow::with_manufacturers_repo(mock);
        let result = MergeManufacturers::execute(&mut uow, &source_id, &target_id).await?;

        assert_eq!(result, 3);
        Ok(())
    }

    #[tokio::test]
    async fn it_should_return_a_business_rule_error_when_merging_the_same_id() {
        let shared_id = ManufacturerId::new_from_parts(&["same"]);
        let mock = MockManufacturerRepository::new();
        let mut uow = FakeUow::with_manufacturers_repo(mock);

        let result = MergeManufacturers::execute(&mut uow, &shared_id, &shared_id).await;

        assert!(matches!(
            result,
            Err(DomainError::BusinessRule {
                reason: RefusalReason::Other,
                ..
            })
        ));
    }

    #[tokio::test]
    async fn it_should_return_not_found_for_a_missing_merge_source() {
        let source_id = ManufacturerId::new_from_parts(&["missing-source"]);
        let target_id = ManufacturerId::new_from_parts(&["target"]);
        let mut mock = MockManufacturerRepository::new();

        mock.expect_find_by_id()
            .with(eq(source_id.clone()))
            .returning(|_| Ok(None));

        let mut uow = FakeUow::with_manufacturers_repo(mock);
        let result = MergeManufacturers::execute(&mut uow, &source_id, &target_id).await;

        assert!(matches!(result, Err(DomainError::NotFound { .. })));
    }

    #[tokio::test]
    async fn it_should_return_a_business_rule_error_when_merging_a_seeded_manufacturer() {
        let source_id = ManufacturerId::new_from_parts(&["seeded-source"]);
        let target_id = ManufacturerId::new_from_parts(&["target"]);
        let mut mock = MockManufacturerRepository::new();

        let source = make_manufacturer(source_id.clone(), true);
        mock.expect_find_by_id()
            .with(eq(source_id.clone()))
            .returning(move |_| Ok(Some(source.clone())));

        let target = make_manufacturer(target_id.clone(), false);
        mock.expect_find_by_id()
            .with(eq(target_id.clone()))
            .returning(move |_| Ok(Some(target.clone())));

        let mut uow = FakeUow::with_manufacturers_repo(mock);
        let result = MergeManufacturers::execute(&mut uow, &source_id, &target_id).await;

        assert!(matches!(
            result,
            Err(DomainError::BusinessRule {
                reason: RefusalReason::Protected,
                ..
            })
        ));
    }

    #[tokio::test]
    async fn it_should_return_not_found_when_the_merge_delete_affects_no_rows() {
        let source_id = ManufacturerId::new_from_parts(&["source"]);
        let target_id = ManufacturerId::new_from_parts(&["target"]);
        let mut mock = MockManufacturerRepository::new();

        let source = make_manufacturer(source_id.clone(), false);
        mock.expect_find_by_id()
            .with(eq(source_id.clone()))
            .returning(move |_| Ok(Some(source.clone())));

        let target = make_manufacturer(target_id.clone(), false);
        mock.expect_find_by_id()
            .with(eq(target_id.clone()))
            .returning(move |_| Ok(Some(target.clone())));

        let source_id_for_relink = source_id.clone();
        let target_id_for_relink = target_id.clone();
        mock.expect_relink_products()
            .with(eq(source_id_for_relink), eq(target_id_for_relink))
            .returning(|_, _| Ok(0));

        let source_id_for_delete = source_id.clone();
        mock.expect_delete_by_id()
            .with(eq(source_id_for_delete))
            .returning(|_| Ok(0));

        let mut uow = FakeUow::with_manufacturers_repo(mock);
        let result = MergeManufacturers::execute(&mut uow, &source_id, &target_id).await;

        assert!(matches!(result, Err(DomainError::NotFound { .. })));
    }
}
