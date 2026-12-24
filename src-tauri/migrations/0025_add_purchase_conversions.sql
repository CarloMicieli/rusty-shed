-- no-transaction
-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

-- Lets a purchase be paid in any currency: the price stays as it was paid, and its value in the
-- currency of the user is kept beside it, with the exchange rate of the day it was bought.
-- Also adds the Swiss franc to the currencies.
--
-- SQLite can only change constraints by building the tables again. Dropping a table deletes the
-- rows that refer to it, unless foreign keys are off, which has no effect in a transaction:
-- hence the first line, which leaves the transaction to this script.
PRAGMA foreign_keys = OFF;

BEGIN IMMEDIATE;

-- In the tables of the purchases, the normalized amount is the value of the whole purchase,
-- whatever its quantity. It is empty when the price was paid in the currency of the user.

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
        CHECK (total_value_currency IN ('EUR', 'USD', 'GBP', 'JPY', 'CHF')),
    created_at                    TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at                    TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version                       INTEGER NOT NULL DEFAULT 0
);

INSERT INTO new_collections
    (id, name, electric_multiple_units_count, freight_cars_count, locomotives_count, passenger_cars_count, railcars_count, starter_sets_count, train_sets_count, total_value_amount, total_value_currency, created_at, updated_at, version)
SELECT id, name, electric_multiple_units_count, freight_cars_count, locomotives_count, passenger_cars_count, railcars_count, starter_sets_count, train_sets_count, total_value_amount, total_value_currency, created_at, updated_at, version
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
    normalized_amount      INTEGER CHECK (normalized_amount > 0), -- Minor currency units
    normalized_currency    TEXT
        CHECK (normalized_currency IN ('EUR', 'USD', 'GBP', 'JPY', 'CHF')),
    exchange_rate          TEXT, -- A decimal number, kept as text to stay exact
    exchange_rate_date     TEXT CHECK (exchange_rate_date IS NULL OR exchange_rate_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
    exchange_rate_provider TEXT,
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

INSERT INTO new_purchase_infos
    (id, collection_item_id, purchase_type, purchase_date, seller_id, buyer_id, sale_date, purchased_price_amount, purchased_price_currency, sale_price_amount, sale_price_currency, deposit_amount, deposit_currency, preorder_total_amount, preorder_total_currency, expected_date)
SELECT id, collection_item_id, purchase_type, purchase_date, seller_id, buyer_id, sale_date, purchased_price_amount, purchased_price_currency, sale_price_amount, sale_price_currency, deposit_amount, deposit_currency, preorder_total_amount, preorder_total_currency, expected_date
FROM purchase_infos
ORDER BY rowid;

DROP TABLE purchase_infos;

ALTER TABLE new_purchase_infos
    RENAME TO purchase_infos;

CREATE UNIQUE INDEX idx_purchase_infos_collection_item_id ON purchase_infos (collection_item_id);
CREATE INDEX idx_purchase_infos_seller_id ON purchase_infos (seller_id);
CREATE INDEX idx_purchase_infos_purchase_type ON purchase_infos (purchase_type);
CREATE INDEX idx_purchase_infos_buyer_id ON purchase_infos (buyer_id);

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
        CHECK (desired_price_currency IN ('EUR', 'USD', 'GBP', 'JPY', 'CHF')),
    added_date               TEXT NOT NULL CHECK (added_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
    removed_date             TEXT CHECK (removed_date IS NULL OR removed_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
    notes                    TEXT,
    purchased_at             TEXT,
    purchased_price_amount   INTEGER CHECK (purchased_price_amount >= 0),
    purchased_price_currency TEXT
        CHECK (purchased_price_currency IN ('EUR', 'USD', 'GBP', 'JPY', 'CHF')),
    FOREIGN KEY (wishlist_id) REFERENCES wishlists (id) ON DELETE CASCADE,
    FOREIGN KEY (railway_model_id) REFERENCES railway_models (id) ON DELETE RESTRICT
);

INSERT INTO new_wishlist_items
    (id, wishlist_id, railway_model_id, priority, status, desired_price_amount, desired_price_currency, added_date, removed_date, notes, purchased_at, purchased_price_amount, purchased_price_currency)
SELECT id, wishlist_id, railway_model_id, priority, status, desired_price_amount, desired_price_currency, added_date, removed_date, notes, purchased_at, purchased_price_amount, purchased_price_currency
FROM wishlist_items
ORDER BY rowid;

DROP TABLE wishlist_items;

ALTER TABLE new_wishlist_items
    RENAME TO wishlist_items;

CREATE INDEX idx_wishlist_items_wishlist_id ON wishlist_items (wishlist_id);
CREATE INDEX idx_wishlist_items_railway_model_id ON wishlist_items (railway_model_id);
CREATE INDEX idx_wishlist_items_status ON wishlist_items (status);

-- budget_config
CREATE TABLE new_budget_config
(
    id              INTEGER PRIMARY KEY CHECK (id = 1),
    mode            TEXT    NOT NULL CHECK (mode IN ('YEARLY', 'MONTHLY')),
    base_amount     INTEGER NOT NULL CHECK (base_amount >= 0),
    currency        TEXT    NOT NULL
        CHECK (currency IN ('EUR', 'USD', 'GBP', 'JPY', 'CHF')),
    last_reset_year INTEGER NOT NULL, -- When the annual reset was last performed
    created_at      TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at      TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version         INTEGER NOT NULL DEFAULT 0
);

INSERT INTO new_budget_config
    (id, mode, base_amount, currency, last_reset_year, created_at, updated_at, version)
SELECT id, mode, base_amount, currency, last_reset_year, created_at, updated_at, version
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
        CHECK (currency IN ('EUR', 'USD', 'GBP', 'JPY', 'CHF')),
    reason     TEXT,
    created_at TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version    INTEGER NOT NULL DEFAULT 0
);

INSERT INTO new_extra_budgets
    (id, year, month, amount, currency, reason, created_at, version)
SELECT id, year, month, amount, currency, reason, created_at, version
FROM extra_budgets
ORDER BY rowid;

DROP TABLE extra_budgets;

ALTER TABLE new_extra_budgets
    RENAME TO extra_budgets;

CREATE INDEX idx_extra_budgets_year_month ON extra_budgets (year, month);

-- track_purchases
CREATE TABLE new_track_purchases
(
    id             TEXT PRIMARY KEY,
    inventory_id   TEXT    NOT NULL,
    track_id       TEXT    NOT NULL,
    quantity       INTEGER NOT NULL CHECK (quantity > 0),
    price_amount   INTEGER NOT NULL CHECK (price_amount > 0), -- Minor currency units
    price_currency TEXT    NOT NULL
        CHECK (price_currency IN ('EUR', 'USD', 'GBP', 'JPY', 'CHF')),
    seller_id      TEXT,
    purchase_date  TEXT    NOT NULL CHECK (purchase_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
    created_at     TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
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

INSERT INTO new_track_purchases
    (id, inventory_id, track_id, quantity, price_amount, price_currency, seller_id, purchase_date, created_at)
SELECT id, inventory_id, track_id, quantity, price_amount, price_currency, seller_id, purchase_date, created_at
FROM track_purchases
ORDER BY rowid;

DROP TABLE track_purchases;

ALTER TABLE new_track_purchases
    RENAME TO track_purchases;

CREATE INDEX idx_track_purchases_inventory_id ON track_purchases (inventory_id);
CREATE INDEX idx_track_purchases_track_id ON track_purchases (track_id);
CREATE INDEX idx_track_purchases_seller_id ON track_purchases (seller_id);

-- scenery_purchases
CREATE TABLE new_scenery_purchases
(
    id             TEXT PRIMARY KEY,
    inventory_id   TEXT NOT NULL,
    scenery_id     TEXT NOT NULL,
    quantity       INTEGER NOT NULL CHECK (quantity > 0),
    price_amount   INTEGER NOT NULL CHECK (price_amount > 0), -- Minor currency units
    price_currency TEXT NOT NULL
        CHECK (price_currency IN ('EUR', 'USD', 'GBP', 'JPY', 'CHF')),
    seller_id      TEXT,
    purchase_date  TEXT NOT NULL CHECK (purchase_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
    created_at     TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    normalized_amount      INTEGER CHECK (normalized_amount > 0), -- Minor currency units
    normalized_currency    TEXT
        CHECK (normalized_currency IN ('EUR', 'USD', 'GBP', 'JPY', 'CHF')),
    exchange_rate          TEXT, -- A decimal number, kept as text to stay exact
    exchange_rate_date     TEXT CHECK (exchange_rate_date IS NULL OR exchange_rate_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
    exchange_rate_provider TEXT,
    FOREIGN KEY (inventory_id) REFERENCES scenery_inventories (id) ON DELETE CASCADE,
    FOREIGN KEY (scenery_id) REFERENCES scenery_products (id) ON DELETE RESTRICT,
    FOREIGN KEY (seller_id) REFERENCES sellers (id) ON DELETE SET NULL,
    CHECK (
        (normalized_amount IS NULL AND normalized_currency IS NULL AND exchange_rate IS NULL
            AND exchange_rate_date IS NULL AND exchange_rate_provider IS NULL)
        OR (normalized_amount IS NOT NULL AND normalized_currency IS NOT NULL AND exchange_rate IS NOT NULL
            AND exchange_rate_date IS NOT NULL AND exchange_rate_provider IS NOT NULL)
    )
);

INSERT INTO new_scenery_purchases
    (id, inventory_id, scenery_id, quantity, price_amount, price_currency, seller_id, purchase_date, created_at)
SELECT id, inventory_id, scenery_id, quantity, price_amount, price_currency, seller_id, purchase_date, created_at
FROM scenery_purchases
ORDER BY rowid;

DROP TABLE scenery_purchases;

ALTER TABLE new_scenery_purchases
    RENAME TO scenery_purchases;

CREATE INDEX idx_scenery_purchases_inventory_id ON scenery_purchases (inventory_id);
CREATE INDEX idx_scenery_purchases_scenery_id ON scenery_purchases (scenery_id);
CREATE INDEX idx_scenery_purchases_seller_id ON scenery_purchases (seller_id);

-- decoder_purchases
CREATE TABLE new_decoder_purchases
(
    id                TEXT PRIMARY KEY,
    decoder_id        TEXT    NOT NULL,
    quantity          INTEGER NOT NULL CHECK (quantity > 0),
    unit_price_amount INTEGER NOT NULL CHECK (unit_price_amount > 0), -- Minor currency units
    price_currency    TEXT    NOT NULL
        CHECK (price_currency IN ('EUR', 'USD', 'GBP', 'JPY', 'CHF')),
    seller_id         TEXT,
    purchase_date     TEXT    NOT NULL CHECK (purchase_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
    created_at        TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    normalized_amount      INTEGER CHECK (normalized_amount > 0), -- Minor currency units
    normalized_currency    TEXT
        CHECK (normalized_currency IN ('EUR', 'USD', 'GBP', 'JPY', 'CHF')),
    exchange_rate          TEXT, -- A decimal number, kept as text to stay exact
    exchange_rate_date     TEXT CHECK (exchange_rate_date IS NULL OR exchange_rate_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
    exchange_rate_provider TEXT,
    FOREIGN KEY (decoder_id) REFERENCES decoders (id) ON DELETE RESTRICT,
    FOREIGN KEY (seller_id) REFERENCES sellers (id) ON DELETE SET NULL,
    CHECK (
        (normalized_amount IS NULL AND normalized_currency IS NULL AND exchange_rate IS NULL
            AND exchange_rate_date IS NULL AND exchange_rate_provider IS NULL)
        OR (normalized_amount IS NOT NULL AND normalized_currency IS NOT NULL AND exchange_rate IS NOT NULL
            AND exchange_rate_date IS NOT NULL AND exchange_rate_provider IS NOT NULL)
    )
);

INSERT INTO new_decoder_purchases
    (id, decoder_id, quantity, unit_price_amount, price_currency, seller_id, purchase_date, created_at)
SELECT id, decoder_id, quantity, unit_price_amount, price_currency, seller_id, purchase_date, created_at
FROM decoder_purchases
ORDER BY rowid;

DROP TABLE decoder_purchases;

ALTER TABLE new_decoder_purchases
    RENAME TO decoder_purchases;

CREATE INDEX idx_decoder_purchases_decoder_id ON decoder_purchases (decoder_id);
CREATE INDEX idx_decoder_purchases_seller_id ON decoder_purchases (seller_id);

-- spare_purchases
CREATE TABLE new_spare_purchases
(
    id                TEXT PRIMARY KEY NOT NULL,
    spare_product_id  TEXT    NOT NULL,
    seller_id         TEXT,
    quantity          INTEGER NOT NULL CHECK (quantity > 0),     -- Packages
    package_size      INTEGER NOT NULL CHECK (package_size > 0), -- As it was when bought
    unit_price_amount INTEGER NOT NULL CHECK (unit_price_amount > 0), -- Of one package, in minor currency units
    price_currency    TEXT    NOT NULL CHECK (price_currency IN ('EUR', 'USD', 'GBP', 'JPY', 'CHF')),
    purchase_date     TEXT    NOT NULL CHECK (purchase_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
    created_at        TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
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

INSERT INTO new_spare_purchases
    (id, spare_product_id, seller_id, quantity, package_size, unit_price_amount, price_currency, purchase_date, created_at)
SELECT id, spare_product_id, seller_id, quantity, package_size, unit_price_amount, price_currency, purchase_date, created_at
FROM spare_purchases
ORDER BY rowid;

DROP TABLE spare_purchases;

ALTER TABLE new_spare_purchases
    RENAME TO spare_purchases;

CREATE INDEX idx_spare_purchases_spare_product_id ON spare_purchases (spare_product_id);
CREATE INDEX idx_spare_purchases_seller_id ON spare_purchases (seller_id);

-- publication_purchases
CREATE TABLE new_publication_purchases
(
    publication_id TEXT PRIMARY KEY NOT NULL,
    price_amount   INTEGER NOT NULL CHECK (price_amount > 0), -- Minor currency units
    price_currency TEXT    NOT NULL CHECK (price_currency IN ('EUR', 'USD', 'GBP', 'JPY', 'CHF')),
    seller_id      TEXT,
    purchase_date  TEXT    NOT NULL CHECK (purchase_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
    created_at     TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    normalized_amount      INTEGER CHECK (normalized_amount > 0), -- Minor currency units
    normalized_currency    TEXT
        CHECK (normalized_currency IN ('EUR', 'USD', 'GBP', 'JPY', 'CHF')),
    exchange_rate          TEXT, -- A decimal number, kept as text to stay exact
    exchange_rate_date     TEXT CHECK (exchange_rate_date IS NULL OR exchange_rate_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
    exchange_rate_provider TEXT,
    FOREIGN KEY (publication_id) REFERENCES publications (id) ON DELETE CASCADE,
    FOREIGN KEY (seller_id) REFERENCES sellers (id) ON DELETE SET NULL,
    CHECK (
        (normalized_amount IS NULL AND normalized_currency IS NULL AND exchange_rate IS NULL
            AND exchange_rate_date IS NULL AND exchange_rate_provider IS NULL)
        OR (normalized_amount IS NOT NULL AND normalized_currency IS NOT NULL AND exchange_rate IS NOT NULL
            AND exchange_rate_date IS NOT NULL AND exchange_rate_provider IS NOT NULL)
    )
);

INSERT INTO new_publication_purchases
    (publication_id, price_amount, price_currency, seller_id, purchase_date, created_at)
SELECT publication_id, price_amount, price_currency, seller_id, purchase_date, created_at
FROM publication_purchases
ORDER BY rowid;

DROP TABLE publication_purchases;

ALTER TABLE new_publication_purchases
    RENAME TO publication_purchases;

CREATE INDEX idx_publication_purchases_seller_id ON publication_purchases (seller_id);

-- What each purchase of any kind cost: as it was paid, and in the currency of the collection.
-- Amounts are those of the whole purchase. Pre-orders have none until they are received.
CREATE VIEW purchase_values AS
SELECT 'RAILWAY_MODEL' AS kind,
       id AS purchase_id,
       collection_item_id,
       purchase_date,
       purchased_price_amount AS purchase_amount,
       purchased_price_currency AS purchase_currency,
       COALESCE(normalized_amount, purchased_price_amount) AS collection_value,
       COALESCE(normalized_currency, purchased_price_currency) AS collection_currency,
       exchange_rate,
       exchange_rate_date,
       exchange_rate_provider
FROM purchase_infos
UNION ALL
SELECT 'TRACK',
       id,
       NULL,
       purchase_date,
       price_amount,
       price_currency,
       COALESCE(normalized_amount, price_amount),
       COALESCE(normalized_currency, price_currency),
       exchange_rate,
       exchange_rate_date,
       exchange_rate_provider
FROM track_purchases
UNION ALL
SELECT 'SCENERY',
       id,
       NULL,
       purchase_date,
       price_amount,
       price_currency,
       COALESCE(normalized_amount, price_amount),
       COALESCE(normalized_currency, price_currency),
       exchange_rate,
       exchange_rate_date,
       exchange_rate_provider
FROM scenery_purchases
UNION ALL
SELECT 'DECODER',
       id,
       NULL,
       purchase_date,
       quantity * unit_price_amount,
       price_currency,
       COALESCE(normalized_amount, quantity * unit_price_amount),
       COALESCE(normalized_currency, price_currency),
       exchange_rate,
       exchange_rate_date,
       exchange_rate_provider
FROM decoder_purchases
UNION ALL
SELECT 'SPARE_PART',
       id,
       NULL,
       purchase_date,
       quantity * unit_price_amount,
       price_currency,
       COALESCE(normalized_amount, quantity * unit_price_amount),
       COALESCE(normalized_currency, price_currency),
       exchange_rate,
       exchange_rate_date,
       exchange_rate_provider
FROM spare_purchases
UNION ALL
SELECT 'PUBLICATION',
       publication_id,
       NULL,
       purchase_date,
       price_amount,
       price_currency,
       COALESCE(normalized_amount, price_amount),
       COALESCE(normalized_currency, price_currency),
       exchange_rate,
       exchange_rate_date,
       exchange_rate_provider
FROM publication_purchases;

COMMIT;

PRAGMA foreign_keys = ON;
