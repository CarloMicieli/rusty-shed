use super::set_rolling_stock_coupler::{SetRollingStockCoupler, SetRollingStockCouplerInput};
use super::update_rolling_stock_dcc::{UpdateRollingStockDcc, UpdateRollingStockDccInput};
use super::update_rolling_stock_prototype::{
    PrototypeChange, UpdateRollingStockPrototype, UpdateRollingStockPrototypeInput,
};
use super::update_rolling_stock_specifications::{
    UpdateRollingStockSpecifications, UpdateRollingStockSpecificationsInput,
};
use crate::catalog::domain::railway_model::{
    CouplerUowExt, LengthOverBuffers, RailwayModelId, RailwayModelUowExt, RollingStockId,
    RollingStockSpecPatch,
};
use crate::core::domain::domain_error::DomainError;
use crate::maintenance::domain::MaintenanceUowExt;
use crate::prototypes::domain::livery::LiveryUowExt;
use crate::prototypes::domain::prototype::PrototypeUowExt;

/// Input for [`UpdateRollingStock::execute`]. What is `None` doesn't change.
pub struct UpdateRollingStockInput {
    /// The parent railway model.
    pub railway_model_id: RailwayModelId,
    /// The rolling stock unit to update.
    pub rolling_stock_id: RollingStockId,
    pub prototype: Option<PrototypeChange>,
    pub spec: RollingStockSpecPatch,
    /// The new length; `Some(None)` clears it.
    pub length_over_buffers: Option<Option<LengthOverBuffers>>,
    pub coupler: Option<SetRollingStockCouplerInput>,
}

/// Use case that saves everything the user changed of a vehicle.
///
/// It is all one change: the caller commits the unit of work only when every part was accepted.
pub struct UpdateRollingStock;

impl UpdateRollingStock {
    /// Execute the use case.
    ///
    /// # Errors
    /// Those of the use cases for each part. The unit of work must not be committed then.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        input: UpdateRollingStockInput,
    ) -> Result<(), DomainError>
    where
        U: RailwayModelUowExt
            + PrototypeUowExt
            + LiveryUowExt
            + CouplerUowExt
            + MaintenanceUowExt
            + Send,
    {
        let UpdateRollingStockInput {
            railway_model_id,
            rolling_stock_id,
            prototype,
            spec,
            length_over_buffers,
            coupler,
        } = input;

        // The specifications depend on the prototype, as only some vehicles have a motor
        if let Some(change) = prototype {
            let input = UpdateRollingStockPrototypeInput {
                railway_model_id: railway_model_id.clone(),
                rolling_stock_id: rolling_stock_id.clone(),
                change,
            };
            UpdateRollingStockPrototype::execute(unit_of_work, input).await?;
        }

        let (control, dcc_interface) = (spec.control, spec.dcc_interface);
        let input = UpdateRollingStockSpecificationsInput {
            railway_model_id: railway_model_id.clone(),
            rolling_stock_id: rolling_stock_id.clone(),
            spec,
        };
        UpdateRollingStockSpecifications::execute(unit_of_work, input).await?;

        if let Some(length_over_buffers) = length_over_buffers {
            let input = UpdateRollingStockDccInput {
                railway_model_id,
                rolling_stock_id,
                control,
                dcc_interface,
                length_over_buffers,
            };
            UpdateRollingStockDcc::execute(unit_of_work, input).await?;
        }

        if let Some(input) = coupler {
            SetRollingStockCoupler::execute(unit_of_work, input).await?;
        }
        Ok(())
    }
}
