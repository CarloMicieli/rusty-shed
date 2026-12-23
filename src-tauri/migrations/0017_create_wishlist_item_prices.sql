-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

-- The prices sellers asked for a model of a wishlist, one row each time a price was seen.
-- The estimated price stays in wishlist_items. Amounts are in minor currency units.
CREATE TABLE wishlist_item_prices
(
    id               TEXT PRIMARY KEY NOT NULL,
    wishlist_item_id TEXT    NOT NULL,
    seller_id        TEXT    NOT NULL,
    price_amount     INTEGER NOT NULL CHECK (price_amount > 0),
    price_currency   TEXT    NOT NULL,
    observed_on      TEXT    NOT NULL CHECK (observed_on GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
    created_at       TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (wishlist_item_id) REFERENCES wishlist_items (id) ON DELETE CASCADE,
    FOREIGN KEY (seller_id) REFERENCES sellers (id) ON DELETE RESTRICT
);

CREATE INDEX idx_wishlist_item_prices_wishlist_item_id ON wishlist_item_prices (wishlist_item_id);
CREATE INDEX idx_wishlist_item_prices_seller_id ON wishlist_item_prices (seller_id);
