//! Checks that the seed files are valid, and that the application can import and read them.
//!
//! The check knows the format of the files and what they refer to, but nothing about single
//! records. It collects every problem, so that a file can be corrected in one go.

use crate::accessories::domain::railway_tracks::{TrackId, TrackProductUowExt};
use crate::catalog::domain::manufacturer::{
    ManufacturerId, ManufacturerStatus, ManufacturerUowExt,
};
use crate::catalog::domain::railway_company::{
    RailwayCompanyId, RailwayCompanyUowExt, RailwayStatus,
};
use crate::catalog::domain::railway_model::{
    CouplerTypeId, CouplerUowExt, CouplingSocket, DccInterface, PowerMethod,
};
use crate::catalog::domain::scale::Scale;
use crate::core::domain::Language;
use crate::core::domain::identifiers::Identifier;
use crate::core::infrastructure::db::Database;
use crate::core::infrastructure::logos::{EpochRange, LogoOwner};
use crate::core::infrastructure::seed_files::{SeedFile, SeedFiles};
use crate::core::infrastructure::seeder;
use crate::core::infrastructure::unit_of_work::SqliteUnitOfWork;
use crate::dcc_management::domain::{DccManagementUowExt, DecoderId, DecoderType, DigitalProtocol};
use crate::prototypes::domain::classification::{
    RollingStockCategory, RollingStockType, ServiceLevel,
};
use crate::prototypes::domain::livery::{LiveryId, LiveryUowExt};
use crate::prototypes::domain::prototype::{PrototypeId, PrototypeUowExt};
use crate::sellers::domain::SellersUowExt;
use crate::sellers::domain::seller_id::SellerId;
use crate::sellers::domain::seller_type::SellerType;
use crate::train_formations::domain::TrainFormationsUowExt;
use anyhow::Context;
use chrono::NaiveDate;
use csv::{ReaderBuilder, StringRecord};
use isocountry::CountryCode;
use serde::de::DeserializeOwned;
use sqlx::SqlitePool;
use std::collections::{HashMap, HashSet};
use std::fmt;
use tempfile::TempDir;

/// Something wrong in a seed file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeedProblem {
    pub file: SeedFile,
    /// The line of the file, starting from 1 for the header.
    pub row: Option<u64>,
    pub id: Option<String>,
    pub message: String,
}

impl fmt::Display for SeedProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.file)?;
        if let Some(row) = self.row {
            write!(f, ":{row}")?;
        }
        if let Some(id) = &self.id {
            write!(f, " [{id}]")?;
        }
        write!(f, " {}", self.message)
    }
}

/// What the check found.
#[derive(Debug, Default)]
pub struct SeedReport {
    pub records: usize,
    /// Not a problem: the texts of a prototype are optional.
    pub prototypes_without_translations: usize,
    pub problems: Vec<SeedProblem>,
}

/// An empty database in a temporary folder, which is deleted together with this value.
struct EmptyDatabase {
    pool: SqlitePool,
    _folder: TempDir,
}

impl EmptyDatabase {
    async fn create() -> anyhow::Result<Self> {
        let folder = tempfile::tempdir().context("Failed to create a temporary folder")?;
        let pool = Database::new_sqlite_pool(&folder.path().join("seed.sqlite")).await?;
        Database::run_migrations(&pool).await?;
        Ok(Self {
            pool,
            _folder: folder,
        })
    }
}

/// Runs all the migrations on an empty database.
pub async fn check_migrations() -> anyhow::Result<()> {
    let database = EmptyDatabase::create().await?;
    database.pool.close().await;
    Ok(())
}

