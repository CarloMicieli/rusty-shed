-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

-- Some track products that come with the application had a wrong length, and six of Roco were
-- described as another piece. The seed never changes a product that is already there, so they are
-- corrected here. Any other length or description was changed by the user, and stays.
WITH corrections (track_id, wrong_length, length) AS (
    VALUES
        ('trn:track:trix:62172', 171, 171.7),
        ('trn:track:trix:62188', 188, 188.3),
        ('trn:track:trix:62611', 188, 188.3),
        ('trn:track:marklin:24172', 171, 171.7),
        ('trn:track:marklin:24188', 188, 188.3),
        ('trn:track:marklin:24611', 188, 188.3),
        ('trn:track:peco:sl-108f', 168, 914),
        ('trn:track:roco:42411', 115, 119),
        ('trn:track:roco:42412', 57, 115),
        ('trn:track:roco:42413', 107, 57.5),
        ('trn:track:roco:42511', 115, 119),
        ('trn:track:roco:42512', 58, 115),
        ('trn:track:roco:42513', 107, 57.5)
)
UPDATE track_products
SET length_mm = corrections.length
FROM corrections
WHERE track_products.track_id = corrections.track_id
  AND track_products.length_mm = corrections.wrong_length;

-- The seed describes the products in English only
WITH corrections (track_id, wrong_description, description) AS (
    VALUES
        ('trn:track:roco:42411', 'Roco Line G1/2 Straight Track 115mm', 'Roco Line DG1 Diagonal Straight 119mm'),
        ('trn:track:roco:42412', 'Roco Line G1/4 Straight Track 57.5mm', 'Roco Line G1/2 Straight Track 115mm'),
        ('trn:track:roco:42413', 'Roco Line DG1 Diagonal Straight 107.5mm', 'Roco Line G1/4 Straight Track 57.5mm'),
        ('trn:track:roco:42511', 'Roco Line w/Bedding G1/2 Straight', 'Roco Line w/Bedding DG1 Diagonal'),
        ('trn:track:roco:42512', 'Roco Line w/Bedding G1/4 Straight', 'Roco Line w/Bedding G1/2 Straight'),
        ('trn:track:roco:42513', 'Roco Line w/Bedding G1/2 Diagonal', 'Roco Line w/Bedding G1/4 Straight')
)
UPDATE track_product_translations
SET description = corrections.description
FROM corrections
WHERE track_product_translations.track_id = corrections.track_id
  AND track_product_translations.language_code = 'en'
  AND track_product_translations.description = corrections.wrong_description;
