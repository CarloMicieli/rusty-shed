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
    total_value_currency          TEXT    NOT NULL DEFAULT 'EUR'
        CHECK (total_value_currency IN ('EUR', 'USD', 'GBP', 'JPY', 'CHF')),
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
    -- Off for the decoders that came with the model, and for those installed before purchases
    -- were recorded: they were never part of the stock.
    decoder_from_stock   INTEGER NOT NULL DEFAULT 0 CHECK (decoder_from_stock IN (0, 1)),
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

-- Amounts are in minor currency units.
--
-- The normalized amount is the value of the whole purchase in the currency of the user, whatever
-- its quantity, at the exchange rate of the day it was bought. It is empty when the price was paid
-- in that currency.
CREATE TABLE purchase_infos
(
    id                       TEXT PRIMARY KEY,
    collection_item_id       TEXT NOT NULL,
    purchase_type            TEXT
        CHECK (purchase_type IN ('PURCHASED', 'SOLD', 'PREORDER')),
    purchase_date            TEXT NOT NULL CHECK (purchase_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
    seller_id                TEXT,
    buyer_id                 TEXT,
    sale_date                TEXT CHECK (sale_date IS NULL OR sale_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
    purchased_price_amount   INTEGER CHECK (purchased_price_amount > 0),
    purchased_price_currency TEXT
        CHECK (purchased_price_currency IN ('EUR', 'USD', 'GBP', 'JPY', 'CHF')),
    sale_price_amount        INTEGER CHECK (sale_price_amount >= 0),
    sale_price_currency      TEXT
        CHECK (sale_price_currency IN ('EUR', 'USD', 'GBP', 'JPY', 'CHF')),
    deposit_amount           INTEGER CHECK (deposit_amount >= 0),
    deposit_currency         TEXT
        CHECK (deposit_currency IN ('EUR', 'USD', 'GBP', 'JPY', 'CHF')),
    preorder_total_amount    INTEGER CHECK (preorder_total_amount >= 0),
    preorder_total_currency  TEXT
        CHECK (preorder_total_currency IN ('EUR', 'USD', 'GBP', 'JPY', 'CHF')),
    expected_date            TEXT CHECK (expected_date IS NULL OR expected_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
    normalized_amount        INTEGER CHECK (normalized_amount > 0), -- Minor currency units
    normalized_currency      TEXT
        CHECK (normalized_currency IN ('EUR', 'USD', 'GBP', 'JPY', 'CHF')),
    exchange_rate            TEXT, -- A decimal number, kept as text to stay exact
    exchange_rate_date       TEXT CHECK (exchange_rate_date IS NULL OR exchange_rate_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
    exchange_rate_provider   TEXT,
    FOREIGN KEY (collection_item_id) REFERENCES collection_items (id) ON DELETE CASCADE,
    FOREIGN KEY (seller_id) REFERENCES sellers (id) ON DELETE SET NULL,
    FOREIGN KEY (buyer_id) REFERENCES sellers (id) ON DELETE SET NULL,
    CHECK (
        (normalized_amount IS NULL AND normalized_currency IS NULL AND exchange_rate IS NULL
            AND exchange_rate_date IS NULL AND exchange_rate_provider IS NULL)
        OR (normalized_amount IS NOT NULL AND normalized_currency IS NOT NULL AND exchange_rate IS NOT NULL
            AND exchange_rate_date IS NOT NULL AND exchange_rate_provider IS NOT NULL)
    )
);

CREATE UNIQUE INDEX idx_purchase_infos_collection_item_id ON purchase_infos (collection_item_id);
CREATE INDEX idx_purchase_infos_seller_id ON purchase_infos (seller_id);
CREATE INDEX idx_purchase_infos_purchase_type ON purchase_infos (purchase_type);
CREATE INDEX idx_purchase_infos_buyer_id ON purchase_infos (buyer_id);
