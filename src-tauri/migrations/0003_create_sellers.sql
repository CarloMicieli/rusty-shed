-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

CREATE TABLE sellers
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
    version          INTEGER NOT NULL DEFAULT 0,
    -- 1 for a favourite, 0 when the user removed it from them, NULL when nobody decided yet
    is_favourite     INTEGER CHECK (is_favourite IN (0, 1))
);

CREATE INDEX idx_sellers_name ON sellers (LOWER(name));
