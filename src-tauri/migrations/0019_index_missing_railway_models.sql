-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

-- Adds to the search index the models that are not there: those created while recording an
-- acquisition were left out until they were saved again. The rows are the same the application
-- writes when a model is saved.
INSERT INTO railway_model_search_idx (
    railway_model_id, language_code, description, details, manufacturer_name, rolling_stocks_text
)
WITH lang (code) AS (VALUES ('en'), ('it'), ('de'), ('fr'))
SELECT rm.id,
       lang.code,
       COALESCE(t_req.description, t_any.description, ''),
       COALESCE(t_req.details, t_any.details, ''),
       COALESCE(m.name, ''),
       COALESCE((SELECT group_concat(search_text, ' ')
                 FROM (SELECT concat_ws(' ', d.road_number, d.series_code, d.series_label,
                                        d.friendly_name, d.livery, d.depot) AS search_text
                       FROM rolling_stock_details d
                       WHERE d.railway_model_id = rm.id AND d.language_code = lang.code
                       ORDER BY d.rolling_stock_id)), '')
FROM railway_models rm
         JOIN manufacturers m ON m.id = rm.manufacturer_id
         CROSS JOIN lang
         LEFT JOIN railway_model_translations t_req
                   ON t_req.railway_model_id = rm.id AND t_req.language_code = lang.code
         LEFT JOIN railway_model_translations t_any
                   ON t_any.railway_model_id = rm.id AND t_any.language_code = (
                       SELECT language_code FROM railway_model_translations
                       WHERE railway_model_id = rm.id
                       ORDER BY language_code <> 'en', language_code
                       LIMIT 1)
WHERE rm.id NOT IN (SELECT railway_model_id FROM railway_model_search_idx);
