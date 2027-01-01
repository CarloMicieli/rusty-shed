use crate::collecting::domain::OwnedRollingStockId;
use crate::core::domain::Language;
use crate::dcc_management::domain::{Decoder, DecoderId, DigitalRollingStockId};
use crate::dcc_management::infrastructure::entities::{
    DecoderRow, DigitalRollingStockRow, EnrichedRow, InstallableRow, SummaryRow,
};

/// Condition on `collection_items ci` that keeps the models the user has at home:
/// not sold or removed, and not a preorder that has yet to arrive.
///
/// The SQL counterpart of `CollectionItemView::is_owned`.
pub(super) const OWNED_ITEM: &str = "ci.removed_date IS NULL
          AND NOT EXISTS (
              SELECT 1 FROM purchase_infos pi
              WHERE pi.collection_item_id = ci.id
                AND pi.purchase_type IN ('PREORDER', 'SOLD')
          )";

/// A vehicle on the roster: a decoder drives it, with or without an address, or it came with one
/// that is not on record and has an address. An address left without a decoder in any other vehicle
/// doesn't count.
const ON_ROSTER: &str = "CASE
              WHEN d.id IS NULL THEN ors.dcc_address IS NOT NULL
                   AND COALESCE(rs.control IN ('DCC_SOUND', 'DCC_FITTED'), 0)
              ELSE d.decoder_type != 'FUNCTION'
          END";

async fn ensure_owned_rolling_stock_exists(
    executor: &mut sqlx::SqliteConnection,
    owned_rolling_stock_id: &str,
) -> Result<(), sqlx::Error> {
    let exists: Option<i64> =
        sqlx::query_scalar("SELECT 1 FROM owned_rolling_stocks WHERE id = ?1 LIMIT 1")
            .bind(owned_rolling_stock_id)
            .fetch_optional(&mut *executor)
            .await?;

    if exists.is_some() {
        Ok(())
    } else {
        Err(sqlx::Error::RowNotFound)
    }
}

/// Fetch a single `digital_rolling_stocks` row by primary key.
///
/// Returns `Ok(None)` when no row matches.
///
/// # Errors
/// Propagates any [`sqlx::Error`] from the underlying query.
pub async fn find_digital_rolling_stock_by_id(
    executor: &mut sqlx::SqliteConnection,
    id: &DigitalRollingStockId,
) -> Result<Option<DigitalRollingStockRow>, sqlx::Error> {
    let sql = r#"
        SELECT
            ors.id,
            ors.id AS owned_rolling_stock_id,
            ors.dcc_address,
            ors.installed_decoder_id
        FROM owned_rolling_stocks ors
        WHERE ors.id = ?1
          AND (ors.dcc_address IS NOT NULL OR ors.installed_decoder_id IS NOT NULL)
        LIMIT 1
    "#;

    sqlx::query_as::<_, DigitalRollingStockRow>(sql)
        .bind(id)
        .fetch_optional(executor)
        .await
}

/// Apply the `Created` event by digitalizing an existing owned rolling stock.
///
/// # Errors
/// Propagates any [`sqlx::Error`] from the underlying query.
pub async fn insert_digital_rolling_stock(
    executor: &mut sqlx::SqliteConnection,
    _id: &DigitalRollingStockId,
    owned_rolling_stock_id: &OwnedRollingStockId,
    dcc_address: u16,
    decoder_id: Option<DecoderId>,
    from_stock: bool,
) -> Result<(), sqlx::Error> {
    let sql = r#"
        UPDATE owned_rolling_stocks
        SET dcc_address = ?1,
            installed_decoder_id = ?2,
            decoder_from_stock = ?3
        WHERE id = ?4
    "#;

    sqlx::query(sql)
        .bind(dcc_address)
        .bind(decoder_id)
        .bind(from_stock)
        .bind(owned_rolling_stock_id)
        .execute(&mut *executor)
        .await?;

    ensure_owned_rolling_stock_exists(executor, owned_rolling_stock_id.as_ref()).await?;

    Ok(())
}

