//! Dependency-rule checker over `cargo metadata`. Workspace-internal edges only,
//! plus a deny-list of I/O crates the pure layers must never pull in (transitively).
use std::collections::{BTreeMap, BTreeSet};

pub const DOMAIN: &str = "cue-on-domain";
pub const APP: &str = "cue-on-app";
/// Third-party crates banned anywhere below domain/app (I/O, DB, UI, XML, async runtimes).
pub const IO_BANNED: &[&str] = &[
    "rusqlite",
    "quick-xml",
    "tokio",
    "tauri",
    "egui",
    "eframe",
    "std-fs-extra",
    "reqwest",
    "lofty",
    "notify",
    "trash",
    "beat-this",
    "rten",
    "symphonia",
];

pub type Graph = BTreeMap<String, BTreeSet<String>>;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Layer {
    Domain,
    App,
    Adapter,
    Driving,
    Tool,
    External,
}

pub fn layer(name: &str) -> Layer {
    match name {
        DOMAIN => Layer::Domain,
        APP => Layer::App,
        "arch-check" => Layer::Tool,
        "cue-on-ui" => Layer::Driving,
        n if n.starts_with("cue-on-cli") || n.starts_with("cue-on-desktop") => Layer::Driving,
        n if n.starts_with("cue-on-") => Layer::Adapter,
        _ => Layer::External,
    }
}

fn reachable(g: &Graph, from: &str) -> BTreeSet<String> {
    let mut seen = BTreeSet::new();
    let mut stack = vec![from.to_string()];
    while let Some(n) = stack.pop() {
        for d in g.get(&n).into_iter().flatten() {
            if seen.insert(d.clone()) {
                stack.push(d.clone());
            }
        }
    }
    seen
}

/// Returns human-readable violations; empty means the rules hold.
pub fn violations(g: &Graph) -> Vec<String> {
    let mut v = Vec::new();
    for (from, deps) in g {
        let lf = layer(from);
        for to in deps {
            let lt = layer(to);
            let bad = match (lf, lt) {
                (Layer::Domain, Layer::App | Layer::Adapter | Layer::Driving) => true,
                (Layer::App, Layer::Adapter | Layer::Driving) => true,
                (Layer::Adapter, Layer::Adapter | Layer::Driving) => true,
                (Layer::Driving, Layer::Driving) if from != to => true,
                _ => false,
            };
            if bad {
                v.push(format!("{from} -> {to}: {lf:?} must not depend on {lt:?}"));
            }
        }
    }
    for pure in [DOMAIN, APP] {
        for dep in reachable(g, pure) {
            if IO_BANNED.contains(&dep.as_str()) {
                v.push(format!(
                    "{pure} transitively depends on banned I/O crate {dep}"
                ));
            }
        }
    }
    // Driving adapters other than the composition root (cli) must not touch driven adapters.
    for (from, deps) in g {
        if from == "cue-on-ui" {
            for to in deps {
                if layer(to) == Layer::Adapter {
                    v.push(format!(
                        "{from} -> {to}: UI must not depend on driven adapters"
                    ));
                }
            }
        }
    }
    v
}

/// Builds the graph from `cargo metadata` (normal + build deps only; dev-deps excluded).
pub fn load(manifest: &std::path::Path) -> Graph {
    let md = cargo_metadata::MetadataCommand::new()
        .manifest_path(manifest)
        .exec()
        .expect("cargo metadata");
    let resolve = md.resolve.expect("resolve");
    let names: BTreeMap<_, _> = md
        .packages
        .iter()
        .map(|p| (p.id.clone(), p.name.to_string()))
        .collect();
    let mut g = Graph::new();
    for node in resolve.nodes {
        let entry = g.entry(names[&node.id].clone()).or_default();
        for d in node.deps {
            let normal = d
                .dep_kinds
                .iter()
                .any(|k| k.kind != cargo_metadata::DependencyKind::Development);
            if normal {
                entry.insert(names[&d.pkg].clone());
            }
        }
    }
    g
}
