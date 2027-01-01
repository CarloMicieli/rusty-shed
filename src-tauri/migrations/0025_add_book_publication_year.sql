-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

-- The year the book came out, not the one it was bought in. Magazine issues have it in their period.
ALTER TABLE books
    ADD COLUMN publication_year INTEGER CHECK (publication_year BETWEEN 1800 AND 9999);
