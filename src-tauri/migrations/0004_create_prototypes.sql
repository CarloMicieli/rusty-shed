-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

-- The real vehicles that rolling stocks reproduce and train formations are made of, and the
-- liveries they wear. Both belong to a railway company, and have their texts in every language.

-- One row for each class (E.646) and sub-series (E.646, variant 1) of a company.
-- The type and the service level are the usual ones: a rolling stock may differ from them.
CREATE TABLE prototypes
(
    id                          TEXT    NOT NULL PRIMARY KEY,
    railway_company_id          TEXT    NOT NULL,
    series_code                 TEXT    NOT NULL,
    variant_code                TEXT,
    -- The family of the prototype, such as E.656 for each of its series. Within a company and a
    -- category, the prototypes with the same family are the same vehicle for many purposes.
    family_code                 TEXT,
    is_motorized                INTEGER NOT NULL DEFAULT 0 CHECK (is_motorized IN (0, 1)),
    default_is_dummy            INTEGER NOT NULL DEFAULT 0 CHECK (default_is_dummy IN (0, 1)),
    is_custom                   INTEGER NOT NULL DEFAULT 0 CHECK (is_custom IN (0, 1)),
    specification_type          TEXT    NOT NULL
        CHECK (specification_type IN ('LOCOMOTIVE', 'FREIGHT_CAR', 'PASSENGER_CAR', 'ELECTRIC_MULTIPLE_UNIT', 'RAILCAR')),
    locomotive_type             TEXT,
    service_level               TEXT,
    passenger_car_type          TEXT,
    freight_car_type            TEXT,
    railcar_type                TEXT,
    electric_multiple_unit_type TEXT,
    elements_count              INTEGER,
    is_permanently_coupled      INTEGER CHECK (is_permanently_coupled IN (0, 1)),
    created_at                  TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at                  TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version                     INTEGER NOT NULL DEFAULT 0,
    FOREIGN KEY (railway_company_id) REFERENCES railway_companies (id) ON DELETE RESTRICT
);

CREATE UNIQUE INDEX idx_prototypes_company_series_variant
    ON prototypes (railway_company_id, series_code, COALESCE(variant_code, ''), specification_type);
CREATE INDEX idx_prototypes_specification_type ON prototypes (specification_type);
CREATE INDEX idx_prototypes_is_custom ON prototypes (is_custom);

CREATE TABLE prototype_translations
(
    prototype_id  TEXT NOT NULL,
    language_code TEXT NOT NULL CHECK (language_code IN ('en', 'it', 'de', 'fr')),
    series_label  TEXT, -- "First series"; the class itself is not translated
    friendly_name TEXT, -- the nickname of the class, like "Caimano"
    notes         TEXT,
    PRIMARY KEY (prototype_id, language_code),
    FOREIGN KEY (prototype_id) REFERENCES prototypes (id) ON DELETE CASCADE
);

CREATE TABLE liveries
(
    id                 TEXT    NOT NULL PRIMARY KEY,
    railway_company_id TEXT    NOT NULL,
    code               TEXT    NOT NULL,
    is_custom          INTEGER NOT NULL DEFAULT 0 CHECK (is_custom IN (0, 1)),
    created_at         TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at         TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version            INTEGER NOT NULL DEFAULT 0,
    FOREIGN KEY (railway_company_id) REFERENCES railway_companies (id) ON DELETE RESTRICT
);

CREATE UNIQUE INDEX idx_liveries_company_code ON liveries (railway_company_id, code);

CREATE TABLE livery_translations
(
    livery_id     TEXT NOT NULL,
    language_code TEXT NOT NULL CHECK (language_code IN ('en', 'it', 'de', 'fr')),
    name          TEXT NOT NULL,
    PRIMARY KEY (livery_id, language_code),
    FOREIGN KEY (livery_id) REFERENCES liveries (id) ON DELETE CASCADE
);
