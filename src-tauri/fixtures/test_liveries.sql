-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

INSERT INTO railway_companies (id, name)
VALUES ('trn:railway-company:fs', 'FS'),
       ('trn:railway-company:db', 'db');

INSERT INTO liveries (id, railway_company_id, code, is_custom)
VALUES ('trn:livery:fs-castano-isabella', 'trn:railway-company:fs', 'castano-isabella', 0),
       ('trn:livery:fs-verde', 'trn:railway-company:fs', 'verde', 1),
       ('trn:livery:db-rosso', 'trn:railway-company:db', 'rosso', 0);

-- "verde" has no name at all
INSERT INTO livery_translations (livery_id, language_code, name)
VALUES ('trn:livery:fs-castano-isabella', 'it', 'Castano / Isabella'),
       ('trn:livery:fs-castano-isabella', 'en', 'Brown / Isabelline'),
       ('trn:livery:db-rosso', 'it', 'Rosso'),
       ('trn:livery:db-rosso', 'en', 'Red'),
       ('trn:livery:db-rosso', 'de', 'Rot'),
       ('trn:livery:db-rosso', 'fr', 'Rouge');

-- Two rolling stocks of one model with the first livery
INSERT INTO manufacturers (id, name)
VALUES ('trn:manufacturer:acme', 'ACME');

INSERT INTO railway_models (id, manufacturer_id, product_code, epoch, category, scale, power_method)
VALUES ('trn:railway-model:acme-1', 'trn:manufacturer:acme', '1', 'III', 'LOCOMOTIVES', 'H0', 'DC');

INSERT INTO railway_model_translations (railway_model_id, language_code, description)
VALUES ('trn:railway-model:acme-1', 'en', 'Two locomotives');

INSERT INTO prototypes (id, railway_company_id, series_code, specification_type)
VALUES ('trn:prototype:fs-e428', 'trn:railway-company:fs', 'E.428', 'LOCOMOTIVE');

INSERT INTO rolling_stocks (id, railway_model_id, prototype_id, livery_id)
VALUES ('trn:rolling-stock:1', 'trn:railway-model:acme-1', 'trn:prototype:fs-e428', 'trn:livery:fs-castano-isabella'),
       ('trn:rolling-stock:2', 'trn:railway-model:acme-1', 'trn:prototype:fs-e428', 'trn:livery:fs-castano-isabella');