/// Checks the files, imports them into an empty database and reads the records back.
///
/// An error means that the check could not run. What is wrong in the files is in the report.
pub async fn check_seed(files: &SeedFiles) -> anyhow::Result<SeedReport> {
    let database = EmptyDatabase::create().await?;
    let tables: Vec<Table> = SeedFile::ALL
        .into_iter()
        .map(|file| Table::parse(file, files.content(file)))
        .collect();
    let ids: HashMap<SeedFile, HashSet<&str>> = tables
        .iter()
        .map(|table| (table.file, table.rows.iter().filter_map(Row::id).collect()))
        .collect();

    let mut check = Check {
        ids: &ids,
        problems: Vec::new(),
    };
    for table in &tables {
        check.table(table);
    }
    check.logos(files);
    let mut problems = check.problems;
    problems.extend(import(&database.pool, files, &tables, &problems).await?);
    problems.extend(read_back(&database.pool, &problems).await?);
    database.pool.close().await;

    problems.sort_by_key(|problem| (problem.file as usize, problem.row));
    let without_translations =
        ids[&SeedFile::Prototypes].difference(&ids[&SeedFile::PrototypeTranslations]);
    Ok(SeedReport {
        records: tables.iter().map(|table| table.rows.len()).sum(),
        prototypes_without_translations: without_translations.count(),
        problems,
    })
}

/// A file with its rows, which are read by the names in its own header.
struct Table {
    file: SeedFile,
    header: Vec<String>,
    rows: Vec<Row>,
    /// The rows that are not CSV at all.
    unreadable: Vec<String>,
}

struct Row {
    line: u64,
    record: StringRecord,
}

impl Row {
    /// The first column of every file is an id.
    fn id(&self) -> Option<&str> {
        self.record.get(0).filter(|id| !id.is_empty())
    }
}

impl Table {
    fn parse(file: SeedFile, content: &str) -> Self {
        let mut reader = ReaderBuilder::new()
            .flexible(true)
            .from_reader(content.as_bytes());
        let mut unreadable = Vec::new();
        let header = match reader.headers() {
            Ok(header) => header.iter().map(str::to_string).collect(),
            Err(error) => {
                unreadable.push(error.to_string());
                Vec::new()
            }
        };
        let mut rows = Vec::new();
        for record in reader.records() {
            match record {
                Ok(record) => rows.push(Row {
                    line: record.position().map_or(0, csv::Position::line),
                    record: match file {
                        // The seeder accepts a name with commas and no quotes
                        SeedFile::RailwayCompanies => seeder::with_whole_company_name(record),
                        _ => record,
                    },
                }),
                Err(error) => unreadable.push(error.to_string()),
            }
        }
        Self {
            file,
            header,
            rows,
            unreadable,
        }
    }
}

/// Reads one row, and writes down what is wrong with it.
struct RowCheck<'a> {
    table: &'a Table,
    row: &'a Row,
    ids: &'a HashMap<SeedFile, HashSet<&'a str>>,
    problems: &'a mut Vec<SeedProblem>,
}