/// Update `installed_decoder_id` for an existing digital rolling stock row.
///
/// # Errors
/// Propagates any [`sqlx::Error`] from the underlying query.
pub async fn update_digital_rolling_stock_decoder(
    executor: &mut sqlx::SqliteConnection,
    id: &DigitalRollingStockId,
    decoder_id: Option<DecoderId>,
    from_stock: bool,
) -> Result<(), sqlx::Error> {
    let sql = r#"
        UPDATE owned_rolling_stocks
        SET installed_decoder_id = ?1,
            decoder_from_stock = ?2
        WHERE id = ?3
    "#;

    sqlx::query(sql)
        .bind(decoder_id)
        .bind(from_stock)
        .bind(id)
        .execute(&mut *executor)
        .await?;

    ensure_owned_rolling_stock_exists(executor, id.as_ref()).await?;

    Ok(())
}

/// Update the `dcc_address` for an existing digital rolling stock row, or clear it with `None`.
///
/// # Errors
/// Propagates any [`sqlx::Error`] from the underlying query.
pub async fn update_digital_rolling_stock_address(
    executor: &mut sqlx::SqliteConnection,
    id: &DigitalRollingStockId,
    dcc_address: Option<u16>,
) -> Result<(), sqlx::Error> {
    let sql = r#"
        UPDATE owned_rolling_stocks
        SET dcc_address = ?1
        WHERE id = ?2
    "#;

    sqlx::query(sql)
        .bind(dcc_address)
        .bind(id)
        .execute(&mut *executor)
        .await?;

    ensure_owned_rolling_stock_exists(executor, id.as_ref()).await?;

    Ok(())
}

/// Clear the decoder and the DCC address of a digital rolling stock row.
///
/// # Errors
/// Propagates any [`sqlx::Error`] from the underlying query.
pub async fn clear_digital_rolling_stock(
    executor: &mut sqlx::SqliteConnection,
    id: &DigitalRollingStockId,
) -> Result<(), sqlx::Error> {
    let sql = r#"
        UPDATE owned_rolling_stocks
        SET dcc_address = NULL,
            installed_decoder_id = NULL,
            decoder_from_stock = 0
        WHERE id = ?1
    "#;

    sqlx::query(sql).bind(id).execute(&mut *executor).await?;

    ensure_owned_rolling_stock_exists(executor, id.as_ref()).await?;

    Ok(())
}

/// Run the enriched JOIN query that backs the `DigitalRollingStockView` list.
///
/// Lists the vehicles the user has at home that have a decoder, those without an
/// address last. Excludes `FUNCTION`-type decoders and orders by `dcc_address ASC`.
///
/// # Errors
/// Propagates any [`sqlx::Error`] from the underlying query.
pub async fn find_all_digital_rolling_stocks_view(
    executor: &mut sqlx::SqliteConnection,
    lang: Language,
) -> Result<Vec<EnrichedRow>, sqlx::Error> {
    let sql = format!(
        r#"
        SELECT
            ors.id,
            ors.id AS owned_rolling_stock_id,
            ors.dcc_address,
            ors.decoder_from_stock,
            d.id AS decoder_id,
            d.product_code AS decoder_product_code,
            d.decoder_type,
            d.protocol AS decoder_protocol,
            d.decoder_interface,
            m.name AS manufacturer_name,
            rsd.category,
            rs.road_number,
            rsd.series_code,
            t.description,
            rsd.railway_company_name,
            rm.scale,
            rm.epoch,
            rm.power_method,
            ci.id AS collection_item_id,
            ci.railway_model_id
        FROM owned_rolling_stocks ors
        LEFT JOIN decoders d ON ors.installed_decoder_id = d.id
        LEFT JOIN manufacturers m ON d.manufacturer_id = m.id
        LEFT JOIN rolling_stocks rs ON ors.rolling_stock_id = rs.id
        LEFT JOIN rolling_stock_details rsd
               ON rsd.rolling_stock_id = ors.rolling_stock_id AND rsd.language_code = 'en'
        JOIN collection_items ci ON ors.collection_item_id = ci.id
        LEFT JOIN railway_models rm ON ci.railway_model_id = rm.id
        LEFT JOIN railway_model_translations t
               ON t.railway_model_id = rm.id AND t.language_code = (
                    SELECT language_code FROM railway_model_translations
                    WHERE railway_model_id = rm.id AND TRIM(COALESCE(description, '')) <> ''
                    ORDER BY language_code <> ?1, language_code <> 'en', language_code
                    LIMIT 1
                )
        WHERE {ON_ROSTER}
          AND {OWNED_ITEM}
        ORDER BY ors.dcc_address IS NULL, ors.dcc_address ASC
    "#
    );

    sqlx::query_as::<_, EnrichedRow>(sqlx::AssertSqlSafe(sql))
        .bind(lang.to_string())
        .fetch_all(executor)
        .await
}

