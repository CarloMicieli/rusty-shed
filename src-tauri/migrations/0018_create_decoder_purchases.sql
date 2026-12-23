-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

-- The decoders the user bought. The stock is not stored: it is what was bought, minus the
-- vehicles whose decoder was taken from it.

CREATE TABLE decoder_purchases
(
    id                TEXT PRIMARY KEY,
    decoder_id        TEXT    NOT NULL,
    quantity          INTEGER NOT NULL CHECK (quantity > 0),
    unit_price_amount INTEGER NOT NULL CHECK (unit_price_amount > 0), -- Minor currency units
    price_currency    TEXT    NOT NULL
        CHECK (price_currency IN ('EUR', 'USD', 'GBP', 'JPY')),
    seller_id         TEXT,
    purchase_date     TEXT    NOT NULL CHECK (purchase_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
    created_at        TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (decoder_id) REFERENCES decoders (id) ON DELETE RESTRICT,
    FOREIGN KEY (seller_id) REFERENCES sellers (id) ON DELETE SET NULL
);

CREATE INDEX idx_decoder_purchases_decoder_id ON decoder_purchases (decoder_id);
CREATE INDEX idx_decoder_purchases_seller_id ON decoder_purchases (seller_id);

-- Off for the decoders that came with the model, and for those installed before purchases
-- were recorded: they were never part of the stock.
ALTER TABLE owned_rolling_stocks
    ADD COLUMN decoder_from_stock INTEGER NOT NULL DEFAULT 0 CHECK (decoder_from_stock IN (0, 1));
