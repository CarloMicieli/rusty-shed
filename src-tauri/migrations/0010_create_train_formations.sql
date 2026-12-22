-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

CREATE TABLE formation_categories
(
    id         TEXT    NOT NULL PRIMARY KEY,
    name       TEXT    NOT NULL UNIQUE,
    is_custom  INTEGER NOT NULL DEFAULT 0 CHECK (is_custom IN (0, 1)),
    created_at TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE train_formations
(
    id          TEXT    NOT NULL PRIMARY KEY,
    name        TEXT    NOT NULL UNIQUE,
    category_id TEXT,
    start_year  INTEGER,
    end_year    INTEGER,
    epoch       TEXT,
    notes       TEXT,
    created_at  TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at  TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version     INTEGER NOT NULL DEFAULT 0,
    FOREIGN KEY (category_id) REFERENCES formation_categories (id) ON DELETE SET NULL,
    CHECK (start_year IS NULL OR end_year IS NULL OR start_year <= end_year)
);

CREATE INDEX idx_train_formations_category_id ON train_formations (category_id);

CREATE TABLE formation_elements
(
    id                     TEXT    NOT NULL PRIMARY KEY,
    formation_id           TEXT    NOT NULL,
    prototype_id           TEXT    NOT NULL,
    owned_rolling_stock_id TEXT,
    snapshot_series_code   TEXT,
    snapshot_company_name  TEXT,
    position_order         INTEGER NOT NULL CHECK (position_order >= 0),
    -- 1 forces the vehicle to count as traction, -1 keeps it from counting, 0 follows the prototype
    traction_override      INTEGER NOT NULL DEFAULT 0 CHECK (traction_override IN (-1, 0, 1)),
    created_at             TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at             TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (formation_id) REFERENCES train_formations (id) ON DELETE CASCADE,
    FOREIGN KEY (prototype_id) REFERENCES prototypes (id) ON DELETE RESTRICT,
    FOREIGN KEY (owned_rolling_stock_id) REFERENCES owned_rolling_stocks (id) ON DELETE SET NULL
);

CREATE UNIQUE INDEX idx_formation_elements_position_unique ON formation_elements (formation_id, position_order);
CREATE INDEX idx_formation_elements_prototype_id ON formation_elements (prototype_id);
CREATE INDEX idx_formation_elements_owned_rolling_stock_id ON formation_elements (owned_rolling_stock_id);