/// Run the COUNT/CASE summary query for the digital overview dashboard.
///
/// # Errors
/// Propagates any [`sqlx::Error`] from the underlying query.
pub async fn get_digital_summary(
    executor: &mut sqlx::SqliteConnection,
) -> Result<SummaryRow, sqlx::Error> {
    let sql = format!(
        r#"
        SELECT
            COALESCE(SUM(CASE WHEN rs.is_dummy = 0 OR rs.is_dummy IS NULL THEN 1 ELSE 0 END), 0) as total_non_dummy,
            COALESCE(SUM(
                CASE
                    WHEN (rs.is_dummy = 0 OR rs.is_dummy IS NULL)
                    AND (
                        rs.control IN ('DCC_SOUND', 'DCC_FITTED')
                        OR ors.dcc_address IS NOT NULL
                        OR ors.installed_decoder_id IS NOT NULL
                    )
                    THEN 1
                    ELSE 0
                END
            ), 0) as digital_count
        FROM owned_rolling_stocks ors
        LEFT JOIN rolling_stocks rs ON ors.rolling_stock_id = rs.id
        JOIN collection_items ci ON ors.collection_item_id = ci.id
        WHERE {OWNED_ITEM}
    "#
    );

    sqlx::query_as::<_, SummaryRow>(sqlx::AssertSqlSafe(sql))
        .fetch_one(executor)
        .await
}

/// Check whether a DCC address is already assigned, optionally excluding one
/// record by its ID (used when updating an existing entry).
///
/// Models that were sold or removed no longer hold on to their address.
///
/// Returns the [`DigitalRollingStockId`] of the conflicting row, or `None` if
/// the address is free.
///
/// # Errors
/// Propagates any [`sqlx::Error`] from the underlying query.
pub async fn check_address_exists(
    executor: &mut sqlx::SqliteConnection,
    address: u16,
    exclude_id: Option<&DigitalRollingStockId>,
) -> Result<Option<DigitalRollingStockId>, sqlx::Error> {
    let sql = r#"
        SELECT ors.id
        FROM owned_rolling_stocks ors
        JOIN collection_items ci ON ors.collection_item_id = ci.id
        WHERE ors.dcc_address = ?1
        AND ors.id != ?2
        AND ci.removed_date IS NULL
        LIMIT 1
    "#;

    let exclude_id_str = exclude_id.map(|id| id.to_string()).unwrap_or_default();

    let row: Option<(DigitalRollingStockId,)> = sqlx::query_as(sql)
        .bind(address)
        .bind(&exclude_id_str)
        .fetch_optional(executor)
        .await?;

    Ok(row.map(|(id,)| id))
}

