-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

-- Harden track inventory quantities and purchase quantities at the database boundary.

PRAGMA foreign_keys = OFF;

CREATE TABLE track_inventory_items_new (
    inventory_id TEXT NOT NULL,
    track_id TEXT NOT NULL,
    quantity INTEGER NOT NULL DEFAULT 0 CHECK (quantity >= 0),
    required INTEGER NOT NULL DEFAULT 0 CHECK (required >= 0),
    PRIMARY KEY (inventory_id, track_id),
    FOREIGN KEY (inventory_id) REFERENCES track_inventories (id) ON DELETE CASCADE,
    FOREIGN KEY (track_id) REFERENCES track_products (track_id) ON DELETE CASCADE
);

CREATE TRIGGER track_inventory_items_new_validate
BEFORE INSERT ON track_inventory_items_new
WHEN NEW.quantity < 0 OR NEW.required < 0
BEGIN
    SELECT RAISE(ABORT, 'Track inventory quantity and required quantity must be non-negative');
END;

INSERT INTO track_inventory_items_new (inventory_id, track_id, quantity, required)
SELECT inventory_id, track_id, quantity, required
FROM track_inventory_items;

DROP TABLE track_inventory_items;
ALTER TABLE track_inventory_items_new RENAME TO track_inventory_items;
DROP TRIGGER track_inventory_items_new_validate;

CREATE INDEX IF NOT EXISTS idx_track_inventory_items_inventory_id
ON track_inventory_items(inventory_id);

CREATE INDEX IF NOT EXISTS idx_track_inventory_items_shortage
ON track_inventory_items(inventory_id, track_id)
WHERE quantity < required;

CREATE TABLE track_purchases_new (
    id TEXT PRIMARY KEY,
    inventory_id TEXT NOT NULL,
    track_id TEXT NOT NULL,
    quantity INTEGER NOT NULL CHECK (quantity > 0),
    price_amount INTEGER NOT NULL CHECK(price_amount > 0),
    price_currency TEXT NOT NULL,
    seller_id TEXT,
    purchase_date TEXT NOT NULL CHECK (purchase_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (inventory_id) REFERENCES track_inventories (id) ON DELETE CASCADE,
    FOREIGN KEY (track_id) REFERENCES track_products (track_id) ON DELETE RESTRICT,
    FOREIGN KEY (seller_id) REFERENCES sellers (id) ON DELETE SET NULL
);

CREATE TRIGGER track_purchases_new_validate
BEFORE INSERT ON track_purchases_new
WHEN NEW.quantity <= 0
BEGIN
    SELECT RAISE(ABORT, 'Track purchase quantity must be positive');
END;

INSERT INTO track_purchases_new (
    id, inventory_id, track_id, quantity, price_amount,
    price_currency, seller_id, purchase_date, created_at
)
SELECT id, inventory_id, track_id, quantity, price_amount,
       price_currency, seller_id, purchase_date, created_at
FROM track_purchases;

DROP TABLE track_purchases;
ALTER TABLE track_purchases_new RENAME TO track_purchases;
DROP TRIGGER track_purchases_new_validate;

CREATE INDEX IF NOT EXISTS idx_track_purchases_inventory_id
ON track_purchases(inventory_id);
CREATE INDEX IF NOT EXISTS idx_track_purchases_track_id
ON track_purchases(track_id);

PRAGMA foreign_keys = ON;
