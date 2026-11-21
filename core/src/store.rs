use crate::context::{self, Context};
pub use praxis_cas::Hash;
pub use praxis_graph::{
    Detail, Event, Execution, Live, Parts, Work, claim, enqueue, live, log, parts, revise,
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

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sql(e) => write!(f, "{e}"),
            Self::Graph(e) => write!(f, "{e}"),
            Self::Cas(e) => write!(f, "{e}"),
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

pub fn machines(dir: &Path) -> Result<BTreeMap<String, PathBuf>, Error> {
    std::fs::read_dir(dir)?
        .map(|file| {
            let path = file?.path();
            Ok((Hash::of(&std::fs::read(&path)?).to_string(), path))
        })
        .collect()
}

pub fn context(conn: &Connection, claim: &str) -> Result<Context, Error> {
    let named = parts(conn, claim)?;
    Ok(Context {
        premises: named
            .premises
            .iter()
            .map(|premise| parts(conn, premise).map(|parts| parts.statement))
            .collect::<Result<_, _>>()?,
        conclusion: named
            .conclusion
            .as_deref()
            .map(|conclusion| parts(conn, conclusion).map(|parts| parts.statement))
            .transpose()?,
        statement: named.statement,
    })
}

pub fn execute(
    conn: &mut Connection,
    claim: &str,
    machine: &[u8],
    code: i32,
    text: &[u8],
) -> Result<String, Error> {
    let encoded = context::encode(&context(conn, claim)?);
    let answer = praxis_cas::put(conn, text)?.to_string();
    let work = Work {
        machine: praxis_cas::put(conn, machine)?.to_string(),
        context: praxis_cas::put(conn, &encoded)?.to_string(),
        trace: answer.clone(),
        answer,
    };
    praxis_graph::execute(conn, None, claim, &work, code).map_err(Error::from)
}

pub fn interface(name: &str, client: Option<&str>) -> Vec<u8> {
    context::records(
        std::iter::once(("interface", name.as_bytes()))
            .chain(client.map(|client| ("client", client.as_bytes()))),
    )
}

pub fn abbrev(bytes: &[u8]) -> String {
    Hash::of(bytes).to_string().chars().take(6).collect()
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
    type Began = Option<(String, i64)>;
    match std::iter::repeat(()).try_fold((None, 0), |(began, written): (Began, usize), ()| {
        match praxis_graph::trace(conn, claim) {
            Err(e) => ControlFlow::Break(Err(Error::Graph(e))),
            Ok(None) => ControlFlow::Break(Ok(())),
            Ok(Some(read))
                if began.is_some_and(|run| run != (read.machine.clone(), read.epoch)) =>
            {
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
                    ControlFlow::Continue((Some((read.machine, read.epoch)), read.bytes.len()))
                }
            },
        }
    }) {
        ControlFlow::Break(followed) => followed,
        ControlFlow::Continue(_) => Ok(()),
    }
}