/// Query rolling stocks that are eligible for DCC decoder installation.
///
/// Excludes dummy models, removed collection items and preorders.
///
/// # Errors
/// Propagates any [`sqlx::Error`] from the underlying query.
pub async fn find_installable_rolling_stocks(
    executor: &mut sqlx::SqliteConnection,
    lang: Language,
) -> Result<Vec<InstallableRow>, sqlx::Error> {
    let sql = format!(
        r#"
        SELECT
            ors.id AS owned_rolling_stock_id,
            rsd.category,
            rs.road_number,
            rsd.series_code,
            rsd.railway_company_name,
            rm.scale,
            rm.epoch,
            CASE
                WHEN {ON_ROSTER} THEN 1
                ELSE 0
            END AS has_decoder,
            rs.dcc_interface,
            rs.control,
            t.description,
            ci.id AS collection_item_id,
            ci.railway_model_id
        FROM owned_rolling_stocks ors
        LEFT JOIN rolling_stocks rs ON ors.rolling_stock_id = rs.id
        LEFT JOIN rolling_stock_details rsd
               ON rsd.rolling_stock_id = ors.rolling_stock_id AND rsd.language_code = 'en'
        LEFT JOIN decoders d ON ors.installed_decoder_id = d.id
        JOIN collection_items ci ON ors.collection_item_id = ci.id
        LEFT JOIN railway_models rm ON rm.id = ci.railway_model_id
        LEFT JOIN railway_model_translations t
               ON t.railway_model_id = ci.railway_model_id AND t.language_code = (
                    SELECT language_code FROM railway_model_translations
                    WHERE railway_model_id = ci.railway_model_id AND TRIM(COALESCE(description, '')) <> ''
                    ORDER BY language_code <> ?1, language_code <> 'en', language_code
                    LIMIT 1
                )
        WHERE {OWNED_ITEM}
        AND (rs.is_dummy = 0 OR rs.is_dummy IS NULL)
        ORDER BY rs.road_number ASC, ors.id ASC
    "#
    );

    sqlx::query_as::<_, InstallableRow>(sqlx::AssertSqlSafe(sql))
        .bind(lang.to_string())
        .fetch_all(executor)
        .await
}

/// Fetch all decoder rows ordered by `id`.
///
/// # Errors
/// Propagates any [`sqlx::Error`] from the underlying query.
pub async fn find_all_decoders(
    executor: &mut sqlx::SqliteConnection,
) -> Result<Vec<DecoderRow>, sqlx::Error> {
    let sql = r#"
        SELECT id, manufacturer_id, product_code, decoder_type, protocol, decoder_interface
        FROM decoders
        ORDER BY id
    "#;

    sqlx::query_as::<_, DecoderRow>(sql)
        .fetch_all(executor)
        .await
}
/// Tell whether a decoder has the same id, or the same manufacturer and product code.
///
/// A merge moves decoders to another manufacturer without changing their ids, so neither check is
/// enough alone.
///
/// # Errors
/// Propagates any [`sqlx::Error`] from the underlying query.
pub async fn has_decoder(
    executor: &mut sqlx::SqliteConnection,
    decoder: &Decoder,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM decoders \
         WHERE id = ?1 OR (manufacturer_id = ?2 AND product_code = ?3 COLLATE NOCASE))",
    )
    .bind(&decoder.id)
    .bind(&decoder.manufacturer_id)
    .bind(&decoder.product_code)
    .fetch_one(executor)
    .await
}

/// Insert a decoder.
///
/// # Errors
/// Propagates any [`sqlx::Error`] from the underlying query.
pub async fn insert_decoder(
    executor: &mut sqlx::SqliteConnection,
    decoder: &Decoder,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO decoders (id, manufacturer_id, product_code, decoder_type, protocol, decoder_interface) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
    )
    .bind(&decoder.id)
    .bind(&decoder.manufacturer_id)
    .bind(&decoder.product_code)
    .bind(&decoder.decoder_type)
    .bind(&decoder.protocol)
    .bind(decoder.decoder_interface)
    .execute(executor)
    .await?;
    Ok(())
}
