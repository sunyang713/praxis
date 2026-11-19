use crate::context;
use crate::delegate::{self, Abort, End, Exit, Status};
use crate::query::{self, Set};
use crate::store;
use praxis_graph::Work;
use rusqlite::Connection;
use std::collections::BTreeMap;
use std::fmt;
use std::ops::ControlFlow;
use std::path::Path;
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
    Blocked(String),
    Unreleased {
        run: Box<Error>,
        release: praxis_graph::Error,
    },
    Query(query::Error),
    Unknown(query::Unknown),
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
            Self::Blocked(claim) => {
                write!(f, "dependency {claim} is not accepted with a proof")
            }
            Self::Unreleased { run, release } => {
                write!(f, "{run}; releasing the lease failed too: {release}")
            }
            Self::Query(e) => write!(f, "{e}"),
            Self::Unknown(e) => write!(f, "{e}"),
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
            Self::Query(e) => Some(e),
            Self::Unknown(e) => Some(e),
            Self::Blocked(_) => None,
        }
    }
}

pub const RUNNABLE: &str = "(minus (intersect queued (minus (minus (minus * true) (image part *)) (image (converse dep) (minus * true)))) leased)";

pub fn drain(
    conn: &mut Connection,
    runner: &Runner,
    machine: &Path,
) -> Result<Vec<(String, End)>, Error> {
    let runnable = RUNNABLE.parse::<Set>().map_err(Error::Query)?;
    match std::iter::repeat(()).try_fold(Vec::new(), |ran: Vec<(String, End)>, ()| {
        let next = praxis_graph::snapshot(conn)
            .map_err(Error::from)
            .and_then(|snapshot| {
                query::eval(&runnable, &query::structure(&snapshot, &BTreeMap::new()))
                    .map_err(Error::Unknown)
                    .map(|members| {
                        snapshot
                            .queued
                            .into_iter()
                            .find(|claim| members.contains(claim))
                    })
            });
        match next.and_then(|next| {
            next.map(|claim| {
                run(conn, runner, machine, &claim).and_then(|exit| match exit.end {
                    End::Answered => praxis_graph::accept(conn, &claim)
                        .map_err(Error::from)
                        .map(|()| (claim, exit.end)),
                    End::Unanswered(_) => Ok((claim, exit.end)),
                })
            })
            .transpose()
        }) {
            Err(e) => ControlFlow::Break(Err(e)),
            Ok(None) => ControlFlow::Break(Ok(ran)),
            Ok(Some(done)) => ControlFlow::Continue(ran.into_iter().chain([done]).collect()),
        }
    }) {
        ControlFlow::Break(drained) => drained,
        ControlFlow::Continue(ran) => Ok(ran),
    }
}

pub fn run(
    conn: &mut Connection,
    runner: &Runner,
    machine: &Path,
    claim: &str,
) -> Result<Exit, Error> {
    praxis_graph::dependencies(conn, claim)?
        .into_iter()
        .find(|up| !up.accepted || up.answer.is_none())
        .map_or(Ok(()), |up| Err(Error::Blocked(up.claim)))?;
    let context = context::encode(&store::context(conn, claim)?);
    let script = praxis_cas::put(conn, &std::fs::read(machine)?)?.to_string();
    let read = praxis_cas::put(conn, &context)?.to_string();
    let lease = runner.limit + delegate::GRACE;
    let token = praxis_graph::acquire(conn, claim, &runner.holder, lease)?;
    let ran = praxis_graph::now(conn)
        .map_err(Error::from)
        .and_then(|started| {
            delegate::run(
                Command::new(machine),
                context,
                runner.limit,
                runner.now,
                |piece| praxis_graph::stream(conn, &token, piece).map_err(std::io::Error::other),
            )
            .map_err(Error::from)
            .map(|exit| (started, exit))
        })
        .and_then(|(started, exit)| {
            let work = Work {
                machine: script,
                context: read,
                trace: praxis_cas::put(conn, &exit.stderr)?.to_string(),
                answer: praxis_cas::put(conn, &exit.stdout)?.to_string(),
            };
            praxis_graph::record(
                conn,
                claim,
                &work,
                match exit.end {
                    End::Answered => praxis_graph::End::Answered,
                    End::Unanswered(Abort::Exit(code)) => praxis_graph::End::Exit(code),
                    End::Unanswered(Abort::Signal(signal)) => praxis_graph::End::Signal(signal),
                    End::Unanswered(Abort::Timeout(Status::Exit(code) | Status::Signal(code))) => {
                        praxis_graph::End::Timeout(code)
                    }
                },
                started,
            )?;
            match exit.end {
                End::Answered => praxis_graph::renew(conn, &token, lease)
                    .and_then(|()| praxis_graph::prove_holding(conn, &token, &work))
                    .map_err(Error::from)
                    .map(|()| exit),
                End::Unanswered(_) => Ok(exit),
            }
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
