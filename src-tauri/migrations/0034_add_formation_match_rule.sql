-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

-- Whether a place in a train needs its very prototype, or accepts any vehicle of its family.
ALTER TABLE formation_elements
    ADD COLUMN match_rule TEXT NOT NULL DEFAULT 'PROTOTYPE' CHECK (match_rule IN ('PROTOTYPE', 'FAMILY'));
