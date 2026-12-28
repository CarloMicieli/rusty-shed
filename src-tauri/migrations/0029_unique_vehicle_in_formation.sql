-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

-- A vehicle can be in several formations, but has one place at most in each. Where one had more,
-- it keeps the first. The others stay in the train without a vehicle, as if never assigned.
UPDATE formation_elements
SET owned_rolling_stock_id = NULL,
    snapshot_series_code   = NULL,
    snapshot_company_name  = NULL
WHERE EXISTS (
    SELECT 1
    FROM formation_elements earlier
    WHERE earlier.formation_id = formation_elements.formation_id
      AND earlier.owned_rolling_stock_id = formation_elements.owned_rolling_stock_id
      AND earlier.position_order < formation_elements.position_order
);

CREATE UNIQUE INDEX idx_formation_elements_vehicle_unique
    ON formation_elements (formation_id, owned_rolling_stock_id);
