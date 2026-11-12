//! The runner, `run(M, β, claim_context) → Trace` (automata-spec `:60`,
//! `:74-96`): where the three leaves meet. It reads the claim and its
//! dependencies from the graph, holds the claim's lease for the whole run,
//! keeps each output in the CAS, and walks the machine.
//!
//! The order at the end is prove, release, accept. The fence (P13) refuses a
//! prove without the live lease, and `accept_needs_no_live_token` refuses an
//! accept with one, so no other order goes through. complete-spec `:328-334`
//! releases before proving; it predates the fence.

use crate::binding::{self, Binding, Bound, Claude};
use crate::context::{self, Context, Dependency, Name, NotAName};
use crate::delegate::{self, Abort, Event};
use praxis_cas::Hash;
use praxis_machine::{Accept, At, Next, Symbol};
use rusqlite::Connection;
use std::collections::BTreeMap;
use std::fmt;
use std::ops::ControlFlow;
use std::time::Duration;

/// What a run is given besides the claim and the machine.
#[derive(Clone, Debug)]
pub struct Runner {
    pub claude: Claude,
    /// Who holds the lease, as the token row records it.
    pub holder: String,
    /// Each delegate's time limit (complete-spec `:241`).
    pub limit: Duration,
    /// The most steps a run takes before it halts: a retry loop is a cycle
    /// in δ, and nothing else bounds it.
    pub steps: usize,
}

/// One state the run executed: its step, the symbol it answered, and the
/// hash of its output in the CAS.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Record {
    pub step: usize,
    pub symbol: Symbol,
    pub output: Hash,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    /// Final state `index` was reached. The last output is the claim's proof
    /// (PD37; complete-spec `:347`, of the material before it: "When the
    /// final state is reached, the last state's blob hash becomes the
    /// material"), proven under the lease, and accepted if `accept` is `Auto`.
    Proved {
        index: usize,
        proof: Hash,
        accept: Accept,
    },
    /// The machine stopped short of F. Nothing was proven.
    Halted(Halt),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Halt {
    /// The binding at `step` ended in `error`: "It aborts the machine
    /// immediately. No transition fires" (automata-spec `:96`).
    Abort { step: usize, abort: Abort },
    /// δ(step, symbol) is undefined.
    Stuck { step: usize, symbol: Symbol },
    /// `Runner::steps` steps ran without reaching F.
    Limit,
}

/// The run, step by step, and how it ended (automata-spec `:85-94`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trace {
    pub records: Vec<Record>,
    pub end: End,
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

// A configuration `c = (s, O)` (automata-spec `:76-83`), plus the records so
// far. O holds each step's latest output: a step that runs again replaces it.
struct Config<'m> {
    at: At<'m, Binding>,
    outputs: BTreeMap<usize, Vec<u8>>,
    records: Vec<Record>,
}

/// Runs `bound` on `claim` until a final state, a halt, or an error.
pub fn run(
    conn: &mut Connection,
    runner: &Runner,
    bound: &Bound,
    claim: &str,
) -> Result<Trace, Error> {
    let base = {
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
            from: BTreeMap::new(),
        }
    };
    // A lease covers one delegate, which returns within `limit + GRACE`
    // (`delegate::GRACE`). The fence, not the length, keeps a run correct: a
    // holder whose lease lapsed has its prove refused (P13).
    let lease = runner.limit + delegate::GRACE;
    let token = praxis_graph::acquire(conn, claim, &runner.holder, lease)?;
    let machine = bound.machine();
    let walked = {
        let db: &Connection = conn;
        let start = Config {
            at: machine.start(),
            outputs: BTreeMap::new(),
            records: Vec::new(),
        };
        // At most `runner.steps` steps, as a fold that breaks at the first
        // final state, halt, or error. Each step renews the lease, runs its
        // binding on its context, keeps the output, and follows δ.
        match (0..runner.steps).try_fold(start, |config, _| {
            // Isolation is the default: a step reads only the outputs V
            // names (complete-spec `:190`).
            let context = Context {
                from: config
                    .at
                    .step
                    .see
                    .iter()
                    .filter_map(|seen| {
                        config
                            .outputs
                            .get(seen)
                            .map(|output| (Name::from(*seen), output.clone()))
                    })
                    .collect(),
                ..base.clone()
            };
            let stepped =
                praxis_graph::renew(db, &token, lease)
                    .map_err(Error::from)
                    .and_then(|()| {
                        binding::run(
                            &config.at.step.bind,
                            &runner.claude,
                            context::encode(&context),
                            runner.limit,
                        )
                        .map_err(Error::from)
                    })
                    .and_then(|exit| {
                        let index = config.at.index;
                        let answered = match exit.event {
                            Event::Done => Ok(Symbol::Done),
                            Event::Fail => Ok(Symbol::Fail),
                            Event::Error(abort) => Err(abort),
                        };
                        match answered {
                            Err(abort) => Ok(ControlFlow::Break(Trace {
                                records: config.records,
                                end: End::Halted(Halt::Abort { step: index, abort }),
                            })),
                            Ok(symbol) => praxis_cas::put(db, &exit.stdout)
                                .map_err(Error::from)
                                .map(|output| {
                                    let records: Vec<Record> = config
                                        .records
                                        .into_iter()
                                        .chain([Record {
                                            step: index,
                                            symbol,
                                            output,
                                        }])
                                        .collect();
                                    match machine.next(&config.at, symbol) {
                                        None => ControlFlow::Break(Trace {
                                            records,
                                            end: End::Halted(Halt::Stuck {
                                                step: index,
                                                symbol,
                                            }),
                                        }),
                                        Some(Next::Final {
                                            index: last,
                                            accept,
                                        }) => ControlFlow::Break(Trace {
                                            records,
                                            end: End::Proved {
                                                index: last,
                                                proof: output,
                                                accept,
                                            },
                                        }),
                                        Some(Next::Step(at)) => ControlFlow::Continue(Config {
                                            at,
                                            outputs: config
                                                .outputs
                                                .into_iter()
                                                .chain([(index, exit.stdout)])
                                                .collect(),
                                            records,
                                        }),
                                    }
                                }),
                        }
                    });
            match stepped {
                Ok(flow) => flow.map_break(Ok),
                Err(e) => ControlFlow::Break(Err(e)),
            }
        }) {
            ControlFlow::Break(result) => result,
            ControlFlow::Continue(config) => Ok(Trace {
                records: config.records,
                end: End::Halted(Halt::Limit),
            }),
        }
    };
    let ran = walked.and_then(|trace| match &trace.end {
        // Renewed first, so no delegate's time stands between the last
        // renewal and the prove.
        End::Proved { proof, .. } => praxis_graph::renew(conn, &token, lease)
            .and_then(|()| praxis_graph::prove_holding(conn, &token, &proof.to_string()))
            .map(|()| trace)
            .map_err(Error::from),
        End::Halted(_) => Ok(trace),
    });
    let released = praxis_graph::release(conn, token);
    match (ran, released) {
        (Ok(trace), Ok(())) => match &trace.end {
            End::Proved {
                accept: Accept::Auto,
                ..
            } => praxis_graph::accept(conn, claim)
                .map(|()| trace)
                .map_err(Error::from),
            End::Proved {
                accept: Accept::Hold,
                ..
            }
            | End::Halted(_) => Ok(trace),
        },
        (Ok(_), Err(release)) => Err(Error::Graph(release)),
        (Err(run), Ok(())) => Err(run),
        (Err(run), Err(release)) => Err(Error::Unreleased {
            run: Box::new(run),
            release,
        }),
    }
}
