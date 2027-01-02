-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

-- The scale and the power method of the tracks, with the values of the railway models. Not known
-- for the products added before these columns.
ALTER TABLE track_products
    ADD COLUMN scale TEXT
        CHECK (scale IN ('H0', 'H0m', 'H0e', 'N', 'TT', 'Z', 'G', '1', '0', '00'));
ALTER TABLE track_products
    ADD COLUMN power_method TEXT
        CHECK (power_method IN ('AC', 'DC', 'TRIX_EXPRESS'));

-- The seed leaves alone the products that are already there, so those that came with the
-- application get their values here. The products of the user stay empty.
UPDATE track_products
SET scale        = CASE WHEN id LIKE 'trn:track:tillig:%' THEN 'TT' ELSE 'H0' END,
    power_method = CASE WHEN id LIKE 'trn:track:marklin:%' THEN 'AC' ELSE 'DC' END
WHERE id IN (SELECT id FROM seeded_entries);
