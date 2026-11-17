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

pub fn find(start: &Path, home: &Path) -> PathBuf {
    start
        .ancestors()
        .find(|dir| dir.join(".praxis").join("praxis.db").is_file())
        .unwrap_or(home)
        .to_owned()
}

pub fn open(path: &Path) -> Result<Connection, Error> {
    let conn = Connection::open(path)?;
    praxis_graph::init(&conn)?;
    praxis_cas::init(&conn)?;
    Ok(conn)
}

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

pub fn interface(name: &str, client: Option<&str>) -> Vec<u8> {
    context::records(
        std::iter::once(("interface".to_owned(), name.as_bytes()))
            .chain(client.map(|client| ("client".to_owned(), client.as_bytes()))),
    )
}

pub fn abbrev(bytes: &[u8]) -> String {
    Hash::of(bytes).to_string().chars().take(6).collect()
}

pub fn proofs(conn: &Connection, snapshot: &Snapshot) -> Result<BTreeMap<String, Vec<u8>>, Error> {
    snapshot
        .proof
        .iter()
        .map(|(claim, work)| Ok((claim.clone(), blob(conn, &work.answer)?)))
        .collect()
}

pub fn blob(conn: &Connection, hash: &str) -> Result<Vec<u8>, Error> {
    Ok(praxis_cas::get(conn, &hash.parse()?)?)
}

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
        ControlFlow::Continue(_) => Ok(()),
    }
}
