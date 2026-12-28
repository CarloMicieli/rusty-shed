-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

-- Until now there was no type for the crossings: the built-in ones had none, or were turnouts. The
-- seed never changes a product that is already there, so they are corrected here. As before, a
-- value is changed only if it is still the one of the seed.
WITH corrections (track_id, wrong_type) AS (
    VALUES
        ('trn:track:roco:42493', NULL),
        ('trn:track:roco:42496', NULL),
        ('trn:track:roco:42594', NULL),
        ('trn:track:roco:42597', NULL),
        ('trn:track:peco:sl-94', NULL),
        ('trn:track:peco:sl-e193', 'TURNOUT'),
        ('trn:track:peco:sl-e194', 'TURNOUT')
)
UPDATE track_products
SET track_type = 'CROSSING'
FROM corrections
WHERE track_products.track_id = corrections.track_id
  AND track_products.track_type IS corrections.wrong_type;

UPDATE track_products
SET length_mm = 258
WHERE track_id IN ('trn:track:peco:sl-e186', 'trn:track:peco:sl-e187')
  AND length_mm = 249;
