-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

-- The same for all the issues of a magazine. Not known for those added before this column.
ALTER TABLE magazine_series
    ADD COLUMN publisher TEXT CHECK (trim(publisher) <> '');
