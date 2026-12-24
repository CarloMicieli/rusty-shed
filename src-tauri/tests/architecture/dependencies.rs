use crate::support::{imports_between_features, production_sources};
use archunit::{assert_passes, project_files};

// ADR 0004 and ADR 0011 require the domain to remain independent of the Tauri
// runtime and its IPC framework.
#[test]
fn it_should_keep_the_domain_independent_of_tauri() {
    let rule = project_files()
        .in_path("src/**/domain/**")
        .should_not()
        .depend_on_external_modules()
        .matching("tauri");

    assert_passes!(rule);
}

// The depot reads the tables of the collection, and shares only its
// identifiers. Its entities, views and repositories stay out of reach.
#[test]
fn it_should_share_only_identifiers_between_depot_and_collection() {
    let imports = imports_between_features(&production_sources(), "depot", "collecting");

    assert!(
        !imports.is_empty(),
        "no import was found; update the source traversal before disabling this test"
    );
    let forbidden: Vec<_> = imports
        .iter()
        .filter(|name| !name.ends_with("Id"))
        .collect();
    assert!(
        forbidden.is_empty(),
        "the depot may use only identifiers of the collection: {forbidden:?}"
    );
}

// ADR 0013: prototypes and liveries are master data that the rolling stocks of the
// catalogue refer to. The dependency has one direction: they only know the identifier
// of the company they belong to.
#[test]
fn it_should_share_only_the_railway_company_id_with_the_catalogue() {
    let imports = imports_between_features(&production_sources(), "prototypes", "catalog");

    assert!(
        !imports.is_empty(),
        "no import was found; update the source traversal before disabling this test"
    );
    let forbidden: Vec<_> = imports
        .iter()
        .filter(|name| *name != "railway_company::RailwayCompanyId")
        .collect();
    assert!(
        forbidden.is_empty(),
        "ADR 0013: prototypes may use only `RailwayCompanyId` of the catalogue: {forbidden:?}"
    );
}
