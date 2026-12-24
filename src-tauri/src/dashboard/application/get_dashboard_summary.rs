use crate::catalog::domain::railway_model::RailwayModelId;
use crate::core::domain::Language;
use crate::core::domain::domain_error::DomainError;
use crate::dashboard::domain::{DashboardSummary, DashboardUowExt, QueryParams};
use crate::media::application::MediaStoragePort;
use crate::media::domain::ImageKind;

/// Query to retrieve the dashboard summary from the database.
pub struct GetDashboardSummary;

impl GetDashboardSummary {
    /// Execute the query to retrieve the dashboard summary
    ///
    /// # Arguments
    /// * `unit_of_work` - The unit of work managing the database transaction.
    /// * `number_of_recent_items` - The number of recent items to include in the summary.
    /// * `lang` - The language of the model descriptions.
    /// * `images` - The storage with the images of the models.
    ///
    /// # Returns
    /// - `Ok(DashboardSummary)` dashboard summary on success.
    /// - `Err(DomainError)` with an error message on failure.
    ///
    /// # Type Parameters
    /// - `U`: Unit of work type implementing `DashboardUowExt` and `Send`.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        number_of_recent_items: u8,
        lang: Language,
        images: &dyn MediaStoragePort,
    ) -> Result<DashboardSummary, DomainError>
    where
        U: DashboardUowExt + Send,
    {
        let params = QueryParams {
            number_of_recent_items,
            lang,
        };

        let mut summary = unit_of_work
            .dashboard_repository()
            .find_summary(params)
            .await?;
        for group in &mut summary.purchase_groups {
            for card in &mut group.model_cards {
                card.thumbnail_path = find_thumbnail(&card.railway_model_id, images).await;
            }
        }
        Ok(summary)
    }
}

/// The dashboard is of use without an image, so a failure is only logged.
async fn find_thumbnail(id: &RailwayModelId, images: &dyn MediaStoragePort) -> Option<String> {
    match images.find(&ImageKind::RailwayModel(id.clone())).await {
        Ok(path) => path.map(|path| path.to_string_lossy().into_owned()),
        Err(error) => {
            tracing::warn!(model_id = %id, %error, "failed to find the image of a model");
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::domain::railway_model::{Category, PowerMethod};
    use crate::collecting::domain::{CollectionItemId, PurchaseCondition};
    use crate::dashboard::domain::{
        DashboardRepository, DashboardSummary, DashboardTotals, MockDashboardRepository, ModelCard,
        PurchaseGroup,
    };
    use crate::media::application::ports::MockMediaStoragePort;
    use crate::media::domain::StorageError;
    use pretty_assertions::assert_eq;

    struct FakeDashboardUow {
        repo: Option<MockDashboardRepository>,
    }

    impl FakeDashboardUow {
        fn new(repo: MockDashboardRepository) -> Self {
            Self { repo: Some(repo) }
        }
    }

    impl DashboardUowExt for FakeDashboardUow {
        fn dashboard_repository(&mut self) -> Box<dyn DashboardRepository + '_> {
            Box::new(
                self.repo
                    .take()
                    .expect("dashboard repository already taken"),
            )
        }
    }

    fn empty_summary() -> DashboardSummary {
        DashboardSummary {
            totals: DashboardTotals {
                collection_items: 0,
                wishlists: 0,
                maintenance_due: 0,
                total_value: None,
            },
            recent_items: vec![],
            purchase_groups: vec![],
        }
    }

    #[tokio::test]
    async fn it_should_return_the_dashboard_summary_on_success() {
        let summary = empty_summary();

        let mut mock = MockDashboardRepository::new();
        mock.expect_find_summary()
            .times(1)
            .returning(move |_| Ok(summary.clone()));

        let mut uow = FakeDashboardUow::new(mock);
        let result = GetDashboardSummary::execute(
            &mut uow,
            5,
            Language::English,
            &MockMediaStoragePort::new(),
        )
        .await
        .expect("should return dashboard summary");

        assert_eq!(result.totals.collection_items, 0);
        assert!(result.recent_items.is_empty());
    }

    #[tokio::test]
    async fn it_should_pass_query_params_to_the_repository() {
        let mut mock = MockDashboardRepository::new();
        mock.expect_find_summary()
            .withf(move |p| p.number_of_recent_items == 10 && p.lang == Language::German)
            .times(1)
            .returning(|_| Ok(empty_summary()));

        let mut uow = FakeDashboardUow::new(mock);
        GetDashboardSummary::execute(&mut uow, 10, Language::German, &MockMediaStoragePort::new())
            .await
            .expect("should succeed");
    }

    #[tokio::test]
    async fn it_should_propagate_an_infrastructure_error() {
        let mut mock = MockDashboardRepository::new();
        mock.expect_find_summary()
            .times(1)
            .returning(|_| Err(DomainError::infrastructure("db error".to_string())));

        let mut uow = FakeDashboardUow::new(mock);
        let err = GetDashboardSummary::execute(
            &mut uow,
            5,
            Language::English,
            &MockMediaStoragePort::new(),
        )
        .await
        .expect_err("repository error should propagate");

        assert!(
            matches!(err, DomainError::Infrastructure { .. }),
            "expected Infrastructure error, got {err:?}"
        );
    }

    #[tokio::test]
    async fn it_should_add_the_images_that_can_be_found() {
        let card = |code: &str| ModelCard {
            id: CollectionItemId::try_from("trn:collection-item:1").expect("valid id"),
            railway_model_id: RailwayModelId::try_from(
                format!("trn:railway-model:acme:{code}").as_str(),
            )
            .expect("valid id"),
            thumbnail_path: None,
            manufacturer: "ACME".to_string(),
            product_code: code.to_string(),
            condition: PurchaseCondition::default(),
            category: Category::Locomotives,
            power_method: PowerMethod::DC,
            description: String::new(),
            scale: None,
            era: None,
            price: None,
        };
        let mut summary = empty_summary();
        summary.purchase_groups.push(PurchaseGroup {
            id: "purchase".to_string(),
            purchase_date: "2026-01-01".to_string(),
            seller_name: None,
            notes: None,
            model_cards: ["found", "missing", "broken"].map(card).to_vec(),
            total_count: 3,
        });
        let mut repository = MockDashboardRepository::new();
        repository
            .expect_find_summary()
            .return_once(move |_| Ok(summary));
        let mut images = MockMediaStoragePort::new();
        images
            .expect_find()
            .times(3)
            .returning(|image| match image.as_ref().rsplit(':').next() {
                Some("found") => Ok(Some("/models/found.jpg".into())),
                Some("missing") => Ok(None),
                _ => Err(StorageError::ReadFailed("no permission".to_string())),
            });

        let mut uow = FakeDashboardUow::new(repository);
        let result = GetDashboardSummary::execute(&mut uow, 5, Language::English, &images)
            .await
            .expect("summary");

        let paths: Vec<_> = result.purchase_groups[0]
            .model_cards
            .iter()
            .map(|card| card.thumbnail_path.as_deref())
            .collect();
        assert_eq!(paths, [Some("/models/found.jpg"), None, None]);
    }
}
