use crate::catalog::infrastructure::mappers::length_over_buffers;
use crate::core::domain::domain_error::DomainError;
use crate::prototypes::domain::classification::RollingStockType;
use crate::prototypes::domain::prototype::PrototypeView;
use crate::train_formations::domain::formation::matching::{MatchRule, VehicleProfile, compare};
use crate::train_formations::domain::formation::wagon_load::{LoadsTooLong, WagonLoad};
use crate::train_formations::infrastructure::entities::{
    FormationCategoryRow, FormationElementDetailRow, OwnedVehicleRow, TrainFormationRow,
    TrainFormationSummaryRow,
};

// Re-export all view types so existing `use crate::train_formations::infrastructure::mappers::*`
// call-sites continue to compile without modification.
pub use crate::train_formations::domain::views::{
    AssignedModelView, AssignedVehicleView, FormationCandidateView, FormationCategoryView,
    FormationElementView, PlaceDetailsView, TrainFormationDetail, TrainFormationSummary,
    TrainFormationView, VehicleFactsView,
};

/// Map a [`FormationCategoryRow`] to a [`FormationCategoryView`].
pub fn category_row_to_view(row: FormationCategoryRow) -> FormationCategoryView {
    FormationCategoryView {
        id: row.id,
        name: row.name,
        is_custom: row.is_custom != 0,
    }
}

/// Compute whether a slot counts as providing traction.
///
/// Logic mirrors [`isTractionSlot`] on the frontend:
/// `(is_motorized && !default_is_dummy && override != -1) || override === 1`
pub fn is_traction_slot(
    is_motorized: bool,
    default_is_dummy: bool,
    traction_override: i32,
) -> bool {
    (is_motorized && !default_is_dummy && traction_override != -1) || traction_override == 1
}

/// Compare an owned vehicle with what a slot asks for.
pub fn owned_vehicle_row_to_candidate(
    row: OwnedVehicleRow,
    wanted: &VehicleProfile,
    match_rule: MatchRule,
) -> Result<FormationCandidateView, DomainError> {
    let rolling_stock_type = row
        .rolling_stock_type
        .map(|value| RollingStockType::parse(row.category, &value))
        .transpose()
        .map_err(|error| DomainError::infrastructure(format!("{}: {error}", row.id)))?;
    let profile = VehicleProfile {
        prototype_id: row.prototype_id,
        railway_company_id: row.railway_company_id,
        category: row.category,
        series_code: row.series_code.clone(),
        variant_code: row.variant_code,
        family_code: row.family_code,
        is_custom: row.is_custom,
        rolling_stock_type,
        service_level: row.service_level,
        livery_id: row.livery_id,
        road_number: row.road_number.clone(),
    };
    Ok(FormationCandidateView {
        owned_rolling_stock_id: row.id,
        comparison: compare(wanted, match_rule, &profile),
        facts: VehicleFactsView {
            category: row.category,
            railway_company_name: row.railway_company_name,
            series_code: row.series_code,
            series_label: row.series_label,
            rolling_stock_type,
            service_level: row.service_level,
            livery: row.livery,
            road_number: row.road_number,
        },
    })
}

