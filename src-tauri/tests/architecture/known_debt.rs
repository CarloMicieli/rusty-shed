use crate::support::{DependencyDebt, observed_outward_dependencies, production_sources};
use std::collections::BTreeSet;

const KNOWN_OUTWARD_DEPENDENCIES: &[(&str, &str)] = &[];

#[test]
fn it_should_not_let_inner_layer_dependency_debt_grow() {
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
