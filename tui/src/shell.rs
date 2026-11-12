//! The effects `update` asks for, run against the store and the focus file:
//! the imperative shell around the pure state machine. The terminal loop in
//! `main.rs` drives it with keys and the tick; a test drives it with keys
//! alone.

use crate::{Effect, Input, Read, State, Time, Write, update};
use praxis_core::store::{self, Connection};
use std::error::Error;
use std::fs;
use std::path::Path;

/// The store as `time` shows it, its log, its proofs, and the focus
/// file's ids.
pub fn read(conn: &Connection, focus: &Path, time: Time) -> Result<Read, Box<dyn Error>> {
    let snapshot = match time {
        Time::Live => store::snapshot(conn)?,
        Time::At(seq) => store::at(conn, seq)?,
    };
    Ok(Read {
        proofs: store::proofs(conn, &snapshot)?,
        log: store::log(conn)?,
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
pub fn perform(conn: &mut Connection, focus: &Path, state: State, input: Input) -> Option<State> {
    let (state, effects) = update(state, input);
    effects
        .into_iter()
        .try_fold(state, |state, effect| match effect {
            Effect::Quit => None,
            Effect::Read(time) => {
                let input = read(conn, focus, time)
                    .map_or_else(|e| Input::Failed(e.to_string()), Input::Read);
                perform(conn, focus, state, input)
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
                    } => store::prove(
                        conn,
                        &claim,
                        &store::interface(
                            concat!(env!("CARGO_PKG_NAME"), " ", env!("CARGO_PKG_VERSION")),
                            None,
                        ),
                        &proof,
                        started as f64,
                    )
                    .map(|()| None),
                    Write::Accept(claim) => store::accept(conn, &claim)
                        .map(|()| None)
                        .map_err(store::Error::from),
                    Write::Reject(claim) => store::reject(conn, &claim)
                        .map(|()| None)
                        .map_err(store::Error::from),
                };
                match wrote {
                    Ok(Some(created)) => perform(conn, focus, state, Input::Created(created)),
                    Ok(None) => Some(state),
                    Err(e) => perform(conn, focus, state, Input::Failed(e.to_string())),
                }
            }
            Effect::Focus(ids) => match fs::write(
                focus,
                ids.iter().map(|id| format!("{id}\n")).collect::<String>(),
            ) {
                Ok(()) => Some(state),
                Err(e) => perform(conn, focus, state, Input::Failed(e.to_string())),
            },
        })
}
