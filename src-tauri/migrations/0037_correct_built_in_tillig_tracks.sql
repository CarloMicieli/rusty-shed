-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

-- The Tillig tracks that come with the application were described as H0 Elite track, with measures
-- to match, but their codes belong to TT track (1:120). The seed never changes a product that is
-- already there, so they are corrected here. Each value is changed only if it is still the one of
-- the seed: any other was changed by the user, and stays.
WITH corrections (track_id, wrong_length, length) AS (
    VALUES
        ('trn:track:tillig:83100', 475, 41.5),
        ('trn:track:tillig:83102', 129, 83),
        ('trn:track:tillig:83103', 114, 41.5),
        ('trn:track:tillig:83104', 106, 36.5),
        ('trn:track:tillig:83105', 57, 43),
        ('trn:track:tillig:83125', 890, 664),
        ('trn:track:tillig:83321', 228, 129.5),
        ('trn:track:tillig:83322', 228, 129.5),
        ('trn:track:tillig:83331', 284, 166),
        ('trn:track:tillig:83332', 284, 166),
        ('trn:track:tillig:83341', 389, 207),
        ('trn:track:tillig:83342', 389, 207),
        ('trn:track:tillig:83380', 228, 167),
        ('trn:track:tillig:83300', NULL, 166)
)
UPDATE track_products
SET length_mm = corrections.length
FROM corrections
WHERE track_products.track_id = corrections.track_id
  AND track_products.length_mm IS corrections.wrong_length;

WITH corrections (track_id, wrong_radius, radius) AS (
    VALUES
        ('trn:track:tillig:83106', 366, 353),
        ('trn:track:tillig:83107', 425, 353),
        ('trn:track:tillig:83109', 543, 310),
        ('trn:track:tillig:83110', 59, 310),
        ('trn:track:tillig:83113', 1350, 310),
        ('trn:track:tillig:83321', 866, 353),
        ('trn:track:tillig:83322', 866, 353),
        ('trn:track:tillig:83331', 1350, 631),
        ('trn:track:tillig:83332', 1350, 631),
        ('trn:track:tillig:83341', 2180, 984),
        ('trn:track:tillig:83342', 2180, 984),
        ('trn:track:tillig:83380', NULL, 1273),
        ('trn:track:tillig:83300', 366, 310),
        ('trn:track:tillig:83361', NULL, 310)
)
UPDATE track_products
SET radius_mm = corrections.radius
FROM corrections
WHERE track_products.track_id = corrections.track_id
  AND track_products.radius_mm IS corrections.wrong_radius;

-- The seed describes the products in English only
WITH corrections (track_id, wrong_description, description) AS (
    VALUES
        ('trn:track:tillig:83100', 'Tillig HO Elite Straight G6 475mm', 'Tillig TT Buffer Stop with Track 41.5mm'),
        ('trn:track:tillig:83101', 'Tillig HO Elite Straight G1 166mm', 'Tillig TT Straight 166mm'),
        ('trn:track:tillig:83102', 'Tillig HO Elite Straight G2 129mm', 'Tillig TT Straight 83mm'),
        ('trn:track:tillig:83103', 'Tillig HO Elite Straight G3 114mm', 'Tillig TT Straight 41.5mm'),
        ('trn:track:tillig:83104', 'Tillig HO Elite Straight G4 106.5mm', 'Tillig TT Straight 36.5mm'),
        ('trn:track:tillig:83105', 'Tillig HO Elite Straight G5 57mm', 'Tillig TT Straight 43mm'),
        ('trn:track:tillig:83125', 'Tillig HO Elite Flex Track Wood Sleeper', 'Tillig TT Flex Track Wood Sleeper'),
        ('trn:track:tillig:83106', 'Tillig HO Elite Curved R11 30°', 'Tillig TT Curved R21 30°'),
        ('trn:track:tillig:83107', 'Tillig HO Elite Curved R21 30°', 'Tillig TT Curved R22 15°'),
        ('trn:track:tillig:83109', 'Tillig HO Elite Curved R41 30°', 'Tillig TT Curved R11 30°'),
        ('trn:track:tillig:83110', 'Tillig HO Elite Curved R12 7.5°', 'Tillig TT Curved R12 15°'),
        ('trn:track:tillig:83113', 'Tillig HO Elite Curved R51 15°', 'Tillig TT Curved R14 7.5°'),
        ('trn:track:tillig:83321', 'Tillig HO Elite Left Turnout EW1 15°', 'Tillig TT Right Turnout EW1 15°'),
        ('trn:track:tillig:83322', 'Tillig HO Elite Right Turnout EW1 15°', 'Tillig TT Left Turnout EW1 15°'),
        ('trn:track:tillig:83331', 'Tillig HO Elite Left Turnout EW2 11°', 'Tillig TT Right Turnout EW2 15°'),
        ('trn:track:tillig:83332', 'Tillig HO Elite Right Turnout EW2 11°', 'Tillig TT Left Turnout EW2 15°'),
        ('trn:track:tillig:83341', 'Tillig HO Elite Left Turnout EW3 9°', 'Tillig TT Right Turnout EW3 12°'),
        ('trn:track:tillig:83342', 'Tillig HO Elite Right Turnout EW3 9°', 'Tillig TT Left Turnout EW3 12°'),
        ('trn:track:tillig:83380', 'Tillig HO Elite Double Slip DKW1 15°', 'Tillig TT Outer Curved Turnout ABW 15°'),
        ('trn:track:tillig:83300', 'Tillig HO Elite Curved Turnout Left R11/R21', 'Tillig TT Double Slip DKW 15°'),
        ('trn:track:tillig:83361', 'Tillig HO Elite Three Way Turnout DWW', 'Tillig TT Right Inner Curved Turnout IBW R310/R631')
)
UPDATE track_product_translations
SET description = corrections.description
FROM corrections
WHERE track_product_translations.track_id = corrections.track_id
  AND track_product_translations.language_code = 'en'
  AND track_product_translations.description = corrections.wrong_description;
