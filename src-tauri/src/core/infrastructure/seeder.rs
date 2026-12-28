use crate::core::infrastructure::unit_of_work::begin_write;
use anyhow::Context;
use chrono::Utc;
use csv::{ReaderBuilder, StringRecord};
use sqlx::{QueryBuilder, SqliteConnection, SqlitePool};
use std::collections::{HashMap, HashSet};

static MANUFACTURES: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/seed/manufacturers.csv"
));
static RAILWAY_COMPANIES: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/seed/railway_companies.csv"
));
static DECODERS: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/seed/decoders.csv"));
static SELLERS: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/seed/sellers.csv"));
static TRACK_PRODUCTS: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/seed/track_products.csv"
));
static TRAIN_CATEGORIES: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/seed/train_categories.csv"
));
static PROTOTYPES: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/seed/prototypes.csv"));
static PROTOTYPE_TRANSLATIONS: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/seed/prototype_translations.csv"
));
static LIVERIES: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/seed/liveries.csv"));
static COUPLERS: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/seed/couplers.csv"));

const CHUNK_SIZE: usize = 50;

/// The languages of `prototype_translations.csv`, in the order of its columns.
const TRANSLATION_LANGUAGES: [&str; 4] = ["it", "en", "de", "fr"];

pub async fn seed_manufacturers(pool: &SqlitePool) -> anyhow::Result<()> {
    let mut rdr = ReaderBuilder::new()
        .has_headers(true)
        .from_reader(MANUFACTURES.as_bytes());

    let now = Utc::now().to_rfc3339();

    // Collect records into a Vec so we can chunk them
    let records: Vec<_> = rdr
        .records()
        .collect::<Result<Vec<_>, _>>()
        .context("Failed to parse manufacturers CSV records")?;

    // Start a single transaction for the entire operation
    // This ensures that either all manufacturers are inserted, or none are.
    let mut tx = begin_write(pool)
        .await
        .context("Failed to start transaction")?;
    // Only new entries are inserted: the changes made by the user are kept
    let records = take_new_records(&mut tx, "manufacturers", records).await?;

    // Process in chunks of 50 (safe for SQLite's parameter limits)
    for chunk in records.chunks(CHUNK_SIZE) {
        let mut query_builder: QueryBuilder<sqlx::Sqlite> = QueryBuilder::new(
            "INSERT INTO manufacturers (id, name, registered_company_name, status, country_code, website_url, created_at, updated_at) ",
        );

        query_builder.push_values(chunk, |mut b, record| {
            let id = record.get(0).unwrap_or_default();
            let name = record.get(1).unwrap_or_default();

            b.push_bind(id)
                .push_bind(name.to_string())
                .push_bind(
                    record
                        .get(2)
                        .filter(|s| !s.is_empty())
                        .map(|s| s.to_string()),
                )
                .push_bind(record.get(3).unwrap_or("ACTIVE").to_string())
                .push_bind(
                    record
                        .get(4)
                        .filter(|s| !s.is_empty())
                        .map(|s| s.to_string()),
                )
                .push_bind(
                    record
                        .get(5)
                        .filter(|s| !s.is_empty())
                        .map(|s| s.to_string()),
                )
                .push_bind(&now)
                .push_bind(&now);
        });

        // The user may have given the same name to another manufacturer
        query_builder.push(" ON CONFLICT DO NOTHING");

        // Execute this chunk against the transaction
        let query = query_builder.build();
        query
            .execute(&mut *tx)
            .await
            .context("Failed to execute manufacturer insert chunk")?;
    }

    // 6. Commit everything
    tx.commit().await.context("Failed to commit transaction")?;

    Ok(())
}

pub async fn seed_railway_companies(pool: &SqlitePool) -> anyhow::Result<()> {
    let mut rdr = ReaderBuilder::new()
        .has_headers(true)
        .flexible(true)
        .from_reader(RAILWAY_COMPANIES.as_bytes());

    let records: Vec<_> = rdr.records().collect::<Result<Vec<_>, _>>()?;
    let now = Utc::now().to_rfc3339();

    let mut tx = pool.begin().await.context("Failed to start transaction")?;

    let insert_cmd = r#"
            INSERT INTO railway_companies (
                id, name, registered_company_name, country_code,
                status, operating_since, operating_until,
                created_at, updated_at
            )
        "#;

    for chunk in records.chunks(CHUNK_SIZE) {
        let mut query_builder: QueryBuilder<sqlx::Sqlite> = QueryBuilder::new(insert_cmd);

        query_builder.push_values(chunk, |mut b, record| {
            // Handle CSV rows that may contain stray commas inside the registered_company_name
            // column (e.g. "London, Midland and Scottish Railway" unquoted). The CSV has
            // 7 columns: id, name, registered_company_name, country_code, status, operating_since, operating_until.
            // If a row has more than 7 fields, join the middle fields into the registered_company_name.
            let len = record.len();
            let id = record.get(0).unwrap_or_default();
            let name = record.get(1).unwrap_or_default();

            // Reconstruct registered_company_name: everything between the first two columns and the last 4 columns
            let registered_company_name: Option<String> = if len > 7 {
                // join the middle parts (from index 2 up to len-4)
                let middle_count = len - 6; // number of fields that belong to registered_company_name
                let joined = record
                    .iter()
                    .skip(2)
                    .take(middle_count)
                    .map(|s| s.trim())
                    .collect::<Vec<_>>()
                    .join(",");
                if joined.is_empty() {
                    None
                } else {
                    Some(joined)
                }
            } else {
                record
                    .get(2)
                    .filter(|s| !s.is_empty())
                    .map(|s| s.to_string())
            };

            let country_code = if len >= 4 {
                record
                    .get(len - 4)
                    .filter(|s| !s.is_empty())
                    .map(|s| s.to_string())
            } else {
                None
            };

            let status = if len >= 3 {
                record
                    .get(len - 3)
                    .filter(|s| !s.is_empty())
                    .map(|s| s.to_string())
            } else {
                None
            };

            let operating_since = if len >= 2 {
                record
                    .get(len - 2)
                    .filter(|s| !s.is_empty())
                    .map(|s| s.to_string())
            } else {
                None
            };

            let operating_until = if len >= 1 {
                record
                    .get(len - 1)
                    .filter(|s| !s.is_empty())
                    .map(|s| s.to_string())
            } else {
                None
            };

            b.push_bind(id.to_string())
                .push_bind(name.to_string())
                .push_bind(registered_company_name)
                .push_bind(country_code)
                .push_bind(status)
                .push_bind(operating_since)
                .push_bind(operating_until)
                .push_bind(&now) // Use reference to avoid cloning inside loop
                .push_bind(&now);
        });

        // Add the UPSERT (ON CONFLICT) logic
        // If the ID already exists, we update the existing row instead of failing.
        query_builder.push(" ON CONFLICT(id) DO UPDATE SET ");
        query_builder.push("name = EXCLUDED.name, ");
        query_builder.push("registered_company_name = EXCLUDED.registered_company_name, ");
        query_builder.push("status = EXCLUDED.status, ");
        query_builder.push("country_code = EXCLUDED.country_code, ");
        query_builder.push("operating_until = EXCLUDED.operating_until, ");
        query_builder.push("updated_at = EXCLUDED.updated_at");

        let query = query_builder.build();
        query
            .execute(&mut *tx) // Use &mut *tx to borrow the transaction for each chunk
            .await
            .context("Failed to execute a batch chunk within transaction")?;
    }

    // 4. Commit the transaction
    tx.commit().await.context("Failed to commit transaction")?;

    Ok(())
}

