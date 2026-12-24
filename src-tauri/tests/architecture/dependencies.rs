use crate::support::{imports_between_features, production_sources};
use archunit::{assert_passes, project_files};

// ADR 0004 and ADR 0011 require the domain to remain independent of the Tauri
// runtime and its IPC framework.
#[test]
fn domain_does_not_depend_on_tauri() {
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
fn depot_shares_only_identifiers_with_the_collection() {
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
