-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

-- The budget of a year is the one with the latest first year up to it. The years before the first
-- one have no budget. budget_config keeps the current one, which is also the latest here.
CREATE TABLE budget_years
(
    first_year  INTEGER PRIMARY KEY,
    mode        TEXT    NOT NULL CHECK (mode IN ('YEARLY', 'MONTHLY')),
    base_amount INTEGER NOT NULL CHECK (base_amount >= 0),
    currency    TEXT    NOT NULL CHECK (currency IN ('EUR', 'USD', 'GBP', 'JPY', 'CHF'))
);

-- Until now every year had the same budget: it is kept from the year it was set, or from the first
-- year with an amount added to it.
INSERT INTO budget_years (first_year, mode, base_amount, currency)
SELECT MIN(last_reset_year,
           CAST(SUBSTR(created_at, 1, 4) AS INTEGER),
           COALESCE((SELECT MIN(year) FROM extra_budgets), last_reset_year)),
       mode,
       base_amount,
       currency
FROM budget_config;
