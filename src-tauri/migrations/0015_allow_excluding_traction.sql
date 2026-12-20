-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

-- 0012 limited formation_elements.traction_override to 0 and 1, but -1 is a valid
-- value too: it keeps a motorized vehicle from counting as traction.

PRAGMA foreign_keys = OFF;

CREATE TABLE formation_elements_new (
    id                      TEXT NOT NULL PRIMARY KEY,
    formation_id            TEXT NOT NULL,
    prototype_id            TEXT NOT NULL,
    owned_rolling_stock_id  TEXT,
    snapshot_series_code    TEXT,
    snapshot_company_name   TEXT,
    position_order          INTEGER NOT NULL CHECK (position_order >= 0),
    traction_override       INTEGER NOT NULL DEFAULT 0 CHECK (traction_override IN (-1, 0, 1)),
    created_at              TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at              TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (formation_id)           REFERENCES train_formations(id) ON DELETE CASCADE,
    FOREIGN KEY (prototype_id)           REFERENCES prototypes(id) ON DELETE RESTRICT,
    FOREIGN KEY (owned_rolling_stock_id) REFERENCES owned_rolling_stocks(id) ON DELETE SET NULL
);

INSERT INTO formation_elements_new (
    id, formation_id, prototype_id, owned_rolling_stock_id, snapshot_series_code,
    snapshot_company_name, position_order, traction_override, created_at, updated_at
)
SELECT id, formation_id, prototype_id, owned_rolling_stock_id, snapshot_series_code,
       snapshot_company_name, position_order, traction_override, created_at, updated_at
FROM formation_elements;

DROP TABLE formation_elements;
ALTER TABLE formation_elements_new RENAME TO formation_elements;

CREATE INDEX IF NOT EXISTS idx_formation_elements_prototype
  ON formation_elements (prototype_id);
CREATE INDEX IF NOT EXISTS idx_formation_elements_owned_rolling_stock_id
  ON formation_elements (owned_rolling_stock_id);
CREATE UNIQUE INDEX IF NOT EXISTS idx_formation_elements_position_unique
  ON formation_elements (formation_id, position_order);

PRAGMA foreign_keys = ON;
