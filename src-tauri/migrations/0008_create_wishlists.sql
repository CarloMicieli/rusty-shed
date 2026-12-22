-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

CREATE TABLE wishlists
(
    id         TEXT PRIMARY KEY,
    name       TEXT    NOT NULL,
    notes      TEXT,
    is_default INTEGER NOT NULL DEFAULT 0 CHECK (is_default IN (0, 1)),
    created_at TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version    INTEGER NOT NULL DEFAULT 0
);

CREATE INDEX idx_wishlists_name ON wishlists (name);

-- At most one default wishlist: every matching row has the same key
CREATE UNIQUE INDEX idx_wishlists_default_unique ON wishlists (1) WHERE is_default = 1;

-- Amounts are in minor currency units
CREATE TABLE wishlist_items
(
    id                       TEXT PRIMARY KEY,
    wishlist_id              TEXT NOT NULL,
    railway_model_id         TEXT,
    priority                 TEXT NOT NULL DEFAULT 'NORMAL',
    status                   TEXT NOT NULL DEFAULT 'WANTED',
    desired_price_amount     INTEGER CHECK (desired_price_amount > 0),
    desired_price_currency   TEXT,
    added_date               TEXT NOT NULL CHECK (added_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
    removed_date             TEXT CHECK (removed_date IS NULL OR removed_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
    notes                    TEXT,
    purchased_at             TEXT,
    purchased_price_amount   INTEGER CHECK (purchased_price_amount >= 0),
    purchased_price_currency TEXT,
    FOREIGN KEY (wishlist_id) REFERENCES wishlists (id) ON DELETE CASCADE,
    FOREIGN KEY (railway_model_id) REFERENCES railway_models (id) ON DELETE RESTRICT
);

CREATE INDEX idx_wishlist_items_wishlist_id ON wishlist_items (wishlist_id);
CREATE INDEX idx_wishlist_items_railway_model_id ON wishlist_items (railway_model_id);
CREATE INDEX idx_wishlist_items_status ON wishlist_items (status);
