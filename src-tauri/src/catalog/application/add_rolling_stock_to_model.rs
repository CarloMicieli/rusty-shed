use crate::catalog::application::resolve_rolling_stock::resolve_rolling_stock;
use crate::catalog::domain::railway_model::{
    RailwayModelId, RailwayModelUowExt, RollingStockId, RollingStockInput,
};
use crate::core::domain::Language;
use crate::core::domain::domain_error::DomainError;
use crate::prototypes::domain::livery::LiveryUowExt;
use crate::prototypes::domain::prototype::PrototypeUowExt;

/// Input for [`AddRollingStockToModel::execute`].
#[derive(Debug)]
pub struct AddRollingStockToModelInput {
    /// The parent railway model.
    pub railway_model_id: RailwayModelId,
    pub rolling_stock: RollingStockInput,
}

/// Use case that adds a new rolling stock to an existing [`RailwayModel`] aggregate.
///
/// [`RailwayModel`]: crate::catalog::domain::railway_model::RailwayModel
pub struct AddRollingStockToModel;

impl AddRollingStockToModel {
    /// Execute the use case.
    ///
    /// # Errors
    /// - [`DomainError::NotFound`] when the railway model, the prototype or the livery is missing.
    /// - [`DomainError::Infrastructure`] on database failure.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        input: AddRollingStockToModelInput,
    ) -> Result<RollingStockId, DomainError>
    where
        U: RailwayModelUowExt + PrototypeUowExt + LiveryUowExt + Send,
    {
        let rolling_stock = resolve_rolling_stock(unit_of_work, input.rolling_stock).await?;
        let rolling_stock_id = rolling_stock.id.clone();

        let mut repository = unit_of_work.railway_model_repository();
        let mut model = repository
            .find_by_id(&input.railway_model_id, Language::English)
            .await?
            .ok_or_else(|| {
                DomainError::not_found("RailwayModel", input.railway_model_id.to_string())
            })?;
        model.add_rolling_stock(rolling_stock);
        repository.save(&mut model).await?;

        Ok(rolling_stock_id)
    }
}
