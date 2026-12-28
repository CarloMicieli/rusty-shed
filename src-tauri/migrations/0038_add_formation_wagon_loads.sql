-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

-- The containers on a wagon of a train, in the order in which the user listed them. They belong to
-- the place in the train, not to the model that is there.
CREATE TABLE formation_element_loads
(
    element_id TEXT    NOT NULL,
    position   INTEGER NOT NULL CHECK (position >= 0),
    size       TEXT    NOT NULL CHECK (size IN ('FEET20', 'FEET30', 'FEET40', 'FEET45')),
    livery     TEXT,
    quantity   INTEGER NOT NULL CHECK (quantity BETWEEN 1 AND 99),
    PRIMARY KEY (element_id, position),
    FOREIGN KEY (element_id) REFERENCES formation_elements (id) ON DELETE CASCADE
);
