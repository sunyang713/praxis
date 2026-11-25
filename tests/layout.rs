#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

const CRATES: [(&str, &[&str]); 2] = [(".", &["core"]), ("core", &[])];

const SURFACE: [&str; 11] = [
    "open",
    "claim",
    "revise",
    "execute",
    "enqueue",
    "reconcile",
    "at",
    "query",
    "diff",
    "trace",
    "parts",
];

const INTERFACES: [(&str, &[&str]); 3] = [
    ("cli", &["src/cli.rs"]),
    ("mcp", &["src/mcp.rs"]),
    ("tui", &["src/tui.rs", "src/tui"]),
];

const RUN: [&str; 7] = [
    "run", "runs", "running", "runner", "runners", "runnable", "ran",
];

fn praxis() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .canonicalize()
        .unwrap()
}

fn manifests() -> BTreeMap<String, String> {
    let praxis = praxis();
    fs::read_dir(&praxis)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|dir| dir.join("Cargo.toml").is_file())
        .map(|dir| dir.file_name().unwrap().to_string_lossy().into_owned())
        .chain([".".to_owned()])
        .map(|name| {
            let text = fs::read_to_string(praxis.join(&name).join("Cargo.toml")).unwrap();
            (name, text)
        })
        .collect()
}

fn sources(path: &str) -> Vec<(PathBuf, String)> {
    let path = praxis().join(path);
    if path.is_dir() {
        fs::read_dir(&path)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|file| file.extension().is_some_and(|extension| extension == "rs"))
            .map(|file| {
                let text = fs::read_to_string(&file).unwrap();
                (file, text)
            })
            .collect()
    } else {
        vec![(path.clone(), fs::read_to_string(&path).unwrap())]
    }
}

fn ident(text: &str) -> String {
    text.trim_start()
        .chars()
        .take_while(|c| c.is_alphanumeric() || *c == '_')
        .collect()
}

fn roots(text: &str) -> BTreeSet<String> {
    text.split("crate::")
        .skip(1)
        .flat_map(|rest| {
            rest.strip_prefix('{').map_or_else(
                || vec![ident(rest)],
                |group| {
                    let (items, _, _) = group.chars().fold(
                        (vec![String::new()], 0_usize, false),
                        |(items, depth, closed), c| match (closed, c, depth) {
                            (true, _, _) | (false, '}', 0) => (items, depth, true),
                            (false, ',', 0) => (
                                items.into_iter().chain([String::new()]).collect(),
                                depth,
                                false,
                            ),
                            (false, _, _) => {
                                let depth = match c {
                                    '{' => depth + 1,
                                    '}' => depth - 1,
                                    _ => depth,
                                };
                                let (last, rest) = items.split_last().unwrap();
                                (
                                    rest.iter().cloned().chain([format!("{last}{c}")]).collect(),
                                    depth,
                                    false,
                                )
                            }
                        },
                    );
                    items.iter().map(|item| ident(item)).collect()
                },
            )
        })
        .filter(|root| !root.is_empty())
        .collect()
}

#[derive(Clone, Copy)]
enum Scan {
    Code,
    Text,
    Escaped,
    Quote,
    QuoteOne(char),
    Char,
}

fn identifiers(text: &str) -> Vec<String> {
    let word = |c: char| c.is_alphanumeric() || c == '_';
    let (_, last, found) = text.chars().fold(
        (Scan::Code, String::new(), Vec::new()),
        |(scan, current, found): (Scan, String, Vec<String>), c| {
            let flushed = || {
                found
                    .iter()
                    .cloned()
                    .chain((!current.is_empty()).then(|| current.clone()))
                    .collect::<Vec<_>>()
            };
            match scan {
                Scan::Code if word(c) => (Scan::Code, format!("{current}{c}"), found),
                Scan::Code => (
                    match c {
                        '"' => Scan::Text,
                        '\'' => Scan::Quote,
                        _ => Scan::Code,
                    },
                    String::new(),
                    flushed(),
                ),
                Scan::Text => (
                    match c {
                        '\\' => Scan::Escaped,
                        '"' => Scan::Code,
                        _ => Scan::Text,
                    },
                    current,
                    found,
                ),
                Scan::Escaped => (Scan::Text, current, found),
                Scan::Quote if c == '\\' => (Scan::Char, current, found),
                Scan::Quote => (Scan::QuoteOne(c), current, found),
                Scan::QuoteOne(_) if c == '\'' => (Scan::Code, current, found),
                Scan::QuoteOne(first) => (Scan::Code, format!("{first}{c}"), found),
                Scan::Char if c == '\'' => (Scan::Code, current, found),
                Scan::Char => (Scan::Char, current, found),
            }
        },
    );
    found
        .into_iter()
        .chain((!last.is_empty()).then_some(last))
        .collect()
}

fn words(identifier: &str) -> Vec<String> {
    identifier
        .split('_')
        .flat_map(|part| {
            part.chars()
                .fold(Vec::<String>::new(), |words, c| match words.split_last() {
                    Some((last, rest)) if !c.is_uppercase() => {
                        rest.iter().cloned().chain([format!("{last}{c}")]).collect()
                    }
                    _ => words.into_iter().chain([c.to_string()]).collect(),
                })
        })
        .map(|word| word.to_lowercase())
        .filter(|word| !word.is_empty())
        .collect()
}

