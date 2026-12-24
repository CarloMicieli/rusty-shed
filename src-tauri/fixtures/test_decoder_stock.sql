-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

-- Purchases of decoders, to be loaded after test_dcc_management.sql, whose only vehicle has a
-- D-100 that was not taken from the stock.

INSERT INTO sellers (id, name, type)
VALUES ('trn:seller:shop', 'Shop', 'SHOP');

INSERT INTO decoders (id, manufacturer_id, product_code, decoder_type, protocol, decoder_interface)
VALUES ('trn:decoder:acme:d-200', 'trn:manufacturer:acme', 'D-200', 'SOUND', 'MFX', 'NEM_652'),
       ('trn:decoder:acme:d-300', 'trn:manufacturer:acme', 'D-300', 'PLAIN', 'DCC', 'NEM_651');

-- Not in the order of their dates; nobody ever bought a D-300
INSERT INTO decoder_purchases (id, decoder_id, quantity, unit_price_amount, price_currency, seller_id, purchase_date)
VALUES ('trn:decoder-purchase:second', 'trn:decoder:acme:d-200', 1, 9900, 'USD', NULL, '2026-02-10'),
       ('trn:decoder-purchase:first', 'trn:decoder:acme:d-100', 3, 2500, 'EUR', 'trn:seller:shop', '2026-01-05'),
       ('trn:decoder-purchase:third', 'trn:decoder:acme:d-100', 2, 2600, 'EUR', 'trn:seller:shop', '2026-03-15');
