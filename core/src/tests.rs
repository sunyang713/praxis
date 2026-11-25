#![allow(clippy::unwrap_used, clippy::expect_used)]

mod cas;
mod context;
mod execution;
mod fleet;
mod invariants;
mod query;
mod spec;
mod store;

use crate::cas::Hash;
use crate::{Graph, Interface, Parts, Place, Point, Store};
use std::collections::BTreeSet;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

const TMP: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/tmp/praxis-core");

fn store(name: &str, pid: u32) -> Store {
    let dir = Path::new(TMP).join(format!("{name}-{pid}"));
    dir.exists().then(|| std::fs::remove_dir_all(&dir).unwrap());
    crate::open(Place::At(&dir)).unwrap()
}

fn machine(store: &Store, name: &str, script: &str) -> String {
    let folder = store.dir.join("machines");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join(name), script).unwrap();
    std::fs::set_permissions(folder.join(name), std::fs::Permissions::from_mode(0o755)).unwrap();
    Hash::of(script.as_bytes()).to_string()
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

fn now(store: &Store) -> Graph {
    crate::at(store, Point::Live, &|_| true).unwrap()
}

fn person(name: &str) -> Interface {
    Interface {
        name: name.to_owned(),
        abbrev: "3f9a2c".to_owned(),
        client: None,
    }
}
