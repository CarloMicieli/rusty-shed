-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

CREATE TABLE railway_companies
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

CREATE UNIQUE INDEX idx_railway_companies_name ON railway_companies (LOWER(name));
