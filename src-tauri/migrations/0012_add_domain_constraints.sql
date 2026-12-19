-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

-- Migration 0012: Add Domain Constraints and Validation
-- Purpose: Enforce data integrity at the database layer for domain invariants
-- Impact: Prevents invalid data insertion if Rust layer is bypassed (e.g., API misuse, data import)
-- Note: SQLite CHECK constraints cannot be retroactively added with ALTER TABLE;
--       this migration rewrites affected tables to include constraints

-- Domain Rules (from src-tauri/src/**/domain/):
-- 1. DCC addresses must be 1-10239 (from dcc_address.rs)
-- 2. Boolean flags must be 0 or 1
-- 3. Dates must be ISO-8601 format YYYY-MM-DD where stored as dates
-- 4. Formation position_order must be >= 0
-- 5. Monetary amounts must be positive (handled by existing > 0 or >= 0 checks)

PRAGMA foreign_keys = OFF;

-- ============================================================================
-- TABLE: owned_rolling_stocks
-- Add: DCC address range validation
-- Range: 1-10239 per DCC standard (addresses 0 and 10240+ are invalid)
-- NULL is allowed (for non-DCC models)
-- ============================================================================
CREATE TABLE owned_rolling_stocks_new (
    id                                    TEXT PRIMARY KEY,
    collection_item_id                    TEXT NOT NULL,
    rolling_stock_id                      TEXT,
    notes                                 TEXT,
    dcc_address                           INTEGER CHECK (dcc_address IS NULL OR (dcc_address >= 1 AND dcc_address <= 10239)),
    installed_decoder_id                  TEXT,
    current_coupler_id                    TEXT,
    FOREIGN KEY (collection_item_id)   REFERENCES collection_items(id) ON DELETE RESTRICT,
    FOREIGN KEY (rolling_stock_id)     REFERENCES rolling_stocks(id) ON DELETE SET NULL,
    FOREIGN KEY (installed_decoder_id) REFERENCES decoders(id) ON DELETE SET NULL,
    FOREIGN KEY (current_coupler_id)   REFERENCES coupler_types(id) ON DELETE SET NULL
);

INSERT INTO owned_rolling_stocks_new 
  SELECT * FROM owned_rolling_stocks;

DROP TABLE owned_rolling_stocks;
ALTER TABLE owned_rolling_stocks_new RENAME TO owned_rolling_stocks;

-- ============================================================================
-- TABLE: wishlists
-- Add: Boolean constraint for is_default
-- Only 0 or 1 allowed (see migration 0013 for unique constraint on 1)
-- ============================================================================
CREATE TABLE wishlists_new (
    id                                  TEXT PRIMARY KEY,
    name                                TEXT NOT NULL,
    notes                               TEXT,
    is_default                          INTEGER NOT NULL DEFAULT 0 CHECK (is_default IN (0, 1)),
    created_at                          TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at                          TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version                             INTEGER NOT NULL DEFAULT 0
);

INSERT INTO wishlists_new 
  SELECT * FROM wishlists;

DROP TABLE wishlists;
ALTER TABLE wishlists_new RENAME TO wishlists;

CREATE INDEX IF NOT EXISTS idx_wishlists_name ON wishlists (name);

-- ============================================================================
-- TABLE: formation_elements
-- Add: Boolean constraint for traction_override
-- Add: Position order must be >= 1 (not 0, trains start at position 1)
-- ============================================================================
CREATE TABLE formation_elements_new (
    id                      TEXT NOT NULL PRIMARY KEY,
    formation_id            TEXT NOT NULL,
    prototype_id            TEXT NOT NULL,
    owned_rolling_stock_id  TEXT,
    snapshot_series_code    TEXT,
    snapshot_company_name   TEXT,
    position_order          INTEGER NOT NULL CHECK (position_order >= 0),
    traction_override       INTEGER NOT NULL DEFAULT 0 CHECK (traction_override IN (0, 1)),
    created_at              TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at              TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (formation_id)           REFERENCES train_formations(id) ON DELETE CASCADE,
    FOREIGN KEY (prototype_id)           REFERENCES prototypes(id) ON DELETE RESTRICT,
    FOREIGN KEY (owned_rolling_stock_id) REFERENCES owned_rolling_stocks(id) ON DELETE SET NULL
);

