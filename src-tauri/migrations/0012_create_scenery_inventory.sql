-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

-- Scenery products (buildings, kits, paint and other landscape material) with
-- their texts, inventories, purchases and search index.
-- The structure follows the track tables; scenery has no required quantity.

CREATE TABLE scenery_products
(
    id              TEXT PRIMARY KEY,
    manufacturer_id TEXT NOT NULL,
    product_code    TEXT NOT NULL,
    -- A model scale, or NEUTRAL for products that fit every scale
    scale           TEXT NOT NULL,
    length_mm       INTEGER CHECK (length_mm IS NULL OR length_mm > 0),
    width_mm        INTEGER CHECK (width_mm IS NULL OR width_mm > 0),
    height_mm       INTEGER CHECK (height_mm IS NULL OR height_mm > 0),
    -- When the manufacturer released the product: YYYY, YYYY/MM or YYYY/Qn
    delivery_date   TEXT,
    created_at      TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at      TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version         INTEGER NOT NULL DEFAULT 0,
    FOREIGN KEY (manufacturer_id) REFERENCES manufacturers (id) ON DELETE RESTRICT,
    UNIQUE (manufacturer_id, product_code)
);

CREATE TABLE scenery_product_translations
(
    scenery_id    TEXT NOT NULL,
    language_code TEXT NOT NULL,
    description   TEXT,
    details       TEXT,
    created_at    TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at    TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    PRIMARY KEY (scenery_id, language_code),
    FOREIGN KEY (scenery_id) REFERENCES scenery_products (id) ON DELETE CASCADE
);

CREATE TABLE scenery_inventories
(
    id          TEXT PRIMARY KEY,
    name        TEXT NOT NULL,
    description TEXT,
    created_at  TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at  TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version     INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE scenery_inventory_items
(
    inventory_id TEXT NOT NULL,
    scenery_id   TEXT NOT NULL,
    quantity     INTEGER NOT NULL DEFAULT 0 CHECK (quantity >= 0),
    PRIMARY KEY (inventory_id, scenery_id),
    FOREIGN KEY (inventory_id) REFERENCES scenery_inventories (id) ON DELETE CASCADE,
    FOREIGN KEY (scenery_id) REFERENCES scenery_products (id) ON DELETE CASCADE
);

CREATE INDEX idx_scenery_inventory_items_scenery_id ON scenery_inventory_items (scenery_id);

CREATE TABLE scenery_purchases
(
    id             TEXT PRIMARY KEY,
    inventory_id   TEXT NOT NULL,
    scenery_id     TEXT NOT NULL,
    quantity       INTEGER NOT NULL CHECK (quantity > 0),
    price_amount   INTEGER NOT NULL CHECK (price_amount > 0), -- Minor currency units
    price_currency TEXT NOT NULL,
    seller_id      TEXT,
    purchase_date  TEXT NOT NULL CHECK (purchase_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
    created_at     TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (inventory_id) REFERENCES scenery_inventories (id) ON DELETE CASCADE,
    FOREIGN KEY (scenery_id) REFERENCES scenery_products (id) ON DELETE RESTRICT,
    FOREIGN KEY (seller_id) REFERENCES sellers (id) ON DELETE SET NULL
);

CREATE INDEX idx_scenery_purchases_inventory_id ON scenery_purchases (inventory_id);
CREATE INDEX idx_scenery_purchases_scenery_id ON scenery_purchases (scenery_id);
CREATE INDEX idx_scenery_purchases_seller_id ON scenery_purchases (seller_id);

-- Kept in sync by the application whenever a product is saved
CREATE VIRTUAL TABLE scenery_product_search_idx USING fts5 (
    scenery_id UNINDEXED,
    language_code UNINDEXED,
    description,
    details,
    tokenize = 'unicode61'
);
