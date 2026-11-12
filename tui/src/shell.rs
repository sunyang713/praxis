//! The effects `update` asks for, run against the store, the focus file, and
//! the machines: the imperative shell around the pure state machine. The
//! terminal loop in `main.rs` drives it with keys, the tick, and the ends of
//! runs; a test drives it with keys alone.

use crate::{Effect, Input, Read, State, Time, Write, update};
use praxis_core::delegate::{Abort, End};
use praxis_core::run::{self, Runner};
use praxis_core::store::{self, Connection};
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use std::time::Duration;

/// A run's limit (PD46). User, 2026-11-11: "let's cap a run at 90 minutes
/// for now."
const LIMIT: Duration = Duration::from_secs(90 * 60);

/// What the shell acts on besides the connection, resolved by `main` at the
/// boundary (PD25): the store's file, which a run opens again on its own
/// thread; the focus file; the machines' folder (PD49); the TUI as a
/// person's proof records it (PD44, PD47); where a run reports its end; and
/// where the bytes to page go, to `main`, which holds the terminal.
pub struct Shell {
    pub store: PathBuf,
    pub focus: PathBuf,
    pub machines: PathBuf,
    pub machine: Vec<u8>,
    pub ran: Sender<Input>,
    pub page: Sender<Vec<u8>>,
}

/// The store as `time` shows it, its log, its work, its proofs, and the
/// focus file's ids.
pub fn read(conn: &Connection, focus: &Path, time: Time) -> Result<Read, Box<dyn Error>> {
    let snapshot = match time {
        Time::Live => store::snapshot(conn)?,
        Time::At(seq) => store::at(conn, seq)?,
    };
    Ok(Read {
        proofs: store::proofs(conn, &snapshot)?,
        log: store::log(conn)?,
        work: store::work(conn)?,
        focus: fs::read_to_string(focus)?
            .lines()
            .filter(|line| !line.is_empty())
            .map(str::to_owned)
            .collect(),
        snapshot,
    })
}

/// Feeds one input to `update` and runs the effects it returns, in order: a
/// read, a write's new claim, and a failure are inputs in turn. `None` is a
/// quit.
pub fn perform(conn: &mut Connection, shell: &Shell, state: State, input: Input) -> Option<State> {
    let (state, effects) = update(state, input);
    effects
        .into_iter()
        .try_fold(state, |state, effect| match effect {
            Effect::Quit => None,
            Effect::Read(time) => {
                let input = read(conn, &shell.focus, time)
                    .map_or_else(|e| Input::Failed(e.to_string()), Input::Read);
                perform(conn, shell, state, input)
            }
            Effect::Write(write) => {
                let wrote = match write {
                    Write::Claim(request) => store::claim(conn, &request)
                        .map(Some)
                        .map_err(store::Error::from),
                    Write::Compose { on, plan } => store::compose(conn, &on, &plan)
                        .map(|created| created.into_iter().next())
                        .map_err(store::Error::from),
                    Write::Revise { claim, request } => store::revise(conn, &claim, &request)
                        .map(|()| None)
                        .map_err(store::Error::from),
                    // The TUI is the person's machine (PD32, PD44).
                    Write::Prove {
                        claim,
                        proof,
                        started,
                    } => store::prove(conn, &claim, &shell.machine, &proof, started as f64)
                        .map(|()| None),
                    Write::Accept(claim) => store::accept(conn, &claim)
                        .map(|()| None)
                        .map_err(store::Error::from),
                    Write::Reject(claim) => store::reject(conn, &claim)
                        .map(|()| None)
                        .map_err(store::Error::from),
                };
                // The new claim or the failure as an input, then its turn.
                match wrote.map_or_else(
                    |e| Some(Input::Failed(e.to_string())),
                    |created| created.map(Input::Created),
                ) {
                    Some(input) => perform(conn, shell, state, input),
                    None => Some(state),
                }
            }
            Effect::Page(hash) => match store::blob(conn, &hash)
                .map_err(|e| e.to_string())
                .and_then(|bytes| shell.page.send(bytes).map_err(|e| e.to_string()))
                .err()
            {
                Some(message) => perform(conn, shell, state, Input::Failed(message)),
                None => Some(state),
            },
            Effect::Focus(ids) => match fs::write(
                &shell.focus,
                ids.iter().map(|id| format!("{id}\n")).collect::<String>(),
            )
            .err()
            {
                Some(e) => perform(conn, shell, state, Input::Failed(e.to_string())),
                None => Some(state),
            },
            // The folder's one machine runs on its own thread and its own
            // connection, so the screen keeps its tick; the lease it holds is
            // the row's spinner, and its end comes back on `ran`. A folder
            // with no machine or with several is refused: naming one among
            // several waits on a second machine.
            Effect::Run(claim) => {
                let started = fs::read_dir(&shell.machines)
                    .and_then(|entries| {
                        entries
                            .map(|entry| entry.map(|entry| entry.path()))
                            .collect::<std::io::Result<Vec<PathBuf>>>()
                    })
                    .map_err(|e| format!("{}: {e}", shell.machines.display()))
                    .and_then(|machines| match machines.as_slice() {
                        [machine] => Ok(machine.clone()),
                        others => Err(format!(
                            "{} machines in {}; M needs exactly one",
                            others.len(),
                            shell.machines.display()
                        )),
                    })
                    .map(|machine| {
                        let (path, ran) = (shell.store.clone(), shell.ran.clone());
                        std::thread::spawn(move || {
                            let runner = Runner {
                                holder: env!("CARGO_PKG_NAME").to_owned(),
                                limit: LIMIT,
                            };
                            let said = store::open(&path)
                                .map_err(|e| e.to_string())
                                .and_then(|mut conn| {
                                    run::run(&mut conn, &runner, &machine, &claim)
                                        .map_err(|e| e.to_string())
                                })
                                .map_or_else(
                                    |e| format!("{claim}: {e}"),
                                    |exit| {
                                        format!(
                                            "{claim}: {}",
                                            match exit.end {
                                                End::Answered => "answered, proved".to_owned(),
                                                End::Unanswered(Abort::Exit(code)) => {
                                                    format!("exit {code}, unproved")
                                                }
                                                End::Unanswered(Abort::Signal(signal)) => {
                                                    format!("signal {signal}, unproved")
                                                }
                                                End::Unanswered(Abort::Timeout(_)) => {
                                                    "timed out, unproved".to_owned()
                                                }
                                            }
                                        )
                                    },
                                );
                            ran.send(Input::Ran(said))
                        });
                    });
                match started.err() {
                    Some(message) => perform(conn, shell, state, Input::Failed(message)),
                    None => Some(state),
                }
            }
        })
}
