-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

-- Track products with their texts, inventories, purchases and search index.

CREATE TABLE track_products
(
    id              TEXT PRIMARY KEY,
    track_id        TEXT    NOT NULL UNIQUE,
    manufacturer_id TEXT    NOT NULL,
    product_code    TEXT    NOT NULL,
    with_roadbed    INTEGER NOT NULL DEFAULT 0 CHECK (with_roadbed IN (0, 1)),
    length_mm       INTEGER,
    radius_mm       INTEGER,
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

CREATE TABLE track_purchases
(
    id             TEXT PRIMARY KEY,
    inventory_id   TEXT    NOT NULL,
    track_id       TEXT    NOT NULL,
    quantity       INTEGER NOT NULL CHECK (quantity > 0),
    price_amount   INTEGER NOT NULL CHECK (price_amount > 0), -- Minor currency units
    price_currency TEXT    NOT NULL,
    seller_id      TEXT,
    purchase_date  TEXT    NOT NULL CHECK (purchase_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
    created_at     TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (inventory_id) REFERENCES track_inventories (id) ON DELETE CASCADE,
    FOREIGN KEY (track_id) REFERENCES track_products (track_id) ON DELETE RESTRICT,
    FOREIGN KEY (seller_id) REFERENCES sellers (id) ON DELETE SET NULL
);

CREATE INDEX idx_track_purchases_inventory_id ON track_purchases (inventory_id);
CREATE INDEX idx_track_purchases_track_id ON track_purchases (track_id);
CREATE INDEX idx_track_purchases_seller_id ON track_purchases (seller_id);

-- Kept in sync by the application whenever a product is saved
CREATE VIRTUAL TABLE track_product_search_idx USING fts5 (
    track_id UNINDEXED,
    language_code UNINDEXED,
    description,
    details,
    track_code,
    track_type,
    tokenize = 'unicode61'
);
