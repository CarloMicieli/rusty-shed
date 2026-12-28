-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

-- Books and magazine issues, and whether the user owns or wants them.
-- The want list of publications is separate from the wishlists of models.

CREATE TABLE publications
(
    id         TEXT PRIMARY KEY,
    type       TEXT    NOT NULL CHECK (type IN ('BOOK', 'MAGAZINE')),
    -- ISO 639-1
    language   TEXT    NOT NULL CHECK (language GLOB '[a-z][a-z]'),
    pages      INTEGER CHECK (pages IS NULL OR pages > 0),
    created_at TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version    INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE books
(
    publication_id TEXT PRIMARY KEY,
    title          TEXT NOT NULL,
    publisher      TEXT NOT NULL,
    -- Always the 13 digits, without hyphens
    isbn           TEXT UNIQUE CHECK (isbn IS NULL OR length(isbn) = 13),
    edition        TEXT,
    FOREIGN KEY (publication_id) REFERENCES publications (id) ON DELETE CASCADE
);

CREATE TABLE book_authors
(
    publication_id TEXT    NOT NULL,
    position       INTEGER NOT NULL CHECK (position >= 0),
    name           TEXT    NOT NULL,
    PRIMARY KEY (publication_id, position),
    FOREIGN KEY (publication_id) REFERENCES books (publication_id) ON DELETE CASCADE
);

CREATE TABLE magazine_series
(
    id         TEXT PRIMARY KEY,
    name       TEXT NOT NULL COLLATE NOCASE UNIQUE,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE magazine_issues
(
    publication_id TEXT PRIMARY KEY,
    series_id      TEXT    NOT NULL,
    number         TEXT    NOT NULL COLLATE NOCASE,
    period_kind    TEXT    NOT NULL CHECK (period_kind IN ('MONTH', 'MONTH_RANGE', 'QUARTER', 'YEAR')),
    period_year    INTEGER NOT NULL,
    -- The months covered, whatever the kind of period: enough to sort issues by date
    start_month    INTEGER NOT NULL CHECK (start_month BETWEEN 1 AND 12),
    end_month      INTEGER NOT NULL CHECK (end_month BETWEEN start_month AND 12),
    FOREIGN KEY (publication_id) REFERENCES publications (id) ON DELETE CASCADE,
    FOREIGN KEY (series_id) REFERENCES magazine_series (id) ON DELETE RESTRICT,
    -- Some magazines number their issues from 1 again every year
    UNIQUE (series_id, number, period_year)
);

-- No row for the publications that are neither owned nor wanted
CREATE TABLE user_publications
(
    publication_id TEXT PRIMARY KEY,
    status         TEXT NOT NULL CHECK (status IN ('OWNED', 'WANTED')),
    acquired_at    TEXT CHECK (acquired_at IS NULL OR
                               (status = 'OWNED' AND
                                acquired_at GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]')),
    notes          TEXT,
    updated_at     TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (publication_id) REFERENCES publications (id) ON DELETE CASCADE
);

CREATE INDEX idx_user_publications_status ON user_publications (status);

-- What the user paid for a publication they own. The application removes the purchase when
-- the publication is no longer owned.
--
-- The normalized amount is the value of the whole purchase in the currency of the user, whatever
-- its quantity, at the exchange rate of the day it was bought. It is empty when the price was paid
-- in that currency.
CREATE TABLE publication_purchases
(
    publication_id         TEXT PRIMARY KEY NOT NULL,
    price_amount           INTEGER NOT NULL CHECK (price_amount > 0), -- Minor currency units
    price_currency         TEXT    NOT NULL CHECK (price_currency IN ('EUR', 'USD', 'GBP', 'JPY', 'CHF')),
    seller_id              TEXT,
    purchase_date          TEXT    NOT NULL CHECK (purchase_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
    created_at             TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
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

CREATE INDEX idx_publication_purchases_seller_id ON publication_purchases (seller_id);
