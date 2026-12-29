-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

-- An SVG <symbol>, which only the seed writes
ALTER TABLE manufacturers ADD COLUMN logo_svg TEXT;

-- The logos of a railway company, which only the seed writes. The one without epochs is the
-- fallback, for the epochs that have no logo of their own.
CREATE TABLE railway_company_logos
(
    -- The name of the file in the seed, such as `fs_iv-v`
    id                 TEXT PRIMARY KEY NOT NULL,
    railway_company_id TEXT             NOT NULL REFERENCES railway_companies (id) ON DELETE CASCADE,
    first_epoch        INTEGER CHECK (first_epoch BETWEEN 1 AND 6),
    last_epoch         INTEGER CHECK (last_epoch BETWEEN 1 AND 6),
    logo_svg           TEXT             NOT NULL,
    CHECK ((first_epoch IS NULL) = (last_epoch IS NULL)),
    CHECK (first_epoch <= last_epoch)
);

CREATE INDEX idx_railway_company_logos_company ON railway_company_logos (railway_company_id);
CREATE UNIQUE INDEX idx_railway_company_logos_fallback ON railway_company_logos (railway_company_id)
    WHERE first_epoch IS NULL;
