-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

-- Track products with their texts, inventories and purchases.

CREATE TABLE track_products
(
    id              TEXT PRIMARY KEY,
    track_id        TEXT    NOT NULL UNIQUE,
    manufacturer_id TEXT    NOT NULL,
    product_code    TEXT    NOT NULL,
    with_roadbed    INTEGER NOT NULL DEFAULT 0 CHECK (with_roadbed IN (0, 1)),
    -- Makers state the measures with decimals, such as 111.06 mm
    length_mm       REAL CHECK (length_mm > 0),
    radius_mm       REAL CHECK (radius_mm > 0),
    track_code      TEXT,
    track_type      TEXT,
    created_at      TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at      TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version         INTEGER NOT NULL DEFAULT 0,
    FOREIGN KEY (manufacturer_id) REFERENCES manufacturers (id) ON DELETE RESTRICT
);

CREATE INDEX idx_track_products_manufacturer_product_code ON track_products (manufacturer_id, product_code);

CREATE TABLE track_product_translations
(
    track_id      TEXT NOT NULL,
    language_code TEXT NOT NULL,
    description   TEXT,
    details       TEXT,
    created_at    TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at    TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    PRIMARY KEY (track_id, language_code),
    FOREIGN KEY (track_id) REFERENCES track_products (track_id) ON DELETE CASCADE
);

CREATE TABLE track_inventories
(
    id          TEXT PRIMARY KEY,
    name        TEXT    NOT NULL,
    description TEXT,
    created_at  TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at  TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version     INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE track_inventory_items
(
    inventory_id TEXT    NOT NULL,
    track_id     TEXT    NOT NULL,
    quantity     INTEGER NOT NULL DEFAULT 0 CHECK (quantity >= 0),
    required     INTEGER NOT NULL DEFAULT 0 CHECK (required >= 0),
    PRIMARY KEY (inventory_id, track_id),
    FOREIGN KEY (inventory_id) REFERENCES track_inventories (id) ON DELETE CASCADE,
    FOREIGN KEY (track_id) REFERENCES track_products (track_id) ON DELETE CASCADE
);

CREATE INDEX idx_track_inventory_items_track_id ON track_inventory_items (track_id);
CREATE INDEX idx_track_inventory_items_shortage ON track_inventory_items (inventory_id, track_id)
    WHERE quantity < required;

-- The normalized amount is the value of the whole purchase in the currency of the user, whatever
-- its quantity, at the exchange rate of the day it was bought. It is empty when the price was paid
-- in that currency.
CREATE TABLE track_purchases
(
    id                     TEXT PRIMARY KEY,
    inventory_id           TEXT    NOT NULL,
    track_id               TEXT    NOT NULL,
    quantity               INTEGER NOT NULL CHECK (quantity > 0),
    price_amount           INTEGER NOT NULL CHECK (price_amount > 0), -- Minor currency units
    price_currency         TEXT    NOT NULL
        CHECK (price_currency IN ('EUR', 'USD', 'GBP', 'JPY', 'CHF')),
    seller_id              TEXT,
    purchase_date          TEXT    NOT NULL CHECK (purchase_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
    created_at             TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    normalized_amount      INTEGER CHECK (normalized_amount > 0), -- Minor currency units
    normalized_currency    TEXT
        CHECK (normalized_currency IN ('EUR', 'USD', 'GBP', 'JPY', 'CHF')),
    exchange_rate          TEXT, -- A decimal number, kept as text to stay exact
    exchange_rate_date     TEXT CHECK (exchange_rate_date IS NULL OR exchange_rate_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
    exchange_rate_provider TEXT,
    FOREIGN KEY (inventory_id) REFERENCES track_inventories (id) ON DELETE CASCADE,
    FOREIGN KEY (track_id) REFERENCES track_products (track_id) ON DELETE RESTRICT,
    FOREIGN KEY (seller_id) REFERENCES sellers (id) ON DELETE SET NULL,
    CHECK (
        (normalized_amount IS NULL AND normalized_currency IS NULL AND exchange_rate IS NULL
            AND exchange_rate_date IS NULL AND exchange_rate_provider IS NULL)
        OR (normalized_amount IS NOT NULL AND normalized_currency IS NOT NULL AND exchange_rate IS NOT NULL
            AND exchange_rate_date IS NOT NULL AND exchange_rate_provider IS NOT NULL)
    )
);

CREATE INDEX idx_track_purchases_inventory_id ON track_purchases (inventory_id);
CREATE INDEX idx_track_purchases_track_id ON track_purchases (track_id);
CREATE INDEX idx_track_purchases_seller_id ON track_purchases (seller_id);
