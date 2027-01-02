use crate::accessories::domain::railway_tracks::{TrackCode, TrackType};
use crate::core::infrastructure::logos::{LogoOwner, SeedLogo};
use crate::core::infrastructure::seed_files::{SeedFile, SeedFiles};
use crate::core::infrastructure::unit_of_work::begin_write;
use anyhow::Context;
use chrono::Utc;
use csv::{ReaderBuilder, StringRecord};
use sqlx::{QueryBuilder, SqliteConnection, SqlitePool};
use std::collections::{HashMap, HashSet};

const CHUNK_SIZE: usize = 50;

/// The languages of `prototype_translations.csv`, in the order of its columns.
const TRANSLATION_LANGUAGES: [&str; 4] = ["it", "en", "de", "fr"];

/// Import every file of the seed. Safe to call on every startup.
pub async fn seed(pool: &SqlitePool, files: &SeedFiles) -> anyhow::Result<()> {
    for file in SeedFile::ALL {
        seed_file(pool, files, file).await?;
    }
    Ok(())
}

/// The ids of every record of the seed, in no order.
pub fn seeded_ids(files: &SeedFiles) -> anyhow::Result<Vec<String>> {
    let mut ids = Vec::new();
    for file in SeedFile::ALL {
        let mut reader = ReaderBuilder::new()
            .flexible(true)
            .from_reader(files.content(file).as_bytes());
        for record in reader.records() {
            ids.extend(record?.get(0).map(str::to_string));
        }
    }
    Ok(ids)
}

/// Import one file of the seed. The files that it refers to must be there already.
pub async fn seed_file(pool: &SqlitePool, files: &SeedFiles, file: SeedFile) -> anyhow::Result<()> {
    let content = files.content(file);
    match file {
        SeedFile::RailwayCompanies => {
            seed_railway_companies(pool, content).await?;
            seed_railway_company_logos(pool, files.logos(LogoOwner::RailwayCompany)).await
        }
        SeedFile::Manufacturers => {
            seed_manufacturers(pool, content, files.logos(LogoOwner::Manufacturer)).await
        }
        SeedFile::Decoders => seed_decoders(pool, content).await,
        SeedFile::TrackProducts => seed_track_products(pool, content).await,
        SeedFile::Sellers => seed_sellers(pool, content).await,
        SeedFile::TrainCategories => seed_train_categories(pool, content).await,
        SeedFile::Prototypes => {
            let translations = files.content(SeedFile::PrototypeTranslations);
            seed_prototypes(pool, content, translations).await
        }
        // The texts are stored together with their prototypes
        SeedFile::PrototypeTranslations => Ok(()),
        SeedFile::Liveries => seed_liveries(pool, content).await,
        SeedFile::Couplers => seed_coupler_types(pool, content).await,
    }
}

async fn seed_manufacturers(
    pool: &SqlitePool,
    content: &str,
    logos: impl Iterator<Item = &SeedLogo>,
) -> anyhow::Result<()> {
    let mut rdr = ReaderBuilder::new()
        .has_headers(true)
        .from_reader(content.as_bytes());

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

    // The user can't change a logo, so the manufacturers that are already there get it too
    for logo in logos {
        sqlx::query("UPDATE manufacturers SET logo_svg = ?2 WHERE id = ?1 AND logo_svg IS NOT ?2")
            .bind(logo.owner_id())
            .bind(logo.symbol.trim())
            .execute(&mut *tx)
            .await
            .with_context(|| format!("Failed to store the logo of {}", logo.name))?;
    }

    // 6. Commit everything
    tx.commit().await.context("Failed to commit transaction")?;

    Ok(())
}

/// Puts together the `registered_company_name` of a row of `railway_companies.csv` when it has
/// commas and no quotes, such as `London, Midland and Scottish Railway`.
pub(super) fn with_whole_company_name(record: StringRecord) -> StringRecord {
    const NAME: usize = 2;
    let columns = SeedFile::RailwayCompanies.columns().len();
    if record.len() <= columns {
        return record;
    }
    let after_name = NAME + 1 + record.len() - columns;
    let fields: Vec<&str> = record.iter().collect();
    let name = fields[NAME..after_name]
        .iter()
        .map(|part| part.trim())
        .collect::<Vec<_>>()
        .join(",");
    let mut whole = StringRecord::from(fields[..NAME].to_vec());
    whole.push_field(&name);
    whole.extend(&fields[after_name..]);
    whole
}

