-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

INSERT INTO manufacturers (id, name, status, created_at, updated_at)
VALUES ('trn:manufacturer:coupler-test', 'Coupler Test Manufacturer', 'ACTIVE', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
       ('trn:manufacturer:coupler-acme', 'ACME', 'ACTIVE', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
       ('trn:manufacturer:coupler-roco', 'ROCO', 'ACTIVE', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
       ('trn:manufacturer:coupler-zeta', 'ZETA', 'ACTIVE', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP);

INSERT INTO railway_models (id, manufacturer_id, product_code, power_method, scale, epoch, category)
VALUES ('trn:railway-model:coupler-test:model-1', 'trn:manufacturer:coupler-test', 'CT-1', 'DC', 'H0', 'V', 'LOCOMOTIVES');

INSERT INTO collections (id, name)
VALUES ('trn:collection:coupler-test', 'Coupler Test Collection');

INSERT INTO collection_items (
    id,
    collection_id,
    railway_model_id,
    added_date,
    purchase_condition,
    model_condition,
    box_condition,
    notes
)
VALUES
    (
        'trn:collection-item:coupler-test-1',
        'trn:collection:coupler-test',
        'trn:railway-model:coupler-test:model-1',
        '2026-01-01',
        'NEW',
        'MINT',
        'ORIGINAL_MINT',
        'item 1'
    ),
    (
        'trn:collection-item:coupler-test-2',
        'trn:collection:coupler-test',
        'trn:railway-model:coupler-test:model-1',
        '2026-01-02',
        'NEW',
        'MINT',
        'ORIGINAL_MINT',
        'item 2'
    );

INSERT INTO coupler_types (id, manufacturer_id, name, compatible_socket)
VALUES
    ('trn:coupler:acme:close', 'trn:manufacturer:coupler-acme', 'Close', 'NEM_362'),
    ('trn:coupler:acme:universal', 'trn:manufacturer:coupler-acme', 'Universal', 'NEM_362'),
    ('trn:coupler:roco:standard', 'trn:manufacturer:coupler-roco', 'Standard', 'NEM_362'),
    ('trn:coupler:zeta:hook', 'trn:manufacturer:coupler-zeta', 'Hook', 'NEM_355');

INSERT INTO owned_rolling_stocks (id, collection_item_id, rolling_stock_id, current_coupler_id, notes)
VALUES
    (
        'trn:owned-rolling-stock:coupler-test-1',
        'trn:collection-item:coupler-test-1',
        NULL,
        'trn:coupler:acme:close',
        'has coupler'
    ),
    (
        'trn:owned-rolling-stock:coupler-test-2',
        'trn:collection-item:coupler-test-2',
        NULL,
        NULL,
        'no coupler'
    );
