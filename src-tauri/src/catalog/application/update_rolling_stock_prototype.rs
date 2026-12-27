use crate::catalog::application::resolve_rolling_stock::{load_prototype, own_nickname};
use crate::catalog::domain::railway_model::{
    RailwayModelId, RailwayModelUowExt, RollingStockId, RollingStockOverrides,
};
use crate::core::domain::Language;
use crate::core::domain::domain_error::DomainError;
use crate::prototypes::domain::classification::{ServiceLevel, parse_type};
use crate::prototypes::domain::livery::{LiveryId, LiveryUowExt};
use crate::prototypes::domain::prototype::{PrototypeId, PrototypeUowExt};

/// Input for [`UpdateRollingStockPrototype::execute`].
#[derive(Debug, Clone)]
pub struct UpdateRollingStockPrototypeInput {
    /// The parent railway model.
    pub railway_model_id: RailwayModelId,
    /// The rolling stock unit to update.
    pub rolling_stock_id: RollingStockId,
    pub change: PrototypeChange,
}

/// The vehicle that a rolling stock reproduces, and what differs from it.
#[derive(Debug, Clone)]
pub struct PrototypeChange {
    pub prototype_id: PrototypeId,
    /// A livery of the company of the prototype; `None` clears it.
    pub livery_id: Option<LiveryId>,
    /// The type to show; `None` for the one of the prototype.
    pub rolling_stock_type: Option<String>,
    /// The service level to show; `None` for the one of the prototype.
    pub service_level: Option<ServiceLevel>,
    /// The nickname of this very vehicle; `None` for the one of the prototype.
    pub friendly_name: Option<String>,
}

/// Use case that changes which vehicle a rolling stock reproduces: the prototype, the livery,
/// and what differs from the prototype.
///
/// They change together, as livery and differences depend on the prototype.
pub struct UpdateRollingStockPrototype;

impl UpdateRollingStockPrototype {
    /// Execute the use case.
    ///
    /// # Errors
    /// - [`DomainError::NotFound`] when model, rolling stock, prototype or livery do not exist.
    /// - [`DomainError::BusinessRule`] when the livery belongs to another company.
    /// - [`DomainError::Validation`] when type or service level do not fit the prototype.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        input: UpdateRollingStockPrototypeInput,
    ) -> Result<(), DomainError>
    where
        U: RailwayModelUowExt + PrototypeUowExt + LiveryUowExt + Send,
    {
        let change = input.change;
        let prototype = load_prototype(unit_of_work, &change.prototype_id).await?;
        let livery = match &change.livery_id {
            Some(id) => Some(
                unit_of_work
                    .livery_repository()
                    .find_by_id(id)
                    .await?
                    .ok_or_else(|| DomainError::not_found("Livery", id.to_string()))?,
            ),
            None => None,
        };
        let overrides = RollingStockOverrides {
            rolling_stock_type: parse_type(
                prototype.category,
                change.rolling_stock_type.as_deref(),
            )?,
            service_level: change.service_level,
            friendly_name: own_nickname(&prototype, change.friendly_name),
        };

        let mut repository = unit_of_work.railway_model_repository();
        let mut model = repository
            .find_by_id(&input.railway_model_id, Language::English)
            .await?
            .ok_or_else(|| {
                DomainError::not_found("RailwayModel", input.railway_model_id.to_string())
            })?;
        model.update_rolling_stock(&input.rolling_stock_id, |rolling_stock| {
            rolling_stock.change_prototype(&prototype);
            rolling_stock.set_livery(livery.as_ref())?;
            rolling_stock.set_overrides(overrides)
        })?;
        repository.save(&mut model).await
    }
}
