-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

-- Spare parts: the products, bought in packages, and the single pieces in stock.
-- The stock is the sum of the movements and is not stored anywhere else.

CREATE TABLE spare_products
(
    id              TEXT PRIMARY KEY NOT NULL,
    name            TEXT    NOT NULL COLLATE NOCASE,
    manufacturer_id TEXT    NOT NULL,
    description     TEXT,
    -- Checked by the application, so that a new type does not need the table to be built again
    part_type       TEXT    NOT NULL,
    package_size    INTEGER NOT NULL CHECK (package_size > 0), -- Pieces in one package
    created_at      TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at      TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version         INTEGER NOT NULL DEFAULT 0,
    FOREIGN KEY (manufacturer_id) REFERENCES manufacturers (id) ON DELETE RESTRICT,
    UNIQUE (manufacturer_id, name)
);

-- The normalized amount is the value of the whole purchase in the currency of the user, whatever
-- its quantity, at the exchange rate of the day it was bought. It is empty when the price was paid
-- in that currency.
CREATE TABLE spare_purchases
(
    id                     TEXT PRIMARY KEY NOT NULL,
    spare_product_id       TEXT    NOT NULL,
    seller_id              TEXT,
    quantity               INTEGER NOT NULL CHECK (quantity > 0),     -- Packages
    package_size           INTEGER NOT NULL CHECK (package_size > 0), -- As it was when bought
    unit_price_amount      INTEGER NOT NULL CHECK (unit_price_amount > 0), -- Of one package, in minor currency units
    price_currency         TEXT    NOT NULL CHECK (price_currency IN ('EUR', 'USD', 'GBP', 'JPY', 'CHF')),
    purchase_date          TEXT    NOT NULL CHECK (purchase_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
    created_at             TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    normalized_amount      INTEGER CHECK (normalized_amount > 0), -- Minor currency units
    normalized_currency    TEXT
        CHECK (normalized_currency IN ('EUR', 'USD', 'GBP', 'JPY', 'CHF')),
    exchange_rate          TEXT, -- A decimal number, kept as text to stay exact
    exchange_rate_date     TEXT CHECK (exchange_rate_date IS NULL OR exchange_rate_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
    exchange_rate_provider TEXT,
    FOREIGN KEY (spare_product_id) REFERENCES spare_products (id) ON DELETE RESTRICT,
    FOREIGN KEY (seller_id) REFERENCES sellers (id) ON DELETE SET NULL,
    CHECK (
        (normalized_amount IS NULL AND normalized_currency IS NULL AND exchange_rate IS NULL
            AND exchange_rate_date IS NULL AND exchange_rate_provider IS NULL)
        OR (normalized_amount IS NOT NULL AND normalized_currency IS NOT NULL AND exchange_rate IS NOT NULL
            AND exchange_rate_date IS NOT NULL AND exchange_rate_provider IS NOT NULL)
    )
);

CREATE INDEX idx_spare_purchases_spare_product_id ON spare_purchases (spare_product_id);
CREATE INDEX idx_spare_purchases_seller_id ON spare_purchases (seller_id);

CREATE TABLE spare_stock_movements
(
    id                   TEXT PRIMARY KEY NOT NULL,
    spare_product_id     TEXT    NOT NULL,
    kind                 TEXT    NOT NULL,
    quantity             INTEGER NOT NULL, -- Pieces, negative when they leave the stock
    movement_date        TEXT    NOT NULL CHECK (movement_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
    purchase_id          TEXT UNIQUE,
    -- Empty once the vehicle has left the collection: its pieces are gone with it
    maintenance_event_id TEXT UNIQUE,
    created_at           TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (spare_product_id) REFERENCES spare_products (id) ON DELETE RESTRICT,
    FOREIGN KEY (purchase_id) REFERENCES spare_purchases (id) ON DELETE CASCADE,
    FOREIGN KEY (maintenance_event_id) REFERENCES maintenance_events (id) ON DELETE SET NULL,
    CHECK (
        (kind = 'PURCHASE' AND quantity > 0 AND purchase_id IS NOT NULL AND maintenance_event_id IS NULL)
        OR (kind = 'MAINTENANCE' AND quantity < 0 AND purchase_id IS NULL)
    )
);

CREATE INDEX idx_spare_stock_movements_spare_product_id ON spare_stock_movements (spare_product_id);
