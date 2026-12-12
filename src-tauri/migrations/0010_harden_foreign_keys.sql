-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

-- Migration 0010: Harden Foreign Keys
-- Purpose: Change destructive CASCADE deletes to RESTRICT to prevent silent data loss
-- Timeline: Can be run in-place since we're pre-release (no production data)
-- Risk: This migration rewrites 6 tables; foreign_keys pragma is ON during the entire migration

-- Principle: For a local-first collection management app:
-- - Catalog deletes (manufacturer, company, model) should FAIL if dependent data exists (RESTRICT)
-- - Collection deletes should preserve collection items but reject until manually cleaned (RESTRICT)
-- - Only leaf-node deletes (translations, audit events) should cascade (or be managed by UoW)

PRAGMA foreign_keys = OFF;

-- ============================================================================
-- TABLE: railway_models
-- Current: manufacturer_id ON DELETE CASCADE → deletes all models when manufacturer deleted
-- Change: manufacturer_id ON DELETE RESTRICT → prevents accidental deletion
-- ============================================================================
CREATE TABLE railway_models_new (
    id                                   TEXT PRIMARY KEY,
    manufacturer_id                      TEXT NOT NULL,
    product_code                         TEXT NOT NULL,
    power_method                         TEXT NOT NULL,
    scale                                TEXT NOT NULL,
    epoch                                TEXT NOT NULL,
    category                             TEXT NOT NULL,
    delivery_date                        TEXT,
    availability_status                  TEXT,
    created_at                           TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at                           TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version                              INTEGER NOT NULL DEFAULT 0,
    FOREIGN KEY (manufacturer_id) REFERENCES manufacturers (id) ON DELETE RESTRICT
);

INSERT INTO railway_models_new 
  SELECT * FROM railway_models;

DROP TABLE railway_models;
ALTER TABLE railway_models_new RENAME TO railway_models;

CREATE INDEX IF NOT EXISTS idx_railway_model_product_code ON railway_models (product_code);

-- ============================================================================
-- TABLE: decoders
-- Current: manufacturer_id ON DELETE CASCADE
-- Change: manufacturer_id ON DELETE RESTRICT
-- ============================================================================
CREATE TABLE decoders_new (
  id                                    TEXT PRIMARY KEY,
  manufacturer_id                       TEXT NOT NULL,
  product_code                          TEXT,
  decoder_type                          TEXT NOT NULL,
  protocol                              TEXT NOT NULL,
  decoder_interface                     TEXT NOT NULL,
  version                               INTEGER NOT NULL DEFAULT 0,
  FOREIGN KEY (manufacturer_id) REFERENCES manufacturers(id) ON DELETE RESTRICT
);

INSERT INTO decoders_new 
  SELECT * FROM decoders;

DROP TABLE decoders;
ALTER TABLE decoders_new RENAME TO decoders;

-- ============================================================================
-- TABLE: track_products
-- Current: manufacturer_id ON DELETE CASCADE
-- Change: manufacturer_id ON DELETE RESTRICT
-- ============================================================================
CREATE TABLE track_products_new (
    id                                  TEXT PRIMARY KEY,
    track_id                            TEXT NOT NULL UNIQUE,
    manufacturer_id                     TEXT NOT NULL,
    product_code                        TEXT NOT NULL,
    with_roadbed                        INTEGER NOT NULL CHECK(with_roadbed IN (0,1)) DEFAULT 0,
    length_mm                           INTEGER,
    radius_mm                           INTEGER,
    track_code                          TEXT,
    track_type                          TEXT,
    created_at                          TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at                          TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version                             INTEGER NOT NULL DEFAULT 0,
    FOREIGN KEY (manufacturer_id) REFERENCES manufacturers (id) ON DELETE RESTRICT
);

INSERT INTO track_products_new 
  SELECT * FROM track_products;

DROP TABLE track_products;
ALTER TABLE track_products_new RENAME TO track_products;

CREATE INDEX IF NOT EXISTS idx_track_products_manufacturer_product_code ON track_products (manufacturer_id, product_code);

