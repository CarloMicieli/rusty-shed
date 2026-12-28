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
    power_method        TEXT    NOT NULL
        CHECK (power_method IN ('AC', 'DC', 'TRIX_EXPRESS')),
    scale               TEXT    NOT NULL
        CHECK (scale IN ('H0', 'H0m', 'H0e', 'N', 'TT', 'Z', 'G', '1', '0', '00')),
    epoch               TEXT    NOT NULL,
    category            TEXT    NOT NULL
        CHECK (category IN ('LOCOMOTIVES', 'TRAIN_SETS', 'STARTER_SETS', 'FREIGHT_CARS', 'PASSENGER_CARS', 'ELECTRIC_MULTIPLE_UNITS', 'RAILCARS')),
    delivery_date       TEXT,
    availability_status TEXT
        CHECK (availability_status IN ('ANNOUNCED', 'AVAILABLE', 'CANCELLED', 'DISCONTINUED')),
    -- The length of a whole set as its maker states it: often the only one known, and not always
    -- the sum of the vehicles. NULL when it was not recorded.
    total_length_mm     REAL CHECK (total_length_mm > 0),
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

-- The photos of a model. Without a preferred one, the first by position stands for the model.
CREATE TABLE railway_model_images
(
    id               TEXT PRIMARY KEY, -- also the name of the file
    railway_model_id TEXT    NOT NULL,
    position         INTEGER NOT NULL,
    is_preferred     INTEGER NOT NULL DEFAULT 0 CHECK (is_preferred IN (0, 1)),
    created_at       TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    UNIQUE (railway_model_id, position),
    FOREIGN KEY (railway_model_id) REFERENCES railway_models (id) ON DELETE CASCADE
);

CREATE UNIQUE INDEX idx_railway_model_images_preferred ON railway_model_images (railway_model_id)
    WHERE is_preferred = 1;

-- What a model adds to its prototype. The company, the class, the category and the usual type
-- come from the prototype: read them from the view rolling_stock_details.
CREATE TABLE rolling_stocks
(
    id                                  TEXT PRIMARY KEY,
    railway_model_id                    TEXT    NOT NULL,
    prototype_id                        TEXT    NOT NULL,
    livery_id                           TEXT,
    type_override                       TEXT, -- NULL unless it differs from the prototype
    service_level_override              TEXT, -- NULL unless it differs from the prototype
    road_number                         TEXT,
    friendly_name                       TEXT, -- the nickname of this very vehicle, like "Pirata"
    depot                               TEXT,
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
    FOREIGN KEY (prototype_id) REFERENCES prototypes (id) ON DELETE RESTRICT,
    FOREIGN KEY (livery_id) REFERENCES liveries (id) ON DELETE RESTRICT,
    FOREIGN KEY (railway_model_id) REFERENCES railway_models (id) ON DELETE RESTRICT
);

CREATE INDEX idx_rolling_stocks_railway_model_id ON rolling_stocks (railway_model_id);
CREATE INDEX idx_rolling_stocks_prototype_id ON rolling_stocks (prototype_id);
CREATE INDEX idx_rolling_stocks_livery_id ON rolling_stocks (livery_id);
CREATE INDEX idx_rolling_stocks_road_number ON rolling_stocks (road_number);

-- Kept in sync by the application whenever a model is saved
CREATE VIRTUAL TABLE railway_model_search_idx USING fts5 (
    railway_model_id UNINDEXED,
    language_code UNINDEXED,
    description,
    details,
    manufacturer_name,
    product_code,
    rolling_stocks_text, -- road numbers, classes, nicknames, liveries and depots
    tokenize = 'unicode61'
);
