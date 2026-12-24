-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

-- One product of every kind that can be bought, none of them bought yet.

INSERT INTO manufacturers (id, name)
VALUES ('trn:manufacturer:acme', 'ACME');

INSERT INTO sellers (id, name, type)
VALUES ('trn:seller:shop', 'Shop', 'SHOP');

INSERT INTO decoders (id, manufacturer_id, product_code, decoder_type, protocol, decoder_interface)
VALUES ('trn:decoder:acme:d-100', 'trn:manufacturer:acme', 'D-100', 'SOUND', 'MFX', 'NEM_652');

INSERT INTO publications (id, type, language)
VALUES ('trn:publication:freight-cars', 'BOOK', 'en');
INSERT INTO books (publication_id, title, publisher)
VALUES ('trn:publication:freight-cars', 'Freight Cars', 'Rail Press');
INSERT INTO book_authors (publication_id, position, name)
VALUES ('trn:publication:freight-cars', 0, 'Zoe Smith');

INSERT INTO track_products (id, track_id, manufacturer_id, product_code, with_roadbed)
VALUES ('trn:track-product:acme:60100', 'trn:track:acme:60100', 'trn:manufacturer:acme', '60100', 0);
INSERT INTO track_product_translations (track_id, language_code, description)
VALUES ('trn:track:acme:60100', 'en', 'Straight track');
INSERT INTO track_inventories (id, name)
VALUES ('trn:track-inventory:00000000-0000-0000-0000-000000000001', 'Layout');

INSERT INTO scenery_products (id, manufacturer_id, product_code, scale)
VALUES ('trn:scenery:acme:110113', 'trn:manufacturer:acme', '110113', 'H0');
INSERT INTO scenery_product_translations (scenery_id, language_code, description)
VALUES ('trn:scenery:acme:110113', 'en', 'Country station');
INSERT INTO scenery_inventories (id, name)
VALUES ('trn:scenery-inventory:layout', 'Layout');

INSERT INTO spare_products (id, name, manufacturer_id, part_type, package_size)
VALUES ('trn:spare-product:couplers', 'Close couplers', 'trn:manufacturer:acme', 'COUPLERS', 10);
