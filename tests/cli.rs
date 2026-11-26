#![allow(clippy::unwrap_used, clippy::expect_used)]

use praxis_core::{Machine, Parts, Place, Revision, Store};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;

const KEY: &str =
    "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIHRlc3Qta2V5LWZvci1wcmF4aXMtdGVzdHMtMDAwMA== tester\n";

fn root(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("praxis-cli-{name}"));
    root.exists()
        .then(|| std::fs::remove_dir_all(&root).unwrap());
    std::fs::create_dir_all(root.join("home/.ssh")).unwrap();
    std::fs::write(root.join("home/.ssh/id_ed25519.pub"), KEY).unwrap();
    root
}

fn praxis(root: &Path, start: &Path, args: &[&str]) -> (String, String, Option<i32>) {
    let ran = Command::new(env!("CARGO_BIN_EXE_praxis"))
        .args(args)
        .current_dir(start)
        .env("HOME", root.join("home"))
        .output()
        .unwrap();
    (
        String::from_utf8(ran.stdout).unwrap(),
        String::from_utf8(ran.stderr).unwrap(),
        ran.status.code(),
    )
}

fn stated(text: &str) -> Parts {
    Parts {
        statement: text.as_bytes().to_vec(),
        ..Parts::default()
    }
}

fn gives(premises: &[&String], conclusion: Option<&String>) -> Parts {
    Parts {
        statement: Vec::new(),
        premises: premises.iter().map(|id| (*id).clone()).collect(),
        conclusion: conclusion.cloned(),
    }
}

fn last(store: &Store) -> Vec<String> {
    praxis::followed(store, None, None)
        .unwrap()
        .event
        .into_iter()
        .collect()
}

#[test]
fn declare_assign_and_reconcile_find_the_store_from_where_they_start() {
    let root = root("reconcile");
    let project = root.join("project");
    let deep = project.join("a/b");
    std::fs::create_dir_all(&deep).unwrap();
    let mut store = praxis_core::open(Place::At(&project)).unwrap();
    let parents = last(&store);
    let claim = praxis_core::claim(&mut store, &parents, &stated("Peak load is 60,000"))
        .unwrap()
        .id;
    let script = "#!/bin/sh\ncat >/dev/null\nexit 0\n";
    std::fs::write(deep.join("accepts"), script).unwrap();
    let machine = praxis_core::hash(script.as_bytes());
    let (declared, _, code) = praxis(&root, &deep, &["declare", "--me", "accepts"]);
    assert_eq!(code, Some(0), "{declared}");
    let graph = praxis::followed(&store, None, None).unwrap();
    assert_eq!(
        (
            graph.environment.as_deref(),
            graph.machines.len(),
            graph.machines.contains(&machine)
        ),
        (Some(declared.trim()), 2, true),
        "the environment holds the machine and the person"
    );
    let (unpaired, _, _) = praxis(&root, &deep, &["reconcile"]);
    assert_eq!(unpaired.lines().next(), Some("nothing pending"));
    let (assigned, _, code) = praxis(&root, &deep, &["assign", "px-1", "accepts"]);
    assert_eq!(code, Some(0), "{assigned}");
    let (reconciled, err, code) = praxis(&root, &deep, &["reconcile"]);
    assert_eq!(
        (reconciled.lines().next(), err.as_str(), code),
        (
            Some(format!("px-1 {}: accepted", &machine[..8]).as_str()),
            "",
            Some(0)
        )
    );
    let graph = praxis::followed(&store, None, None).unwrap();
    assert_eq!(
        reconciled.lines().nth(1).map(str::to_owned),
        graph.event.map(|event| format!("at {event}"))
    );
    assert!(graph.accepted.contains(&claim), "{:?}", graph.accepted);
    let (again, _, code) = praxis(&root, &deep, &["reconcile"]);
    assert_eq!(
        (again.lines().next(), code),
        (Some("nothing pending"), Some(0))
    );
}