impl RowCheck<'_> {
    fn report(&mut self, message: String) {
        self.problems.push(SeedProblem {
            file: self.table.file,
            row: Some(self.row.line),
            id: self.row.id().map(str::to_string),
            message,
        });
    }

    /// The value of a column, or `None` when it is empty. A column that is missing is reported
    /// once, for the header.
    fn value(&self, column: &str) -> Option<&str> {
        let index = self.table.header.iter().position(|name| name == column)?;
        self.row.record.get(index).filter(|text| !text.is_empty())
    }

    fn expect(&mut self, column: &str, what: &str, is_valid: impl Fn(&str) -> bool) {
        if let Some(value) = self.value(column).filter(|value| !is_valid(value)) {
            let message = format!("{column}: `{value}` is not {what}");
            self.report(message);
        }
    }

    fn required(&mut self, columns: &[&str]) {
        for column in columns {
            if self.table.header.iter().any(|name| name == column) && self.value(column).is_none() {
                self.report(format!("{column}: a value is needed"));
            }
        }
    }

    fn id_of<T: Identifier>(&mut self) {
        let column = self.table.file.columns()[0];
        let what = format!("an id that starts with `{}:`", T::PREFIX);
        self.expect(column, &what, |value| T::try_from_str(value).is_ok());
    }

    /// The value is one that the application knows, written as it is stored.
    fn known<T: DeserializeOwned>(&mut self, column: &str, what: &str) {
        self.expect(column, what, is_known::<T>);
    }

    fn country(&mut self) {
        self.expect("country_code", "a country code of two letters", |value| {
            CountryCode::for_alpha2(value).is_ok()
        });
    }

    fn boolean(&mut self, column: &str) {
        self.expect(column, "0 or 1", |value| matches!(value, "0" | "1"));
    }

    fn date(&mut self, column: &str) {
        self.expect(column, "a date such as 1905-07-01", |value| {
            NaiveDate::parse_from_str(value, "%Y-%m-%d").is_ok()
        });
    }

    fn measure(&mut self, column: &str) {
        self.expect(column, "a number greater than zero", |value| {
            value
                .parse::<f64>()
                .is_ok_and(|number| number.is_finite() && number > 0.0)
        });
    }

    /// The value, after `prefix`, is the id of a record of another file.
    fn reference(&mut self, column: &str, prefix: &str, target: SeedFile) {
        let ids = self.ids;
        self.expect(column, &format!("in {target}"), |value| {
            ids[&target].contains(format!("{prefix}{value}").as_str())
        });
    }

    fn type_of_category(&mut self) {
        let Some(category) = self.value("specification_type").and_then(category) else {
            return;
        };
        self.expect("type", &format!("a type of {category}"), |value| {
            RollingStockType::parse(category, value).is_ok()
        });
    }
}

fn is_known<T: DeserializeOwned>(value: &str) -> bool {
    serde_json::from_value::<T>(value.into()).is_ok()
}

fn category(value: &str) -> Option<RollingStockCategory> {
    serde_json::from_value(value.into()).ok()
}

/// What is wrong with the logos of one company, taken together.
fn problem_of_ranges(mut ranges: Vec<Option<EpochRange>>) -> Option<String> {
    // The fallback comes first
    ranges.sort_unstable();
    if ranges.first().is_some_and(Option::is_some) {
        return Some("logo: a logo without epochs is needed too, as the fallback".to_string());
    }
    let is_overlapping = ranges
        .windows(2)
        .any(|pair| matches!(pair, [Some((_, last)), Some((first, _))] if first <= last));
    is_overlapping.then(|| "logo: two logos are for the same epoch".to_string())
}

struct Check<'a> {
    ids: &'a HashMap<SeedFile, HashSet<&'a str>>,
    problems: Vec<SeedProblem>,
}