/// Seed the decoders from the embedded CSV file.
///
/// The user cannot edit them, but merging manufacturers moves them to another manufacturer, which
/// is kept.
pub async fn seed_decoders(pool: &SqlitePool) -> anyhow::Result<()> {
    let mut rdr = ReaderBuilder::new()
        .has_headers(true)
        .from_reader(DECODERS.as_bytes());

    let mut records: Vec<_> = rdr.records().collect::<Result<Vec<_>, _>>()?;

    let mut tx = begin_write(pool)
        .await
        .context("Failed to start transaction")?;
    retain_known_manufacturers(&mut tx, &mut records, |record| {
        format!("trn:manufacturer:{}", record.get(1).unwrap_or_default())
    })
    .await?;

    let insert_cmd = r#"
        INSERT INTO decoders (
            id, manufacturer_id, product_code, decoder_type, protocol, decoder_interface
        )
    "#;

    for chunk in records.chunks(CHUNK_SIZE) {
        let mut query_builder: QueryBuilder<sqlx::Sqlite> = QueryBuilder::new(insert_cmd);

        query_builder.push_values(chunk, |mut b, record| {
            let id = record.get(0).unwrap_or_default();
            let manufacturer = record.get(1).unwrap_or_default();
            let product_code = record.get(2).unwrap_or_default();
            let decoder_type = record.get(3).unwrap_or_default();
            let protocol = record.get(4).unwrap_or_default();
            let decoder_interface = record.get(5).unwrap_or_default();

            // manufacturer id stored in DB references manufacturers.id which uses the
            // `trn:manufacturer:{slug}` format. The CSV provides the slug-like short id
            // (e.g. `esu`), so build the full TRN here.
            let manufacturer_id = format!("trn:manufacturer:{}", manufacturer);

            b.push_bind(id.to_string())
                .push_bind(manufacturer_id)
                .push_bind(product_code.to_string())
                .push_bind(decoder_type.to_uppercase())
                .push_bind(protocol.to_uppercase())
                .push_bind(decoder_interface.to_uppercase());
        });

        // Upsert logic: update fields when id already present
        query_builder.push(" ON CONFLICT(id) DO UPDATE SET ");
        query_builder.push("product_code = EXCLUDED.product_code, ");
        query_builder.push("decoder_type = EXCLUDED.decoder_type, ");
        query_builder.push("protocol = EXCLUDED.protocol, ");
        query_builder.push("decoder_interface = EXCLUDED.decoder_interface");

        let query = query_builder.build();
        query
            .execute(&mut *tx)
            .await
            .context("Failed to execute decoder upsert chunk")?;
    }

    tx.commit().await.context("Failed to commit transaction")?;
    Ok(())
}

/// Seed the sellers from the embedded CSV file.
///
/// Only **new** entries are inserted: the changes made by the user are kept.
pub async fn seed_sellers(pool: &SqlitePool) -> anyhow::Result<()> {
    let mut rdr = ReaderBuilder::new()
        .has_headers(true)
        .from_reader(SELLERS.as_bytes());

    let records: Vec<_> = rdr
        .records()
        .collect::<Result<Vec<_>, _>>()
        .context("Failed to parse sellers CSV records")?;

    let now = Utc::now().to_rfc3339();
    let mut tx = begin_write(pool)
        .await
        .context("Failed to start transaction")?;
    let records = take_new_records(&mut tx, "sellers", records).await?;

    let insert_cmd = r#"
        INSERT INTO sellers (
            id, name, type, email, phone, website_url,
            street_address, city, state_region, postal_code, country_code,
            created_at, updated_at
        )
    "#;

    for chunk in records.chunks(CHUNK_SIZE) {
        let mut query_builder: QueryBuilder<sqlx::Sqlite> = QueryBuilder::new(insert_cmd);

        query_builder.push_values(chunk, |mut b, record| {
            let id = record.get(0).unwrap_or_default();
            let name = record.get(1).unwrap_or_default();
            let seller_type = record.get(2).unwrap_or("SHOP");

            // Optional fields (convert empty strings to None)
            let email = record
                .get(3)
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string());

            let phone = record
                .get(4)
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string());

            let website_url = record
                .get(5)
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string());

            let street_address = record
                .get(6)
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string());

            let city = record
                .get(7)
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string());

            // Map CSV `region` -> DB `state_region` (Option A)
            let state_region = record
                .get(8)
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string());

            let postal_code = record
                .get(9)
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string());

            let country_code = record
                .get(10)
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string());

            b.push_bind(id.to_string())
                .push_bind(name.to_string())
                .push_bind(seller_type.to_string())
                .push_bind(email)
                .push_bind(phone)
                .push_bind(website_url)
                .push_bind(street_address)
                .push_bind(city)
                .push_bind(state_region)
                .push_bind(postal_code)
                .push_bind(country_code)
                .push_bind(&now)
                .push_bind(&now);
        });

        let query = query_builder.build();
        query
            .execute(&mut *tx)
            .await
            .context("Failed to execute seller insert chunk")?;
    }

    tx.commit().await.context("Failed to commit transaction")?;
    Ok(())
}

