-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

-- What the railway models refer to; the tests add the models and the items

INSERT INTO manufacturers (id, name)
VALUES ('trn:manufacturer:acme', 'SearchBrand GmbH');

INSERT INTO railway_companies (id, name)
VALUES ('trn:railway-company:fs', 'FS');

INSERT INTO prototypes (id, railway_company_id, series_code, specification_type)
VALUES ('trn:prototype:fs-e636', 'trn:railway-company:fs', 'E636', 'LOCOMOTIVE');

INSERT INTO prototype_translations (prototype_id, language_code, friendly_name)
VALUES ('trn:prototype:fs-e636', 'de', 'Lastesel');

-- No French name: it falls back to English
INSERT INTO liveries (id, railway_company_id, code)
VALUES ('trn:livery:fs-castano', 'trn:railway-company:fs', 'castano');

INSERT INTO livery_translations (livery_id, language_code, name)
VALUES ('trn:livery:fs-castano', 'en', 'Brown'),
       ('trn:livery:fs-castano', 'it', 'Castano'),
       ('trn:livery:fs-castano', 'de', 'Braun');

INSERT INTO collections (id, name)
VALUES ('trn:collection:1', 'My Collection');

INSERT INTO wishlists (id, name)
VALUES ('trn:wishlist:1', 'My Wishlist');
