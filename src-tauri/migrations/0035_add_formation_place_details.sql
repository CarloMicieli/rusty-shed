-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

-- What the real train had at each place, as far as the user knows. All of it is optional.
ALTER TABLE formation_elements
    ADD COLUMN service_level TEXT CHECK (service_level IN ('FIRST', 'SECOND', 'THIRD', 'FIRST_SECOND', 'SECOND_THIRD',
                                                           'FIRST_SECOND_THIRD'));
ALTER TABLE formation_elements
    ADD COLUMN livery_id TEXT REFERENCES liveries (id) ON DELETE RESTRICT;
ALTER TABLE formation_elements
    ADD COLUMN road_number TEXT;
ALTER TABLE formation_elements
    ADD COLUMN note TEXT;
ALTER TABLE formation_elements
    ADD COLUMN evidence TEXT CHECK (evidence IN ('DOCUMENTED', 'ASSUMED'));

CREATE INDEX idx_formation_elements_livery ON formation_elements (livery_id);
