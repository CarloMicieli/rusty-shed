-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

-- What kind of product it is, such as TREES or BUSES. The group of the category follows from it,
-- so it isn't stored. Not known for the products added before this column.
-- As for the type of a track, the application checks the values: a list here could not be
-- extended without building the table again.
ALTER TABLE scenery_products
    ADD COLUMN category TEXT;
