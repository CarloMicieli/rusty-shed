-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

-- The seed entries this database has already received. The seed offers each of them only once, so
-- that an entry deleted by the user, or removed by a merge, does not come back at the next start.
CREATE TABLE seeded_entries
(
    id TEXT PRIMARY KEY NOT NULL
) WITHOUT ROWID;
