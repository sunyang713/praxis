//! The store an interface opens (PD25): the graph and the CAS in one SQLite
//! file, reached through `core` alone (PD9). Every write is one of the six
//! events. A person's prove is the one write that meets both leaves: the
//! material's bytes go into the CAS and their hash into the graph.

pub use praxis_graph::{
    Claim, Compose, Entry, Event, Ref, Snapshot, accept, at, claim, compose, log, reject, revise,
    snapshot,
};
pub use rusqlite::Connection;
use std::collections::BTreeMap;
use std::fmt;
use std::path::Path;

#[derive(Debug)]
pub enum Error {
    Sql(rusqlite::Error),
    Graph(praxis_graph::Error),
    Cas(praxis_cas::Error),
}

impl From<rusqlite::Error> for Error {
    fn from(e: rusqlite::Error) -> Self {
        Self::Sql(e)
    }
}

impl From<praxis_graph::Error> for Error {
    fn from(e: praxis_graph::Error) -> Self {
        Self::Graph(e)
    }
}

impl From<praxis_cas::Error> for Error {
    fn from(e: praxis_cas::Error) -> Self {
        Self::Cas(e)
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sql(e) => write!(f, "{e}"),
            Self::Graph(e) => write!(f, "{e}"),
            Self::Cas(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Sql(e) => Some(e),
            Self::Graph(e) => Some(e),
            Self::Cas(e) => Some(e),
        }
    }
}

/// Opens the store at `path`, creating the file and its tables if absent.
pub fn open(path: &Path) -> Result<Connection, Error> {
    let conn = Connection::open(path)?;
    praxis_graph::init(&conn)?;
    praxis_cas::init(&conn)?;
    Ok(conn)
}

/// Proves `claim` with `material` outside any lease, the path of a person
/// who is present and driving: the bytes into the CAS, their hash as the
/// claim's material.
pub fn prove(conn: &mut Connection, claim: &str, material: &[u8]) -> Result<(), Error> {
    let hash = praxis_cas::put(conn, material)?;
    praxis_graph::prove(conn, claim, &hash.to_string()).map_err(Error::from)
}

/// Each proved claim's material, read from the CAS. A past snapshot's forms
/// read too: a blob is never deleted.
pub fn materials(
    conn: &Connection,
    snapshot: &Snapshot,
) -> Result<BTreeMap<String, Vec<u8>>, Error> {
    snapshot
        .material
        .iter()
        .map(|(claim, form)| Ok((claim.clone(), praxis_cas::get(conn, &form.parse()?)?)))
        .collect()
}
