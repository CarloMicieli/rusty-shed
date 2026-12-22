-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

-- A rolling stock together with its prototype and livery, once for each language.
--
-- Every query that shows a rolling stock reads it from here, with a condition on language_code,
-- so that the rules are written only once:
-- * the type, the service level and the nickname of the rolling stock win over the prototype's;
-- * the service level of the prototype goes with its type, and not with another one;
-- * a text falls back from the language asked for to English, and then to any other.
CREATE VIEW rolling_stock_details AS
WITH lang (code) AS (VALUES ('en'), ('it'), ('de'), ('fr'))
SELECT rs.id           AS rolling_stock_id,
       lang.code       AS language_code,
       rs.railway_model_id,
       rs.prototype_id,
       rs.livery_id,
       p.specification_type AS category,
       p.railway_company_id,
       rc.name         AS railway_company_name,
       rc.country_code AS railway_company_country_code,
       p.series_code,
       p.variant_code,
       COALESCE((SELECT t.series_label FROM prototype_translations t WHERE t.prototype_id = p.id AND t.language_code = lang.code),
                (SELECT t.series_label FROM prototype_translations t WHERE t.prototype_id = p.id AND t.language_code = 'en'),
                (SELECT t.series_label FROM prototype_translations t WHERE t.prototype_id = p.id AND t.series_label IS NOT NULL
                 ORDER BY t.language_code LIMIT 1),
                p.variant_code) AS series_label,
       COALESCE(rs.type_override, p.locomotive_type, p.passenger_car_type, p.freight_car_type,
                p.railcar_type, p.electric_multiple_unit_type) AS rolling_stock_type,
       CASE
           WHEN rs.type_override IS NULL THEN COALESCE(rs.service_level_override, p.service_level)
           ELSE rs.service_level_override
       END             AS service_level,
       COALESCE(rs.friendly_name,
                (SELECT t.friendly_name FROM prototype_translations t WHERE t.prototype_id = p.id AND t.language_code = lang.code),
                (SELECT t.friendly_name FROM prototype_translations t WHERE t.prototype_id = p.id AND t.language_code = 'en'),
                (SELECT t.friendly_name FROM prototype_translations t WHERE t.prototype_id = p.id AND t.friendly_name IS NOT NULL
                 ORDER BY t.language_code LIMIT 1)) AS friendly_name,
       COALESCE((SELECT t.name FROM livery_translations t WHERE t.livery_id = rs.livery_id AND t.language_code = lang.code),
                (SELECT t.name FROM livery_translations t WHERE t.livery_id = rs.livery_id AND t.language_code = 'en'),
                (SELECT t.name FROM livery_translations t WHERE t.livery_id = rs.livery_id AND t.name IS NOT NULL
                 ORDER BY t.language_code LIMIT 1)) AS livery,
       rs.road_number,
       rs.depot,
       rs.is_dummy
FROM rolling_stocks rs
         JOIN prototypes p ON p.id = rs.prototype_id
         JOIN railway_companies rc ON rc.id = p.railway_company_id
         CROSS JOIN lang;
