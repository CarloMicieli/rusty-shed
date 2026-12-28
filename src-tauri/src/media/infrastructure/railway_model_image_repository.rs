use crate::catalog::domain::railway_model::RailwayModelId;
use crate::core::domain::domain_error::DomainError;
use crate::core::infrastructure::unit_of_work::SqliteUnitOfWork;
use crate::media::domain::{
    RailwayModelImage, RailwayModelImageId, RailwayModelImageRepository, RailwayModelImages,
    RailwayModelImagesUowExt,
};
use sqlx::SqliteConnection;

pub struct SqliteRailwayModelImageRepository<'conn> {
    executor: &'conn mut SqliteConnection,
}

impl<'conn> SqliteRailwayModelImageRepository<'conn> {
    pub fn new(executor: &'conn mut SqliteConnection) -> Self {
        Self { executor }
    }
}

fn database_error(error: sqlx::Error) -> DomainError {
    DomainError::infrastructure(error.to_string())
}

/// Tells a change of one image from that of an image the model does not have.
fn found(rows_affected: u64, image_id: RailwayModelImageId) -> Result<(), DomainError> {
    match rows_affected {
        0 => Err(DomainError::not_found(
            "RailwayModelImage",
            image_id.to_string(),
        )),
        _ => Ok(()),
    }
}

#[async_trait::async_trait]
impl RailwayModelImageRepository for SqliteRailwayModelImageRepository<'_> {
    async fn find_by_model(
        &mut self,
        model_id: &RailwayModelId,
    ) -> Result<RailwayModelImages, DomainError> {
        let rows: Vec<(String, bool)> = sqlx::query_as(
            "SELECT id, is_preferred FROM railway_model_images \
             WHERE railway_model_id = ? ORDER BY position",
        )
        .bind(model_id)
        .fetch_all(&mut *self.executor)
        .await
        .map_err(database_error)?;

        let images = rows
            .into_iter()
            .map(|(id, is_preferred)| {
                let id = id
                    .parse()
                    .map_err(|e| DomainError::infrastructure(format!("Invalid image {id}: {e}")))?;
                Ok(RailwayModelImage { id, is_preferred })
            })
            .collect::<Result<_, DomainError>>()?;
        Ok(RailwayModelImages::new(images))
    }

    async fn add(
        &mut self,
        model_id: &RailwayModelId,
        image_id: RailwayModelImageId,
    ) -> Result<(), DomainError> {
        sqlx::query(
            "INSERT INTO railway_model_images (id, railway_model_id, position) \
             VALUES (?1, ?2, (SELECT COALESCE(MAX(position) + 1, 0) FROM railway_model_images \
                              WHERE railway_model_id = ?2))",
        )
        .bind(image_id.to_string())
        .bind(model_id)
        .execute(&mut *self.executor)
        .await
        .map_err(database_error)?;
        Ok(())
    }

    async fn set_preferred(
        &mut self,
        model_id: &RailwayModelId,
        image_id: RailwayModelImageId,
    ) -> Result<(), DomainError> {
        // First, as there can't be two at any time
        sqlx::query(
            "UPDATE railway_model_images SET is_preferred = 0 \
             WHERE railway_model_id = ? AND is_preferred = 1",
        )
        .bind(model_id)
        .execute(&mut *self.executor)
        .await
        .map_err(database_error)?;

        let result = sqlx::query(
            "UPDATE railway_model_images SET is_preferred = 1 \
             WHERE id = ? AND railway_model_id = ?",
        )
        .bind(image_id.to_string())
        .bind(model_id)
        .execute(&mut *self.executor)
        .await
        .map_err(database_error)?;
        found(result.rows_affected(), image_id)
    }

    async fn delete(
        &mut self,
        model_id: &RailwayModelId,
        image_id: RailwayModelImageId,
    ) -> Result<(), DomainError> {
        let result =
            sqlx::query("DELETE FROM railway_model_images WHERE id = ? AND railway_model_id = ?")
                .bind(image_id.to_string())
                .bind(model_id)
                .execute(&mut *self.executor)
                .await
                .map_err(database_error)?;
        found(result.rows_affected(), image_id)
    }
}

impl RailwayModelImagesUowExt for SqliteUnitOfWork {
    fn railway_model_images_repo(&mut self) -> Box<dyn RailwayModelImageRepository + '_> {
        Box::new(SqliteRailwayModelImageRepository::new(&mut self.tx))
    }
}
