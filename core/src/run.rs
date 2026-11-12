//! The runner: a machine, one command (PD40, PD41), run on a claim. It reads
//! the claim and its dependencies from the graph, holds the claim's lease
//! while the machine runs, and proves the claim with the machine's answer.
//!
//! The order at the end is prove, then release. The fence (P13) refuses a
//! prove without the live lease. complete-spec `:328-334` releases before
//! proving; it predates the fence. The run never accepts: the person does
//! (PD34).

use crate::context::{self, Context, Dependency, Name, NotAName};
use crate::delegate::{self, End, Exit};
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
    Io(std::io::Error),
    Name(NotAName),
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

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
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
            Self::Graph(e) => write!(f, "{e}"),
            Self::Cas(e) => write!(f, "{e}"),
            Self::Io(e) => write!(f, "{e}"),
            Self::Name(e) => write!(f, "{e}"),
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
            Self::Io(e) => Some(e),
            Self::Name(e) => Some(e),
            Self::Blocked(_) => None,
        }
    }
}

/// Runs the executable `machine`, with no arguments, on `claim`'s context.
/// If it answered, its stdout, kept in the CAS, is the claim's proof, proven
/// under the lease. The exit holds its answer and its trace either way.
pub fn run(
    conn: &mut Connection,
    runner: &Runner,
    machine: &Path,
    claim: &str,
) -> Result<Exit, Error> {
    let context = {
        let db: &Connection = conn;
        Context {
            request: praxis_graph::request(db, claim)?.into_bytes(),
            dependencies: praxis_graph::dependencies(db, claim)?
                .into_iter()
                .map(|up| match (up.accepted, up.form) {
                    (true, Some(form)) => Ok((
                        up.claim.parse::<Name>()?,
                        Dependency {
                            request: up.request.into_bytes(),
                            proof: praxis_cas::get(db, &form.parse()?)?,
                        },
                    )),
                    (false, _) | (true, None) => Err(Error::Blocked(up.claim)),
                })
                .collect::<Result<_, Error>>()?,
        }
    };
    // The lease covers the machine, which returns within `limit + GRACE`
    // (`delegate::GRACE`). The fence, not the length, keeps a run correct: a
    // holder whose lease lapsed has its prove refused (P13).
    let lease = runner.limit + delegate::GRACE;
    let token = praxis_graph::acquire(conn, claim, &runner.holder, lease)?;
    let ran = delegate::run(
        Command::new(machine),
        context::encode(&context),
        runner.limit,
    )
    .map_err(Error::from)
    .and_then(|exit| match exit.end {
        // Renewed first, so the machine's time does not stand between the
        // last renewal and the prove.
        End::Answered => praxis_cas::put(conn, &exit.stdout)
            .map_err(Error::from)
            .and_then(|answer| {
                praxis_graph::renew(conn, &token, lease)
                    .and_then(|()| praxis_graph::prove_holding(conn, &token, &answer.to_string()))
                    .map_err(Error::from)
            })
            .map(|()| exit),
        End::Unanswered(_) => Ok(exit),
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