/// Seed the track products and their English descriptions from the embedded CSV file.
///
/// Only **new** entries are inserted: the changes made by the user are kept.
pub async fn seed_track_products(pool: &SqlitePool) -> anyhow::Result<()> {
    let mut rdr = ReaderBuilder::new()
        .has_headers(true)
        .flexible(true)
        .from_reader(TRACK_PRODUCTS.as_bytes());

    let mut records: Vec<_> = rdr
        .records()
        .collect::<Result<Vec<_>, _>>()
        .context("Failed to parse track_products CSV")?;

    let now = Utc::now().to_rfc3339();
    let mut tx = begin_write(pool)
        .await
        .context("Failed to start transaction")?;
    retain_known_manufacturers(&mut tx, &mut records, |record| {
        format!("trn:manufacturer:{}", record.get(2).unwrap_or_default())
    })
    .await?;
    let mut records = take_new_records(&mut tx, "track_products", records).await?;

    // An imported product has an id of its own, and is known by its track_id
    let track_ids: HashSet<String> = sqlx::query_scalar("SELECT track_id FROM track_products")
        .fetch_all(&mut *tx)
        .await
        .context("Failed to read the known track products")?
        .into_iter()
        .collect();
    records.retain(|record| record.get(0).is_some_and(|id| !track_ids.contains(id)));

    let insert_cmd = r#"
        INSERT INTO track_products (
            id, track_id, manufacturer_id, product_code, with_roadbed,
            length_mm, radius_mm, track_code, track_type,
            created_at, updated_at, version
        )
    "#;

    for chunk in records.chunks(CHUNK_SIZE) {
        let mut qb: QueryBuilder<sqlx::Sqlite> = QueryBuilder::new(insert_cmd);

        qb.push_values(chunk, |mut b, record| {
            let id = record.get(0).unwrap_or_default();
            let manufacturer = record.get(2).unwrap_or_default(); // col: manufacturer_id
            let product_code = record.get(3).unwrap_or_default();

            let manufacturer_id = format!("trn:manufacturer:{}", manufacturer);

            let with_roadbed: i32 = record.get(4).unwrap_or("0").parse().unwrap_or(0);

            let length_mm: Option<f64> = record
                .get(5)
                .filter(|s| !s.is_empty())
                .and_then(|s| s.parse().ok());

            let radius_mm: Option<f64> = record
                .get(6)
                .filter(|s| !s.is_empty())
                .and_then(|s| s.parse().ok());

            let track_code: Option<String> = match record.get(7).unwrap_or_default() {
                "70" => Some("CODE_70".to_string()),
                "75" => Some("CODE_75".to_string()),
                "83" => Some("CODE_83".to_string()),
                "100" => Some("CODE_100".to_string()),
                _ => None,
            };

            let track_type: Option<String> =
                match record.get(8).unwrap_or_default().to_lowercase().as_str() {
                    "straight" => Some("STRAIGHT".to_string()),
                    "curved" => Some("CURVE".to_string()),
                    "turnout" => Some("TURNOUT".to_string()),
                    "flex" => Some("FLEX_TRACK".to_string()),
                    _ => None,
                };

            b.push_bind(id.to_string())
                .push_bind(id.to_string())
                .push_bind(manufacturer_id)
                .push_bind(product_code.to_string())
                .push_bind(with_roadbed)
                .push_bind(length_mm)
                .push_bind(radius_mm)
                .push_bind(track_code)
                .push_bind(track_type)
                .push_bind(&now)
                .push_bind(&now)
                .push_bind(0i32);
        });

        qb.build()
            .execute(&mut *tx)
            .await
            .context("Failed to insert the track products")?;

        for record in chunk {
            let track_id = record.get(0).unwrap_or_default().to_string();
            let description = record
                .get(9)
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string());

            if description.is_some() {
                sqlx::query(
                    "INSERT INTO track_product_translations \
                     (track_id, language_code, description, details, created_at, updated_at) \
                     VALUES (?1, 'en', ?2, NULL, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP) \
                     ON CONFLICT(track_id, language_code) \
                     DO UPDATE SET description = excluded.description, updated_at = CURRENT_TIMESTAMP",
                )
                .bind(track_id)
                .bind(description)
                .execute(&mut *tx)
                .await
                .context("Failed to execute track_product_translations upsert row")?;
            }
        }
    }

    tx.commit().await.context("Failed to commit transaction")?;
    Ok(())
}

