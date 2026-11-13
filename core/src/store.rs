//! The store an interface opens (PD25): the graph and the CAS in one SQLite
//! file, reached through `core` alone (PD9). Every write is one of the six
//! events. A person's prove is the one write that meets both leaves: its
//! work's bytes go into the CAS and their hashes into the graph.

use crate::context::{self, Context, Dependency, Name, NotAName};
pub use praxis_cas::Hash;
pub use praxis_graph::{
    Claim, Compose, End, Entry, Event, Execution, Ref, Snapshot, Work, accept, at, claim, compose,
    enqueue, log, now, reject, revise, snapshot, work,
};
pub use rusqlite::Connection;
use std::collections::BTreeMap;
use std::fmt;
use std::io::{ErrorKind, Write};
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Debug)]
pub enum Error {
    Sql(rusqlite::Error),
    Graph(praxis_graph::Error),
    Cas(praxis_cas::Error),
    Name(NotAName),
    Io(std::io::Error),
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

impl From<NotAName> for Error {
    fn from(e: NotAName) -> Self {
        Self::Name(e)
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sql(e) => write!(f, "{e}"),
            Self::Graph(e) => write!(f, "{e}"),
            Self::Cas(e) => write!(f, "{e}"),
            Self::Name(e) => write!(f, "{e}"),
            Self::Io(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Sql(e) => Some(e),
            Self::Graph(e) => Some(e),
            Self::Cas(e) => Some(e),
            Self::Name(e) => Some(e),
            Self::Io(e) => Some(e),
        }
    }
}

/// The folder whose `.praxis/` a binary started in `start` opens (PD53), as
/// `--store DIR` names one: the nearest of `start` and its ancestors holding
/// `.praxis/praxis.db`, as git finds `.git`; with none, `home`, the default.
pub fn find(start: &Path, home: &Path) -> PathBuf {
    start
        .ancestors()
        .find(|dir| dir.join(".praxis").join("praxis.db").is_file())
        .unwrap_or(home)
        .to_owned()
}

/// Opens the store at `path`, creating the file and its tables if absent.
pub fn open(path: &Path) -> Result<Connection, Error> {
    let conn = Connection::open(path)?;
    praxis_graph::init(&conn)?;
    praxis_cas::init(&conn)?;
    Ok(conn)
}

/// The claim's context as it reads now (PD14): its request, and each
/// dependency that has a proof, with its answer (PD44). A run refuses a
/// claim before this when any dependency is not true and proved.
pub fn context(conn: &Connection, claim: &str) -> Result<Context, Error> {
    Ok(Context {
        request: praxis_graph::request(conn, claim)?.into_bytes(),
        dependencies: praxis_graph::dependencies(conn, claim)?
            .into_iter()
            .filter_map(|up| up.answer.map(|answer| (up.claim, up.request, answer)))
            .map(|(id, request, answer)| {
                Ok((
                    id.parse::<Name>()?,
                    Dependency {
                        request: request.into_bytes(),
                        proof: blob(conn, &answer)?,
                    },
                ))
            })
            .collect::<Result<_, Error>>()?,
    })
}

/// Proves `claim` with `text` outside any lease, the path of a person who
/// is present and driving (PD32): a work whose machine is `machine`, the
/// interface's name (PD44), whose context is the claim's as it reads now,
/// and whose trace and answer are the text, begun at `started`, in Unix
/// seconds. The bytes go into the CAS; the work is recorded, then proves.
pub fn prove(
    conn: &mut Connection,
    claim: &str,
    machine: &[u8],
    text: &[u8],
    started: f64,
) -> Result<(), Error> {
    let encoded = context::encode(&context(conn, claim)?);
    let answer = praxis_cas::put(conn, text)?.to_string();
    let work = Work {
        machine: praxis_cas::put(conn, machine)?.to_string(),
        context: praxis_cas::put(conn, &encoded)?.to_string(),
        trace: answer.clone(),
        answer,
    };
    praxis_graph::record(conn, claim, &work, End::Answered, started)?;
    praxis_graph::prove(conn, claim, &work).map_err(Error::from)
}

/// The machine an interface records as a person's (PD44): its name and its
/// `abbrev` (PD47), then, for one that serves a client, the client's.
pub fn interface(name: &str, client: Option<&str>) -> Vec<u8> {
    context::records(
        std::iter::once(("interface".to_owned(), name.as_bytes()))
            .chain(client.map(|client| ("client".to_owned(), client.as_bytes()))),
    )
}

/// The first six hex digits of the bytes' SHA-256: an interface's name for
/// its own executable (PD47), the rule a script's identity follows (PD42).
pub fn abbrev(bytes: &[u8]) -> String {
    Hash::of(bytes).to_string().chars().take(6).collect()
}

/// Each proved claim's answer, read from the CAS. A past snapshot's answers
/// read too: a blob is never deleted.
pub fn proofs(conn: &Connection, snapshot: &Snapshot) -> Result<BTreeMap<String, Vec<u8>>, Error> {
    snapshot
        .proof
        .iter()
        .map(|(claim, work)| Ok((claim.clone(), blob(conn, &work.answer)?)))
        .collect()
}

/// The bytes a hash names, as the graph holds a hash: text (Work).
pub fn blob(conn: &Connection, hash: &str) -> Result<Vec<u8>, Error> {
    Ok(praxis_cas::get(conn, &hash.parse()?)?)
}

/// Writes the trace of the claim's last run to `out` as it arrives (PD55):
/// what has arrived, from the start, then every `tick` what arrived since.
/// It stops when that run has ended, its last pieces written; when another
/// run has taken the claim; when no run ever held it; and when `out` closes,
/// a pager that quit.
pub fn follow(
    conn: &Connection,
    claim: &str,
    tick: Duration,
    mut out: impl Write,
) -> Result<(), Error> {
    match std::iter::repeat(()).try_fold((None, 0), |(began, written): (Option<i64>, usize), ()| {
        match praxis_graph::trace(conn, claim) {
            Err(e) => ControlFlow::Break(Err(Error::Graph(e))),
            Ok(None) => ControlFlow::Break(Ok(())),
            Ok(Some(read)) if began.is_some_and(|epoch| epoch != read.epoch) => {
                ControlFlow::Break(Ok(()))
            }
            Ok(Some(read)) => match out
                .write_all(read.bytes.get(written..).unwrap_or(&[]))
                .and_then(|()| out.flush())
            {
                Err(e) if e.kind() == ErrorKind::BrokenPipe => ControlFlow::Break(Ok(())),
                Err(e) => ControlFlow::Break(Err(Error::Io(e))),
                Ok(()) if !read.live => ControlFlow::Break(Ok(())),
                Ok(()) => {
                    std::thread::sleep(tick);
                    ControlFlow::Continue((Some(read.epoch), read.bytes.len()))
                }
            },
        }
    }) {
        ControlFlow::Break(followed) => followed,
        // An endless iterator ends only by a break.
        ControlFlow::Continue(_) => Ok(()),
    }
}