#[test]
fn diff_prints_each_violation_between_two_events_with_its_reason_and_its_cause() {
    let root = root("diff");
    let mut store = praxis_core::open(Place::At(&root)).unwrap();
    let person = praxis_core::hash(b"person");
    let claim = |store: &mut Store, parts: &Parts| {
        let parents = last(store);
        praxis_core::claim(store, &parents, parts).unwrap().id
    };
    let accept = |store: &mut Store, id: &String| {
        let parents = last(store);
        praxis_core::execute(store, &parents, id, &person, 0, b"").unwrap();
    };
    let [hundred, rate, capacity, peak, serves] = [
        "The fleet has 100 nodes",
        "Each node serves 1,000",
        "Capacity is 100,000",
        "Peak load is 60,000",
        "The fleet serves peak load",
    ]
    .map(|statement| claim(&mut store, &stated(statement)));
    let product = claim(&mut store, &gives(&[&hundred, &rate], Some(&capacity)));
    let margin = claim(&mut store, &gives(&[&capacity, &peak], Some(&serves)));
    let parents = last(&store);
    praxis_core::declare(&mut store, &parents, &[Machine::Hash(person.clone())]).unwrap();
    [&hundred, &rate, &peak, &product, &margin]
        .into_iter()
        .for_each(|id| accept(&mut store, id));
    let before = last(&store).concat();
    let parents = last(&store);
    let ten = praxis_core::revise(
        &mut store,
        &parents,
        &Revision::Claim(stated("The fleet has 10 nodes")),
        &hundred,
    )
    .unwrap()
    .id;
    accept(&mut store, &ten);
    let after = last(&store).concat();
    let (printed, _, code) = praxis(&root, &root, &["diff", &before, &after]);
    assert_eq!(
        (printed.lines().collect::<BTreeSet<_>>(), code),
        (
            [
                "violation: Capacity is 100,000",
                "violation: The fleet serves peak load",
                "  no longer follows",
                "  cause: The fleet has 10 nodes",
            ]
            .into_iter()
            .collect(),
            Some(1)
        )
    );
    assert_eq!(printed.lines().count(), 6);
    let (none, _, code) = praxis(&root, &root, &["diff", &after, &after]);
    assert_eq!((none.as_str(), code), ("no violations\n", Some(0)));
}

#[test]
fn a_person_is_the_sha256_of_the_ssh_key_that_ssh_keygen_fingerprints() {
    let root = root("person");
    std::fs::remove_file(root.join("home/.ssh/id_ed25519.pub")).unwrap();
    let key = root.join("home/.ssh/id_ed25519");
    let made = Command::new("ssh-keygen")
        .args(["-q", "-t", "ed25519", "-N", "", "-C", "test", "-f"])
        .arg(&key)
        .status()
        .unwrap();
    assert_eq!(made.code(), Some(0));
    let printed = Command::new("ssh-keygen")
        .args(["-l", "-E", "sha256", "-f"])
        .arg(key.with_extension("pub"))
        .output()
        .unwrap();
    let fingerprint = String::from_utf8(printed.stdout).unwrap();
    let encoded = fingerprint
        .split_whitespace()
        .nth(1)
        .and_then(|field| field.strip_prefix("SHA256:"))
        .unwrap();
    let decoded = Command::new("sh")
        .args([
            "-c",
            "printf '%s=' \"$1\" | base64 -d | od -An -tx1 | tr -d ' \\n'",
            "sh",
            encoded,
        ])
        .output()
        .unwrap();
    let (declared, err, code) = praxis(
        &root,
        &root,
        &["declare", "--store", root.to_str().unwrap(), "--me"],
    );
    assert_eq!(code, Some(0), "{err}");
    let store = praxis_core::open(Place::At(&root)).unwrap();
    let graph = praxis::followed(&store, None, None).unwrap();
    assert_eq!(graph.environment.as_deref(), Some(declared.trim()));
    assert_eq!(
        graph.machines.into_iter().collect::<Vec<_>>(),
        [String::from_utf8(decoded.stdout).unwrap()]
    );
}

#[test]
fn a_store_of_an_earlier_schema_is_refused_and_left_unwritten() {
    let root = root("earlier");
    std::fs::create_dir_all(root.join(".praxis")).unwrap();
    let db = root.join(".praxis/praxis.db");
    let made = Command::new("sqlite3")
        .arg(&db)
        .arg("CREATE TABLE log (seq INTEGER PRIMARY KEY);")
        .status()
        .unwrap();
    assert_eq!(made.code(), Some(0));
    let before = std::fs::read(&db).unwrap();
    let (out, err, code) = praxis(&root, &root, &["reconcile"]);
    assert_eq!((out.as_str(), code), ("", Some(1)), "{err}");
    assert!(err.contains("earlier schema"), "{err}");
    assert_eq!(std::fs::read(&db).unwrap(), before);
}
