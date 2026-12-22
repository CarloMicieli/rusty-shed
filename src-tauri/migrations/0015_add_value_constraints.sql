-- no-transaction
-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

-- Limits the columns with a fixed set of values to those the application knows, links the
-- buyers and the coupler manufacturers to their tables, and keeps one purchase per item.
--
-- SQLite can only add constraints by building the tables again. Dropping a table deletes the
-- rows that refer to it, unless foreign keys are off, which has no effect in a transaction:
-- hence the first line, which leaves the transaction to this script.
PRAGMA foreign_keys = OFF;

BEGIN IMMEDIATE;

-- What could not be kept as it was, so that nothing is lost.
CREATE TABLE replaced_values
(
    table_name  TEXT NOT NULL,
    row_id      TEXT NOT NULL,
    column_name TEXT NOT NULL,
    value       TEXT NOT NULL,
    replaced_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- The known values, by the spellings they may have been stored with.
CREATE TEMP TABLE known_values
(
    kind     TEXT NOT NULL,
    spelling TEXT NOT NULL,
    value    TEXT NOT NULL,
    PRIMARY KEY (kind, spelling)
);

INSERT INTO known_values (kind, spelling, value)
VALUES
    ('category', 'LOCOMOTIVES', 'LOCOMOTIVES'),
    ('category', 'TRAIN_SETS', 'TRAIN_SETS'),
    ('category', 'STARTER_SETS', 'STARTER_SETS'),
    ('category', 'FREIGHT_CARS', 'FREIGHT_CARS'),
    ('category', 'PASSENGER_CARS', 'PASSENGER_CARS'),
    ('category', 'ELECTRIC_MULTIPLE_UNITS', 'ELECTRIC_MULTIPLE_UNITS'),
    ('category', 'RAILCARS', 'RAILCARS'),
    ('category', 'LOCOMOTIVE', 'LOCOMOTIVES'),
    ('category', 'TRAIN_SET', 'TRAIN_SETS'),
    ('category', 'STARTER_SET', 'STARTER_SETS'),
    ('category', 'FREIGHT_CAR', 'FREIGHT_CARS'),
    ('category', 'PASSENGER_CAR', 'PASSENGER_CARS'),
    ('category', 'ELECTRIC_MULTIPLE_UNIT', 'ELECTRIC_MULTIPLE_UNITS'),
    ('category', 'RAILCAR', 'RAILCARS'),
    ('rolling stock', 'LOCOMOTIVE', 'LOCOMOTIVE'),
    ('rolling stock', 'FREIGHT_CAR', 'FREIGHT_CAR'),
    ('rolling stock', 'PASSENGER_CAR', 'PASSENGER_CAR'),
    ('rolling stock', 'ELECTRIC_MULTIPLE_UNIT', 'ELECTRIC_MULTIPLE_UNIT'),
    ('rolling stock', 'RAILCAR', 'RAILCAR'),
    ('rolling stock', 'LOCOMOTIVES', 'LOCOMOTIVE'),
    ('rolling stock', 'FREIGHT_CARS', 'FREIGHT_CAR'),
    ('rolling stock', 'PASSENGER_CARS', 'PASSENGER_CAR'),
    ('rolling stock', 'ELECTRIC_MULTIPLE_UNITS', 'ELECTRIC_MULTIPLE_UNIT'),
    ('rolling stock', 'RAILCARS', 'RAILCAR'),
    ('scale', 'H0', 'H0'),
    ('scale', 'H0M', 'H0m'),
    ('scale', 'H0E', 'H0e'),
    ('scale', 'N', 'N'),
    ('scale', 'TT', 'TT'),
    ('scale', 'Z', 'Z'),
    ('scale', 'G', 'G'),
    ('scale', '1', '1'),
    ('scale', '0', '0'),
    ('scale', '00', '00'),
    ('scale', 'SCALE1', '1'),
    ('scale', 'SCALE0', '0'),
    ('scale', 'SCALE00', '00'),
    ('scale', 'SCALE_1', '1'),
    ('scale', 'SCALE_0', '0'),
    ('scale', 'SCALE_00', '00'),
    ('scale', 'H0_M', 'H0m'),
    ('scale', 'H0_E', 'H0e'),
    ('power method', 'AC', 'AC'),
    ('power method', 'DC', 'DC'),
    ('power method', 'TRIX_EXPRESS', 'TRIX_EXPRESS'),
    ('availability', 'ANNOUNCED', 'ANNOUNCED'),
    ('availability', 'AVAILABLE', 'AVAILABLE'),
    ('availability', 'CANCELLED', 'CANCELLED'),
    ('availability', 'DISCONTINUED', 'DISCONTINUED'),
    ('manufacturer status', 'ACTIVE', 'ACTIVE'),
    ('manufacturer status', 'MERGED', 'MERGED'),
    ('manufacturer status', 'OUT_OF_BUSINESS', 'OUT_OF_BUSINESS'),
    ('railway status', 'ACTIVE', 'ACTIVE'),
    ('railway status', 'INACTIVE', 'INACTIVE'),
    ('railway status', 'MERGED', 'MERGED'),
    ('seller type', 'SHOP', 'SHOP'),
    ('seller type', 'PRIVATE', 'PRIVATE'),
    ('seller type', 'MARKETPLACE', 'MARKETPLACE'),
    ('seller type', 'DISTRIBUTOR', 'DISTRIBUTOR'),
    ('wishlist status', 'WANTED', 'WANTED'),
    ('wishlist status', 'ON_ORDER', 'ON_ORDER'),
    ('wishlist status', 'PURCHASED', 'PURCHASED'),
    ('wishlist status', 'IGNORED', 'IGNORED'),
    ('wishlist status', 'PENDING', 'WANTED'),
    ('wishlist priority', 'LOW', 'LOW'),
    ('wishlist priority', 'NORMAL', 'NORMAL'),
    ('wishlist priority', 'HIGH', 'HIGH'),
    ('wishlist priority', 'MEDIUM', 'NORMAL'),
    ('purchase type', 'PURCHASED', 'PURCHASED'),
    ('purchase type', 'SOLD', 'SOLD'),
    ('purchase type', 'PREORDER', 'PREORDER'),
    ('purchase type', 'PRE_ORDERED', 'PREORDER'),
    ('purchase type', 'PREORDERED', 'PREORDER'),
    ('currency', 'EUR', 'EUR'),
    ('currency', 'USD', 'USD'),
    ('currency', 'GBP', 'GBP'),
    ('currency', 'JPY', 'JPY'),
    ('scenery scale', 'H0', 'H0'),
    ('scenery scale', 'H0M', 'H0m'),
    ('scenery scale', 'H0E', 'H0e'),
    ('scenery scale', 'N', 'N'),
    ('scenery scale', 'TT', 'TT'),
    ('scenery scale', 'Z', 'Z'),
    ('scenery scale', 'G', 'G'),
    ('scenery scale', '1', '1'),
    ('scenery scale', '0', '0'),
    ('scenery scale', '00', '00'),
    ('scenery scale', 'NEUTRAL', 'NEUTRAL'),
    ('scenery scale', 'SCALE1', '1'),
    ('scenery scale', 'SCALE0', '0'),
    ('scenery scale', 'SCALE00', '00'),
    ('scenery scale', 'SCALE_1', '1'),
    ('scenery scale', 'SCALE_0', '0'),
    ('scenery scale', 'SCALE_00', '00'),
    ('scenery scale', 'H0_M', 'H0m'),
    ('scenery scale', 'H0_E', 'H0e');

INSERT INTO replaced_values (table_name, row_id, column_name, value)
SELECT 'manufacturers', id, 'status', status
FROM manufacturers
WHERE status IS NOT NULL
  AND UPPER(TRIM(status)) NOT IN (SELECT spelling FROM known_values WHERE kind = 'manufacturer status')
UNION ALL
SELECT 'railway_companies', id, 'status', status
FROM railway_companies
WHERE status IS NOT NULL
  AND UPPER(TRIM(status)) NOT IN (SELECT spelling FROM known_values WHERE kind = 'railway status')
UNION ALL
SELECT 'sellers', id, 'type', type
FROM sellers
WHERE type IS NOT NULL
  AND UPPER(TRIM(type)) NOT IN (SELECT spelling FROM known_values WHERE kind = 'seller type')
UNION ALL
SELECT 'railway_models', id, 'power_method', power_method
FROM railway_models
WHERE power_method IS NOT NULL
  AND UPPER(TRIM(power_method)) NOT IN (SELECT spelling FROM known_values WHERE kind = 'power method')
UNION ALL
SELECT 'railway_models', id, 'scale', scale
FROM railway_models
WHERE scale IS NOT NULL
  AND UPPER(TRIM(scale)) NOT IN (SELECT spelling FROM known_values WHERE kind = 'scale')
UNION ALL
SELECT 'railway_models', id, 'category', category
FROM railway_models
WHERE category IS NOT NULL
  AND UPPER(TRIM(category)) NOT IN (SELECT spelling FROM known_values WHERE kind = 'category')
UNION ALL
SELECT 'railway_models', id, 'availability_status', availability_status
FROM railway_models
WHERE availability_status IS NOT NULL
  AND UPPER(TRIM(availability_status)) NOT IN (SELECT spelling FROM known_values WHERE kind = 'availability')
UNION ALL
SELECT 'rolling_stocks', id, 'category', category
FROM rolling_stocks
WHERE category IS NOT NULL
  AND UPPER(TRIM(category)) NOT IN (SELECT spelling FROM known_values WHERE kind = 'rolling stock')
UNION ALL
SELECT 'collections', id, 'total_value_currency', total_value_currency
FROM collections
WHERE total_value_currency IS NOT NULL
  AND UPPER(TRIM(total_value_currency)) NOT IN (SELECT spelling FROM known_values WHERE kind = 'currency')
UNION ALL
SELECT 'purchase_infos', id, 'purchase_type', purchase_type
FROM purchase_infos
WHERE purchase_type IS NOT NULL
  AND UPPER(TRIM(purchase_type)) NOT IN (SELECT spelling FROM known_values WHERE kind = 'purchase type')
UNION ALL
SELECT 'purchase_infos', id, 'purchased_price_currency', purchased_price_currency
FROM purchase_infos
WHERE purchased_price_currency IS NOT NULL
  AND UPPER(TRIM(purchased_price_currency)) NOT IN (SELECT spelling FROM known_values WHERE kind = 'currency')
UNION ALL
SELECT 'purchase_infos', id, 'sale_price_currency', sale_price_currency
FROM purchase_infos
WHERE sale_price_currency IS NOT NULL
  AND UPPER(TRIM(sale_price_currency)) NOT IN (SELECT spelling FROM known_values WHERE kind = 'currency')
UNION ALL
SELECT 'purchase_infos', id, 'deposit_currency', deposit_currency
FROM purchase_infos
WHERE deposit_currency IS NOT NULL
  AND UPPER(TRIM(deposit_currency)) NOT IN (SELECT spelling FROM known_values WHERE kind = 'currency')
UNION ALL
SELECT 'purchase_infos', id, 'preorder_total_currency', preorder_total_currency
FROM purchase_infos
WHERE preorder_total_currency IS NOT NULL
  AND UPPER(TRIM(preorder_total_currency)) NOT IN (SELECT spelling FROM known_values WHERE kind = 'currency')
UNION ALL
SELECT 'wishlist_items', id, 'priority', priority
FROM wishlist_items
WHERE priority IS NOT NULL
  AND UPPER(TRIM(priority)) NOT IN (SELECT spelling FROM known_values WHERE kind = 'wishlist priority')
UNION ALL
SELECT 'wishlist_items', id, 'status', status
FROM wishlist_items
WHERE status IS NOT NULL
  AND UPPER(TRIM(status)) NOT IN (SELECT spelling FROM known_values WHERE kind = 'wishlist status')
UNION ALL
SELECT 'wishlist_items', id, 'desired_price_currency', desired_price_currency
FROM wishlist_items
WHERE desired_price_currency IS NOT NULL
  AND UPPER(TRIM(desired_price_currency)) NOT IN (SELECT spelling FROM known_values WHERE kind = 'currency')
UNION ALL
SELECT 'wishlist_items', id, 'purchased_price_currency', purchased_price_currency
FROM wishlist_items
WHERE purchased_price_currency IS NOT NULL
  AND UPPER(TRIM(purchased_price_currency)) NOT IN (SELECT spelling FROM known_values WHERE kind = 'currency')
UNION ALL
SELECT 'track_purchases', id, 'price_currency', price_currency
FROM track_purchases
WHERE price_currency IS NOT NULL
  AND UPPER(TRIM(price_currency)) NOT IN (SELECT spelling FROM known_values WHERE kind = 'currency')
UNION ALL
SELECT 'scenery_products', id, 'scale', scale
FROM scenery_products
WHERE scale IS NOT NULL
  AND UPPER(TRIM(scale)) NOT IN (SELECT spelling FROM known_values WHERE kind = 'scenery scale')
UNION ALL
SELECT 'scenery_purchases', id, 'price_currency', price_currency
FROM scenery_purchases
WHERE price_currency IS NOT NULL
  AND UPPER(TRIM(price_currency)) NOT IN (SELECT spelling FROM known_values WHERE kind = 'currency')
UNION ALL
SELECT 'budget_config', id, 'currency', currency
FROM budget_config
WHERE currency IS NOT NULL
  AND UPPER(TRIM(currency)) NOT IN (SELECT spelling FROM known_values WHERE kind = 'currency')
UNION ALL
SELECT 'extra_budgets', id, 'currency', currency
FROM extra_budgets
WHERE currency IS NOT NULL
  AND UPPER(TRIM(currency)) NOT IN (SELECT spelling FROM known_values WHERE kind = 'currency')
UNION ALL
SELECT 'maintenance_cards', id, 'last_maintenance_date', last_maintenance_date
FROM maintenance_cards
WHERE last_maintenance_date IS NOT NULL
  AND SUBSTR(last_maintenance_date, 1, 10) NOT GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'
UNION ALL
SELECT 'maintenance_cards', id, 'next_maintenance_date', next_maintenance_date
FROM maintenance_cards
WHERE next_maintenance_date IS NOT NULL
  AND SUBSTR(next_maintenance_date, 1, 10) NOT GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]';

