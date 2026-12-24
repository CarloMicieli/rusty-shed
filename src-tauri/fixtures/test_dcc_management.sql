-- Fixtures for dcc_management integration tests

PRAGMA foreign_keys = ON;
BEGIN TRANSACTION;

-- sample manufacturer
INSERT INTO manufacturers (id, name)
VALUES ('trn:manufacturer:acme', 'ACME');

-- sample decoder
INSERT INTO decoders (id, manufacturer_id, product_code, decoder_type, protocol, decoder_interface)
VALUES ('trn:decoder:acme:d-100', 'trn:manufacturer:acme', 'D-100', 'PLAIN', 'DCC', 'PLUX_22');

-- sample railway company
INSERT INTO railway_companies (id, name)
VALUES ('trn:railway-company:test', 'Test Railway');

-- sample railway model
INSERT INTO railway_models (id, manufacturer_id, product_code, epoch, category, scale, power_method)
VALUES ('trn:railway-model:acme:test-001', 'trn:manufacturer:acme', 'TEST-001', 'III', 'STARTER_SETS', 'H0', 'AC');

INSERT INTO railway_model_translations (railway_model_id, language_code, description)
VALUES ('trn:railway-model:acme:test-001', 'en', 'Test Model');

-- sample collection and collection item referenced by owned rolling stock
INSERT INTO collections (id, name)
VALUES ('trn:collection:test', 'Test Collection');

INSERT INTO collection_items (id, collection_id, railway_model_id, added_date)
VALUES ('trn:collection-item:test', 'trn:collection:test', 'trn:railway-model:acme:test-001', '2026-01-01');

-- sample rolling stock
INSERT INTO prototypes (id, railway_company_id, series_code, specification_type)
VALUES ('trn:prototype:test-e428', 'trn:railway-company:test', 'E.428', 'LOCOMOTIVE');

INSERT INTO rolling_stocks (id, railway_model_id, prototype_id, road_number, control, is_dummy)
VALUES ('trn:rolling-stock:test', 'trn:railway-model:acme:test-001', 'trn:prototype:test-e428', '001', 'DCC_READY', 0);

-- sample owned rolling stock
INSERT INTO owned_rolling_stocks (id, rolling_stock_id, collection_item_id, dcc_address, installed_decoder_id)
VALUES ('trn:owned-rolling-stock:11111111-1111-1111-1111-111111111111', 'trn:rolling-stock:test', 'trn:collection-item:test', 500, 'trn:decoder:acme:d-100');

COMMIT;
