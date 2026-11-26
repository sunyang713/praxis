#![allow(clippy::unwrap_used, clippy::expect_used)]

mod environments;
mod log;
mod query;
mod reconcile;
mod store;

use crate::{Graph, Machine, Parts, Place, Revision, Store};
use std::collections::BTreeSet;
use std::path::Path;

const TMP: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/tmp/praxis-core");

fn store(name: &str, pid: u32) -> Store {
    let dir = Path::new(TMP).join(format!("{name}-{pid}"));
    dir.exists().then(|| std::fs::remove_dir_all(&dir).unwrap());
    crate::open(Place::At(&dir)).unwrap()
}

fn head(store: &Store) -> Vec<String> {
    crate::at(store, None, None)
        .unwrap()
        .ahead
        .last()
        .cloned()
        .into_iter()
        .collect()
}

fn now(store: &Store, environment: &str) -> Graph {
    let head = head(store);
    crate::at(store, head.first().map(String::as_str), Some(environment)).unwrap()
}

fn claim(store: &mut Store, parts: &Parts) -> String {
    let parents = head(store);
    crate::claim(store, &parents, parts).unwrap().id
}

fn revise(store: &mut Store, parts: &Parts, of: &str) -> String {
    let parents = head(store);
    crate::revise(store, &parents, &Revision::Claim(parts.clone()), of)
        .unwrap()
        .id
}

fn execute(store: &mut Store, claim: &str, by: &str, code: i32) -> String {
    let parents = head(store);
    crate::execute(store, &parents, claim, by, code, b"")
        .unwrap()
        .id
}

fn assign(store: &mut Store, claim: &str, machine: &Machine) -> String {
    let parents = head(store);
    crate::assign(store, &parents, claim, machine).unwrap().id
}

fn declare(store: &mut Store, machines: &[Machine]) -> String {
    let parents = head(store);
    crate::declare(store, &parents, machines).unwrap().id
}

fn person(name: &str) -> String {
    crate::hash(name.as_bytes())
}

fn by(hash: &str) -> Machine {
    Machine::Hash(hash.to_owned())
}

fn stated(statement: &str) -> Parts {
    Parts {
        statement: statement.as_bytes().to_vec(),
        ..Parts::default()
    }
}

fn gives(premises: &[&String], conclusion: Option<&String>) -> Parts {
    Parts {
        statement: Vec::new(),
        premises: set(premises),
        conclusion: conclusion.cloned(),
    }
}

fn set(claims: &[&String]) -> BTreeSet<String> {
    claims.iter().map(|id| (*id).clone()).collect()
}
