-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

-- The catalogue: railway models with their texts, rolling stocks and search index.
-- Catalogue data is never deleted as a side effect, hence the RESTRICT foreign keys.

CREATE TABLE railway_models
(
    id                  TEXT PRIMARY KEY,
    manufacturer_id     TEXT    NOT NULL,
    product_code        TEXT    NOT NULL,
    power_method        TEXT    NOT NULL,
    scale               TEXT    NOT NULL,
    epoch               TEXT    NOT NULL,
    category            TEXT    NOT NULL,
    delivery_date       TEXT,
    availability_status TEXT,
    created_at          TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at          TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version             INTEGER NOT NULL DEFAULT 0,
    FOREIGN KEY (manufacturer_id) REFERENCES manufacturers (id) ON DELETE RESTRICT
);

CREATE INDEX idx_railway_models_manufacturer_product_code ON railway_models (manufacturer_id, product_code);
CREATE INDEX idx_railway_models_product_code ON railway_models (product_code);

CREATE TABLE railway_model_translations
(
    railway_model_id TEXT NOT NULL,
    language_code    TEXT NOT NULL,
    description      TEXT,
    details          TEXT,
    created_at       TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at       TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    PRIMARY KEY (railway_model_id, language_code),
    FOREIGN KEY (railway_model_id) REFERENCES railway_models (id) ON DELETE CASCADE
);

CREATE TABLE rolling_stocks
(
    id                                  TEXT PRIMARY KEY,
    railway_model_id                    TEXT    NOT NULL,
    category                            TEXT    NOT NULL,
    railway_company_id                  TEXT    NOT NULL,
    series_code                         TEXT    NOT NULL,
    prototype_id                        TEXT,
    series                              TEXT,
    road_number                         TEXT,
    friendly_name                       TEXT,
    depot                               TEXT,
    livery                              TEXT,
    electric_multiple_unit_type         TEXT,
    freight_car_type                    TEXT,
    locomotive_type                     TEXT,
    passenger_car_type                  TEXT,
    railcar_type                        TEXT,
    service_level                       TEXT,
    length_inches                       REAL,
    length_millimeters                  REAL,
    technical_minimum_radius_mm         REAL,
    technical_coupling_socket           TEXT,
    technical_coupling_close_couplers   TEXT,
    technical_coupling_digital_shunting TEXT,
    technical_flywheel_fitted           TEXT,
    technical_body_shell                TEXT,
    technical_chassis                   TEXT,
    technical_interior_lights           TEXT,
    technical_lights                    TEXT,
    technical_sprung_buffers            TEXT,
    dcc_interface                       TEXT,
    control                             TEXT,
    is_dummy                            INTEGER NOT NULL DEFAULT 0 CHECK (is_dummy IN (0, 1)),
    FOREIGN KEY (prototype_id) REFERENCES prototypes (id) ON DELETE SET NULL,
    FOREIGN KEY (railway_model_id) REFERENCES railway_models (id) ON DELETE RESTRICT,
    FOREIGN KEY (railway_company_id) REFERENCES railway_companies (id) ON DELETE RESTRICT
);

CREATE INDEX idx_rolling_stocks_railway_model_id ON rolling_stocks (railway_model_id);
CREATE INDEX idx_rolling_stocks_railway_company_id ON rolling_stocks (railway_company_id);
CREATE INDEX idx_rolling_stocks_prototype_id ON rolling_stocks (prototype_id);
CREATE INDEX idx_rolling_stocks_road_number ON rolling_stocks (road_number);

-- Kept in sync by the application whenever a model is saved
CREATE VIRTUAL TABLE railway_model_search_idx USING fts5 (
    railway_model_id UNINDEXED,
    language_code UNINDEXED,
    description,
    details,
    manufacturer_name,
    rolling_stocks_text, -- road numbers, series codes, liveries and depots
    tokenize = 'unicode61'
);
