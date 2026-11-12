//! The runner: a machine, one command (PD40, PD41), run on a claim. It reads
//! the claim and its dependencies from the graph, holds the claim's lease
//! while the machine runs, records the work, and proves the claim with the
//! machine's answer.
//!
//! The order at the end is record, prove, release. The fence (P13) refuses a
//! prove without the live lease. complete-spec `:328-334` releases before
//! proving; it predates the fence. The run never accepts: the person does
//! (PD34).

use crate::context;
use crate::delegate::{self, Abort, End, Exit, Status};
use crate::store;
use praxis_graph::Work;
use rusqlite::Connection;
use std::fmt;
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
            Self::Blocked(_) => None,
        }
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
