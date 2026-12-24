-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

-- What the user paid for a publication they own. The application removes the purchase when
-- the publication is no longer owned.

CREATE TABLE publication_purchases
(
    publication_id TEXT PRIMARY KEY NOT NULL,
    price_amount   INTEGER NOT NULL CHECK (price_amount > 0), -- Minor currency units
    price_currency TEXT    NOT NULL CHECK (price_currency IN ('EUR', 'USD', 'GBP', 'JPY')),
    seller_id      TEXT,
    purchase_date  TEXT    NOT NULL CHECK (purchase_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
    created_at     TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (publication_id) REFERENCES publications (id) ON DELETE CASCADE,
    FOREIGN KEY (seller_id) REFERENCES sellers (id) ON DELETE SET NULL
);

CREATE INDEX idx_publication_purchases_seller_id ON publication_purchases (seller_id);