impl Check<'_> {
    fn logos(&mut self, files: &SeedFiles) {
        for (owner, file) in [
            (LogoOwner::RailwayCompany, SeedFile::RailwayCompanies),
            (LogoOwner::Manufacturer, SeedFile::Manufacturers),
        ] {
            let mut epochs: HashMap<String, Vec<Option<EpochRange>>> = HashMap::new();
            for logo in files.logos(owner) {
                let id = logo.owner_id();
                let message = if self.ids[&file].contains(id.as_str()) {
                    logo.problem()
                } else {
                    Some(format!("logo: the owner is not in {file}"))
                };
                if message.is_none()
                    && let Ok(range) = logo.epochs()
                {
                    epochs.entry(id.clone()).or_default().push(range);
                }
                self.logo_problem(file, id, message);
            }
            for (id, ranges) in epochs {
                self.logo_problem(file, id, problem_of_ranges(ranges));
            }
        }
    }

    fn logo_problem(&mut self, file: SeedFile, id: String, message: Option<String>) {
        self.problems.extend(message.map(|message| SeedProblem {
            file,
            row: None,
            id: Some(id),
            message,
        }));
    }

    fn table(&mut self, table: &Table) {
        self.header(table);
        for message in &table.unreadable {
            self.problems.push(SeedProblem {
                file: table.file,
                row: None,
                id: None,
                message: message.clone(),
            });
        }
        for row in &table.rows {
            let mut row = RowCheck {
                table,
                row,
                ids: self.ids,
                problems: &mut self.problems,
            };
            let (found, expected) = (row.row.record.len(), table.header.len());
            // The values of the row are in the wrong columns: anything else would be noise
            if found == expected {
                check_row(&mut row);
            } else {
                row.report(format!("{found} columns, but the header has {expected}"));
            }
        }
        // An id, and what the database wants only once
        self.once(table, &table.file.columns()[..1], str::to_string);
        match table.file {
            SeedFile::RailwayCompanies | SeedFile::Manufacturers => {
                self.once(table, &["name"], str::to_lowercase);
            }
            SeedFile::Prototypes => self.once(
                table,
                &[
                    "railway_company_id",
                    "series_code",
                    "variant_code",
                    "specification_type",
                ],
                str::to_string,
            ),
            SeedFile::Liveries => {
                self.once(table, &["railway_company_id", "code"], str::to_string);
            }
            _ => {}
        }
    }

    fn header(&mut self, table: &Table) {
        let expected = table.file.columns();
        let missing = expected
            .iter()
            .filter(|column| !table.header.iter().any(|name| name == *column))
            .map(|column| format!("the column `{column}` is missing"));
        let unknown = table
            .header
            .iter()
            .filter(|name| !expected.contains(&name.as_str()))
            .map(|name| format!("the column `{name}` is not known"));
        let mut messages: Vec<String> = missing.chain(unknown).collect();
        if messages.is_empty() && table.header != expected {
            messages.push(format!("the columns must be {}", expected.join(",")));
        }
        self.problems
            .extend(messages.into_iter().map(|message| SeedProblem {
                file: table.file,
                row: Some(1),
                id: None,
                message,
            }));
    }

    /// Reports every row that has the same values as an earlier one.
    fn once(&mut self, table: &Table, columns: &[&str], normalize: fn(&str) -> String) {
        let Some(indexes) = columns
            .iter()
            .map(|column| table.header.iter().position(|name| name == column))
            .collect::<Option<Vec<_>>>()
        else {
            return;
        };
        let mut seen: HashMap<Vec<String>, u64> = HashMap::new();
        for row in &table.rows {
            let values: Vec<&str> = indexes
                .iter()
                .map(|index| row.record.get(*index).unwrap_or_default())
                .collect();
            if values.iter().all(|value| value.is_empty()) {
                continue;
            }
            let key = values.iter().map(|value| normalize(value)).collect();
            if let Some(first) = seen.get(&key) {
                self.problems.push(SeedProblem {
                    file: table.file,
                    row: Some(row.line),
                    id: row.id().map(str::to_string),
                    message: format!("same {} as row {first}", columns.join(", ")),
                });
            } else {
                seen.insert(key, row.line);
            }
        }
    }
}