/// Seed the default formation categories from the embedded CSV file.
///
/// Uses an `ON CONFLICT(id) DO UPDATE SET` upsert so it is safe to call
/// on every application startup. `is_custom` is always `0`.
pub async fn seed_train_categories(pool: &SqlitePool) -> anyhow::Result<()> {
    let mut rdr = ReaderBuilder::new()
        .has_headers(true)
        .from_reader(TRAIN_CATEGORIES.as_bytes());

    let records: Vec<_> = rdr
        .records()
        .collect::<Result<Vec<_>, _>>()
        .context("Failed to parse train_categories CSV records")?;

    let mut tx = pool.begin().await.context("Failed to start transaction")?;

    for chunk in records.chunks(CHUNK_SIZE) {
        let mut query_builder: QueryBuilder<sqlx::Sqlite> =
            QueryBuilder::new("INSERT INTO formation_categories (id, name, is_custom) ");

        query_builder.push_values(chunk, |mut b, record| {
            let id = record.get(0).unwrap_or_default();
            let name = record.get(1).unwrap_or_default();

            b.push_bind(id.to_string())
                .push_bind(name.to_string())
                .push_bind(0i64);
        });

        query_builder.push(" ON CONFLICT(id) DO UPDATE SET name = EXCLUDED.name");

        query_builder
            .build()
            .execute(&mut *tx)
            .await
            .context("Failed to execute formation_categories upsert chunk")?;
    }

    tx.commit().await.context("Failed to commit transaction")?;
    Ok(())
}

/// Seed the prototypes and their translations from the embedded CSV files.
///
/// CSV columns of `prototype_translations.csv`: `prototype_id`, then `series_label`,
/// `friendly_name` and `notes`, each with one column for every language (`series_label_it`, ...).
///
/// `prototypes.csv` has a single `type` column: the value goes to the type column that belongs
/// to the `specification_type` of the row.
///
/// Prototypes can be edited in the application, so only **missing** rows are inserted: a row
/// which is already there keeps its values and its translations. Safe to call on every startup.
pub async fn seed_prototypes(pool: &SqlitePool) -> anyhow::Result<()> {
    let prototypes = csv_records(PROTOTYPES).context("Failed to parse prototypes CSV records")?;
    let mut translations: HashMap<String, StringRecord> = HashMap::new();
    for record in csv_records(PROTOTYPE_TRANSLATIONS)
        .context("Failed to parse prototype translations CSV records")?
    {
        let prototype_id = record.get(0).unwrap_or_default().to_string();
        anyhow::ensure!(
            translations.insert(prototype_id, record).is_none(),
            "A prototype has two lines of translations"
        );
    }

    let mut tx = pool.begin().await.context("Failed to start transaction")?;

    for record in &prototypes {
        let id = record.get(0).unwrap_or_default();
        let specification_type = record.get(4).unwrap_or_default();
        let type_of = |category: &str| {
            (specification_type == category)
                .then(|| optional(record, 5))
                .flatten()
        };

        let inserted = sqlx::query(
            r#"INSERT INTO prototypes (
                   id, railway_company_id, series_code, variant_code, specification_type,
                   locomotive_type, passenger_car_type, freight_car_type, railcar_type,
                   electric_multiple_unit_type, service_level, elements_count,
                   is_permanently_coupled, is_motorized, default_is_dummy, is_custom
               ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, 0)
               ON CONFLICT DO NOTHING"#,
        )
        .bind(id)
        .bind(record.get(1))
        .bind(record.get(2))
        .bind(optional(record, 3))
        .bind(specification_type)
        .bind(type_of("LOCOMOTIVE"))
        .bind(type_of("PASSENGER_CAR"))
        .bind(type_of("FREIGHT_CAR"))
        .bind(type_of("RAILCAR"))
        .bind(type_of("ELECTRIC_MULTIPLE_UNIT"))
        .bind(optional(record, 6))
        .bind(optional_number(record, 7)?)
        .bind(optional_number(record, 8)?)
        .bind(optional_number(record, 9)?.unwrap_or(0))
        .bind(optional_number(record, 10)?.unwrap_or(0))
        .execute(&mut *tx)
        .await
        .with_context(|| format!("Failed to insert the prototype {id}"))?;

        if inserted.rows_affected() == 0 {
            continue;
        }
        for translation in translations.get(id).into_iter().flat_map(translations_of) {
            sqlx::query(
                r#"INSERT INTO prototype_translations
                       (prototype_id, language_code, series_label, friendly_name, notes)
                   VALUES (?1, ?2, ?3, ?4, ?5)"#,
            )
            .bind(id)
            .bind(translation.language)
            .bind(translation.series_label)
            .bind(translation.friendly_name)
            .bind(translation.notes)
            .execute(&mut *tx)
            .await
            .with_context(|| format!("Failed to insert the translations of {id}"))?;
        }
    }

    tx.commit().await.context("Failed to commit transaction")?;
    Ok(())
}

/// The texts of a prototype in one language.
#[derive(Debug, PartialEq)]
struct PrototypeTexts<'a> {
    language: &'static str,
    series_label: Option<&'a str>,
    friendly_name: Option<&'a str>,
    notes: Option<&'a str>,
}

/// The texts of a line of `prototype_translations.csv`, without the languages that have none.
fn translations_of(record: &StringRecord) -> impl Iterator<Item = PrototypeTexts<'_>> {
    let languages = TRANSLATION_LANGUAGES.len();
    TRANSLATION_LANGUAGES
        .into_iter()
        .enumerate()
        .map(move |(index, language)| PrototypeTexts {
            language,
            series_label: optional(record, 1 + index),
            friendly_name: optional(record, 1 + languages + index),
            notes: optional(record, 1 + 2 * languages + index),
        })
        .filter(|texts| {
            texts.series_label.is_some() || texts.friendly_name.is_some() || texts.notes.is_some()
        })
}

