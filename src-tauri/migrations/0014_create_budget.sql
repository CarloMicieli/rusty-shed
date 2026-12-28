-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

-- Amounts are in minor currency units, currencies are ISO 4217 codes

-- A single row
CREATE TABLE budget_config
(
    id              INTEGER PRIMARY KEY CHECK (id = 1),
    mode            TEXT    NOT NULL CHECK (mode IN ('YEARLY', 'MONTHLY')),
    base_amount     INTEGER NOT NULL CHECK (base_amount >= 0),
    currency        TEXT    NOT NULL
        CHECK (currency IN ('EUR', 'USD', 'GBP', 'JPY', 'CHF')),
    last_reset_year INTEGER NOT NULL, -- When the annual reset was last performed
    created_at      TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at      TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version         INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE extra_budgets
(
    id         TEXT PRIMARY KEY,
    year       INTEGER NOT NULL CHECK (year >= 2000 AND year <= 2100),
    month      INTEGER NOT NULL CHECK (month >= 1 AND month <= 12),
    amount     INTEGER NOT NULL CHECK (amount > 0),
    currency   TEXT    NOT NULL
        CHECK (currency IN ('EUR', 'USD', 'GBP', 'JPY', 'CHF')),
    reason     TEXT,
    created_at TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version    INTEGER NOT NULL DEFAULT 0
);

CREATE INDEX idx_extra_budgets_year_month ON extra_budgets (year, month);
