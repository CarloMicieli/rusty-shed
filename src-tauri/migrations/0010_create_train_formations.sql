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
    id           TEXT    NOT NULL PRIMARY KEY,
    name         TEXT    NOT NULL UNIQUE,
    category_id  TEXT,
    start_year   INTEGER,
    end_year     INTEGER,
    epoch        TEXT,
    -- Where the real train ran, and under which number
    origin       TEXT,
    destination  TEXT,
    train_number TEXT,
    notes        TEXT,
    created_at   TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at   TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version      INTEGER NOT NULL DEFAULT 0,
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
    -- Whether the place needs its very prototype, or accepts any vehicle of its family
    match_rule             TEXT    NOT NULL DEFAULT 'PROTOTYPE' CHECK (match_rule IN ('PROTOTYPE', 'FAMILY')),
    -- What the real train had at this place, as far as the user knows. All of it is optional.
    service_level          TEXT
        CHECK (service_level IN ('FIRST', 'SECOND', 'THIRD', 'FIRST_SECOND', 'SECOND_THIRD', 'FIRST_SECOND_THIRD')),
    livery_id              TEXT,
    road_number            TEXT,
    note                   TEXT,
    evidence               TEXT CHECK (evidence IN ('DOCUMENTED', 'ASSUMED')),
    created_at             TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at             TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (formation_id) REFERENCES train_formations (id) ON DELETE CASCADE,
    FOREIGN KEY (prototype_id) REFERENCES prototypes (id) ON DELETE RESTRICT,
    FOREIGN KEY (owned_rolling_stock_id) REFERENCES owned_rolling_stocks (id) ON DELETE SET NULL,
    FOREIGN KEY (livery_id) REFERENCES liveries (id) ON DELETE RESTRICT
);

CREATE UNIQUE INDEX idx_formation_elements_position_unique ON formation_elements (formation_id, position_order);
CREATE INDEX idx_formation_elements_prototype_id ON formation_elements (prototype_id);
CREATE INDEX idx_formation_elements_owned_rolling_stock_id ON formation_elements (owned_rolling_stock_id);
-- A vehicle can be in several formations, but has one place at most in each
CREATE UNIQUE INDEX idx_formation_elements_vehicle_unique
    ON formation_elements (formation_id, owned_rolling_stock_id);
CREATE INDEX idx_formation_elements_livery ON formation_elements (livery_id);

-- The containers on a wagon of a train, in the order in which the user listed them. They belong to
-- the place in the train, not to the model that is there.
CREATE TABLE formation_element_loads
(
    element_id TEXT    NOT NULL,
    position   INTEGER NOT NULL CHECK (position >= 0),
    size       TEXT    NOT NULL CHECK (size IN ('FEET20', 'FEET30', 'FEET40', 'FEET45')),
    livery     TEXT,
    quantity   INTEGER NOT NULL CHECK (quantity BETWEEN 1 AND 99),
    PRIMARY KEY (element_id, position),
    FOREIGN KEY (element_id) REFERENCES formation_elements (id) ON DELETE CASCADE
);

-- Where the user knows a train from: a book, a page on the web, a timetable.
CREATE TABLE formation_sources
(
    id           TEXT PRIMARY KEY NOT NULL,
    formation_id TEXT             NOT NULL REFERENCES train_formations (id) ON DELETE CASCADE,
    position     INTEGER          NOT NULL,
    title        TEXT             NOT NULL,
    link         TEXT CHECK (link LIKE 'http://%' OR link LIKE 'https://%'),
    note         TEXT
);

CREATE INDEX idx_formation_sources_formation ON formation_sources (formation_id, position);