-- Of several purchases of an item, the sale tells the most, then the latest purchase.
CREATE TEMP TABLE kept_purchases AS
SELECT id
FROM (SELECT id,
             ROW_NUMBER() OVER (
                 PARTITION BY collection_item_id
                 ORDER BY CASE UPPER(purchase_type) WHEN 'SOLD' THEN 0 WHEN 'PURCHASED' THEN 1 ELSE 2 END,
                     purchase_date DESC,
                     rowid DESC
                 ) AS position
      FROM purchase_infos)
WHERE position = 1;

INSERT INTO replaced_values (table_name, row_id, column_name, value)
SELECT 'purchase_infos',
       id,
       'collection_item_id',
       json_object('collection_item_id', collection_item_id,
                   'purchase_type', purchase_type,
                   'purchase_date', purchase_date,
                   'seller_id', seller_id,
                   'buyer_id', buyer_id,
                   'sale_date', sale_date,
                   'purchased_price_amount', purchased_price_amount,
                   'purchased_price_currency', purchased_price_currency,
                   'sale_price_amount', sale_price_amount,
                   'sale_price_currency', sale_price_currency,
                   'deposit_amount', deposit_amount,
                   'deposit_currency', deposit_currency,
                   'preorder_total_amount', preorder_total_amount,
                   'preorder_total_currency', preorder_total_currency,
                   'expected_date', expected_date)
