//! The runner: a machine, one command (PD40, PD41), run on a claim. It reads
//! the claim and its dependencies from the graph, holds the claim's lease
//! while the machine runs, records the work, and proves the claim with the
//! machine's answer.
//!
//! The order at the end is record, prove, release. The fence (P13) refuses a
//! prove without the live lease. complete-spec `:328-334` releases before
//! proving; it predates the fence. A run never accepts. A drain runs the
//! queue's runnable claims one by one and accepts each run that answered
//! (PD60): the person who starts it accepts what it proves.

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
use std::time::Duration;

/// What a run is given besides the claim and the machine.
#[derive(Clone, Debug)]
pub struct Runner {
    /// Who holds the lease, as the token row records it.
    pub holder: String,
    /// The machine's time limit (complete-spec `:241`).
    pub limit: Duration,
}

#[derive(Debug)]
pub enum Error {
    Graph(praxis_graph::Error),
    Cas(praxis_cas::Error),
    Store(store::Error),
    Io(std::io::Error),
    /// A dependency is not accepted, or has no proof to hand on
    /// (complete-spec `:142`: "Downstream claims blocked").
    Blocked(String),
    /// The run failed, and so did releasing its lease.
    Unreleased {
        run: Box<Error>,
        release: praxis_graph::Error,
    },
    /// `RUNNABLE` does not parse, or names what the graph lacks.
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

/// The claims a drain runs (PD58), as SPEC's derived vocabulary writes them:
/// queued, ready ("open leaves whose dependencies are all true"), and not
/// leased.
pub const RUNNABLE: &str = "(minus (intersect queued (minus (minus (minus * true) (image part *)) (image (converse dep) (minus * true)))) leased)";

/// Runs the runnable claims (`RUNNABLE`) one at a time, in the order
/// enqueued, each by `run`, and accepts each run that answered (PD60); ends
/// when none is runnable. Each pass reads the store again, so a claim
/// enqueued or made ready meanwhile runs too. Its work uses its claim's
/// entries up (PD58), so a run on a claim enqueued once is its only one. A
/// refused run or accept ends the drain. Returns each claim it ran, in the
/// order run, with how its machine ended.
pub fn drain(
    conn: &mut Connection,
    runner: &Runner,
    machine: &Path,
) -> Result<Vec<(String, End)>, Error> {
    let runnable = RUNNABLE.parse::<Set>().map_err(Error::Query)?;
    match std::iter::repeat(()).try_fold(Vec::new(), |ran: Vec<(String, End)>, ()| {
        // `RUNNABLE` reads no claim's text, so the structure needs no proof.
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
        // An endless iterator ends only by a break.
        ControlFlow::Continue(ran) => Ok(ran),
    }
}

/// Runs the executable `machine`, with no arguments, on `claim`'s context,
/// and records the work however it ends (PD39): the script's bytes as its
/// machine (PD42), the context, the trace, and the answer, each kept in the
/// CAS. If it answered, the work is the claim's proof, proven under the
/// lease. The exit holds the answer and the trace either way.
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
    // The lease covers the machine, which returns within `limit + GRACE`
    // (`delegate::GRACE`). The fence, not the length, keeps a run correct: a
    // holder whose lease lapsed has its prove refused (P13).
    let lease = runner.limit + delegate::GRACE;
    let token = praxis_graph::acquire(conn, claim, &runner.holder, lease)?;
    let ran = praxis_graph::now(conn)
        .map_err(Error::from)
        .and_then(|started| {
            // The trace goes into the store as it arrives (PD55), under the
            // run's lease, for a viewer that comes before the end.
            delegate::run(Command::new(machine), context, runner.limit, |piece| {
                praxis_graph::stream(conn, &token, piece).map_err(std::io::Error::other)
            })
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
                // Renewed first, so the machine's time does not stand between
                // the last renewal and the prove.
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