fn check_row(row: &mut RowCheck<'_>) {
    match row.table.file {
        SeedFile::RailwayCompanies => {
            row.required(&["id", "name", "status"]);
            row.id_of::<RailwayCompanyId>();
            // Its country may no longer exist, and have no code in the present standard
            row.expect("country_code", "a code of two capital letters", |value| {
                value.len() == 2 && value.bytes().all(|letter| letter.is_ascii_uppercase())
            });
            row.known::<RailwayStatus>("status", "a status of a railway company");
            row.date("operating_since");
            row.date("operating_until");
        }
        SeedFile::Manufacturers => {
            row.required(&["id", "name", "status"]);
            row.id_of::<ManufacturerId>();
            row.country();
            row.known::<ManufacturerStatus>("status", "a status of a manufacturer");
        }
        SeedFile::Decoders => {
            row.required(row.table.file.columns());
            row.id_of::<DecoderId>();
            row.reference(
                "manufacturer_id",
                "trn:manufacturer:",
                SeedFile::Manufacturers,
            );
            // These are stored in upper case
            row.expect("decoder_type", "a type of decoder", |value| {
                is_known::<DecoderType>(&value.to_uppercase())
            });
            row.expect("protocol", "a protocol", |value| {
                is_known::<DigitalProtocol>(&value.to_uppercase())
            });
            row.expect("decoder_interface", "an interface of a decoder", |value| {
                is_known::<DccInterface>(&value.to_uppercase())
            });
        }
        SeedFile::TrackProducts => {
            row.required(&["id", "manufacturer_id", "product_code", "with_roadbed"]);
            row.id_of::<TrackId>();
            row.reference(
                "manufacturer_id",
                "trn:manufacturer:",
                SeedFile::Manufacturers,
            );
            row.boolean("with_roadbed");
            row.measure("length_mm");
            row.measure("radius_mm");
            row.expect("track_code", "a known rail height", |value| {
                seeder::track_code(value).is_ok()
            });
            row.expect("track_type", "a type of track", |value| {
                seeder::track_type(value).is_ok()
            });
            row.known::<Scale>("scale", "a scale");
            row.known::<PowerMethod>("power_method", "a power method");
        }
        SeedFile::Sellers => {
            row.required(&["id", "name", "type"]);
            row.id_of::<SellerId>();
            row.known::<SellerType>("type", "a type of seller");
            row.country();
        }
        SeedFile::TrainCategories => row.required(&["id", "name"]),
        SeedFile::Prototypes => {
            row.required(&[
                "id",
                "railway_company_id",
                "series_code",
                "specification_type",
                "is_motorized",
                "default_is_dummy",
            ]);
            row.id_of::<PrototypeId>();
            row.reference("railway_company_id", "", SeedFile::RailwayCompanies);
            row.known::<RollingStockCategory>("specification_type", "a category");
            row.type_of_category();
            row.known::<ServiceLevel>("service_level", "a service level");
            row.expect(
                "elements_count",
                "a whole number greater than zero",
                |value| value.parse::<u16>().is_ok_and(|count| count > 0),
            );
            for column in ["is_permanently_coupled", "is_motorized", "default_is_dummy"] {
                row.boolean(column);
            }
        }
        SeedFile::PrototypeTranslations => {
            row.required(&["prototype_id"]);
            row.reference("prototype_id", "", SeedFile::Prototypes);
        }
        SeedFile::Liveries => {
            row.required(row.table.file.columns());
            row.id_of::<LiveryId>();
            row.reference("railway_company_id", "", SeedFile::RailwayCompanies);
        }
        SeedFile::Couplers => {
            row.required(row.table.file.columns());
            row.id_of::<CouplerTypeId>();
            row.reference("manufacturer_id", "", SeedFile::Manufacturers);
            row.known::<CouplingSocket>("compatible_socket", "a coupling socket");
        }
    }
}

/// The files that a file refers to, and the table where its records go.
fn storage(file: SeedFile) -> (&'static [SeedFile], Option<&'static str>) {
    match file {
        SeedFile::RailwayCompanies => (&[], Some("railway_companies")),
        SeedFile::Manufacturers => (&[], Some("manufacturers")),
        SeedFile::Decoders => (&[SeedFile::Manufacturers], Some("decoders")),
        SeedFile::TrackProducts => (&[SeedFile::Manufacturers], Some("track_products")),
        SeedFile::Sellers => (&[], Some("sellers")),
        SeedFile::TrainCategories => (&[], Some("formation_categories")),
        SeedFile::Prototypes => (
            &[SeedFile::RailwayCompanies, SeedFile::PrototypeTranslations],
            Some("prototypes"),
        ),
        // Imported together with the prototypes
        SeedFile::PrototypeTranslations => (&[SeedFile::Prototypes], None),
        SeedFile::Liveries => (&[SeedFile::RailwayCompanies], Some("liveries")),
        SeedFile::Couplers => (&[SeedFile::Manufacturers], Some("coupler_types")),
    }
}

/// Whether a file, or one that it refers to, already has a problem. What goes wrong afterwards
/// is a consequence of it.
fn is_affected(file: SeedFile, problems: &[SeedProblem]) -> bool {
    problems
        .iter()
        .any(|problem| problem.file == file || storage(file).0.contains(&problem.file))
}

