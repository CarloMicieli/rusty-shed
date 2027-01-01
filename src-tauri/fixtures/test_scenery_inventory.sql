-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

INSERT INTO manufacturers (id, name)
VALUES ('trn:manufacturer:faller', 'Faller'),
       ('trn:manufacturer:auhagen', 'Auhagen');

INSERT INTO sellers (id, name, type)
VALUES ('trn:seller:shop', 'Shop', 'SHOP');

INSERT INTO scenery_products (id, manufacturer_id, product_code, scale, length_mm, width_mm, height_mm, delivery_date, category)
VALUES ('trn:scenery:faller:110113', 'trn:manufacturer:faller', '110113', 'H0', 360, 150, 170, '2024/Q3', 'STATIONS'),
       ('trn:scenery:faller:180500', 'trn:manufacturer:faller', '180500', 'NEUTRAL', NULL, NULL, NULL, NULL, NULL),
       ('trn:scenery:auhagen:11331', 'trn:manufacturer:auhagen', '11331', 'TT', 95, 80, 75, '2020', 'RAILWAY_BUILDINGS');

INSERT INTO scenery_product_translations (scenery_id, language_code, description, details)
VALUES ('trn:scenery:faller:110113', 'en', 'Country station', 'With platform'),
       ('trn:scenery:faller:110113', 'it', 'Stazione di campagna', NULL),
       ('trn:scenery:faller:180500', 'en', 'Rock plaster', NULL),
       ('trn:scenery:auhagen:11331', 'de', 'Stellwerk', NULL);

INSERT INTO scenery_product_search_idx (scenery_id, language_code, description, details)
SELECT scenery_id, language_code, COALESCE(description, ''), COALESCE(details, '')
FROM scenery_product_translations;

INSERT INTO scenery_inventories (id, name, description, created_at)
VALUES ('trn:scenery-inventory:layout', 'Layout', 'The main layout', '2026-01-01 10:00:00'),
       ('trn:scenery-inventory:empty', 'Empty', NULL, '2026-02-01 10:00:00');

INSERT INTO scenery_inventory_items (inventory_id, scenery_id, quantity)
VALUES ('trn:scenery-inventory:layout', 'trn:scenery:faller:110113', 2),
       ('trn:scenery-inventory:layout', 'trn:scenery:auhagen:11331', 5);

-- Not in the order of their dates
INSERT INTO scenery_purchases (id, inventory_id, scenery_id, quantity, price_amount, price_currency, seller_id, purchase_date)
VALUES ('trn:scenery-purchase:second', 'trn:scenery-inventory:layout', 'trn:scenery:auhagen:11331', 3, 4500, 'USD',
        NULL, '2026-03-02'),
       ('trn:scenery-purchase:first', 'trn:scenery-inventory:layout', 'trn:scenery:faller:110113', 2, 7999, 'EUR',
        'trn:seller:shop', '2026-01-15');
