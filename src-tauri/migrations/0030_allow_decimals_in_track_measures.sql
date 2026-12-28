-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

-- Makers state the length and the radius of a track with decimals, such as 111.06 mm. SQLite
-- cannot change the type of a column, so the new ones take the place of the old ones. A measure
-- of zero or less is not a measure: it was a mistake that the form accepted.

ALTER TABLE track_products
    ADD COLUMN length_decimal REAL CHECK (length_decimal > 0);
ALTER TABLE track_products
    ADD COLUMN radius_decimal REAL CHECK (radius_decimal > 0);

UPDATE track_products
SET length_decimal = CASE WHEN length_mm > 0 THEN length_mm END,
    radius_decimal = CASE WHEN radius_mm > 0 THEN radius_mm END;

ALTER TABLE track_products
    DROP COLUMN length_mm;
ALTER TABLE track_products
    DROP COLUMN radius_mm;

ALTER TABLE track_products
    RENAME COLUMN length_decimal TO length_mm;
ALTER TABLE track_products
    RENAME COLUMN radius_decimal TO radius_mm;