FROM purchase_infos
WHERE id NOT IN (SELECT id FROM kept_purchases);

-- The buyer was free text: a name or an id. One that is not among the sellers is moved to the
-- notes of the item.
CREATE TEMP TABLE buyers AS
SELECT p.id,
       p.collection_item_id,
       TRIM(p.buyer_id) AS buyer,
       COALESCE((SELECT s.id FROM sellers s WHERE s.id = TRIM(p.buyer_id)),
                (SELECT s.id FROM sellers s WHERE LOWER(s.name) = LOWER(TRIM(p.buyer_id)) ORDER BY s.rowid LIMIT 1)
       ) AS seller_id
FROM purchase_infos p
WHERE TRIM(COALESCE(p.buyer_id, '')) <> ''
  AND p.id IN (SELECT id FROM kept_purchases);

UPDATE collection_items
SET notes = COALESCE(NULLIF(collection_items.notes, '') || CHAR(10), '') || 'Buyer: ' || buyers.buyer
FROM buyers
WHERE buyers.collection_item_id = collection_items.id
  AND buyers.seller_id IS NULL;

-- manufacturers
CREATE TABLE new_manufacturers
(
    id                      TEXT PRIMARY KEY,
    name                    TEXT    NOT NULL,
    registered_company_name TEXT,
    status                  TEXT    NOT NULL DEFAULT 'ACTIVE'
        CHECK (status IN ('ACTIVE', 'MERGED', 'OUT_OF_BUSINESS')),
    street_address          TEXT,
    extended_address        TEXT,
    city                    TEXT,
    state_region            TEXT,
    postal_code             TEXT,
    country_code            TEXT,
    website_url             TEXT,
    is_system_seeded        INTEGER NOT NULL DEFAULT 0 CHECK (is_system_seeded IN (0, 1)),
    created_at              TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at              TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version                 INTEGER NOT NULL DEFAULT 0
);

