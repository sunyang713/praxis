//! The layout of `praxis/` as data. Which Praxis crate each crate may import
//! (PD9), and that no manifest names a path outside `praxis/` (PD8), so the
//! directory splits out of djs as its own workspace.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

// Leaves import nothing; `core` is the one composition; each interface
// translates `core` and reaches past it to nothing. The view (PD57) is a
// filter over a trace's bytes, as a machine is a command, and imports no
// Praxis crate.
const IMPORTS: [(&str, &[&str]); 7] = [
    ("cas", &[]),
    ("graph", &[]),
    ("core", &["cas", "graph"]),
    ("cli", &["core"]),
    ("mcp", &["core"]),
    ("tui", &["core"]),
    ("view", &[]),
];

// Every crate directory under `praxis/`, with its manifest's text.
fn manifests() -> (PathBuf, BTreeMap<String, String>) {
    let praxis = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .canonicalize()
        .unwrap();
    let crates = fs::read_dir(&praxis)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|dir| dir.join("Cargo.toml").is_file())
        .map(|dir| {
            (
                dir.file_name().unwrap().to_string_lossy().into_owned(),
                fs::read_to_string(dir.join("Cargo.toml")).unwrap(),
            )
        })
        .collect();
    (praxis, crates)
}

#[test]
fn each_crate_imports_only_what_the_layout_allows() {
    let (_, crates) = manifests();
    let imports: BTreeMap<&str, BTreeSet<&str>> = crates
        .iter()
        .map(|(name, text)| {
            (
                name.as_str(),
                text.lines()
                    .filter_map(|line| line.trim_start().strip_prefix("praxis-"))
                    .filter_map(|rest| rest.split([' ', '=']).next())
                    .collect(),
            )
        })
        .collect();
    let allowed: BTreeMap<&str, BTreeSet<&str>> = IMPORTS
        .iter()
        .map(|(name, deps)| (*name, deps.iter().copied().collect()))
        .collect();
    assert_eq!(
        imports.keys().collect::<Vec<_>>(),
        allowed.keys().collect::<Vec<_>>(),
        "every crate under praxis/ has a row in IMPORTS"
    );
    let reaching: BTreeMap<&str, BTreeSet<&str>> = imports
        .iter()
        .map(|(name, deps)| {
            (
                *name,
                deps.iter()
                    .filter(|dep| !allowed.get(name).is_some_and(|ok| ok.contains(*dep)))
                    .copied()
                    .collect::<BTreeSet<_>>(),
            )
        })
        .filter(|(_, outside)| !outside.is_empty())
        .collect();
    assert!(
        reaching.is_empty(),
        "imports outside the layout: {reaching:?}"
    );
}

#[test]
fn no_manifest_path_leaves_praxis() {
    let (praxis, crates) = manifests();
    let escapes: Vec<String> = crates
        .iter()
        .flat_map(|(name, text)| {
            text.split("path = \"")
                .skip(1)
                .filter_map(|rest| rest.split_once('"').map(|(path, _)| path))
                .filter(|path| {
                    !praxis
                        .join(name)
                        .join(path)
                        .canonicalize()
                        .is_ok_and(|resolved| resolved.starts_with(&praxis))
                })
                .map(|path| format!("{name}: {path}"))
                .collect::<Vec<_>>()
        })
        .collect();
    assert!(escapes.is_empty(), "{escapes:#?}");
}
