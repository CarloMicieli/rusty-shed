use crate::catalog::domain::railway_model::{Category, Control, ProductCode};
use crate::core::domain::domain_error::DomainError;
use crate::depot::application::DepotRollingStockView;
use crate::depot::infrastructure::entities::DepotRollingStockRow;
use crate::prototypes::domain::classification::RollingStockCategory;
use std::str::FromStr;

impl TryFrom<DepotRollingStockRow> for DepotRollingStockView {
    type Error = DomainError;

    fn try_from(row: DepotRollingStockRow) -> Result<Self, Self::Error> {
        // Sets mix vehicles of different kinds, so the vehicle's own category comes first
        let category = row
            .category
            .as_deref()
            .and_then(|category| RollingStockCategory::from_str(category).ok())
            .unwrap_or_else(|| category_of_model(row.model_category));

        let product_code = ProductCode::try_from(row.product_code)
            .map_err(|e| DomainError::validation(e.to_string()))?;

        Ok(Self {
            id: row.id,
            collection_item_id: row.collection_item_id,
            railway_model_id: row.railway_model_id,
            description: row.description,
            series_code: row.series_code,
            series: row.series,
            road_number: row.road_number,
            depot: row.depot,
            category,
            manufacturer_name: row.manufacturer_name,
            product_code,
            control: row
                .control
                .as_deref()
                .and_then(|control| Control::from_str(control).ok()),
            livery: row.livery,
            railway_company_name: row.railway_company_name,
            epoch: Some(row.epoch),
            scale: row.scale,
            dcc_address: row.dcc_address,
        })
    }
}

/// The most likely kind of a vehicle, judging only by the model it belongs to.
fn category_of_model(category: Category) -> RollingStockCategory {
    match category {
        Category::Locomotives => RollingStockCategory::Locomotive,
        Category::FreightCars => RollingStockCategory::FreightCar,
        Category::PassengerCars | Category::TrainSets | Category::StarterSets => {
            RollingStockCategory::PassengerCar
        }
        Category::ElectricMultipleUnits => RollingStockCategory::ElectricMultipleUnit,
        Category::Railcars => RollingStockCategory::Railcar,
    }
}
