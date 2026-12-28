//! Checks the migrations and the seed files on an empty database, which is not the one of the user.
//!
//! - `check_seed` checks both;
//! - `check_seed --migrations` only runs the migrations;
//! - `check_seed FOLDER` checks the files of a folder in place of the ones of the application.

use rusty_shed_lib::core::infrastructure::seed_check::{check_migrations, check_seed};
use rusty_shed_lib::core::infrastructure::seed_files::SeedFiles;
use std::path::Path;
use std::process::ExitCode;

#[tokio::main]
async fn main() -> ExitCode {
    let argument = std::env::args().nth(1);
    let result = match argument.as_deref() {
        Some("--migrations") => migrations().await,
        folder => seed(folder.map(Path::new)).await,
    };
    match result {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(error) => {
            eprintln!("The check could not run: {error:#}");
            ExitCode::FAILURE
        }
    }
}

async fn migrations() -> anyhow::Result<bool> {
    check_migrations().await?;
    println!("All the migrations run on an empty database.");
    Ok(true)
}

async fn seed(folder: Option<&Path>) -> anyhow::Result<bool> {
    let files = folder.map_or_else(|| Ok(SeedFiles::embedded()), SeedFiles::read_from)?;
    let report = check_seed(&files).await?;
    for problem in &report.problems {
        eprintln!("{problem}");
    }
    if report.prototypes_without_translations > 0 {
        println!(
            "Warning: {} prototypes have no row of translations.",
            report.prototypes_without_translations
        );
    }
    println!(
        "{} records, {} problems.",
        report.records,
        report.problems.len()
    );
    Ok(report.problems.is_empty())
}