/// Seed the liveries and their names from the embedded CSV file.
///
/// CSV columns: `id, railway_company_id, code, it, en, de, fr`. As for the prototypes, only
/// **missing** rows are inserted, so that the names edited by the user are kept.
pub async fn seed_liveries(pool: &SqlitePool) -> anyhow::Result<()> {
    let records = csv_records(LIVERIES).context("Failed to parse liveries CSV records")?;
    let mut tx = pool.begin().await.context("Failed to start transaction")?;

    for record in &records {
        let id = record.get(0).unwrap_or_default();
        let inserted = sqlx::query(
            r#"INSERT INTO liveries (id, railway_company_id, code, is_custom)
               VALUES (?1, ?2, ?3, 0)
               ON CONFLICT DO NOTHING"#,
        )
        .bind(id)
        .bind(record.get(1))
        .bind(record.get(2))
        .execute(&mut *tx)
        .await
        .with_context(|| format!("Failed to insert the livery {id}"))?;

        if inserted.rows_affected() == 0 {
            continue;
        }
        for (language, column) in [("it", 3), ("en", 4), ("de", 5), ("fr", 6)] {
            let Some(name) = optional(record, column) else {
                continue;
            };
            sqlx::query(
                "INSERT INTO livery_translations (livery_id, language_code, name) VALUES (?1, ?2, ?3)",
            )
            .bind(id)
            .bind(language)
            .bind(name)
            .execute(&mut *tx)
            .await
            .with_context(|| format!("Failed to insert the names of {id}"))?;
        }
    }

    tx.commit().await.context("Failed to commit transaction")?;
    Ok(())
}

/// Keep only the records that this database has never received, and remember them.
///
/// The user can edit and delete the entries of `table`, and a merge removes them, so each entry is
/// offered only once. One that is already in the table belongs to the user. The first column of
/// the records is the id.
async fn take_new_records(
    connection: &mut SqliteConnection,
    table: &'static str,
    mut records: Vec<StringRecord>,
) -> anyhow::Result<Vec<StringRecord>> {
    let known: HashSet<String> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT id FROM {table} UNION SELECT id FROM seeded_entries"
    )))
    .fetch_all(&mut *connection)
    .await
    .with_context(|| format!("Failed to read the known entries of {table}"))?
    .into_iter()
    .collect();

    for id in records.iter().filter_map(|record| record.get(0)) {
        sqlx::query("INSERT INTO seeded_entries (id) VALUES (?1) ON CONFLICT DO NOTHING")
            .bind(id)
            .execute(&mut *connection)
            .await
            .with_context(|| format!("Failed to remember the seed entry {id}"))?;
    }

    records.retain(|record| record.get(0).is_some_and(|id| !known.contains(id)));
    Ok(records)
}

/// Drop the records of a manufacturer that is not there: the user can delete it, or merge it
/// into another one.
async fn retain_known_manufacturers(
    connection: &mut SqliteConnection,
    records: &mut Vec<StringRecord>,
    manufacturer_id: impl Fn(&StringRecord) -> String,
) -> anyhow::Result<()> {
    let manufacturers: HashSet<String> = sqlx::query_scalar("SELECT id FROM manufacturers")
        .fetch_all(connection)
        .await
        .context("Failed to read the manufacturers")?
        .into_iter()
        .collect();
    records.retain(|record| manufacturers.contains(&manufacturer_id(record)));
    Ok(())
}

/// Read every record of an embedded CSV file with a header.
fn csv_records(content: &str) -> Result<Vec<StringRecord>, csv::Error> {
    ReaderBuilder::new()
        .has_headers(true)
        .from_reader(content.as_bytes())
        .records()
        .collect()
}

/// The value of a CSV column, or `None` when it is empty.
fn optional(record: &StringRecord, column: usize) -> Option<&str> {
    record.get(column).filter(|value| !value.is_empty())
}

/// The number in a CSV column, or `None` when it is empty.
fn optional_number(record: &StringRecord, column: usize) -> anyhow::Result<Option<i64>> {
    optional(record, column)
        .map(|value| {
            value
                .parse()
                .with_context(|| format!("Not a number: {value}"))
        })
        .transpose()
}

