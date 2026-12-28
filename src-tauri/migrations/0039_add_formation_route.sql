-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

-- Where the real train ran, and under which number. All of it is optional.
ALTER TABLE train_formations
    ADD COLUMN origin TEXT;
ALTER TABLE train_formations
    ADD COLUMN destination TEXT;
ALTER TABLE train_formations
    ADD COLUMN train_number TEXT;
