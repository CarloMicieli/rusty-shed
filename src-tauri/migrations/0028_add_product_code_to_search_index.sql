-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

-- The search finds the railway models by product code too. An FTS5 table can't get new columns, so
-- the index is created again. The rows are the same the application writes when a model is saved.
DROP TABLE railway_model_search_idx;

-- Kept in sync by the application whenever a model is saved
CREATE VIRTUAL TABLE railway_model_search_idx USING fts5 (
    railway_model_id UNINDEXED,
    language_code UNINDEXED,
    description,
    details,
    manufacturer_name,
    product_code,
    rolling_stocks_text, -- road numbers, classes, nicknames, liveries and depots
    tokenize = 'unicode61'
);

INSERT INTO railway_model_search_idx (
    railway_model_id, language_code, description, details, manufacturer_name, product_code,
    rolling_stocks_text
)
WITH lang (code) AS (VALUES ('en'), ('it'), ('de'), ('fr'))
SELECT rm.id,
       lang.code,
       COALESCE(t_description.description, ''),
       COALESCE(t_details.details, ''),
       COALESCE(m.name, ''),
       rm.product_code,
       COALESCE((SELECT group_concat(search_text, ' ')
                 FROM (SELECT concat_ws(' ', d.road_number, d.series_code, d.series_label,
                                        d.friendly_name, d.livery, d.depot) AS search_text
                       FROM rolling_stock_details d
                       WHERE d.railway_model_id = rm.id AND d.language_code = lang.code
                       ORDER BY d.rolling_stock_id)), '')
FROM railway_models rm
         JOIN manufacturers m ON m.id = rm.manufacturer_id
         CROSS JOIN lang
         LEFT JOIN railway_model_translations t_description
                   ON t_description.railway_model_id = rm.id AND t_description.language_code = (
                       SELECT language_code FROM railway_model_translations
                       WHERE railway_model_id = rm.id AND TRIM(COALESCE(description, '')) <> ''
                       ORDER BY language_code <> lang.code, language_code <> 'en', language_code
                       LIMIT 1)
         LEFT JOIN railway_model_translations t_details
                   ON t_details.railway_model_id = rm.id AND t_details.language_code = (
                       SELECT language_code FROM railway_model_translations
                       WHERE railway_model_id = rm.id AND TRIM(COALESCE(details, '')) <> ''
                       ORDER BY language_code <> lang.code, language_code <> 'en', language_code
                       LIMIT 1);
