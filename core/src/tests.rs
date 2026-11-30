mod log;
mod machine;
mod query;
mod reconcile;

use crate::{At, By, Clock, Executed, Machine, Parts, Place, Reconciliation, Revision, Store};
use std::collections::BTreeSet;
use std::path::Path;
use std::time::Duration;

const TMP: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/tmp/praxis-core");
const LIMIT: Duration = Duration::from_secs(10);

const CURRENT: &str =
    "(minus * (image (minus (closure revision) (converse (closure revision))) *))";
const UNEXECUTED: &str = "(image (converse (minus assignment (union accept reject))) \
                          (image (minus assignment (union accept reject)) *))";

fn store(name: &str, pid: u32) -> Store {
    let dir = Path::new(TMP).join(format!("{name}-{pid}"));
    dir.exists().then(|| std::fs::remove_dir_all(&dir).unwrap());
    crate::open(Place::At(&dir)).unwrap()
}

fn script(body: &str) -> Machine {
    Machine::Bytes(format!("#!/bin/sh\n{body}\n").into_bytes())
}

fn worded(name: &str) -> Machine {
    script(&format!("# {name}\ntail -n 1 | grep -q yes"))
}

fn free() -> Machine {
    script("exec cat >/dev/null")
}

fn id(machine: &Machine) -> String {
    match machine {
        Machine::Hash(hash) => hash.clone(),
        Machine::Bytes(bytes) => crate::hash(bytes),
    }
}

fn by(machine: &Machine) -> By<'_> {
    By {
        machine,
        answer: &|_| Ok(b"yes".to_vec()),
        limit: LIMIT,
    }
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

fn claim(store: &mut Store, parts: &Parts) -> String {
    crate::claim(store, parts, &by(&free())).unwrap().id
}

fn revise(store: &mut Store, parts: &Parts, supersedes: &[&String], machine: &Machine) -> String {
    let supersedes: Vec<String> = supersedes.iter().map(|id| (*id).clone()).collect();
    crate::revise(
        store,
        &Revision::Claim(parts.clone()),
        &supersedes,
        &by(machine),
    )
    .unwrap()
    .id
}

fn assign(store: &mut Store, claim: &str, machine: &Machine) -> String {
    crate::assign(store, claim, machine, &by(&free()))
        .unwrap()
        .id
}

fn execute(store: &mut Store, claim: &str, machine: &Machine, answer: &[u8]) -> Executed {
    crate::execute(store, claim, machine, answer, LIMIT, Some(&by(&free()))).unwrap()
}

fn now(store: &Store, machines: &[&Machine], clock: Clock) -> Reconciliation {
    crate::reconcile(
        store,
        &At::Now(clock),
        &machines.iter().map(|machine| id(machine)).collect(),
    )
    .unwrap()
}

fn ask(reconciliation: &Reconciliation, query: &str) -> BTreeSet<String> {
    crate::query(reconciliation, &query.parse().unwrap())
        .unwrap()
        .into_iter()
        .collect()
}

fn set(ids: &[&String]) -> BTreeSet<String> {
    ids.iter().map(|id| (*id).clone()).collect()
}
