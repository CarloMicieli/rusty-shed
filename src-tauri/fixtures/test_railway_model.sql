-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

INSERT INTO manufacturers (id, name, registered_company_name, country_code, status, created_at, updated_at)
VALUES ('trn:manufacturer:acme',
        'ACME',
        null,
        'IT',
        'ACTIVE',
        '2025-12-26T15:50:13.995315135+00:00',
        '2025-12-26 15:50:14');

INSERT INTO railway_companies (id, name, registered_company_name, country_code, status, created_at, updated_at)
VALUES ('trn:railway-company:fs',
        'FS',
        'Ferrovie dello Stato',
        'IT',
        'ACTIVE',
        '2025-12-26T15:50:13.995410967+00:00',
        '2025-12-26 15:50:14');

INSERT INTO prototypes (id, railway_company_id, series_code, variant_code, is_motorized, specification_type,
                        locomotive_type, passenger_car_type, service_level)
VALUES ('trn:prototype:fs-e444', 'trn:railway-company:fs', 'E.444', NULL, 1, 'LOCOMOTIVE', 'ELECTRIC_LOCOMOTIVE', NULL, NULL),
       ('trn:prototype:fs-uic-x-1970', 'trn:railway-company:fs', 'UIC-X', '1970', 0, 'PASSENGER_CAR', NULL, 'OPEN_COACH', 'SECOND');

INSERT INTO prototype_translations (prototype_id, language_code, series_label, friendly_name)
VALUES ('trn:prototype:fs-e444', 'it', NULL, 'Tartaruga'),
       ('trn:prototype:fs-uic-x-1970', 'it', 'Tipo 1970', NULL);

INSERT INTO liveries (id, railway_company_id, code)
VALUES ('trn:livery:fs-grigio-nebbia-blu-orientale', 'trn:railway-company:fs', 'grigio-nebbia-blu-orientale');

INSERT INTO livery_translations (livery_id, language_code, name)
VALUES ('trn:livery:fs-grigio-nebbia-blu-orientale', 'it', 'Grigio nebbia / Blu orientale'),
       ('trn:livery:fs-grigio-nebbia-blu-orientale', 'en', 'Fog grey / Oriental blue');

-- 1. Insert the FS E.444.005 "Tartaruga" (Electric Locomotive)
INSERT INTO railway_models (id, manufacturer_id, product_code, power_method, scale, epoch, category,
                            availability_status)
VALUES ('trn:railway-model:acme:60100',
        'trn:manufacturer:acme',
        '60100',
        'DC',
        'H0',
        'IV',
        'LOCOMOTIVES',
        'AVAILABLE');

INSERT INTO railway_model_translations (railway_model_id, language_code, description)
VALUES ('trn:railway-model:acme:60100', 'en', 'Locomotiva elettrica E.444.005 Tartaruga');

INSERT INTO rolling_stocks (id, railway_model_id, prototype_id, livery_id, length_millimeters, technical_lights,
                            road_number, dcc_interface, control, is_dummy)
VALUES ('trn:rolling-stock:70300b1c-b1df-475f-a7be-291e435b1cf8',
        'trn:railway-model:acme:60100',
        'trn:prototype:fs-e444',
        'trn:livery:fs-grigio-nebbia-blu-orientale',
        195.0,
        'White/Red directional',
        'E.444.005',
        'MTC_21',
        'DCC_READY',
        0);

INSERT INTO railway_models (id, manufacturer_id, product_code, power_method, scale, epoch, category,
                            availability_status)
VALUES ('trn:railway-model:acme:1234',
        'trn:manufacturer:acme',
        '1234',
        'DC',
        'H0',
        'IV',
        'TRAIN_SETS',
        'AVAILABLE');

INSERT INTO railway_model_translations (railway_model_id, language_code, description)
VALUES ('trn:railway-model:acme:1234', 'en', 'Test Train Set');
