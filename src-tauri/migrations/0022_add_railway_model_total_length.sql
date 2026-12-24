-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

-- The length of a whole set as its maker states it, in millimetres: often the only one known, and
-- not always the sum of the vehicles. NULL when it was not recorded.
ALTER TABLE railway_models
    ADD COLUMN total_length_mm REAL CHECK (total_length_mm > 0);