#[test]
fn praxis_is_two_crates_and_the_binary_imports_core_only() {
    let manifests = manifests();
    let allowed: BTreeMap<&str, BTreeSet<&str>> = CRATES
        .iter()
        .map(|(name, deps)| (*name, deps.iter().copied().collect()))
        .collect();
    assert_eq!(
        manifests.keys().map(String::as_str).collect::<Vec<_>>(),
        allowed.keys().copied().collect::<Vec<_>>(),
        "every crate under praxis/ has a row in CRATES"
    );
    manifests.iter().for_each(|(name, text)| {
        let imports: BTreeSet<&str> = text
            .lines()
            .filter_map(|line| line.trim_start().strip_prefix("praxis-"))
            .filter_map(|rest| rest.split([' ', '=']).next())
            .collect();
        assert_eq!(Some(&imports), allowed.get(name.as_str()), "{name}");
    });
}

#[test]
fn no_manifest_path_leaves_praxis() {
    let praxis = praxis();
    let escapes: Vec<String> = manifests()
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

#[test]
fn core_shows_the_ruled_functions_and_no_other() {
    let lib = fs::read_to_string(praxis().join("core/src/lib.rs")).unwrap();
    let shown: BTreeSet<String> = lib
        .split("pub use ")
        .skip(1)
        .filter_map(|rest| rest.split_once(';').map(|(path, _)| path))
        .flat_map(|path| {
            path.split_once('{').map_or_else(
                || {
                    path.rsplit("::")
                        .next()
                        .map(str::to_owned)
                        .into_iter()
                        .collect()
                },
                |(_, items)| {
                    items
                        .trim_end_matches('}')
                        .split(',')
                        .map(|item| item.trim().to_owned())
                        .collect::<Vec<_>>()
                },
            )
        })
        .filter(|item| item.chars().next().is_some_and(char::is_lowercase))
        .collect();
    assert_eq!(
        shown,
        SURFACE.iter().map(|name| (*name).to_owned()).collect(),
        "core/src/lib.rs exports exactly these functions; a change to the list is a ruling"
    );
    assert!(
        !lib.contains("pub fn "),
        "core/src/lib.rs defines no function"
    );
}

#[test]
fn no_name_in_core_carries_run() {
    let found: Vec<String> = sources("core/src")
        .iter()
        .chain(&sources("core/src/tests"))
        .flat_map(|(file, text)| {
            identifiers(text)
                .into_iter()
                .filter(|identifier| {
                    words(identifier)
                        .iter()
                        .any(|word| RUN.contains(&word.as_str()))
                })
                .map(|identifier| format!("{}: {identifier}", file.display()))
                .collect::<Vec<_>>()
        })
        .collect();
    assert!(found.is_empty(), "PD71: {found:#?}");
}

#[test]
fn the_cas_names_nothing_of_core_but_its_error_and_the_graph_never_the_cas() {
    let error = BTreeSet::from(["Error".to_owned(), "Result".to_owned()]);
    sources("core/src/cas.rs").iter().for_each(|(file, text)| {
        let named = roots(text);
        assert!(named.is_subset(&error), "{}: {named:?}", file.display());
    });
    sources("core/src/graph.rs")
        .iter()
        .for_each(|(file, text)| {
            assert!(!roots(text).contains("cas"), "{}", file.display());
        });
}

#[test]
fn no_interface_names_another_and_reconciliation_names_none() {
    let names: BTreeSet<String> = INTERFACES
        .iter()
        .map(|(name, _)| (*name).to_owned())
        .collect();
    INTERFACES
        .iter()
        .chain([&("work", &["src/work.rs"][..])])
        .for_each(|(name, paths)| {
            paths
                .iter()
                .flat_map(|path| sources(path))
                .for_each(|(file, text)| {
                    let others: BTreeSet<String> = roots(&text)
                        .intersection(&names)
                        .filter(|other| *other != name)
                        .cloned()
                        .collect();
                    assert!(
                        others.is_empty() && !text.contains("super::super::"),
                        "{}: {others:?}",
                        file.display()
                    );
                });
        });
}

#[test]
fn the_reach_of_a_path_is_read_through_its_braces() {
    assert_eq!(
        roots("use crate::{graph::{self, Work}, Error};\nlet x = crate::cas::put(conn);"),
        BTreeSet::from(["Error".to_owned(), "cas".to_owned(), "graph".to_owned()])
    );
}

#[test]
fn identifiers_skip_strings_and_chars_and_words_split_case_and_underscores() {
    assert_eq!(
        identifiers("let run_it = \"run \\\" it\"; c == '\"' && 'a' < 'b'; fn f<'life>() {}"),
        ["let", "run_it", "c", "fn", "f", "life"]
    );
    assert_eq!(words("TheRunner_ran"), ["the", "runner", "ran"]);
}
