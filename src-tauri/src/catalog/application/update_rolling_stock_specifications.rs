use crate::catalog::domain::railway_model::{
    RailwayModelId, RailwayModelUowExt, RollingStockId, RollingStockSpecPatch,
};
use crate::core::domain::Language;
use crate::core::domain::domain_error::DomainError;

/// Input for [`UpdateRollingStockSpecifications::execute`].
pub struct UpdateRollingStockSpecificationsInput {
    /// The parent railway model.
    pub railway_model_id: RailwayModelId,
    /// The rolling stock unit to update.
    pub rolling_stock_id: RollingStockId,
    /// Full specification patch to apply.
    pub spec: RollingStockSpecPatch,
}

/// Use case that updates the full technical specifications of a single rolling stock unit.
pub struct UpdateRollingStockSpecifications;

impl UpdateRollingStockSpecifications {
    /// Execute the use case.
    ///
    /// # Errors
    /// - [`DomainError::NotFound`] when no railway model with the given id exists.
    /// - [`DomainError::NotFound`] when no rolling stock with `rolling_stock_id` exists.
    /// - [`DomainError::Infrastructure`] on database failure.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        input: UpdateRollingStockSpecificationsInput,
    ) -> Result<(), DomainError>
    where
        U: RailwayModelUowExt + Send,
    {
        let mut repo = unit_of_work.railway_model_repository();

        let mut model = repo
            .find_by_id(&input.railway_model_id, Language::English)
            .await?
            .ok_or_else(|| DomainError::NotFound {
                id: crate::core::domain::ErrorId::generate(),
                resource: "RailwayModel".to_string(),
                identifier: input.railway_model_id.to_string(),
            })?;

        model.update_rolling_stock(&input.rolling_stock_id, |rolling_stock| {
            rolling_stock.apply_specifications(input.spec);
            Ok(())
        })?;

        repo.save(&mut model).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::application::testing::FakeUow;
    use crate::catalog::domain::manufacturer::ManufacturerId;
    use crate::catalog::domain::railway_model::localized_field::LocalizedField;
    use crate::catalog::domain::railway_model::{
        Category, MockRailwayModelRepository, PowerMethod, ProductCode, RailwayModel,
        RailwayModelId, RollingStock,
    };
    use crate::catalog::domain::scale::Scale;
    use crate::prototypes::domain::classification::RollingStockCategory;
    use crate::prototypes::domain::prototype::Prototype;

    fn make_model_with_locomotive(model_id: RailwayModelId, rs_id: RollingStockId) -> RailwayModel {
        let manufacturer = ManufacturerId::try_from("trn:manufacturer:acme").unwrap();
        let product = ProductCode::try_from("P100").unwrap();
        let mut loco = RollingStock::new(&Prototype::for_test(
            "fs-e656",
            RollingStockCategory::Locomotive,
            "E.656",
        ));
        loco.id = rs_id;
        RailwayModel {
            id: model_id,
            manufacturer_id: manufacturer,
            product_code: product,
            description: LocalizedField {
                lang: Language::English,
                value: "Test".to_string(),
            },
            details: None,
            power_method: PowerMethod::DC,
            scale: Scale::H0,
            epoch: "IV".into(),
            category: Category::Locomotives,
            delivery_date: None,
            availability_status: None,
            total_length: None,
            rolling_stocks: vec![loco],
            pending_events: vec![],
        }
    }

    #[tokio::test]
    async fn updates_specifications_successfully() {
        let model_id = RailwayModelId::new(
            &ManufacturerId::try_from("trn:manufacturer:acme").unwrap(),
            "P100",
        )
        .unwrap();
        let rs_id = RollingStockId::from_uuid(&uuid::Uuid::new_v4());
        let model = make_model_with_locomotive(model_id.clone(), rs_id.clone());

        let mut mock = MockRailwayModelRepository::new();
        mock.expect_find_by_id()
            .times(1)
            .returning(move |_, _| Ok(Some(model.clone())));
        mock.expect_save().times(1).returning(|_| Ok(()));

        let mut uow = FakeUow::with_railway_models_repo(mock);

        UpdateRollingStockSpecifications::execute(
            &mut uow,
            UpdateRollingStockSpecificationsInput {
                railway_model_id: model_id,
                rolling_stock_id: rs_id,
                spec: RollingStockSpecPatch {
                    road_number: Some("999".to_string()),
                    depot: None,
                    flywheel_fitted: None,
                    body_shell: None,
                    chassis: None,
                    interior_lights: None,
                    lights: None,
                    sprung_buffers: None,
                    dcc_interface: None,
                    control: None,
                    coupling_socket: None,
                    close_couplers: None,
                    digital_shunting: None,
                    is_dummy: None,
                    minimum_radius: None,
                },
            },
        )
        .await
        .expect("should succeed");
    }
}