/// Imports the files with the code of the application, and looks for the records that were left
/// out: it skips the ones that conflict with another.
async fn import(
    pool: &SqlitePool,
    files: &SeedFiles,
    tables: &[Table],
    known: &[SeedProblem],
) -> anyhow::Result<Vec<SeedProblem>> {
    let mut problems = Vec::new();
    for table in tables {
        let imported = seeder::seed_file(pool, files, table.file).await;
        if is_affected(table.file, known) {
            continue;
        }
        if let Err(error) = imported {
            problems.push(SeedProblem {
                file: table.file,
                row: None,
                id: None,
                message: format!("the import failed: {error:#}"),
            });
            continue;
        }
        let Some(name) = storage(table.file).1 else {
            continue;
        };
        let stored: HashSet<String> =
            sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT id FROM {name}")))
                .fetch_all(pool)
                .await
                .with_context(|| format!("Failed to read the ids of {name}"))?
                .into_iter()
                .collect();
        problems.extend(
            table
                .rows
                .iter()
                .filter(|row| row.id().is_some_and(|id| !stored.contains(id)))
                .map(|row| SeedProblem {
                    file: table.file,
                    row: Some(row.line),
                    id: row.id().map(str::to_string),
                    message: "the import left this record out".to_string(),
                }),
        );
    }
    Ok(problems)
}