async fn seed_railway_companies(pool: &SqlitePool, content: &str) -> anyhow::Result<()> {
    let mut rdr = ReaderBuilder::new()
        .has_headers(true)
        .flexible(true)
        .from_reader(content.as_bytes());

    let records = rdr
        .records()
        .map(|record| record.map(with_whole_company_name))
        .collect::<Result<Vec<_>, _>>()?;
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
            let text = |column| optional(record, column).map(str::to_string);

            b.push_bind(record.get(0).unwrap_or_default().to_string())
                .push_bind(record.get(1).unwrap_or_default().to_string())
                .push_bind(text(2))
                .push_bind(text(3))
                .push_bind(text(4))
                .push_bind(text(5))
                .push_bind(text(6))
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
        query_builder.push("updated_at = EXCLUDED.updated_at ");
        // The user may have added the same company, or given its name to another one
        query_builder.push(
            "WHERE NOT is_custom AND NOT EXISTS (SELECT 1 FROM railway_companies AS other \
             WHERE LOWER(other.name) = LOWER(EXCLUDED.name) AND other.id <> EXCLUDED.id) \
             ON CONFLICT DO NOTHING",
        );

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

/// Makes the stored logos of the railway companies the same as the ones of the seed.
///
/// The user can't change them, so nothing of theirs is lost.
async fn seed_railway_company_logos(
    pool: &SqlitePool,
    logos: impl Iterator<Item = &SeedLogo>,
) -> anyhow::Result<()> {
    let mut tx = begin_write(pool)
        .await
        .context("Failed to start transaction")?;
    sqlx::query("DELETE FROM railway_company_logos")
        .execute(&mut *tx)
        .await
        .context("Failed to clear the logos of the railway companies")?;
    for logo in logos {
        let epochs = logo.epochs()?;
        sqlx::query(
            "INSERT INTO railway_company_logos (id, railway_company_id, first_epoch, last_epoch, logo_svg)
             SELECT ?1, id, ?3, ?4, ?5 FROM railway_companies WHERE id = ?2",
        )
        .bind(logo.name.as_ref())
        .bind(logo.owner_id())
        .bind(epochs.map(|(first, _)| first))
        .bind(epochs.map(|(_, last)| last))
        .bind(logo.symbol.trim())
        .execute(&mut *tx)
        .await
        .with_context(|| format!("Failed to store the logo {}", logo.name))?;
    }
    tx.commit().await.context("Failed to commit transaction")?;
    Ok(())
}

/// Seed the decoders from the CSV file.
///
/// The user cannot edit them, but merging manufacturers moves them to another manufacturer, which
/// is kept.
async fn seed_decoders(pool: &SqlitePool, content: &str) -> anyhow::Result<()> {
    let mut rdr = ReaderBuilder::new()
        .has_headers(true)
        .from_reader(content.as_bytes());

    let mut records: Vec<_> = rdr.records().collect::<Result<Vec<_>, _>>()?;

    let mut tx = begin_write(pool)
        .await
        .context("Failed to start transaction")?;
    retain_known_owners(&mut tx, "manufacturers", &mut records, |record| {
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

/// Seed the sellers from the CSV file.
///
/// Only **new** entries are inserted: the changes made by the user are kept.
async fn seed_sellers(pool: &SqlitePool, content: &str) -> anyhow::Result<()> {
    let mut rdr = ReaderBuilder::new()
        .has_headers(true)
        .from_reader(content.as_bytes());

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

/// Seed the track products and their English descriptions from the CSV file.
///
/// Only **new** entries are inserted: the changes made by the user are kept.
async fn seed_track_products(pool: &SqlitePool, content: &str) -> anyhow::Result<()> {
    let mut rdr = ReaderBuilder::new()
        .has_headers(true)
        .from_reader(content.as_bytes());

    let mut records: Vec<_> = rdr
        .records()
        .collect::<Result<Vec<_>, _>>()
        .context("Failed to parse track_products CSV")?;

    let now = Utc::now().to_rfc3339();
    let mut tx = begin_write(pool)
        .await
        .context("Failed to start transaction")?;
    retain_known_owners(&mut tx, "manufacturers", &mut records, |record| {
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
            length_mm, radius_mm, track_code, track_type, scale, power_method,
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

            // The check of the seed files refuses a value that can't be read
            let track_code = track_code(record.get(7).unwrap_or_default()).unwrap_or(None);
            let track_type = track_type(record.get(8).unwrap_or_default()).unwrap_or(None);

            b.push_bind(id.to_string())
                .push_bind(id.to_string())
                .push_bind(manufacturer_id)
                .push_bind(product_code.to_string())
                .push_bind(with_roadbed)
                .push_bind(length_mm)
                .push_bind(radius_mm)
                .push_bind(track_code)
                .push_bind(track_type)
                .push_bind(optional(record, 9).map(str::to_string))
                .push_bind(optional(record, 10).map(str::to_string))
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
                .get(11)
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

/// Reads the rail height of `track_products.csv`, which is a number such as `83`.
pub(super) fn track_code(value: &str) -> Result<Option<TrackCode>, strum::ParseError> {
    match value {
        "" => Ok(None),
        height => format!("CODE_{height}").parse().map(Some),
    }
}

/// Reads the type of `track_products.csv`.
pub(super) fn track_type(value: &str) -> Result<Option<TrackType>, strum::ParseError> {
    match value {
        "" => Ok(None),
        "straight" => Ok(Some(TrackType::Straight)),
        "curved" => Ok(Some(TrackType::Curve)),
        "turnout" => Ok(Some(TrackType::Turnout)),
        "crossing" => Ok(Some(TrackType::Crossing)),
        "flex" => Ok(Some(TrackType::FlexTrack)),
        _ => Err(strum::ParseError::VariantNotFound),
    }
}

/// Seed the default formation categories from the CSV file.
///
/// Uses an `ON CONFLICT(id) DO UPDATE SET` upsert so it is safe to call
/// on every application startup. `is_custom` is always `0`.
async fn seed_train_categories(pool: &SqlitePool, content: &str) -> anyhow::Result<()> {
    let mut rdr = ReaderBuilder::new()
        .has_headers(true)
        .from_reader(content.as_bytes());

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

        // The user may have given the same name to a category of their own
        query_builder
            .push(" ON CONFLICT(id) DO UPDATE SET name = EXCLUDED.name ON CONFLICT DO NOTHING");

        query_builder
            .build()
            .execute(&mut *tx)
            .await
            .context("Failed to execute formation_categories upsert chunk")?;
    }

    tx.commit().await.context("Failed to commit transaction")?;
    Ok(())
}

/// Seed the prototypes and their translations from the CSV files.
///
/// CSV columns of `prototype_translations.csv`: `prototype_id`, then `series_label`,
/// `friendly_name` and `notes`, each with one column for every language (`series_label_it`, ...).
///
/// `prototypes.csv` has a single `type` column: the value goes to the type column that belongs
/// to the `specification_type` of the row.
///
/// Prototypes can be edited in the application, so only **missing** rows are inserted: a row
/// which is already there keeps its values and its translations. Safe to call on every startup.
/// A family added here needs a migration too, to reach the databases that have the prototype.
async fn seed_prototypes(
    pool: &SqlitePool,
    prototypes: &str,
    translations: &str,
) -> anyhow::Result<()> {
    let mut prototypes =
        csv_records(prototypes).context("Failed to parse prototypes CSV records")?;
    let mut texts: HashMap<String, StringRecord> = HashMap::new();
    for record in
        csv_records(translations).context("Failed to parse prototype translations CSV records")?
    {
        let prototype_id = record.get(0).unwrap_or_default().to_string();
        anyhow::ensure!(
            texts.insert(prototype_id, record).is_none(),
            "A prototype has two lines of translations"
        );
    }

    let mut tx = begin_write(pool)
        .await
        .context("Failed to start transaction")?;
    retain_known_owners(&mut tx, "railway_companies", &mut prototypes, |record| {
        record.get(1).unwrap_or_default().to_string()
    })
    .await?;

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
                   is_permanently_coupled, is_motorized, default_is_dummy, is_custom, family_code
               ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, 0, ?16)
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
        .bind(optional(record, 11))
        .execute(&mut *tx)
        .await
        .with_context(|| format!("Failed to insert the prototype {id}"))?;

        if inserted.rows_affected() == 0 {
            continue;
        }
        for translation in texts.get(id).into_iter().flat_map(translations_of) {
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

/// Seed the liveries and their names from the CSV file.
///
/// CSV columns: `id, railway_company_id, code, it, en, de, fr`. As for the prototypes, only
/// **missing** rows are inserted, so that the names edited by the user are kept.
async fn seed_liveries(pool: &SqlitePool, content: &str) -> anyhow::Result<()> {
    let mut records = csv_records(content).context("Failed to parse liveries CSV records")?;
    let mut tx = begin_write(pool)
        .await
        .context("Failed to start transaction")?;
    retain_known_owners(&mut tx, "railway_companies", &mut records, |record| {
        record.get(1).unwrap_or_default().to_string()
    })
    .await?;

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

/// Drop the records whose owner, an entry of `table`, is not there: the user can delete a
/// manufacturer or merge it into another one, and have a railway company with the same name.
async fn retain_known_owners(
    connection: &mut SqliteConnection,
    table: &'static str,
    records: &mut Vec<StringRecord>,
    owner_id: impl Fn(&StringRecord) -> String,
) -> anyhow::Result<()> {
    let owners: HashSet<String> =
        sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT id FROM {table}")))
            .fetch_all(connection)
            .await
            .with_context(|| format!("Failed to read the entries of {table}"))?
            .into_iter()
            .collect();
    records.retain(|record| owners.contains(&owner_id(record)));
    Ok(())
}

/// Read every record of a CSV file with a header.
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

/// Seed the coupler type catalogue from the CSV file.
///
/// CSV columns (0-based): id, manufacturer_id, name, compatible_socket
/// The manufacturers must be there already. The user cannot edit the couplers, but merging
/// manufacturers moves them to another manufacturer, which is kept.
/// Uses an `ON CONFLICT(id) DO UPDATE SET` upsert so it is safe to call on every startup.
async fn seed_coupler_types(pool: &SqlitePool, content: &str) -> anyhow::Result<()> {
    let mut rdr = ReaderBuilder::new()
        .has_headers(true)
        .from_reader(content.as_bytes());

    let mut records: Vec<_> = rdr
        .records()
        .collect::<Result<Vec<_>, _>>()
        .context("Failed to parse couplers CSV records")?;

    let mut tx = begin_write(pool)
        .await
        .context("Failed to start transaction")?;
    retain_known_owners(&mut tx, "manufacturers", &mut records, |record| {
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
    use crate::core::infrastructure::seed_check::check_seed;
    use pretty_assertions::assert_eq;

    /// The only test of the files that come with the application: `pnpm seed:check` runs the same
    /// check. The other tests use made-up records.
    #[tokio::test]
    async fn it_should_have_valid_seed_files() {
        let report = check_seed(&SeedFiles::embedded())
            .await
            .expect("the check should run");

        let problems: Vec<String> = report.problems.iter().map(ToString::to_string).collect();
        assert_eq!(problems, Vec::<String>::new());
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

    /// A start of the application, with made-up records in the seed.
    async fn start(pool: &SqlitePool) {
        start_with(pool, SeedFiles::made_up()).await;
    }

    async fn start_with(pool: &SqlitePool, files: SeedFiles) {
        seed(pool, &files).await.expect("the seed should succeed");
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_keep_user_edits_when_seeding_again(pool: SqlitePool) {
        start(&pool).await;
        execute(
            &pool,
            "UPDATE prototypes SET series_code = 'Edited' WHERE id = 'trn:prototype:alfa-1';
             DELETE FROM prototype_translations WHERE prototype_id = 'trn:prototype:alfa-1';
             UPDATE livery_translations SET name = 'Edited'
             WHERE livery_id = 'trn:livery:alfa-red' AND language_code = 'en';",
        )
        .await;

        start(&pool).await;

        assert_eq!(
            texts(
                &pool,
                "SELECT id || '|' || series_code FROM prototypes
                 UNION ALL SELECT prototype_id FROM prototype_translations
                 UNION ALL SELECT language_code || '|' || name FROM livery_translations
                 ORDER BY 1"
            )
            .await,
            [
                "de|Rot",
                "en|Edited",
                "fr|Rouge",
                "it|Rosso",
                "trn:prototype:alfa-1|Edited",
                "trn:prototype:alfa-2|Alfa 2",
            ]
        );
    }

    /// The user can have added a product before the seed had it. An import gives it another id.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_keep_an_imported_track_product_of_the_user(pool: SqlitePool) {
        start(&pool).await;
        execute(
            &pool,
            "UPDATE track_products SET id = 'imported', length_mm = 500 WHERE id = 'trn:track:first:1';
             UPDATE track_product_translations SET description = 'Mine' WHERE track_id = 'trn:track:first:1';
             DELETE FROM seeded_entries WHERE id = 'trn:track:first:1';",
        )
        .await;

        start(&pool).await;

        assert_eq!(
            texts(
                &pool,
                "SELECT p.id || '|' || CAST(p.length_mm AS INTEGER) || '|' || t.description
                 FROM track_products p JOIN track_product_translations t USING (track_id)
                 WHERE p.track_id = 'trn:track:first:1'"
            )
            .await,
            ["imported|500|Mine"]
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_give_a_logo_to_the_manufacturers_that_are_already_there(pool: SqlitePool) {
        const LOGOS: &str =
            "SELECT name || '|' || COALESCE(logo_svg, '-') FROM manufacturers ORDER BY id";
        start(&pool).await;
        execute(
            &pool,
            "UPDATE manufacturers SET name = 'Edited' WHERE id = 'trn:manufacturer:first';
             DELETE FROM manufacturers WHERE id = 'trn:manufacturer:second';",
        )
        .await;

        let files = SeedFiles::made_up()
            .with_logo(LogoOwner::Manufacturer, "first", "old")
            .with_logo(LogoOwner::Manufacturer, "second", "deleted");
        start_with(&pool, files.clone()).await;
        assert_eq!(texts(&pool, LOGOS).await, ["Edited|old", "Third|-"]);

        start_with(
            &pool,
            files.with_logo(LogoOwner::Manufacturer, "first", "new"),
        )
        .await;
        assert_eq!(texts(&pool, LOGOS).await, ["Edited|new", "Third|-"]);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_keep_the_logos_of_the_companies_like_the_seed(pool: SqlitePool) {
        const LOGOS: &str = "SELECT id || '|' || railway_company_id || '|' ||
             COALESCE(first_epoch || '-' || last_epoch, 'fallback') || '|' || logo_svg
             FROM railway_company_logos ORDER BY id";
        let with = |logos: &[(&str, &str)]| {
            logos
                .iter()
                .fold(SeedFiles::made_up(), |files, (name, symbol)| {
                    files.with_logo(LogoOwner::RailwayCompany, name, symbol)
                })
        };

        start_with(
            &pool,
            with(&[("alfa", "old"), ("alfa_iv-v", "red"), ("none", "unknown")]),
        )
        .await;
        assert_eq!(
            texts(&pool, LOGOS).await,
            [
                "alfa|trn:railway-company:alfa|fallback|old",
                "alfa_iv-v|trn:railway-company:alfa|4-5|red",
            ]
        );

        start_with(&pool, with(&[("alfa", "new"), ("alfa_vi", "green")])).await;
        assert_eq!(
            texts(&pool, LOGOS).await,
            [
                "alfa|trn:railway-company:alfa|fallback|new",
                "alfa_vi|trn:railway-company:alfa|6-6|green",
            ]
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_keep_the_favourites_when_it_runs_again(pool: SqlitePool) {
        const FAVOURITES: &str = "SELECT id FROM manufacturers WHERE is_favourite
             UNION ALL SELECT id FROM railway_companies WHERE is_favourite";
        start(&pool).await;
        assert!(texts(&pool, FAVOURITES).await.is_empty());
        execute(
            &pool,
            "UPDATE manufacturers SET is_favourite = 1;
             UPDATE railway_companies SET is_favourite = 1;",
        )
        .await;
        let favourites = texts(&pool, FAVOURITES).await;
        assert!(!favourites.is_empty());

        start(&pool).await;

        assert_eq!(texts(&pool, FAVOURITES).await, favourites);
    }

    const EDIT_LIBRARY: &str =
        "UPDATE manufacturers SET name = 'Edited name', country_code = NULL WHERE id = 'trn:manufacturer:first';
         DELETE FROM manufacturers WHERE id = 'trn:manufacturer:second';
         UPDATE sellers SET name = 'Edited', phone = NULL WHERE id = 'trn:seller:first';
         DELETE FROM sellers WHERE id = 'trn:seller:second';
         UPDATE track_products SET length_mm = 1 WHERE id = 'trn:track:first:1';
         DELETE FROM track_product_translations WHERE track_id = 'trn:track:first:1';
         DELETE FROM track_products WHERE id = 'trn:track:first:2';";

    const EDITED_LIBRARY: &str =
        "SELECT name || '|' || COALESCE(country_code, '-') FROM manufacturers WHERE id = 'trn:manufacturer:first'
         UNION ALL SELECT name || '|' || COALESCE(phone, '-') FROM sellers WHERE id = 'trn:seller:first'
         UNION ALL SELECT CAST(length_mm AS INTEGER) || '' FROM track_products WHERE id = 'trn:track:first:1'
         UNION ALL SELECT description FROM track_product_translations WHERE track_id = 'trn:track:first:1'";

    const DELETED_FROM_LIBRARY: &str =
        "SELECT id FROM manufacturers WHERE id = 'trn:manufacturer:second'
         UNION ALL SELECT id FROM sellers WHERE id = 'trn:seller:second'
         UNION ALL SELECT id FROM track_products WHERE id = 'trn:track:first:2'";

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_keep_edited_and_deleted_library_entries(pool: SqlitePool) {
        start(&pool).await;
        assert_eq!(texts(&pool, DELETED_FROM_LIBRARY).await.len(), 3);
        execute(&pool, EDIT_LIBRARY).await;

        start(&pool).await;
        start(&pool).await;

        assert_eq!(
            texts(&pool, EDITED_LIBRARY).await,
            ["Edited name|-", "Edited|-", "1"]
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
            ["Edited name|-", "Edited|-", "1"]
        );
        execute(
            &pool,
            "DELETE FROM manufacturers WHERE id = 'trn:manufacturer:second';
             DELETE FROM sellers WHERE id = 'trn:seller:second';
             DELETE FROM track_products WHERE id = 'trn:track:first:2';",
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
        execute(&pool, EDIT_LIBRARY).await;

        let newer = SeedFiles::made_up()
            .with(
                SeedFile::Manufacturers,
                &["trn:manufacturer:new,New,,ACTIVE,,"],
            )
            .with(SeedFile::Sellers, &["trn:seller:new,New,SHOP,,,,,,,,"])
            .with(
                SeedFile::TrackProducts,
                &["trn:track:new:1,1,new,1,0,100,,83,straight,N,DC,New"],
            );
        start_with(&pool, newer).await;

        assert_eq!(
            texts(
                &pool,
                "SELECT id FROM manufacturers WHERE id LIKE '%:new%'
                 UNION ALL SELECT id FROM sellers WHERE id LIKE '%:new%'
                 UNION ALL SELECT track_id FROM track_product_translations WHERE description = 'New'"
            )
            .await,
            [
                "trn:manufacturer:new",
                "trn:seller:new",
                "trn:track:new:1"
            ]
        );
        assert_eq!(
            texts(&pool, EDITED_LIBRARY).await,
            ["Edited name|-", "Edited|-", "1"]
        );
        assert_eq!(
            texts(&pool, DELETED_FROM_LIBRARY).await,
            Vec::<String>::new()
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_keep_merged_manufacturers(pool: SqlitePool) {
        const PRODUCTS: &str = "SELECT id || '|' || manufacturer_id FROM decoders
             UNION ALL SELECT id || '|' || manufacturer_id FROM coupler_types
             UNION ALL SELECT id || '|' || manufacturer_id FROM track_products
             ORDER BY 1";
        start(&pool).await;
        // The third manufacturer has a track, decoders and a coupler
        let source = ManufacturerId::try_from("trn:manufacturer:third").expect("valid id");
        let target = ManufacturerId::try_from("trn:manufacturer:second").expect("valid id");
        let mut connection = pool.acquire().await.expect("connection");
        let mut repository = SqliteManufacturerRepository::new(&mut connection);
        repository
            .relink_products(&source, &target)
            .await
            .expect("relink");
        repository.delete_by_id(&source).await.expect("delete");
        drop(connection);

        // A newer seed can still have products of the merged manufacturer
        let newer = SeedFiles::made_up()
            .with(
                SeedFile::Decoders,
                &["trn:decoder:third:9,third,9,Sound,Dcc,NEM_652"],
            )
            .with(
                SeedFile::Couplers,
                &["trn:coupler:third:9,trn:manufacturer:third,Third 9,NEM_362"],
            )
            .with(
                SeedFile::TrackProducts,
                &["trn:track:third:9,9,third,9,0,100,,83,straight,,,Straight"],
            );
        start_with(&pool, newer).await;

        assert_eq!(
            texts(&pool, PRODUCTS).await,
            [
                "trn:coupler:third:1|trn:manufacturer:second",
                "trn:decoder:third:1|trn:manufacturer:second",
                "trn:decoder:third:2|trn:manufacturer:second",
                "trn:track:first:1|trn:manufacturer:first",
                "trn:track:first:2|trn:manufacturer:first",
                "trn:track:third:1|trn:manufacturer:second",
            ]
        );
        assert_eq!(
            texts(&pool, "SELECT id FROM manufacturers ORDER BY id").await,
            ["trn:manufacturer:first", "trn:manufacturer:second"]
        );
    }

    #[test]
    fn it_should_read_the_type_of_a_crossing() {
        assert_eq!(track_type("crossing"), Ok(Some(TrackType::Crossing)));
    }

    /// Also when its id is another one, and the prototypes of the seed have no company.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_keep_a_railway_company_of_the_user_that_the_seed_has_too(pool: SqlitePool) {
        for id in ["trn:railway-company:mine", "trn:railway-company:alfa"] {
            sqlx::query("DELETE FROM railway_companies")
                .execute(&pool)
                .await
                .expect("the companies should be deleted");
            sqlx::query(
                "INSERT INTO railway_companies (id, name, country_code, is_custom) \
                 VALUES (?1, 'ALFA', 'US', 1)",
            )
            .bind(id)
            .execute(&pool)
            .await
            .expect("the company should be stored");

            start(&pool).await;

            assert_eq!(
                texts(
                    &pool,
                    "SELECT id || '|' || name || '|' || country_code FROM railway_companies"
                )
                .await,
                [format!("{id}|ALFA|US")]
            );
        }
        assert!(!texts(&pool, "SELECT id FROM prototypes").await.is_empty());
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_start_when_a_manufacturer_has_the_name_of_a_new_entry(pool: SqlitePool) {
        execute(
            &pool,
            "INSERT INTO manufacturers (id, name) VALUES ('trn:manufacturer:mine', 'SECOND')",
        )
        .await;

        start(&pool).await;

        assert_eq!(
            texts(
                &pool,
                "SELECT id FROM manufacturers WHERE LOWER(name) = 'second'"
            )
            .await,
            ["trn:manufacturer:mine"]
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_start_when_a_category_of_the_user_has_the_name_of_a_built_in_one(
        pool: SqlitePool,
    ) {
        execute(
            &pool,
            "INSERT INTO formation_categories (id, name, is_custom) VALUES ('mine', 'Night', 1)",
        )
        .await;

        start(&pool).await;

        assert_eq!(
            texts(
                &pool,
                "SELECT id FROM formation_categories WHERE name = 'Night'"
            )
            .await,
            ["mine"]
        );
    }
}