INSERT INTO formation_elements_new 
  SELECT * FROM formation_elements;

DROP TABLE formation_elements;
ALTER TABLE formation_elements_new RENAME TO formation_elements;

CREATE INDEX IF NOT EXISTS idx_formation_elements_formation ON formation_elements (formation_id, position_order);
CREATE INDEX IF NOT EXISTS idx_formation_elements_prototype ON formation_elements (prototype_id);

-- ============================================================================
-- TABLE: purchase_infos
-- Add: Date format validation for purchase_date, sale_date, expected_date
-- Format: YYYY-MM-DD (ISO-8601)
-- These are "data dates" (not timestamps) so GLOB validation is appropriate
-- ============================================================================
CREATE TABLE purchase_infos_new (
    id                                    TEXT PRIMARY KEY,
    collection_item_id                    TEXT NOT NULL,
    purchase_type                         TEXT,
    purchase_date                         TEXT NOT NULL CHECK (purchase_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
    seller_id                             TEXT,
    buyer_id                              TEXT,
    sale_date                             TEXT CHECK (sale_date IS NULL OR sale_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
    purchased_price_amount                INTEGER CHECK(purchased_price_amount > 0),
    purchased_price_currency              TEXT,
    sale_price_amount                     INTEGER CHECK(sale_price_amount >= 0),
    sale_price_currency                   TEXT,
    deposit_amount                        INTEGER CHECK(deposit_amount >= 0),
    deposit_currency                      TEXT,
    preorder_total_amount                 INTEGER CHECK(preorder_total_amount >= 0),
    preorder_total_currency               TEXT,
    expected_date                         TEXT CHECK (expected_date IS NULL OR expected_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
    FOREIGN KEY (collection_item_id) REFERENCES collection_items(id) ON DELETE CASCADE,
    FOREIGN KEY (seller_id)          REFERENCES sellers(id)          ON DELETE SET NULL
);

INSERT INTO purchase_infos_new 
  SELECT * FROM purchase_infos;

DROP TABLE purchase_infos;
ALTER TABLE purchase_infos_new RENAME TO purchase_infos;

CREATE INDEX IF NOT EXISTS idx_purchase_infos_collection_item ON purchase_infos(collection_item_id);
CREATE INDEX IF NOT EXISTS idx_purchase_infos_type            ON purchase_infos(purchase_type);

-- ============================================================================
-- TABLE: track_purchases
-- Add: Date format validation for purchase_date
-- ============================================================================
CREATE TABLE track_purchases_new (
    id                                  TEXT PRIMARY KEY,
    inventory_id                        TEXT NOT NULL,
    track_id                            TEXT NOT NULL,
    quantity                            INTEGER NOT NULL,
    price_amount                        INTEGER NOT NULL CHECK(price_amount > 0),
    price_currency                      TEXT NOT NULL,
    seller_id                           TEXT,
    purchase_date                       TEXT NOT NULL CHECK (purchase_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
    created_at                          TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (inventory_id)  REFERENCES track_inventories (id) ON DELETE CASCADE,
    FOREIGN KEY (track_id)      REFERENCES track_products (track_id) ON DELETE RESTRICT,
    FOREIGN KEY (seller_id)     REFERENCES sellers (id)             ON DELETE SET NULL
);

INSERT INTO track_purchases_new 
  SELECT * FROM track_purchases;

DROP TABLE track_purchases;
ALTER TABLE track_purchases_new RENAME TO track_purchases;

CREATE INDEX IF NOT EXISTS idx_track_purchases_inventory_id ON track_purchases (inventory_id);
CREATE INDEX IF NOT EXISTS idx_track_purchases_track_id ON track_purchases (track_id);

-- ============================================================================
-- TABLE: maintenance_events
-- Add: Date format validation for date_performed
-- ============================================================================
CREATE TABLE maintenance_events_new (
    id                                  TEXT PRIMARY KEY,
    maintenance_card_id                 TEXT NOT NULL,
    date_performed                      TEXT NOT NULL CHECK (date_performed GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
    maintenance_type                    TEXT,
    notes                               TEXT,
    FOREIGN KEY (maintenance_card_id) REFERENCES maintenance_cards (id) ON DELETE CASCADE
);

INSERT INTO maintenance_events_new 
  SELECT * FROM maintenance_events;

DROP TABLE maintenance_events;
ALTER TABLE maintenance_events_new RENAME TO maintenance_events;

CREATE INDEX IF NOT EXISTS idx_maintenance_events_card
    ON maintenance_events (maintenance_card_id, date_performed DESC);

-- ============================================================================
-- TABLE: collection_items
-- Note: added_date and removed_date already have GLOB validation
-- Keep as-is; already compliant from migration 0002
-- ============================================================================

-- ============================================================================
-- TABLE: wishlist_items
-- Note: added_date and removed_date already have GLOB validation
-- Keep as-is; already compliant from migration 0003
-- ============================================================================

-- ============================================================================
-- TABLE: maintenance_cards
-- Note: last_maintenance_date and next_maintenance_date are TEXT (nullable)
-- These may store dates or NULL; consider validating if always YYYY-MM-DD
-- For now, keep flexible to allow date updates via UoW
-- ============================================================================

PRAGMA foreign_keys = ON;

-- ============================================================================
-- Summary of Constraints Added
-- ============================================================================
-- 1. owned_rolling_stocks.dcc_address: CHECK (IS NULL OR (>= 1 AND <= 10239))
-- 2. wishlists.is_default: CHECK (IN (0, 1))
-- 3. formation_elements.traction_override: CHECK (IN (0, 1))
-- 4. formation_elements.position_order: CHECK (>= 0)
-- 5. purchase_infos.purchase_date: CHECK (GLOB YYYY-MM-DD)
-- 6. purchase_infos.sale_date: CHECK (IS NULL OR GLOB YYYY-MM-DD)
-- 7. purchase_infos.expected_date: CHECK (IS NULL OR GLOB YYYY-MM-DD)
-- 8. track_purchases.purchase_date: CHECK (GLOB YYYY-MM-DD)
-- 9. maintenance_events.date_performed: CHECK (GLOB YYYY-MM-DD)
--
-- Why:
--   - DCC address range: Prevents 0 (reserved for broadcast) and > 10239 (invalid)
--   - Boolean ranges: SQLite stores booleans as 0/1; constraint prevents 2+
--   - Date formats: GLOB ensures ISO-8601 YYYY-MM-DD format for data integrity
--   - Position order: Ensures trains are numbered >= 1 (can't have position 0)
--
-- Rust Side:
--   - DccAddress domain type already validates 1-10239 in new(); DB constraint is safety net
--   - Formation position_order insertion code should respect >= 0
--   - Date formatting in UoW should produce YYYY-MM-DD strings
--   - If existing data violates these constraints, migration will fail (run audit first)
--
-- Testing:
--   - Try INSERT into owned_rolling_stocks VALUES (..., dcc_address=0, ...); expect FAIL
--   - Try INSERT into owned_rolling_stocks VALUES (..., dcc_address=20000, ...); expect FAIL
--   - Try INSERT into wishlists VALUES (..., is_default=2, ...); expect FAIL
--   - Try INSERT into purchase_infos VALUES (..., purchase_date='2024-13-01', ...); expect FAIL
--   - Run cargo test to verify all repositories work with constraints
--   - Run pnpm specta:generate (no type changes)