/// Reads the records with the code of the application, which refuses the values that it doesn't
/// know.
async fn read_back(pool: &SqlitePool, known: &[SeedProblem]) -> anyhow::Result<Vec<SeedProblem>> {
    let mut uow = SqliteUnitOfWork::new(pool).await?;
    let mut problems = Vec::new();
    for file in SeedFile::ALL {
        let language = Language::English;
        let read = match file {
            SeedFile::RailwayCompanies => uow.railway_companies_repo().find_all().await.err(),
            SeedFile::Manufacturers => uow.manufacturers_repo().find_all().await.err(),
            SeedFile::Decoders => {
                let mut repository = uow.digital_rolling_stocks_repository();
                repository.find_all_decoders().await.err()
            }
            SeedFile::TrackProducts => uow
                .track_products_repo()
                .find_all_views(language)
                .await
                .err(),
            SeedFile::Sellers => uow.sellers_repository().list().await.err(),
            SeedFile::TrainCategories => {
                uow.train_formations_repo().get_all_categories().await.err()
            }
            SeedFile::Prototypes | SeedFile::PrototypeTranslations => {
                uow.prototype_repository().find_views(language).await.err()
            }
            SeedFile::Liveries => uow.livery_repository().find_views(language).await.err(),
            SeedFile::Couplers => uow.coupler_repository().find_all(None).await.err(),
        };
        if let Some(error) = read.filter(|_| !is_affected(file, known)) {
            problems.push(SeedProblem {
                file,
                row: None,
                id: None,
                message: format!("the application can't read the records: {error}"),
            });
        }
    }
    Ok(problems)
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;
    use rstest::rstest;

    async fn problems(files: SeedFiles) -> Vec<String> {
        let report = check_seed(&files).await.expect("the check should run");
        report.problems.iter().map(ToString::to_string).collect()
    }

    #[tokio::test]
    async fn it_should_accept_valid_files() {
        let report = check_seed(&SeedFiles::made_up())
            .await
            .expect("the check should run");

        assert_eq!(report.problems, []);
        assert_eq!(report.records, 17);
        assert_eq!(report.prototypes_without_translations, 1);
    }

    #[tokio::test]
    async fn it_should_run_the_migrations() {
        check_migrations().await.expect("the migrations should run");
    }

    #[tokio::test]
    async fn it_should_list_every_problem_at_once() {
        let files = SeedFiles::made_up()
            .with(
                SeedFile::Manufacturers,
                &["trn:manufacturer:first,Another,,ACTIVE,XX,"],
            )
            .with(
                SeedFile::Decoders,
                &["trn:decoder:none:1,none,1,Loud,Dcc,NEM_652"],
            )
            .with(
                SeedFile::TrackProducts,
                &["trn:track:first:3,3,first,3,yes,-1,,99,spiral,H1,STEAM,Spiral"],
            )
            .with(
                SeedFile::Prototypes,
                &[
                    "trn:prototype:a,trn:railway-company:none,A,,LOCOMOTIVE,ELECTRIC_LOCOMOTIVE,,,,1,0,",
                    "trn:prototype:b,trn:railway-company:alfa,B,,WAGON,HOPPER_WAGON,,,,0,0,",
                    "trn:prototype:c,trn:railway-company:alfa,C,,FREIGHT_CAR,ELECTRIC_LOCOMOTIVE,REGIONAL,,,0,,",
                    "trn:prototype:d,trn:railway-company:alfa,D,,FREIGHT_CAR",
                ],
            )
            .with(SeedFile::PrototypeTranslations, &["trn:prototype:none,,,,,,,,,,,,"])
            .with(
                SeedFile::Liveries,
                &["trn:livery:alfa-blue,trn:railway-company:alfa,blue,Blu,,Blau,Bleu"],
            );

        assert_eq!(
            problems(files).await,
            [
                "manufacturers.csv:5 [trn:manufacturer:first] country_code: `XX` is not a country code of two letters",
                "manufacturers.csv:5 [trn:manufacturer:first] same id as row 2",
                "decoders.csv:4 [trn:decoder:none:1] manufacturer_id: `none` is not in manufacturers.csv",
                "decoders.csv:4 [trn:decoder:none:1] decoder_type: `Loud` is not a type of decoder",
                "track_products.csv:5 [trn:track:first:3] with_roadbed: `yes` is not 0 or 1",
                "track_products.csv:5 [trn:track:first:3] length_mm: `-1` is not a number greater than zero",
                "track_products.csv:5 [trn:track:first:3] track_code: `99` is not a known rail height",
                "track_products.csv:5 [trn:track:first:3] track_type: `spiral` is not a type of track",
                "track_products.csv:5 [trn:track:first:3] scale: `H1` is not a scale",
                "track_products.csv:5 [trn:track:first:3] power_method: `STEAM` is not a power method",
                "prototypes.csv:4 [trn:prototype:a] railway_company_id: `trn:railway-company:none` is not in railway_companies.csv",
                "prototypes.csv:5 [trn:prototype:b] specification_type: `WAGON` is not a category",
                "prototypes.csv:6 [trn:prototype:c] default_is_dummy: a value is needed",
                "prototypes.csv:6 [trn:prototype:c] type: `ELECTRIC_LOCOMOTIVE` is not a type of FREIGHT_CAR",
                "prototypes.csv:6 [trn:prototype:c] service_level: `REGIONAL` is not a service level",
                "prototypes.csv:7 [trn:prototype:d] 5 columns, but the header has 12",
                "prototype_translations.csv:3 [trn:prototype:none] prototype_id: `trn:prototype:none` is not in prototypes.csv",
                "liveries.csv:3 [trn:livery:alfa-blue] en: a value is needed",
            ]
        );
    }

    #[tokio::test]
    async fn it_should_report_the_logos_that_can_not_be_used() {
        let files = SeedFiles::made_up()
            .with_logo(
                LogoOwner::Manufacturer,
                "first",
                r#"<symbol id="logo-first" viewBox="0 0 2 1"><path/></symbol>"#,
            )
            .with_logo(
                LogoOwner::Manufacturer,
                "second",
                r#"<symbol id="logo-second" viewBox="0 0 2 1"><script/></symbol>"#,
            )
            .with_logo(
                LogoOwner::Manufacturer,
                "none",
                r#"<symbol id="logo-none" viewBox="0 0 2 1"></symbol>"#,
            );

        assert_eq!(
            problems(files).await,
            [
                "manufacturers.csv [trn:manufacturer:second] logo: the element `script` is not allowed",
                "manufacturers.csv [trn:manufacturer:none] logo: the owner is not in manufacturers.csv",
            ]
        );
    }

    #[rstest]
    #[case(&["alfa", "alfa_iv-v", "alfa_vi"], &[])]
    #[case(&["none"], &["[trn:railway-company:none] logo: the owner is not in railway_companies.csv"])]
    #[case(&["alfa", "alfa_vii"], &["[trn:railway-company:alfa] logo: `vii` is not an epoch, or a range such as `iv-v`"])]
    #[case(&["alfa_vi"], &["[trn:railway-company:alfa] logo: a logo without epochs is needed too, as the fallback"])]
    #[case(&["alfa", "alfa_iv-v", "alfa_v"], &["[trn:railway-company:alfa] logo: two logos are for the same epoch"])]
    #[tokio::test]
    async fn it_should_check_the_epochs_of_the_company_logos(
        #[case] names: &[&str],
        #[case] expected: &[&str],
    ) {
        let files = names.iter().fold(SeedFiles::made_up(), |files, name| {
            let symbol = format!(r#"<symbol id="company-logo-{name}" viewBox="0 0 2 1"></symbol>"#);
            files.with_logo(LogoOwner::RailwayCompany, name, &symbol)
        });

        let expected: Vec<String> = expected
            .iter()
            .map(|problem| format!("railway_companies.csv {problem}"))
            .collect();
        assert_eq!(problems(files).await, expected);
    }

    #[tokio::test]
    async fn it_should_refuse_a_header_that_the_seeder_does_not_read() {
        let files = SeedFiles::made_up()
            .replacing(SeedFile::TrainCategories, "id,name", "name,id")
            .replacing(SeedFile::Couplers, ",compatible_socket", "")
            .replacing(SeedFile::Couplers, ",NEM_362", "")
            .replacing(SeedFile::Liveries, "code,it", "code,es");

        assert_eq!(
            problems(files).await,
            [
                "train_categories.csv:1 the columns must be id,name",
                "liveries.csv:1 the column `it` is missing",
                "liveries.csv:1 the column `es` is not known",
                "couplers.csv:1 the column `compatible_socket` is missing",
            ]
        );
    }

    /// The seeder reads it, but no other field can have a comma without quotes.
    #[tokio::test]
    async fn it_should_accept_a_company_name_with_commas_and_no_quotes() {
        let files = SeedFiles::made_up()
            .with(
                SeedFile::RailwayCompanies,
                &["trn:railway-company:beta,Beta,Beta, Gamma and Company,GB,MERGED,1923-01-01,"],
            )
            .with(
                SeedFile::TrainCategories,
                &["trn:formation-category:a,A, B"],
            );

        assert_eq!(
            problems(files).await,
            ["train_categories.csv:3 [trn:formation-category:a] 3 columns, but the header has 2"]
        );
    }

    /// The database keeps only the first of them.
    #[tokio::test]
    async fn it_should_find_records_that_are_the_same_under_another_id() {
        let files = SeedFiles::made_up()
            .with(
                SeedFile::RailwayCompanies,
                &["trn:railway-company:other,ALFA,,,ACTIVE,,"],
            )
            .with(
                SeedFile::Prototypes,
                &["trn:prototype:other,trn:railway-company:alfa,Alfa 2,,PASSENGER_CAR,,,,,0,0,"],
            )
            .with(
                SeedFile::Liveries,
                &["trn:livery:other,trn:railway-company:alfa,red,Rosso,Red,Rot,Rouge"],
            );

        assert_eq!(
            problems(files).await,
            [
                "railway_companies.csv:3 [trn:railway-company:other] same name as row 2",
                "prototypes.csv:4 [trn:prototype:other] same railway_company_id, series_code, variant_code, specification_type as row 3",
                "liveries.csv:3 [trn:livery:other] same railway_company_id, code as row 2",
            ]
        );
    }
}