/// Seed the coupler type catalogue from the embedded CSV file.
///
/// CSV columns (0-based): id, manufacturer_id, name, compatible_socket
/// The manufacturers must be there already. The user cannot edit the couplers, but merging
/// manufacturers moves them to another manufacturer, which is kept.
/// Uses an `ON CONFLICT(id) DO UPDATE SET` upsert so it is safe to call on every startup.
pub async fn seed_coupler_types(pool: &SqlitePool) -> anyhow::Result<()> {
    let mut rdr = ReaderBuilder::new()
        .has_headers(true)
        .from_reader(COUPLERS.as_bytes());

    let mut records: Vec<_> = rdr
        .records()
        .collect::<Result<Vec<_>, _>>()
        .context("Failed to parse couplers CSV records")?;

    let mut tx = begin_write(pool)
        .await
        .context("Failed to start transaction")?;
    retain_known_manufacturers(&mut tx, &mut records, |record| {
        record.get(1).unwrap_or_default().to_string()
    })
    .await?;

    for chunk in records.chunks(CHUNK_SIZE) {
        let mut query_builder: QueryBuilder<sqlx::Sqlite> = QueryBuilder::new(
            "INSERT INTO coupler_types (id, manufacturer_id, name, compatible_socket) ",
        );

        query_builder.push_values(chunk, |mut b, record| {
            let id = record.get(0).unwrap_or_default();
            let manufacturer_id = record.get(1).unwrap_or_default();
            let name = record.get(2).unwrap_or_default();
            let compatible_socket = record.get(3).unwrap_or_default();

            b.push_bind(id.to_string())
                .push_bind(manufacturer_id.to_string())
                .push_bind(name.to_string())
                .push_bind(compatible_socket.to_string());
        });

        query_builder.push(" ON CONFLICT(id) DO UPDATE SET ");
        query_builder.push("name = EXCLUDED.name, ");
        query_builder.push("compatible_socket = EXCLUDED.compatible_socket");

        query_builder
            .build()
            .execute(&mut *tx)
            .await
            .context("Failed to execute coupler_types upsert chunk")?;
    }

    tx.commit().await.context("Failed to commit transaction")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::domain::manufacturer::{ManufacturerId, ManufacturerRepository};
    use crate::catalog::infrastructure::manufacturer::SqliteManufacturerRepository;
    use crate::core::infrastructure::db::Database;
    use pretty_assertions::assert_eq;

    fn csv_record_count(csv_content: &str, flexible: bool) -> i64 {
        let mut rdr = ReaderBuilder::new()
            .has_headers(true)
            .flexible(flexible)
            .from_reader(csv_content.as_bytes());

        rdr.records().count() as i64
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_seed_railway_companies(pool: SqlitePool) {
        seed_railway_companies(&pool)
            .await
            .expect("seeder should run without errors");

        let mut conn = pool.acquire().await.expect("acquire conn");

        // Ensure table has rows
        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM railway_companies")
            .fetch_one(&mut *conn)
            .await
            .expect("count query should succeed");

        let expected = csv_record_count(RAILWAY_COMPANIES, true);
        assert_eq!(
            count, expected,
            "railway_companies row count should match CSV records"
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_seed_manufacturers(pool: SqlitePool) {
        // Run the manufacturers seeder
        seed_manufacturers(&pool)
            .await
            .expect("seed_manufacturers should run without errors");

        let mut conn = pool.acquire().await.expect("acquire conn");

        // Ensure table has rows
        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM manufacturers")
            .fetch_one(&mut *conn)
            .await
            .expect("count query should succeed");

        let expected = csv_record_count(MANUFACTURES, false);
        assert_eq!(
            count, expected,
            "manufacturers row count should match CSV records"
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_seed_decoders(pool: SqlitePool) {
        // Ensure manufacturers exist (decoders have FK -> manufacturers)
        seed_manufacturers(&pool)
            .await
            .expect("seed_manufacturers should run without errors");

        // Run the decoders seeder
        seed_decoders(&pool)
            .await
            .expect("seed_decoders should run without errors");

        let mut conn = pool.acquire().await.expect("acquire conn");

        // Ensure table has rows
        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM decoders")
            .fetch_one(&mut *conn)
            .await
            .expect("count query should succeed");

        let expected = csv_record_count(DECODERS, false);
        assert_eq!(
            count, expected,
            "decoders row count should match CSV records"
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_seed_track_products(pool: SqlitePool) {
        seed_manufacturers(&pool)
            .await
            .expect("seed manufacturers first");
        seed_track_products(&pool)
            .await
            .expect("seed track_products");

        let mut conn = pool.acquire().await.expect("acquire conn");

        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM track_products")
            .fetch_one(&mut *conn)
            .await
            .expect("count query");

        assert_eq!(count, csv_record_count(TRACK_PRODUCTS, true));
    }

    /// Of two products with the same id, only one can reach the application.
    #[test]
    fn it_should_have_every_track_product_id_once() {
        let mut seen = HashSet::new();
        let repeated: Vec<String> = csv_records(TRACK_PRODUCTS)
            .expect("tracks")
            .iter()
            .map(|record| record[0].to_string())
            .filter(|id| !seen.insert(id.clone()))
            .collect();
        assert_eq!(repeated, Vec::<String>::new());
    }

    const PECO_FLEX_TRACKS: &str =
        "SELECT p.product_code || '|' || CAST(p.length_mm AS INTEGER) || '|' || p.track_code || '|' || t.description
         FROM track_products p JOIN track_product_translations t USING (track_id)
         WHERE p.track_id IN ('trn:track:peco:sl-100f', 'trn:track:peco:sl-102')
         ORDER BY 1";

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_add_the_wooden_code_75_track_of_peco(pool: SqlitePool) {
        start(&pool).await;
        let wooden = "sl-100f|914|CODE_75|Peco Streamline Code 75 Flex Track Wood";
        assert_eq!(
            texts(&pool, PECO_FLEX_TRACKS).await,
            [
                wooden,
                "sl-102|914|CODE_100|Peco Streamline Code 100 Flex Concrete Sleeper"
            ]
        );

        // An older installation, where the user changed the other track
        execute(
            &pool,
            "DELETE FROM track_product_translations WHERE track_id = 'trn:track:peco:sl-100f';
             DELETE FROM track_products WHERE id = 'trn:track:peco:sl-100f';
             DELETE FROM seeded_entries WHERE id = 'trn:track:peco:sl-100f';
             UPDATE track_products SET length_mm = 900 WHERE id = 'trn:track:peco:sl-102';",
        )
        .await;
        start(&pool).await;
        assert_eq!(
            texts(&pool, PECO_FLEX_TRACKS).await,
            [
                wooden,
                "sl-102|900|CODE_100|Peco Streamline Code 100 Flex Concrete Sleeper"
            ]
        );
    }

    /// The user can have added a product before the seed had it. An import gives it another id.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_keep_an_imported_track_product_of_the_user(pool: SqlitePool) {
        start(&pool).await;
        execute(
            &pool,
            "UPDATE track_products SET id = 'imported', length_mm = 500 WHERE id = 'trn:track:peco:sl-100f';
             UPDATE track_product_translations SET description = 'Mine' WHERE track_id = 'trn:track:peco:sl-100f';
             DELETE FROM seeded_entries WHERE id = 'trn:track:peco:sl-100f';",
        )
        .await;
        start(&pool).await;
        assert_eq!(
            texts(&pool, PECO_FLEX_TRACKS).await[0],
            "sl-100f|500|CODE_75|Mine"
        );
    }

    /// A description such as "Straight 171.7mm" has the length. One in parentheses with two
    /// numbers has radii instead.
    #[test]
    fn it_should_have_the_track_lengths_of_the_descriptions() {
        let mut checked = 0;
        for record in csv_records(TRACK_PRODUCTS).expect("tracks") {
            let description = record.get(9).expect("description");
            let measures: Vec<f64> = description
                .split([' ', '(', ')', '/'])
                .filter_map(|word| word.strip_suffix("mm")?.parse().ok())
                .collect();
            if let [length] = measures[..] {
                let stored = record.get(5).and_then(|text| text.parse().ok());
                assert_eq!(stored, Some(length), "{description}");
                checked += 1;
            }
        }
        assert_eq!(checked, 16);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_seed_sellers(pool: SqlitePool) {
        seed_sellers(&pool)
            .await
            .expect("seed_sellers should run without errors");

        let mut conn = pool.acquire().await.expect("acquire conn");

        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM sellers")
            .fetch_one(&mut *conn)
            .await
            .expect("count query should succeed");

        let expected = csv_record_count(SELLERS, false);
        assert_eq!(
            count, expected,
            "sellers row count should match CSV records"
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_seed_prototypes_and_liveries_with_translations(pool: SqlitePool) {
        seed_railway_companies(&pool).await.expect("companies");
        seed_prototypes(&pool).await.expect("prototypes");
        seed_liveries(&pool).await.expect("liveries");

        for (table, content) in [("prototypes", PROTOTYPES), ("liveries", LIVERIES)] {
            let count: i64 =
                sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT COUNT(*) FROM {table}")))
                    .fetch_one(&pool)
                    .await
                    .expect("count");
            assert_eq!(count, csv_record_count(content, false), "{table}");
        }
        let texts: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM prototype_translations")
            .fetch_one(&pool)
            .await
            .expect("count");
        let expected: usize = csv_records(PROTOTYPE_TRANSLATIONS)
            .expect("translations")
            .iter()
            .map(|record| translations_of(record).count())
            .sum();
        assert_eq!(texts, expected as i64);

        let without_all_names: Vec<String> = sqlx::query_scalar(
            "SELECT livery_id FROM livery_translations GROUP BY livery_id HAVING COUNT(*) <> 4",
        )
        .fetch_all(&pool)
        .await
        .expect("names");
        assert_eq!(without_all_names, Vec::<String>::new());
    }

    #[test]
    fn it_should_have_a_translation_column_for_every_field_and_language() {
        let mut reader = ReaderBuilder::new().from_reader(PROTOTYPE_TRANSLATIONS.as_bytes());
        let header: Vec<String> = reader
            .headers()
            .expect("header")
            .iter()
            .map(str::to_string)
            .collect();

        let mut expected = vec!["prototype_id".to_string()];
        for field in ["series_label", "friendly_name", "notes"] {
            expected.extend(TRANSLATION_LANGUAGES.map(|language| format!("{field}_{language}")));
        }
        assert_eq!(header, expected);
    }

    #[test]
    fn it_should_read_only_the_languages_that_have_a_text() {
        let record = StringRecord::from(vec![
            "id",
            "",
            "First series",
            "",
            "",
            "Tigre",
            "",
            "",
            "",
            "",
            "",
            "Note",
            "",
        ]);

        let texts: Vec<_> = translations_of(&record).collect();

        assert_eq!(
            texts,
            vec![
                PrototypeTexts {
                    language: "it",
                    series_label: None,
                    friendly_name: Some("Tigre"),
                    notes: None,
                },
                PrototypeTexts {
                    language: "en",
                    series_label: Some("First series"),
                    friendly_name: None,
                    notes: None,
                },
                PrototypeTexts {
                    language: "de",
                    series_label: None,
                    friendly_name: None,
                    notes: Some("Note"),
                },
            ]
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_keep_user_edits_when_seeding_again(pool: SqlitePool) {
        seed_railway_companies(&pool).await.expect("companies");
        seed_prototypes(&pool).await.expect("prototypes");
        seed_liveries(&pool).await.expect("liveries");
        sqlx::raw_sql(
            "UPDATE prototypes SET series_code = 'Edited' WHERE id = 'trn:prototype:db-191';
             DELETE FROM prototype_translations WHERE prototype_id = 'trn:prototype:db-191';
             UPDATE livery_translations SET name = 'Edited'
             WHERE livery_id = 'trn:livery:db-rosso' AND language_code = 'en';",
        )
        .execute(&pool)
        .await
        .expect("edit");

        seed_prototypes(&pool).await.expect("prototypes again");
        seed_liveries(&pool).await.expect("liveries again");

        let kept: (String, i64, String) = sqlx::query_as(
            "SELECT (SELECT series_code FROM prototypes WHERE id = 'trn:prototype:db-191'),
                    (SELECT COUNT(*) FROM prototype_translations WHERE prototype_id = 'trn:prototype:db-191'),
                    (SELECT name FROM livery_translations WHERE livery_id = 'trn:livery:db-rosso' AND language_code = 'en')",
        )
        .fetch_one(&pool)
        .await
        .expect("read back");
        assert_eq!(kept, ("Edited".to_string(), 0, "Edited".to_string()));
    }

    async fn execute(pool: &SqlitePool, sql: &'static str) {
        sqlx::raw_sql(sql)
            .execute(pool)
            .await
            .expect("the statements should run");
    }

    async fn texts(pool: &SqlitePool, sql: &'static str) -> Vec<String> {
        sqlx::query_scalar(sql)
            .fetch_all(pool)
            .await
            .expect("the query should run")
    }

    async fn start(pool: &SqlitePool) {
        Database::run_initial_seed(pool)
            .await
            .expect("the seed should succeed");
    }

    const EDIT_LIBRARY: &str =
        "UPDATE manufacturers SET name = 'Accurascale QA', country_code = NULL WHERE id = 'trn:manufacturer:accurascale';
         DELETE FROM manufacturers WHERE id = 'trn:manufacturer:heljan';
         UPDATE sellers SET name = 'Edited', phone = NULL WHERE id = 'trn:seller:ago-model';
         DELETE FROM sellers WHERE id = 'trn:seller:action-models';
         UPDATE track_products SET length_mm = 1 WHERE id = 'trn:track:trix:62172';
         DELETE FROM track_product_translations WHERE track_id = 'trn:track:trix:62172';
         DELETE FROM track_products WHERE id = 'trn:track:trix:62188';";

    const EDITED_LIBRARY: &str =
        "SELECT name || '|' || COALESCE(country_code, '-') FROM manufacturers WHERE id = 'trn:manufacturer:accurascale'
         UNION ALL SELECT name || '|' || COALESCE(phone, '-') FROM sellers WHERE id = 'trn:seller:ago-model'
         UNION ALL SELECT CAST(length_mm AS INTEGER) || '' FROM track_products WHERE id = 'trn:track:trix:62172'
         UNION ALL SELECT description FROM track_product_translations WHERE track_id = 'trn:track:trix:62172'";

    const DELETED_FROM_LIBRARY: &str =
        "SELECT id FROM manufacturers WHERE id = 'trn:manufacturer:heljan'
         UNION ALL SELECT id FROM sellers WHERE id = 'trn:seller:action-models'
         UNION ALL SELECT id FROM track_products WHERE id = 'trn:track:trix:62188'";

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_keep_edited_and_deleted_library_entries(pool: SqlitePool) {
        start(&pool).await;
        assert_eq!(texts(&pool, DELETED_FROM_LIBRARY).await.len(), 3);
        execute(&pool, EDIT_LIBRARY).await;

        start(&pool).await;
        start(&pool).await;

        assert_eq!(
            texts(&pool, EDITED_LIBRARY).await,
            ["Accurascale QA|-", "Edited|-", "1"]
        );
        assert_eq!(
            texts(&pool, DELETED_FROM_LIBRARY).await,
            Vec::<String>::new()
        );
    }

    /// A database seeded before `seeded_entries`, also when it comes from an old backup.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_keep_the_edits_of_an_installation_without_seeded_entries(pool: SqlitePool) {
        start(&pool).await;
        execute(&pool, EDIT_LIBRARY).await;
        execute(&pool, "DELETE FROM seeded_entries").await;

        // What was deleted can't be told from what is new, so it comes back this time only
        start(&pool).await;
        assert_eq!(
            texts(&pool, EDITED_LIBRARY).await,
            ["Accurascale QA|-", "Edited|-", "1"]
        );
        execute(
            &pool,
            "DELETE FROM manufacturers WHERE id = 'trn:manufacturer:heljan';
             DELETE FROM sellers WHERE id = 'trn:seller:action-models';
             DELETE FROM track_products WHERE id = 'trn:track:trix:62188';",
        )
        .await;

        start(&pool).await;
        assert_eq!(
            texts(&pool, DELETED_FROM_LIBRARY).await,
            Vec::<String>::new()
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_add_the_entries_of_a_newer_seed(pool: SqlitePool) {
        start(&pool).await;
        // As if the installed version had not known them
        execute(
            &pool,
            "DELETE FROM manufacturers WHERE id = 'trn:manufacturer:heljan';
             DELETE FROM sellers WHERE id = 'trn:seller:action-models';
             DELETE FROM track_products WHERE id = 'trn:track:trix:62188';
             DELETE FROM seeded_entries WHERE id IN
                 ('trn:manufacturer:heljan', 'trn:seller:action-models', 'trn:track:trix:62188');",
        )
        .await;

        start(&pool).await;

        assert_eq!(texts(&pool, DELETED_FROM_LIBRARY).await.len(), 3);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_keep_merged_manufacturers(pool: SqlitePool) {
        start(&pool).await;
        let mut connection = pool.acquire().await.expect("connection");
        let manufacturer = |id: &str| ManufacturerId::try_from(id).expect("valid id");
        // Trix has tracks, decoders come from ESU and couplers from Kadee
        for source in [
            "trn:manufacturer:trix",
            "trn:manufacturer:esu",
            "trn:manufacturer:kadee-quality-products",
        ] {
            let mut repository = SqliteManufacturerRepository::new(&mut connection);
            let source = manufacturer(source);
            repository
                .relink_products(&source, &manufacturer("trn:manufacturer:heljan"))
                .await
                .expect("relink");
            repository.delete_by_id(&source).await.expect("delete");
        }
        drop(connection);
        // As if a newer seed had a decoder, a coupler and a track of a merged manufacturer
        execute(
            &pool,
            "DELETE FROM decoders WHERE id = 'trn:decoder:esu:58410';
             DELETE FROM track_products WHERE id = 'trn:track:trix:62188';
             DELETE FROM seeded_entries WHERE id = 'trn:track:trix:62188';",
        )
        .await;
        const PRODUCTS: &str = "SELECT id || '|' || manufacturer_id FROM decoders
             UNION ALL SELECT id || '|' || manufacturer_id FROM coupler_types
             UNION ALL SELECT id || '|' || manufacturer_id FROM track_products
             ORDER BY 1";
        let merged = texts(&pool, PRODUCTS).await;

        start(&pool).await;

        assert_eq!(texts(&pool, PRODUCTS).await, merged);
        assert_eq!(
            texts(
                &pool,
                "SELECT id FROM manufacturers WHERE id IN
                 ('trn:manufacturer:trix', 'trn:manufacturer:esu', 'trn:manufacturer:kadee-quality-products')"
            )
            .await,
            Vec::<String>::new()
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_start_when_a_manufacturer_has_the_name_of_a_new_entry(pool: SqlitePool) {
        execute(
            &pool,
            "INSERT INTO manufacturers (id, name) VALUES ('trn:manufacturer:mine', 'ESU')",
        )
        .await;

        start(&pool).await;

        assert_eq!(
            texts(
                &pool,
                "SELECT id FROM manufacturers WHERE LOWER(name) = 'esu'"
            )
            .await,
            ["trn:manufacturer:mine"]
        );
    }
}