INSERT INTO new_manufacturers
    (id, name, registered_company_name, status, street_address, extended_address, city, state_region, postal_code, country_code, website_url, is_system_seeded, created_at, updated_at, version)
SELECT id,
       name,
       registered_company_name,
       COALESCE((SELECT value FROM known_values WHERE kind = 'manufacturer status' AND spelling = UPPER(TRIM(status))), 'ACTIVE'),
       street_address,
       extended_address,
       city,
       state_region,
       postal_code,
       country_code,
       website_url,
       is_system_seeded,
       created_at,
       updated_at,
       version
FROM manufacturers
ORDER BY rowid;

DROP TABLE manufacturers;

ALTER TABLE new_manufacturers
    RENAME TO manufacturers;

CREATE UNIQUE INDEX idx_manufacturers_name ON manufacturers (LOWER(name));

-- railway_companies
CREATE TABLE new_railway_companies
(
    id                      TEXT PRIMARY KEY,
    name                    TEXT    NOT NULL,
    registered_company_name TEXT,
    country_code            TEXT,
    status                  TEXT
        CHECK (status IN ('ACTIVE', 'INACTIVE', 'MERGED')),
    operating_since         TEXT,
    operating_until         TEXT,
    created_at              TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at              TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version                 INTEGER NOT NULL DEFAULT 0
);

INSERT INTO new_railway_companies
    (id, name, registered_company_name, country_code, status, operating_since, operating_until, created_at, updated_at, version)
SELECT id,
       name,
       registered_company_name,
       country_code,
       (SELECT value FROM known_values WHERE kind = 'railway status' AND spelling = UPPER(TRIM(status))),
       operating_since,
       operating_until,
       created_at,
       updated_at,
       version
FROM railway_companies
ORDER BY rowid;

DROP TABLE railway_companies;

ALTER TABLE new_railway_companies
    RENAME TO railway_companies;

CREATE UNIQUE INDEX idx_railway_companies_name ON railway_companies (LOWER(name));

-- sellers
CREATE TABLE new_sellers
(
    id               TEXT PRIMARY KEY NOT NULL,
    name             TEXT    NOT NULL,
    type             TEXT    NOT NULL
        CHECK (type IN ('SHOP', 'PRIVATE', 'MARKETPLACE', 'DISTRIBUTOR')),
    email            TEXT,
    phone            TEXT,
    website_url      TEXT,
    street_address   TEXT,
    extended_address TEXT,
    city             TEXT,
    state_region     TEXT,
    postal_code      TEXT,
    country_code     TEXT,
    is_system_seeded INTEGER NOT NULL DEFAULT 0 CHECK (is_system_seeded IN (0, 1)),
    created_at       TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at       TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version          INTEGER NOT NULL DEFAULT 0
);

INSERT INTO new_sellers
    (id, name, type, email, phone, website_url, street_address, extended_address, city, state_region, postal_code, country_code, is_system_seeded, created_at, updated_at, version)
SELECT id,
       name,
       COALESCE((SELECT value FROM known_values WHERE kind = 'seller type' AND spelling = UPPER(TRIM(type))), 'SHOP'),
       email,
       phone,
       website_url,
       street_address,
       extended_address,
       city,
       state_region,
       postal_code,
       country_code,
       is_system_seeded,
       created_at,
       updated_at,
       version
FROM sellers
ORDER BY rowid;

DROP TABLE sellers;

ALTER TABLE new_sellers
    RENAME TO sellers;

CREATE INDEX idx_sellers_name ON sellers (LOWER(name));

-- railway_models
CREATE TABLE new_railway_models
(
    id                  TEXT PRIMARY KEY,
    manufacturer_id     TEXT    NOT NULL,
    product_code        TEXT    NOT NULL,
    power_method        TEXT    NOT NULL
        CHECK (power_method IN ('AC', 'DC', 'TRIX_EXPRESS')),
    scale               TEXT    NOT NULL
        CHECK (scale IN ('H0', 'H0m', 'H0e', 'N', 'TT', 'Z', 'G', '1', '0', '00')),
    epoch               TEXT    NOT NULL,
    category            TEXT    NOT NULL
        CHECK (category IN ('LOCOMOTIVES', 'TRAIN_SETS', 'STARTER_SETS', 'FREIGHT_CARS', 'PASSENGER_CARS', 'ELECTRIC_MULTIPLE_UNITS', 'RAILCARS')),
    delivery_date       TEXT,
    availability_status TEXT
        CHECK (availability_status IN ('ANNOUNCED', 'AVAILABLE', 'CANCELLED', 'DISCONTINUED')),
    created_at          TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at          TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version             INTEGER NOT NULL DEFAULT 0,
    FOREIGN KEY (manufacturer_id) REFERENCES manufacturers (id) ON DELETE RESTRICT
);

INSERT INTO new_railway_models
    (id, manufacturer_id, product_code, power_method, scale, epoch, category, delivery_date, availability_status, created_at, updated_at, version)
SELECT id,
       manufacturer_id,
       product_code,
       COALESCE((SELECT value FROM known_values WHERE kind = 'power method' AND spelling = UPPER(TRIM(power_method))), 'DC'),
       COALESCE((SELECT value FROM known_values WHERE kind = 'scale' AND spelling = UPPER(TRIM(scale))), 'H0'),
       epoch,
       COALESCE((SELECT value FROM known_values WHERE kind = 'category' AND spelling = UPPER(TRIM(category))), 'LOCOMOTIVES'),
       delivery_date,
       (SELECT value FROM known_values WHERE kind = 'availability' AND spelling = UPPER(TRIM(availability_status))),
       created_at,
       updated_at,
       version
