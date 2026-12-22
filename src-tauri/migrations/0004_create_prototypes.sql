-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

-- The real vehicles that rolling stocks reproduce and train formations are made of.

CREATE TABLE prototypes
(
    id                          TEXT    NOT NULL PRIMARY KEY,
    railway_company_id          TEXT    NOT NULL,
    series_code                 TEXT    NOT NULL,
    friendly_name               TEXT,
    is_motorized                INTEGER NOT NULL DEFAULT 0 CHECK (is_motorized IN (0, 1)),
    default_is_dummy            INTEGER NOT NULL DEFAULT 0 CHECK (default_is_dummy IN (0, 1)),
    is_custom                   INTEGER NOT NULL DEFAULT 0 CHECK (is_custom IN (0, 1)),
    notes                       TEXT,
    specification_type          TEXT    NOT NULL,
    locomotive_type             TEXT,
    locomotive_series           TEXT,
    service_level               TEXT,
    passenger_car_type          TEXT,
    freight_car_type            TEXT,
    railcar_type                TEXT,
    electric_multiple_unit_type TEXT,
    elements_count              INTEGER,
    is_permanently_coupled      INTEGER CHECK (is_permanently_coupled IN (0, 1)),
    created_at                  TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at                  TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version                     INTEGER NOT NULL DEFAULT 0,
    FOREIGN KEY (railway_company_id) REFERENCES railway_companies (id) ON DELETE RESTRICT
);

CREATE INDEX idx_prototypes_company_series ON prototypes (railway_company_id, series_code);
CREATE INDEX idx_prototypes_specification_type ON prototypes (specification_type);
CREATE INDEX idx_prototypes_is_custom ON prototypes (is_custom);
