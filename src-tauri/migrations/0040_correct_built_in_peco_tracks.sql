-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

-- Some of the Peco tracks that come with the application had the values of another article. The
-- seed never changes a product that is already there, so they are corrected here. Each value is
-- changed only if it is still the one of the seed: any other was changed by the user, and stays.

-- SL-103 has code 100 rail. The one with code 75 rail is SL-102F, which the seed adds.
UPDATE track_products
SET track_code = 'CODE_100'
WHERE track_id = 'trn:track:peco:sl-103'
  AND track_code = 'CODE_75';

-- The seed describes the products in English only
UPDATE track_product_translations
SET description = 'Peco Streamline Code 100 Flex Concrete Sleeper with Pandrol Clips'
WHERE track_id = 'trn:track:peco:sl-103'
  AND language_code = 'en'
  AND description = 'Peco Streamline Code 75 Flex Track Concrete';

UPDATE track_products
SET track_type = 'FLEX_TRACK'
WHERE track_id = 'trn:track:peco:sl-108f'
  AND track_type = 'STRAIGHT';

WITH corrections (track_id, wrong_length, length) AS (
    VALUES
        ('trn:track:peco:sl-94', 219, 249),
        ('trn:track:peco:sl-e194', 219, 249),
        ('trn:track:peco:sl-e199', 210, 273)
)
UPDATE track_products
SET length_mm = corrections.length
FROM corrections
WHERE track_products.track_id = corrections.track_id
  AND track_products.length_mm = corrections.wrong_length;
