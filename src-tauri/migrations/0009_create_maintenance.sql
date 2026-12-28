-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

CREATE TABLE maintenance_cards
(
    id                     TEXT PRIMARY KEY,
    owned_rolling_stock_id TEXT    NOT NULL,
    last_maintenance_date  TEXT
        CHECK (last_maintenance_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
    next_maintenance_date  TEXT
        CHECK (next_maintenance_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
    created_at             TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at             TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version                INTEGER NOT NULL DEFAULT 0,
    FOREIGN KEY (owned_rolling_stock_id) REFERENCES owned_rolling_stocks (id) ON DELETE CASCADE
);

-- One card per owned rolling stock
CREATE UNIQUE INDEX idx_maintenance_cards_owned_rolling_stock_id ON maintenance_cards (owned_rolling_stock_id);

CREATE TABLE maintenance_events
(
    id                  TEXT PRIMARY KEY,
    maintenance_card_id TEXT NOT NULL,
    date_performed      TEXT NOT NULL CHECK (date_performed GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
    maintenance_type    TEXT,
    notes               TEXT,
    FOREIGN KEY (maintenance_card_id) REFERENCES maintenance_cards (id) ON DELETE CASCADE
);

CREATE INDEX idx_maintenance_events_card ON maintenance_events (maintenance_card_id, date_performed DESC);
