-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

-- Where the user knows a train from: a book, a page on the web, a timetable.
CREATE TABLE formation_sources
(
    id           TEXT PRIMARY KEY NOT NULL,
    formation_id TEXT             NOT NULL REFERENCES train_formations (id) ON DELETE CASCADE,
    position     INTEGER          NOT NULL,
    title        TEXT             NOT NULL,
    link         TEXT CHECK (link LIKE 'http://%' OR link LIKE 'https://%'),
    note         TEXT
);

CREATE INDEX idx_formation_sources_formation ON formation_sources (formation_id, position);
