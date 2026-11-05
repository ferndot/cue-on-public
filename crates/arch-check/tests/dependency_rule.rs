use arch_check::{Graph, load, violations};
use std::path::PathBuf;

fn graph(edges: &[(&str, &str)]) -> Graph {
    let mut g = Graph::new();
    for (a, b) in edges {
        g.entry(a.to_string()).or_default().insert(b.to_string());
        g.entry(b.to_string()).or_default();
    }
    g
}

fn manifest() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../Cargo.toml")
}

#[test]
fn real_workspace_obeys_dependency_rule() {
    let v = violations(&load(&manifest()));
    assert!(v.is_empty(), "violations: {v:#?}");
}

#[test]
fn domain_has_zero_dependencies() {
    let g = load(&manifest());
    assert!(
        g["cue-on-domain"].is_empty(),
        "domain deps: {:?}",
        g["cue-on-domain"]
    );
}

#[test]
fn detects_domain_to_adapter_edge() {
    assert!(!violations(&graph(&[("cue-on-domain", "cue-on-store-sqlite")])).is_empty());
}

#[test]
fn detects_domain_to_io_crate_transitively() {
    let g = graph(&[("cue-on-domain", "helper"), ("helper", "rusqlite")]);
    assert!(!violations(&g).is_empty());
}

#[test]
fn detects_app_to_adapter_and_adapter_to_adapter() {
    assert!(!violations(&graph(&[("cue-on-app", "cue-on-rekordbox-xml")])).is_empty());
    assert!(!violations(&graph(&[("cue-on-store-sqlite", "cue-on-rekordbox-xml")])).is_empty());
}

#[test]
fn allows_correct_direction() {
    let g = graph(&[
        ("cue-on-app", "cue-on-domain"),
        ("cue-on-store-sqlite", "cue-on-app"),
        ("cue-on-cli", "cue-on-store-sqlite"),
    ]);
    assert!(violations(&g).is_empty());
}
