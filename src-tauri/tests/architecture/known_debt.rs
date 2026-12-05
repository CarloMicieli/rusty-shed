use crate::support::{DependencyDebt, observed_outward_dependencies, production_sources};
use std::collections::BTreeSet;

const KNOWN_OUTWARD_DEPENDENCIES: &[(&str, &str)] = &[
    // ADR 0004 / ADR 0011 application isolation debt. Infrastructure and Tauri
    // access is frozen to these observed edges while the modules migrate.
    (
        "src/cloud_backup/application/connect_google.rs",
        "crate::cloud_backup::infrastructure",
    ),
    (
        "src/cloud_backup/application/connect_google.rs",
        "external::tauri",
    ),
    (
        "src/cloud_backup/application/disconnect_google.rs",
        "crate::cloud_backup::infrastructure",
    ),
    (
        "src/cloud_backup/application/get_connection_status.rs",
        "crate::cloud_backup::infrastructure",
    ),
    (
        "src/cloud_backup/application/list_backups.rs",
        "crate::cloud_backup::infrastructure",
    ),
    (
        "src/cloud_backup/application/restore_backup.rs",
        "crate::cloud_backup::infrastructure",
    ),
    (
        "src/cloud_backup/application/restore_backup.rs",
        "external::tauri",
    ),
    (
        "src/cloud_backup/application/sync_backup.rs",
        "crate::cloud_backup::infrastructure",
    ),
    (
        "src/cloud_backup/application/sync_backup.rs",
        "crate::data_management::interface",
    ),
    (
        "src/cloud_backup/application/sync_backup.rs",
        "external::sqlx",
    ),
    (
        "src/cloud_backup/application/sync_backup.rs",
        "external::tauri",
    ),
];

#[test]
fn inner_layer_dependency_debt_cannot_grow() {
    let expected: BTreeSet<_> = KNOWN_OUTWARD_DEPENDENCIES
        .iter()
        .map(|(source, dependency)| DependencyDebt {
            source: (*source).to_string(),
            dependency: (*dependency).to_string(),
        })
        .collect();
    let observed = observed_outward_dependencies(&production_sources());
    let new_dependencies: Vec<_> = observed.difference(&expected).collect();
    let stale_dependencies: Vec<_> = expected.difference(&observed).collect();

    assert!(
        new_dependencies.is_empty() && stale_dependencies.is_empty(),
        concat!(
            "Inner-layer dependency ratchet changed (ADR 0004, ADR 0011).\n",
            "New forbidden dependencies:\n{new_dependencies:#?}\n",
            "Resolved dependencies; remove these stale ratchet entries:\n{stale_dependencies:#?}"
        ),
        new_dependencies = new_dependencies,
        stale_dependencies = stale_dependencies,
    );
}