-- ============================================================================
-- TABLE: rolling_stocks
-- Current: 
--   - railway_model_id ON DELETE CASCADE
--   - railway_company_id ON DELETE CASCADE
-- Change: Both to ON DELETE RESTRICT
-- ============================================================================
CREATE TABLE rolling_stocks_new (
    id                                   TEXT PRIMARY KEY,
    railway_model_id                     TEXT NOT NULL,
    category                             TEXT NOT NULL,
    railway_company_id                   TEXT NOT NULL,
    series_code                          TEXT NOT NULL,
    prototype_id                         TEXT,
    series                               TEXT,
    road_number                          TEXT,
    friendly_name                        TEXT,
    depot                                TEXT,
    livery                               TEXT,
    electric_multiple_unit_type          TEXT,
    freight_car_type                     TEXT,
    locomotive_type                      TEXT,
    passenger_car_type                   TEXT,
    railcar_type                         TEXT,
    service_level                        TEXT,
    length_inches                        REAL,
    length_millimeters                   REAL,
    technical_minimum_radius_mm          REAL,
    technical_coupling_socket            TEXT,
    technical_coupling_close_couplers    TEXT,
    technical_coupling_digital_shunting  TEXT,
    technical_flywheel_fitted            TEXT,
    technical_body_shell                 TEXT,
    technical_chassis                    TEXT,
    technical_interior_lights            TEXT,
    technical_lights                     TEXT,
    technical_sprung_buffers             TEXT,
    dcc_interface                        TEXT,
    control                              TEXT,
    is_dummy                             INTEGER NOT NULL CHECK (is_dummy IN (0, 1)) DEFAULT 0,
    FOREIGN KEY (prototype_id)       REFERENCES prototypes (id) ON DELETE SET NULL,
    FOREIGN KEY (railway_model_id)   REFERENCES railway_models (id) ON DELETE RESTRICT,
    FOREIGN KEY (railway_company_id) REFERENCES railway_companies (id) ON DELETE RESTRICT
);

INSERT INTO rolling_stocks_new 
  SELECT * FROM rolling_stocks;

DROP TABLE rolling_stocks;
ALTER TABLE rolling_stocks_new RENAME TO rolling_stocks;

CREATE INDEX IF NOT EXISTS idx_rolling_stock_road_number       ON rolling_stocks (road_number);
CREATE INDEX IF NOT EXISTS idx_rolling_stock_railway_model_id  ON rolling_stocks (railway_model_id);
CREATE INDEX IF NOT EXISTS idx_rolling_stock_prototype_id      ON rolling_stocks (prototype_id);

-- ============================================================================
-- TABLE: owned_rolling_stocks
-- Current: collection_item_id ON DELETE CASCADE → 🔴 CRITICAL
--   When a collection item is removed, the entire DCC setup (address, decoder, coupler) is destroyed!
-- Change: collection_item_id ON DELETE RESTRICT
--   Forces explicit cleanup before item removal via UoW pattern
-- ============================================================================
CREATE TABLE owned_rolling_stocks_new (
    id                                    TEXT PRIMARY KEY,
    collection_item_id                    TEXT NOT NULL,
    rolling_stock_id                      TEXT,
    notes                                 TEXT,
    dcc_address                           INTEGER,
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

PRAGMA foreign_keys = ON;

-- ============================================================================
-- Summary of Changes
-- ============================================================================
-- 1. railway_models.manufacturer_id:          CASCADE → RESTRICT
-- 2. decoders.manufacturer_id:                CASCADE → RESTRICT
-- 3. track_products.manufacturer_id:          CASCADE → RESTRICT
-- 4. rolling_stocks.railway_model_id:         CASCADE → RESTRICT
-- 5. rolling_stocks.railway_company_id:       CASCADE → RESTRICT
-- 6. owned_rolling_stocks.collection_item_id: CASCADE → RESTRICT (CRITICAL FIX)
--
-- Why:
--   - Catalog data (models, decoders, tracks) should never silently delete when
--     a manufacturer or company is deleted. RESTRICT forces explicit cleanup.
--   - DCC configuration should never be destroyed when removing an item from
--     a collection. RESTRICT ensures the user must explicitly clean up before removal.
--
-- Testing:
--   - Try to DELETE FROM manufacturers; should fail with FK constraint violation
--   - Verify existing data has no orphaned foreign keys
--   - Run cargo test to verify all repositories still work
--   - Run pnpm specta:generate (no type changes)