FROM railway_models
ORDER BY rowid;

DROP TABLE railway_models;

ALTER TABLE new_railway_models
    RENAME TO railway_models;

CREATE INDEX idx_railway_models_manufacturer_product_code ON railway_models (manufacturer_id, product_code);
CREATE INDEX idx_railway_models_product_code ON railway_models (product_code);

-- rolling_stocks
CREATE TABLE new_rolling_stocks
(
    id                                  TEXT PRIMARY KEY,
    railway_model_id                    TEXT    NOT NULL,
    category                            TEXT    NOT NULL
        CHECK (category IN ('LOCOMOTIVE', 'FREIGHT_CAR', 'PASSENGER_CAR', 'ELECTRIC_MULTIPLE_UNIT', 'RAILCAR')),
    railway_company_id                  TEXT    NOT NULL,
    series_code                         TEXT    NOT NULL,
    prototype_id                        TEXT,
    series                              TEXT,
    road_number                         TEXT,
    friendly_name                       TEXT,
    depot                               TEXT,
    livery                              TEXT,
    electric_multiple_unit_type         TEXT,
    freight_car_type                    TEXT,
    locomotive_type                     TEXT,
    passenger_car_type                  TEXT,
    railcar_type                        TEXT,
    service_level                       TEXT,
    length_inches                       REAL,
    length_millimeters                  REAL,
    technical_minimum_radius_mm         REAL,
    technical_coupling_socket           TEXT,
    technical_coupling_close_couplers   TEXT,
    technical_coupling_digital_shunting TEXT,
    technical_flywheel_fitted           TEXT,
    technical_body_shell                TEXT,
    technical_chassis                   TEXT,
    technical_interior_lights           TEXT,
    technical_lights                    TEXT,
    technical_sprung_buffers            TEXT,
    dcc_interface                       TEXT,
    control                             TEXT,
    is_dummy                            INTEGER NOT NULL DEFAULT 0 CHECK (is_dummy IN (0, 1)),
    FOREIGN KEY (prototype_id) REFERENCES prototypes (id) ON DELETE SET NULL,
    FOREIGN KEY (railway_model_id) REFERENCES railway_models (id) ON DELETE RESTRICT,
    FOREIGN KEY (railway_company_id) REFERENCES railway_companies (id) ON DELETE RESTRICT
);

INSERT INTO new_rolling_stocks
    (id, railway_model_id, category, railway_company_id, series_code, prototype_id, series, road_number, friendly_name, depot, livery, electric_multiple_unit_type, freight_car_type, locomotive_type, passenger_car_type, railcar_type, service_level, length_inches, length_millimeters, technical_minimum_radius_mm, technical_coupling_socket, technical_coupling_close_couplers, technical_coupling_digital_shunting, technical_flywheel_fitted, technical_body_shell, technical_chassis, technical_interior_lights, technical_lights, technical_sprung_buffers, dcc_interface, control, is_dummy)
SELECT id,
       railway_model_id,
       COALESCE((SELECT value FROM known_values WHERE kind = 'rolling stock' AND spelling = UPPER(TRIM(category))), 'LOCOMOTIVE'),
       railway_company_id,
       series_code,
       prototype_id,
       series,
       road_number,
       friendly_name,
       depot,
       livery,
       electric_multiple_unit_type,
       freight_car_type,
       locomotive_type,
       passenger_car_type,
       railcar_type,
       service_level,
       length_inches,
       length_millimeters,
       technical_minimum_radius_mm,
       technical_coupling_socket,
       technical_coupling_close_couplers,
       technical_coupling_digital_shunting,
       technical_flywheel_fitted,
       technical_body_shell,
       technical_chassis,
       technical_interior_lights,
       technical_lights,
       technical_sprung_buffers,
       dcc_interface,
       control,
       is_dummy
FROM rolling_stocks
ORDER BY rowid;

DROP TABLE rolling_stocks;

ALTER TABLE new_rolling_stocks
    RENAME TO rolling_stocks;

CREATE INDEX idx_rolling_stocks_railway_model_id ON rolling_stocks (railway_model_id);
CREATE INDEX idx_rolling_stocks_railway_company_id ON rolling_stocks (railway_company_id);
CREATE INDEX idx_rolling_stocks_prototype_id ON rolling_stocks (prototype_id);
CREATE INDEX idx_rolling_stocks_road_number ON rolling_stocks (road_number);

-- collections
CREATE TABLE new_collections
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
        CHECK (total_value_currency IN ('EUR', 'USD', 'GBP', 'JPY')),
    created_at                    TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at                    TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version                       INTEGER NOT NULL DEFAULT 0
);

INSERT INTO new_collections
    (id, name, electric_multiple_units_count, freight_cars_count, locomotives_count, passenger_cars_count, railcars_count, starter_sets_count, train_sets_count, total_value_amount, total_value_currency, created_at, updated_at, version)
SELECT id,
       name,
       electric_multiple_units_count,
       freight_cars_count,
       locomotives_count,
       passenger_cars_count,
       railcars_count,
       starter_sets_count,
       train_sets_count,
       total_value_amount,
       COALESCE((SELECT value FROM known_values WHERE kind = 'currency' AND spelling = UPPER(TRIM(total_value_currency))), 'EUR'),
       created_at,
       updated_at,
       version
FROM collections
ORDER BY rowid;

DROP TABLE collections;

ALTER TABLE new_collections
    RENAME TO collections;


