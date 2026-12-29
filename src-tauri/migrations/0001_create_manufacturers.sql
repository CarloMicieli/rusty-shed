-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

CREATE TABLE manufacturers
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
    -- An SVG <symbol>, which only the seed writes
    logo_svg                TEXT,
    is_system_seeded        INTEGER NOT NULL DEFAULT 0 CHECK (is_system_seeded IN (0, 1)),
    created_at              TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at              TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version                 INTEGER NOT NULL DEFAULT 0
);

CREATE UNIQUE INDEX idx_manufacturers_name ON manufacturers (LOWER(name));
