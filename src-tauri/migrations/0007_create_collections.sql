-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

-- The models the user owns, how they were purchased and their digital setup.

CREATE TABLE collections
(
    id                            TEXT PRIMARY KEY,
    name                          TEXT    NOT NULL,
    electric_multiple_units_count INTEGER NOT NULL DEFAULT 0,
    freight_cars_count            INTEGER NOT NULL DEFAULT 0,
    locomotives_count             INTEGER NOT NULL DEFAULT 0,
    passenger_cars_count          INTEGER NOT NULL DEFAULT 0,
    railcars_count                INTEGER NOT NULL DEFAULT 0,
    starter_sets_count            INTEGER NOT NULL DEFAULT 0,
    train_sets_count              INTEGER NOT NULL DEFAULT 0,
    total_value_amount            INTEGER NOT NULL DEFAULT 0, -- Minor currency units
    total_value_currency          TEXT    NOT NULL DEFAULT 'EUR',
    created_at                    TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at                    TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version                       INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE collection_items
(
    id                 TEXT PRIMARY KEY,
    collection_id      TEXT NOT NULL,
    railway_model_id   TEXT NOT NULL,
    added_date         TEXT NOT NULL CHECK (added_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
    removed_date       TEXT CHECK (removed_date IS NULL OR removed_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
    purchase_condition TEXT,
    model_condition    TEXT,
    box_condition      TEXT,
    notes              TEXT,
    FOREIGN KEY (collection_id) REFERENCES collections (id) ON DELETE CASCADE,
    FOREIGN KEY (railway_model_id) REFERENCES railway_models (id) ON DELETE RESTRICT
);

-- Also serves the lookups by collection_id alone
CREATE INDEX idx_collection_items_active ON collection_items (collection_id, removed_date);
CREATE INDEX idx_collection_items_railway_model_id ON collection_items (railway_model_id);

-- RESTRICT on the collection item: removing it must not silently destroy the
-- digital setup (address, decoder, coupler) of its rolling stocks.
CREATE TABLE owned_rolling_stocks
(
    id                   TEXT PRIMARY KEY,
    collection_item_id   TEXT NOT NULL,
    rolling_stock_id     TEXT,
    notes                TEXT,
    dcc_address          INTEGER CHECK (dcc_address IS NULL OR (dcc_address >= 1 AND dcc_address <= 10239)),
    installed_decoder_id TEXT,
    current_coupler_id   TEXT,
    FOREIGN KEY (collection_item_id) REFERENCES collection_items (id) ON DELETE RESTRICT,
    FOREIGN KEY (rolling_stock_id) REFERENCES rolling_stocks (id) ON DELETE SET NULL,
    FOREIGN KEY (installed_decoder_id) REFERENCES decoders (id) ON DELETE SET NULL,
    FOREIGN KEY (current_coupler_id) REFERENCES coupler_types (id) ON DELETE SET NULL
);

CREATE INDEX idx_owned_rolling_stocks_collection_item_id ON owned_rolling_stocks (collection_item_id);
CREATE INDEX idx_owned_rolling_stocks_rolling_stock_id ON owned_rolling_stocks (rolling_stock_id);
CREATE INDEX idx_owned_rolling_stocks_installed_decoder_id ON owned_rolling_stocks (installed_decoder_id);
CREATE INDEX idx_owned_rolling_stocks_current_coupler_id ON owned_rolling_stocks (current_coupler_id);
CREATE INDEX idx_owned_rolling_stocks_dcc_address ON owned_rolling_stocks (dcc_address)
    WHERE dcc_address IS NOT NULL;

-- Amounts are in minor currency units
CREATE TABLE purchase_infos
(
    id                       TEXT PRIMARY KEY,
    collection_item_id       TEXT NOT NULL,
    purchase_type            TEXT,
    purchase_date            TEXT NOT NULL CHECK (purchase_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
    seller_id                TEXT,
    buyer_id                 TEXT,
    sale_date                TEXT CHECK (sale_date IS NULL OR sale_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
    purchased_price_amount   INTEGER CHECK (purchased_price_amount > 0),
    purchased_price_currency TEXT,
    sale_price_amount        INTEGER CHECK (sale_price_amount >= 0),
    sale_price_currency      TEXT,
    deposit_amount           INTEGER CHECK (deposit_amount >= 0),
    deposit_currency         TEXT,
    preorder_total_amount    INTEGER CHECK (preorder_total_amount >= 0),
    preorder_total_currency  TEXT,
    expected_date            TEXT CHECK (expected_date IS NULL OR expected_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
    FOREIGN KEY (collection_item_id) REFERENCES collection_items (id) ON DELETE CASCADE,
    FOREIGN KEY (seller_id) REFERENCES sellers (id) ON DELETE SET NULL
);

CREATE INDEX idx_purchase_infos_collection_item_id ON purchase_infos (collection_item_id);
CREATE INDEX idx_purchase_infos_seller_id ON purchase_infos (seller_id);
CREATE INDEX idx_purchase_infos_purchase_type ON purchase_infos (purchase_type);