-- purchase_infos
CREATE TABLE new_purchase_infos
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
        CHECK (purchased_price_currency IN ('EUR', 'USD', 'GBP', 'JPY')),
    sale_price_amount        INTEGER CHECK (sale_price_amount >= 0),
    sale_price_currency      TEXT
        CHECK (sale_price_currency IN ('EUR', 'USD', 'GBP', 'JPY')),
    deposit_amount           INTEGER CHECK (deposit_amount >= 0),
    deposit_currency         TEXT
        CHECK (deposit_currency IN ('EUR', 'USD', 'GBP', 'JPY')),
    preorder_total_amount    INTEGER CHECK (preorder_total_amount >= 0),
    preorder_total_currency  TEXT
        CHECK (preorder_total_currency IN ('EUR', 'USD', 'GBP', 'JPY')),
    expected_date            TEXT CHECK (expected_date IS NULL OR expected_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
    FOREIGN KEY (collection_item_id) REFERENCES collection_items (id) ON DELETE CASCADE,
    FOREIGN KEY (seller_id) REFERENCES sellers (id) ON DELETE SET NULL,
    FOREIGN KEY (buyer_id) REFERENCES sellers (id) ON DELETE SET NULL
);

INSERT INTO new_purchase_infos
    (id, collection_item_id, purchase_type, purchase_date, seller_id, buyer_id, sale_date, purchased_price_amount, purchased_price_currency, sale_price_amount, sale_price_currency, deposit_amount, deposit_currency, preorder_total_amount, preorder_total_currency, expected_date)
SELECT id,
       collection_item_id,
       (SELECT value FROM known_values WHERE kind = 'purchase type' AND spelling = UPPER(TRIM(purchase_type))),
       purchase_date,
       seller_id,
       (SELECT buyers.seller_id FROM buyers WHERE buyers.id = purchase_infos.id),
       sale_date,
       purchased_price_amount,
       (SELECT value FROM known_values WHERE kind = 'currency' AND spelling = UPPER(TRIM(purchased_price_currency))),
       sale_price_amount,
       (SELECT value FROM known_values WHERE kind = 'currency' AND spelling = UPPER(TRIM(sale_price_currency))),
       deposit_amount,
       (SELECT value FROM known_values WHERE kind = 'currency' AND spelling = UPPER(TRIM(deposit_currency))),
       preorder_total_amount,
       (SELECT value FROM known_values WHERE kind = 'currency' AND spelling = UPPER(TRIM(preorder_total_currency))),
       expected_date
FROM purchase_infos
WHERE id IN (SELECT id FROM kept_purchases)
ORDER BY rowid;

DROP TABLE purchase_infos;

ALTER TABLE new_purchase_infos
    RENAME TO purchase_infos;

CREATE UNIQUE INDEX idx_purchase_infos_collection_item_id ON purchase_infos (collection_item_id);
CREATE INDEX idx_purchase_infos_seller_id ON purchase_infos (seller_id);
CREATE INDEX idx_purchase_infos_purchase_type ON purchase_infos (purchase_type);
CREATE INDEX idx_purchase_infos_buyer_id ON purchase_infos (buyer_id);

-- maintenance_cards
CREATE TABLE new_maintenance_cards
(
    id                     TEXT PRIMARY KEY,
    owned_rolling_stock_id TEXT    NOT NULL,
    last_maintenance_date  TEXT
        CHECK (last_maintenance_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
    next_maintenance_date  TEXT
        CHECK (next_maintenance_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
    created_at             TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at             TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version                INTEGER NOT NULL DEFAULT 0,
    FOREIGN KEY (owned_rolling_stock_id) REFERENCES owned_rolling_stocks (id) ON DELETE CASCADE
);

INSERT INTO new_maintenance_cards
    (id, owned_rolling_stock_id, last_maintenance_date, next_maintenance_date, created_at, updated_at, version)
SELECT id,
       owned_rolling_stock_id,
       CASE WHEN SUBSTR(last_maintenance_date, 1, 10) GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]' THEN SUBSTR(last_maintenance_date, 1, 10) END,
       CASE WHEN SUBSTR(next_maintenance_date, 1, 10) GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]' THEN SUBSTR(next_maintenance_date, 1, 10) END,
       created_at,
       updated_at,
       version
FROM maintenance_cards
ORDER BY rowid;

DROP TABLE maintenance_cards;

ALTER TABLE new_maintenance_cards
    RENAME TO maintenance_cards;

CREATE UNIQUE INDEX idx_maintenance_cards_owned_rolling_stock_id ON maintenance_cards (owned_rolling_stock_id);

