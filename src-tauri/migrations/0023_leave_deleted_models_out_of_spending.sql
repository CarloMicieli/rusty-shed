-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

-- The same view as before, without the models that were deleted: they stay in the collection with the
-- date they were removed, as the sold ones do. The money spent on a sold model was spent.
DROP VIEW purchase_values;

-- What each purchase of any kind cost: as it was paid, and in the currency of the collection.
-- Amounts are those of the whole purchase. Pre-orders have none until they are received.
CREATE VIEW purchase_values AS
SELECT 'RAILWAY_MODEL' AS kind,
       pi.id AS purchase_id,
       pi.collection_item_id,
       pi.purchase_date,
       purchased_price_amount AS purchase_amount,
       purchased_price_currency AS purchase_currency,
       COALESCE(normalized_amount, purchased_price_amount) AS collection_value,
       COALESCE(normalized_currency, purchased_price_currency) AS collection_currency,
       exchange_rate,
       exchange_rate_date,
       exchange_rate_provider
FROM purchase_infos pi
JOIN collection_items ci ON ci.id = pi.collection_item_id
WHERE ci.removed_date IS NULL OR pi.purchase_type = 'SOLD'
UNION ALL
SELECT 'TRACK',
       id,
       NULL,
       purchase_date,
       price_amount,
       price_currency,
       COALESCE(normalized_amount, price_amount),
       COALESCE(normalized_currency, price_currency),
       exchange_rate,
       exchange_rate_date,
       exchange_rate_provider
FROM track_purchases
UNION ALL
SELECT 'SCENERY',
       id,
       NULL,
       purchase_date,
       price_amount,
       price_currency,
       COALESCE(normalized_amount, price_amount),
       COALESCE(normalized_currency, price_currency),
       exchange_rate,
       exchange_rate_date,
       exchange_rate_provider
FROM scenery_purchases
UNION ALL
SELECT 'DECODER',
       id,
       NULL,
       purchase_date,
       quantity * unit_price_amount,
       price_currency,
       COALESCE(normalized_amount, quantity * unit_price_amount),
       COALESCE(normalized_currency, price_currency),
       exchange_rate,
       exchange_rate_date,
       exchange_rate_provider
FROM decoder_purchases
UNION ALL
SELECT 'SPARE_PART',
       id,
       NULL,
       purchase_date,
       quantity * unit_price_amount,
       price_currency,
       COALESCE(normalized_amount, quantity * unit_price_amount),
       COALESCE(normalized_currency, price_currency),
       exchange_rate,
       exchange_rate_date,
       exchange_rate_provider
FROM spare_purchases
UNION ALL
SELECT 'PUBLICATION',
       publication_id,
       NULL,
       purchase_date,
       price_amount,
       price_currency,
       COALESCE(normalized_amount, price_amount),
       COALESCE(normalized_currency, price_currency),
       exchange_rate,
       exchange_rate_date,
       exchange_rate_provider
FROM publication_purchases;
