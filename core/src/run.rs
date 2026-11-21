use crate::context;
use crate::delegate::{self, Abort, End, Exit};
use crate::store;
use praxis_graph::Work;
use rusqlite::Connection;
use std::collections::BTreeMap;
use std::fmt;
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

#[derive(Clone, Debug)]
pub struct Runner {
    pub holder: String,
    pub limit: Duration,
    pub now: fn() -> Instant,
}

#[derive(Debug)]
pub enum Error {
    Graph(praxis_graph::Error),
    Cas(praxis_cas::Error),
    Store(store::Error),
    Io(std::io::Error),
    Unreleased {
        run: Box<Error>,
        release: praxis_graph::Error,
    },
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

impl From<store::Error> for Error {
    fn from(e: store::Error) -> Self {
        Self::Store(e)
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
            Self::Graph(e) => write!(f, "{e}"),
            Self::Cas(e) => write!(f, "{e}"),
            Self::Store(e) => write!(f, "{e}"),
            Self::Io(e) => write!(f, "{e}"),
            Self::Unreleased { run, release } => {
                write!(f, "{run}; releasing the lease failed too: {release}")
            }
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Graph(e) | Self::Unreleased { release: e, .. } => Some(e),
            Self::Cas(e) => Some(e),
            Self::Store(e) => Some(e),
            Self::Io(e) => Some(e),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ran {
    pub claim: String,
    pub machine: String,
    pub end: End,
}

pub fn reconcile(
    conn: &mut Connection,
    runner: &Runner,
    machines: &BTreeMap<String, PathBuf>,
) -> Result<Vec<Ran>, Error> {
    match std::iter::repeat(()).try_fold(Vec::new(), |ran: Vec<Ran>, ()| {
        let next = praxis_graph::live(conn)
            .map(|live| {
                live.queued
                    .into_iter()
                    .filter(|entry| !live.leased.contains(entry))
                    .find_map(|(claim, machine)| {
                        machines
                            .get(&machine)
                            .cloned()
                            .map(|path| (claim, machine, path))
                    })
            })
            .map_err(Error::from);
        match next.and_then(|next| {
            next.map(|(claim, machine, path)| {
                run(conn, runner, &path, &claim).map(|exit| Ran {
                    claim,
                    machine,
                    end: exit.end,
                })
            })
            .transpose()
        }) {
            Err(e) => ControlFlow::Break(Err(e)),
            Ok(None) => ControlFlow::Break(Ok(ran)),
            Ok(Some(done)) => ControlFlow::Continue(ran.into_iter().chain([done]).collect()),
        }
    }) {
        ControlFlow::Break(reconciled) => reconciled,
        ControlFlow::Continue(ran) => Ok(ran),
    }
}

pub fn run(
    conn: &mut Connection,
    runner: &Runner,
    machine: &Path,
    claim: &str,
) -> Result<Exit, Error> {
    let context = context::encode(&store::context(conn, claim)?);
    let script = praxis_cas::put(conn, &std::fs::read(machine)?)?.to_string();
    let read = praxis_cas::put(conn, &context)?.to_string();
    let lease = runner.limit + delegate::GRACE;
    let token = praxis_graph::acquire(conn, claim, &script, &runner.holder, lease)?;
    let ran = delegate::run(
        Command::new(machine),
        context,
        runner.limit,
        runner.now,
        |piece| praxis_graph::stream(conn, &token, piece).map_err(std::io::Error::other),
    )
    .map_err(Error::from)
    .and_then(|exit| {
        match exit.end {
            End::Answered => Some(0),
            End::Unanswered(Abort::Exit(code)) => Some(code.get()),
            End::Unanswered(Abort::Signal(_) | Abort::Timeout(_)) => None,
        }
        .map(|code| {
            let work = Work {
                machine: script,
                context: read,
                trace: praxis_cas::put(conn, &exit.stderr)?.to_string(),
                answer: praxis_cas::put(conn, &exit.stdout)?.to_string(),
            };
            praxis_graph::renew(conn, &token, lease)?;
            praxis_graph::execute(conn, Some(&token), claim, &work, code).map_err(Error::from)
        })
        .transpose()
        .map(|_| exit)
    });
    let released = praxis_graph::release(conn, token);
    match (ran, released) {
        (Ok(exit), Ok(())) => Ok(exit),
        (Ok(_), Err(release)) => Err(Error::Graph(release)),
        (Err(run), Ok(())) => Err(run),
        (Err(run), Err(release)) => Err(Error::Unreleased {
            run: Box::new(run),
            release,
        }),
    }
}