/// Map a [`FormationElementDetailRow`], its prototype, its vehicle and its loads to a [`FormationElementView`].
pub fn element_detail_row_to_view(
    row: FormationElementDetailRow,
    prototype: PrototypeView,
    vehicle: Option<FormationCandidateView>,
    loads: Vec<WagonLoad>,
) -> FormationElementView {
    let traction_slot = is_traction_slot(
        prototype.is_motorized,
        prototype.default_is_dummy,
        row.traction_override,
    );

    let match_rule = row.match_rule.for_family(prototype.family_code.as_deref());

    let assigned_model =
        row.model_manufacturer
            .zip(row.model_product_code)
            .map(|(manufacturer, product_code)| AssignedModelView {
                manufacturer,
                product_code,
            });

    let assigned_vehicle = row
        .assigned_collection_item_id
        .zip(row.assigned_railway_model_id)
        .zip(vehicle)
        .map(
            |((collection_item_id, railway_model_id), vehicle)| AssignedVehicleView {
                collection_item_id,
                railway_model_id,
                series_code: row.assigned_series_code,
                road_number: row.assigned_road_number,
                livery_id: row.assigned_livery_id,
                livery: row.assigned_livery,
                epoch: row.assigned_epoch,
                facts: vehicle.facts,
                comparison: vehicle.comparison,
            },
        );

    let loads_too_long = assigned_vehicle
        .as_ref()
        .and(row.model_scale)
        .and_then(|scale| {
            let length = length_over_buffers(row.length_inches, row.length_millimeters);
            LoadsTooLong::check(&loads, &scale, length.as_ref())
        });

    // FR-020: deleting the vehicle clears the FK and leaves the snapshot, selling it keeps both.
    let stock_not_found = assigned_vehicle.is_none()
        && (row.owned_rolling_stock_id.is_some() || row.snapshot_series_code.is_some());

    FormationElementView {
        id: row.id,
        position_order: row.position_order,
        prototype,
        owned_rolling_stock_id: row.owned_rolling_stock_id,
        snapshot_series_code: row.snapshot_series_code,
        snapshot_company_name: row.snapshot_company_name,
        assigned_model,
        assigned_vehicle,
        stock_not_found,
        traction_override: row.traction_override,
        match_rule,
        details: PlaceDetailsView {
            service_level: row.details.service_level,
            livery_id: row.details.livery_id,
            livery: row.livery,
            road_number: row.details.road_number,
            note: row.details.note,
            evidence: row.details.evidence,
        },
        loads,
        loads_too_long,
        is_traction_slot: traction_slot,
    }
}

/// Map a [`TrainFormationSummaryRow`] to a [`TrainFormationSummary`].
///
/// `has_traction` in the summary is computed from the element counts; for
/// the summary view we use the flag returned directly in the query.
pub fn summary_row_to_view(
    row: TrainFormationSummaryRow,
    category: Option<FormationCategoryView>,
    has_traction: bool,
) -> TrainFormationSummary {
    let owned_count = row.owned_count;
    let planned_count = row.element_count - row.owned_count;
    TrainFormationSummary {
        id: row.id,
        name: row.name,
        category,
        start_year: row.start_year,
        end_year: row.end_year,
        epoch: row.epoch,
        route: row.route,
        element_count: row.element_count,
        has_traction,
        owned_count,
        planned_count,
    }
}

/// Map a [`TrainFormationRow`] to a [`TrainFormationView`].
pub fn formation_row_to_view(
    row: TrainFormationRow,
    category: Option<FormationCategoryView>,
    element_count: i64,
    has_traction: bool,
) -> TrainFormationView {
    TrainFormationView {
        id: row.id,
        name: row.name,
        category,
        start_year: row.start_year,
        end_year: row.end_year,
        epoch: row.epoch,
        notes: row.notes,
        route: row.route,
        element_count,
        has_traction,
    }
}

#[cfg(test)]
mod tests {
    use super::is_traction_slot;

    #[test]
    fn it_should_not_count_a_coach_as_traction() {
        assert!(!is_traction_slot(false, false, 0));
    }

    #[test]
    fn it_should_count_a_locomotive_as_traction_by_default() {
        assert!(is_traction_slot(true, false, 0));
    }

    #[test]
    fn it_should_count_a_power_car_as_traction_by_default() {
        assert!(is_traction_slot(true, false, 0));
    }

    #[test]
    fn it_should_exclude_a_dummy_motorized_unit_by_default() {
        assert!(!is_traction_slot(true, true, 0));
    }

    #[test]
    fn it_should_force_include_a_non_motorized_unit_by_override() {
        assert!(is_traction_slot(false, false, 1));
    }

    #[test]
    fn it_should_force_exclude_a_locomotive_by_override() {
        assert!(!is_traction_slot(true, false, -1));
    }

    #[test]
    fn it_should_force_exclude_a_dummy_unit_by_override() {
        assert!(!is_traction_slot(true, true, -1));
    }

    #[test]
    fn it_should_have_no_traction_with_an_empty_slot_configuration() {
        assert!(!is_traction_slot(false, false, 0));
    }
}
