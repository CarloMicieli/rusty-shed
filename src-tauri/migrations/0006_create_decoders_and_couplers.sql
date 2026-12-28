-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

-- The hardware that can be fitted to an owned rolling stock.

CREATE TABLE coupler_types
(
    id                TEXT PRIMARY KEY,
    manufacturer_id   TEXT NOT NULL,
    name              TEXT NOT NULL,
    compatible_socket TEXT NOT NULL,
    FOREIGN KEY (manufacturer_id) REFERENCES manufacturers (id) ON DELETE RESTRICT
);

CREATE INDEX idx_coupler_types_manufacturer_id ON coupler_types (manufacturer_id);

CREATE TABLE decoders
(
    id                TEXT PRIMARY KEY,
    manufacturer_id   TEXT    NOT NULL,
    product_code      TEXT,
    decoder_type      TEXT    NOT NULL,
    protocol          TEXT    NOT NULL,
    decoder_interface TEXT    NOT NULL,
    version           INTEGER NOT NULL DEFAULT 0,
    FOREIGN KEY (manufacturer_id) REFERENCES manufacturers (id) ON DELETE RESTRICT
);

CREATE INDEX idx_decoders_manufacturer_id ON decoders (manufacturer_id);

-- The decoders the user bought. The stock is not stored: it is what was bought, minus the
-- vehicles whose decoder was taken from it.
--
-- The normalized amount is the value of the whole purchase in the currency of the user, whatever
-- its quantity, at the exchange rate of the day it was bought. It is empty when the price was paid
-- in that currency.
CREATE TABLE decoder_purchases
(
    id                     TEXT PRIMARY KEY,
    decoder_id             TEXT    NOT NULL,
    quantity               INTEGER NOT NULL CHECK (quantity > 0),
    unit_price_amount      INTEGER NOT NULL CHECK (unit_price_amount > 0), -- Minor currency units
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
    FOREIGN KEY (decoder_id) REFERENCES decoders (id) ON DELETE RESTRICT,
    FOREIGN KEY (seller_id) REFERENCES sellers (id) ON DELETE SET NULL,
    CHECK (
        (normalized_amount IS NULL AND normalized_currency IS NULL AND exchange_rate IS NULL
            AND exchange_rate_date IS NULL AND exchange_rate_provider IS NULL)
        OR (normalized_amount IS NOT NULL AND normalized_currency IS NOT NULL AND exchange_rate IS NOT NULL
            AND exchange_rate_date IS NOT NULL AND exchange_rate_provider IS NOT NULL)
    )
);

CREATE INDEX idx_decoder_purchases_decoder_id ON decoder_purchases (decoder_id);
CREATE INDEX idx_decoder_purchases_seller_id ON decoder_purchases (seller_id);
