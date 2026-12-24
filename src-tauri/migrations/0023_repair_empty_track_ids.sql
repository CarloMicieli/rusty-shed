-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

-- The track products created in the app were saved with an empty track_id. The column is unique,
-- so there is one at most. It gets the identifier it should have had,
-- trn:track:{manufacturer}:{product-code}, and the rows that refer to it follow.

-- The references are wrong between the updates below, and right again when the migration ends.
PRAGMA defer_foreign_keys = ON;

CREATE TEMP TABLE repaired_track_id AS
WITH RECURSIVE
    broken (manufacturer, code) AS (
        SELECT replace(manufacturer_id, 'trn:manufacturer:', ''),
               lower(replace(trim(product_code), '.', ''))
        FROM track_products
        WHERE track_id = ''
    ),
    -- The code one character at a time: letters and digits stay, anything else becomes a single
    -- hyphen. Unlike the application, this does not transliterate accented letters.
    slug (position, text) AS (
        SELECT 0, '' FROM broken
        UNION ALL
        SELECT position + 1,
               CASE
                   WHEN substr(code, position + 1, 1) GLOB '[a-z0-9]'
                       THEN text || substr(code, position + 1, 1)
                   WHEN text = '' OR text LIKE '%-' THEN text
                   ELSE text || '-'
               END
        FROM slug, broken
        WHERE position < length(code)
    ),
    base (id) AS (
        SELECT 'trn:track:' || manufacturer || ':' || COALESCE(NULLIF(rtrim(text, '-'), ''), 'product')
        FROM slug, broken
        WHERE position = length(code)
    ),
    -- A number is added while the identifier belongs to another product
    candidate (attempt, id) AS (
        SELECT 1, id FROM base
        UNION ALL
        SELECT attempt + 1, base.id || '-' || (attempt + 1)
        FROM candidate, base
        WHERE EXISTS (SELECT 1 FROM track_products WHERE track_id = candidate.id OR track_products.id = candidate.id)
    )
SELECT id FROM candidate ORDER BY attempt DESC LIMIT 1;

UPDATE track_product_translations SET track_id = (SELECT id FROM repaired_track_id) WHERE track_id = '';
UPDATE track_inventory_items SET track_id = (SELECT id FROM repaired_track_id) WHERE track_id = '';
UPDATE track_purchases SET track_id = (SELECT id FROM repaired_track_id) WHERE track_id = '';
UPDATE track_products
SET id       = (SELECT repaired_track_id.id FROM repaired_track_id),
    track_id = (SELECT repaired_track_id.id FROM repaired_track_id)
WHERE track_id = '';

DROP TABLE repaired_track_id;
