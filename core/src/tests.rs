mod log;
mod query;
mod reconcile;
mod work;

use crate::{Claim, Error, Key, Machine, Place, Reconciliation, Refusal, Revision, Store, Verdict};
use ssh_key::private::Ed25519Keypair;
use ssh_key::{HashAlg, LineEnding, PrivateKey};
use std::collections::BTreeSet;
use std::path::Path;

const TMP: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/tmp/praxis-core");

const CURRENT: &str =
    "(minus * (image (minus (closure revision) (converse (closure revision))) *))";
const UNSIGNED: &str = "(image (converse (minus assignment (union accept reject))) \
                        (image (minus assignment (union accept reject)) *))";

struct Keyed {
    id: String,
    private: PrivateKey,
}

fn store(name: &str, pid: u32) -> Store {
    let dir = Path::new(TMP).join(format!("{name}-{pid}"));
    dir.exists().then(|| std::fs::remove_dir_all(&dir).unwrap());
    crate::open(Place::At(&dir)).unwrap()
}

fn key(seed: u8) -> Keyed {
    let private = PrivateKey::from(Ed25519Keypair::from_seed(&[seed; 32]));
    Keyed {
        id: crate::hex(private.public_key().fingerprint(HashAlg::Sha256).as_bytes()),
        private,
    }
}

fn writer() -> Keyed {
    key(1)
}

fn armored(key: &Keyed, lines: &[u8]) -> std::io::Result<Vec<u8>> {
    key.private
        .sign("praxis", HashAlg::Sha512, lines)
        .and_then(|signature| signature.to_pem(LineEnding::LF))
        .map(String::into_bytes)
        .map_err(std::io::Error::other)
}

fn by<T>(key: &Keyed, act: impl FnOnce(&Key<'_>) -> T) -> T {
    act(&Key {
        id: &key.id,
        signature: &|lines| armored(key, lines),
    })
}

fn machine(name: &str) -> Machine {
    Machine::Bytes(format!("#!/bin/sh\n# {name}\n").into_bytes())
}

fn id(machine: &Machine) -> String {
    match machine {
        Machine::Hash(hash) => hash.clone(),
        Machine::Bytes(bytes) => crate::hash(bytes),
    }
}

fn stated(statement: &str) -> Claim {
    Claim {
        statement: statement.as_bytes().to_vec(),
        ..Claim::default()
    }
}

fn gives(premises: &[&String], conclusion: Option<&String>) -> Claim {
    Claim {
        statement: Vec::new(),
        premises: set(premises),
        conclusion: conclusion.cloned(),
    }
}

fn claim(store: &mut Store, entry: &Claim) -> String {
    by(&writer(), |by| crate::claim(store, entry, by))
        .unwrap()
        .id
}

fn revise(store: &mut Store, entry: &Claim, supersedes: &[&String], key: &Keyed) -> String {
    let supersedes: Vec<String> = supersedes.iter().map(|id| (*id).clone()).collect();
    by(key, |by| {
        crate::revise(store, &Revision::Claim(entry.clone()), &supersedes, by)
    })
    .unwrap()
    .id
}

fn assign(store: &mut Store, claim: &str, machine: &Machine) -> String {
    by(&writer(), |by| crate::assign(store, claim, machine, by))
        .unwrap()
        .id
}

fn sign(
    store: &mut Store,
    claim: &str,
    machine: &Machine,
    verdict: Verdict,
    key: &Keyed,
) -> String {
    let signed = |store: &mut Store| by(key, |by| crate::sign(store, claim, machine, verdict, by));
    match signed(store) {
        Err(Error::Refused(Refusal::NoAssign { .. })) => {
            assign(store, claim, machine);
            signed(store)
        }
        wrote => wrote,
    }
    .unwrap()
    .id
}

fn now(store: &Store, machines: &[&Machine], keys: &[&Keyed]) -> Reconciliation {
    crate::reconcile(
        store,
        &crate::last(store).unwrap(),
        &crate::leases(store).unwrap(),
        &machines.iter().map(|machine| id(machine)).collect(),
        &keys.iter().map(|key| key.id.clone()).collect(),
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