-- wishlist_items
CREATE TABLE new_wishlist_items
(
    id                       TEXT PRIMARY KEY,
    wishlist_id              TEXT NOT NULL,
    railway_model_id         TEXT,
    priority                 TEXT NOT NULL DEFAULT 'NORMAL'
        CHECK (priority IN ('LOW', 'NORMAL', 'HIGH')),
    status                   TEXT NOT NULL DEFAULT 'WANTED'
        CHECK (status IN ('WANTED', 'ON_ORDER', 'PURCHASED', 'IGNORED')),
    desired_price_amount     INTEGER CHECK (desired_price_amount > 0),
    desired_price_currency   TEXT
        CHECK (desired_price_currency IN ('EUR', 'USD', 'GBP', 'JPY')),
    added_date               TEXT NOT NULL CHECK (added_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
    removed_date             TEXT CHECK (removed_date IS NULL OR removed_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
    notes                    TEXT,
    purchased_at             TEXT,
    purchased_price_amount   INTEGER CHECK (purchased_price_amount >= 0),
    purchased_price_currency TEXT
        CHECK (purchased_price_currency IN ('EUR', 'USD', 'GBP', 'JPY')),
    FOREIGN KEY (wishlist_id) REFERENCES wishlists (id) ON DELETE CASCADE,
    FOREIGN KEY (railway_model_id) REFERENCES railway_models (id) ON DELETE RESTRICT
);

INSERT INTO new_wishlist_items
    (id, wishlist_id, railway_model_id, priority, status, desired_price_amount, desired_price_currency, added_date, removed_date, notes, purchased_at, purchased_price_amount, purchased_price_currency)
SELECT id,
       wishlist_id,
       railway_model_id,
       COALESCE((SELECT value FROM known_values WHERE kind = 'wishlist priority' AND spelling = UPPER(TRIM(priority))), 'NORMAL'),
       COALESCE((SELECT value FROM known_values WHERE kind = 'wishlist status' AND spelling = UPPER(TRIM(status))), 'WANTED'),
       desired_price_amount,
       (SELECT value FROM known_values WHERE kind = 'currency' AND spelling = UPPER(TRIM(desired_price_currency))),
       added_date,
       removed_date,
       notes,
       purchased_at,
       purchased_price_amount,
       (SELECT value FROM known_values WHERE kind = 'currency' AND spelling = UPPER(TRIM(purchased_price_currency)))
FROM wishlist_items
ORDER BY rowid;

DROP TABLE wishlist_items;

ALTER TABLE new_wishlist_items
    RENAME TO wishlist_items;

CREATE INDEX idx_wishlist_items_wishlist_id ON wishlist_items (wishlist_id);
CREATE INDEX idx_wishlist_items_railway_model_id ON wishlist_items (railway_model_id);
CREATE INDEX idx_wishlist_items_status ON wishlist_items (status);

-- track_purchases
CREATE TABLE new_track_purchases
(
    id             TEXT PRIMARY KEY,
    inventory_id   TEXT    NOT NULL,
    track_id       TEXT    NOT NULL,
    quantity       INTEGER NOT NULL CHECK (quantity > 0),
    price_amount   INTEGER NOT NULL CHECK (price_amount > 0), -- Minor currency units
    price_currency TEXT    NOT NULL
        CHECK (price_currency IN ('EUR', 'USD', 'GBP', 'JPY')),
    seller_id      TEXT,
    purchase_date  TEXT    NOT NULL CHECK (purchase_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
    created_at     TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (inventory_id) REFERENCES track_inventories (id) ON DELETE CASCADE,
    FOREIGN KEY (track_id) REFERENCES track_products (track_id) ON DELETE RESTRICT,
    FOREIGN KEY (seller_id) REFERENCES sellers (id) ON DELETE SET NULL
);

INSERT INTO new_track_purchases
    (id, inventory_id, track_id, quantity, price_amount, price_currency, seller_id, purchase_date, created_at)
SELECT id,
       inventory_id,
       track_id,
       quantity,
       price_amount,
       COALESCE((SELECT value FROM known_values WHERE kind = 'currency' AND spelling = UPPER(TRIM(price_currency))), 'EUR'),
       seller_id,
       purchase_date,
       created_at
FROM track_purchases
ORDER BY rowid;

DROP TABLE track_purchases;

ALTER TABLE new_track_purchases
    RENAME TO track_purchases;

CREATE INDEX idx_track_purchases_inventory_id ON track_purchases (inventory_id);
CREATE INDEX idx_track_purchases_track_id ON track_purchases (track_id);
CREATE INDEX idx_track_purchases_seller_id ON track_purchases (seller_id);

-- scenery_products
CREATE TABLE new_scenery_products
(
    id              TEXT PRIMARY KEY,
    manufacturer_id TEXT NOT NULL,
    product_code    TEXT NOT NULL,
    -- A model scale, or NEUTRAL for products that fit every scale
    scale           TEXT NOT NULL
        CHECK (scale IN ('H0', 'H0m', 'H0e', 'N', 'TT', 'Z', 'G', '1', '0', '00', 'NEUTRAL')),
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

INSERT INTO new_scenery_products
    (id, manufacturer_id, product_code, scale, length_mm, width_mm, height_mm, delivery_date, created_at, updated_at, version)
SELECT id,
       manufacturer_id,
       product_code,
       COALESCE((SELECT value FROM known_values WHERE kind = 'scenery scale' AND spelling = UPPER(TRIM(scale))), 'H0'),
       length_mm,
       width_mm,
       height_mm,
       delivery_date,
       created_at,
       updated_at,
       version
FROM scenery_products
ORDER BY rowid;

DROP TABLE scenery_products;

ALTER TABLE new_scenery_products
    RENAME TO scenery_products;


-- scenery_purchases
CREATE TABLE new_scenery_purchases
(
    id             TEXT PRIMARY KEY,
    inventory_id   TEXT NOT NULL,
    scenery_id     TEXT NOT NULL,
    quantity       INTEGER NOT NULL CHECK (quantity > 0),
    price_amount   INTEGER NOT NULL CHECK (price_amount > 0), -- Minor currency units
    price_currency TEXT NOT NULL
        CHECK (price_currency IN ('EUR', 'USD', 'GBP', 'JPY')),
    seller_id      TEXT,
    purchase_date  TEXT NOT NULL CHECK (purchase_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
    created_at     TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (inventory_id) REFERENCES scenery_inventories (id) ON DELETE CASCADE,
    FOREIGN KEY (scenery_id) REFERENCES scenery_products (id) ON DELETE RESTRICT,
    FOREIGN KEY (seller_id) REFERENCES sellers (id) ON DELETE SET NULL
);

INSERT INTO new_scenery_purchases
    (id, inventory_id, scenery_id, quantity, price_amount, price_currency, seller_id, purchase_date, created_at)
SELECT id,
       inventory_id,
       scenery_id,
       quantity,
       price_amount,
       COALESCE((SELECT value FROM known_values WHERE kind = 'currency' AND spelling = UPPER(TRIM(price_currency))), 'EUR'),
       seller_id,
       purchase_date,
       created_at
FROM scenery_purchases
ORDER BY rowid;

DROP TABLE scenery_purchases;

ALTER TABLE new_scenery_purchases
    RENAME TO scenery_purchases;

CREATE INDEX idx_scenery_purchases_inventory_id ON scenery_purchases (inventory_id);
CREATE INDEX idx_scenery_purchases_scenery_id ON scenery_purchases (scenery_id);
CREATE INDEX idx_scenery_purchases_seller_id ON scenery_purchases (seller_id);

-- budget_config
CREATE TABLE new_budget_config
(
    id              INTEGER PRIMARY KEY CHECK (id = 1),
    mode            TEXT    NOT NULL CHECK (mode IN ('YEARLY', 'MONTHLY')),
    base_amount     INTEGER NOT NULL CHECK (base_amount >= 0),
    currency        TEXT    NOT NULL
        CHECK (currency IN ('EUR', 'USD', 'GBP', 'JPY')),
    last_reset_year INTEGER NOT NULL, -- When the annual reset was last performed
    created_at      TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at      TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version         INTEGER NOT NULL DEFAULT 0
);

INSERT INTO new_budget_config
    (id, mode, base_amount, currency, last_reset_year, created_at, updated_at, version)
SELECT id,
       mode,
       base_amount,
       COALESCE((SELECT value FROM known_values WHERE kind = 'currency' AND spelling = UPPER(TRIM(currency))), 'EUR'),
       last_reset_year,
       created_at,
       updated_at,
       version
FROM budget_config
ORDER BY rowid;

DROP TABLE budget_config;

ALTER TABLE new_budget_config
    RENAME TO budget_config;


-- extra_budgets
CREATE TABLE new_extra_budgets
(
    id         TEXT PRIMARY KEY,
    year       INTEGER NOT NULL CHECK (year >= 2000 AND year <= 2100),
    month      INTEGER NOT NULL CHECK (month >= 1 AND month <= 12),
    amount     INTEGER NOT NULL CHECK (amount > 0),
    currency   TEXT    NOT NULL
        CHECK (currency IN ('EUR', 'USD', 'GBP', 'JPY')),
    reason     TEXT,
    created_at TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version    INTEGER NOT NULL DEFAULT 0
);

INSERT INTO new_extra_budgets
    (id, year, month, amount, currency, reason, created_at, version)
SELECT id,
       year,
       month,
       amount,
       COALESCE((SELECT value FROM known_values WHERE kind = 'currency' AND spelling = UPPER(TRIM(currency))), 'EUR'),
       reason,
       created_at,
       version
FROM extra_budgets
ORDER BY rowid;

DROP TABLE extra_budgets;

ALTER TABLE new_extra_budgets
    RENAME TO extra_budgets;

CREATE INDEX idx_extra_budgets_year_month ON extra_budgets (year, month);

-- coupler_types
-- Two of the seeded manufacturers have a longer name in the manufacturers table. Any other one
-- that is not there is added.
CREATE TEMP TABLE coupler_manufacturers AS
SELECT names.manufacturer,
       COALESCE((SELECT m.id FROM manufacturers m WHERE LOWER(m.name) = LOWER(names.manufacturer)), names.id) AS id,
       names.full_name
FROM (SELECT DISTINCT TRIM(manufacturer) AS manufacturer,
                      CASE TRIM(manufacturer)
                          WHEN 'Hornby' THEN 'trn:manufacturer:hornby-railways'
                          WHEN 'Kadee' THEN 'trn:manufacturer:kadee-quality-products'
                          WHEN 'Märklin' THEN 'trn:manufacturer:marklin'
                          ELSE 'trn:manufacturer:' || REPLACE(LOWER(TRIM(manufacturer)), ' ', '-')
                          END AS id,
                      CASE TRIM(manufacturer)
                          WHEN 'Hornby' THEN 'Hornby Railways'
                          WHEN 'Kadee' THEN 'Kadee Quality Products'
                          ELSE TRIM(manufacturer)
                          END AS full_name
      FROM coupler_types) AS names;

INSERT INTO manufacturers (id, name)
SELECT id, MIN(full_name)
FROM coupler_manufacturers
WHERE id NOT IN (SELECT id FROM manufacturers)
GROUP BY id;

CREATE TABLE new_coupler_types
(
    id                TEXT PRIMARY KEY,
    manufacturer_id   TEXT NOT NULL,
    name              TEXT NOT NULL,
    compatible_socket TEXT NOT NULL,
    FOREIGN KEY (manufacturer_id) REFERENCES manufacturers (id) ON DELETE RESTRICT
);

INSERT INTO new_coupler_types (id, manufacturer_id, name, compatible_socket)
SELECT c.id, m.id, c.name, c.compatible_socket
FROM coupler_types c
         JOIN coupler_manufacturers m ON m.manufacturer = TRIM(c.manufacturer)
ORDER BY c.rowid;

DROP TABLE coupler_types;

ALTER TABLE new_coupler_types
    RENAME TO coupler_types;

CREATE INDEX idx_coupler_types_manufacturer_id ON coupler_types (manufacturer_id);

-- It was kept up to date, but nothing ever searched it.
DROP TABLE track_product_search_idx;

-- Items with several purchases were counted once for each.
UPDATE collections
SET total_value_amount = COALESCE((SELECT SUM(p.purchased_price_amount)
                                   FROM purchase_infos p
                                            JOIN collection_items i ON i.id = p.collection_item_id
                                   WHERE i.collection_id = collections.id
                                     AND i.removed_date IS NULL
                                     AND p.purchase_type = 'PURCHASED'), 0);

DROP TABLE coupler_manufacturers;
DROP TABLE buyers;
DROP TABLE kept_purchases;
DROP TABLE known_values;

COMMIT;

PRAGMA foreign_keys = ON;
