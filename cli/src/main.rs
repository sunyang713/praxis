//! The POSIX interface: arguments in, stdout and an exit code out, over
//! `core` alone (PD9). `praxis run [--store DIR] <id>` (PD51) runs the
//! machine on the claim in a process of its own, records the work, and
//! exits, so a run outlives whatever started it. `praxis work [--store DIR]`
//! (PD60) drains the queue: it runs each runnable claim in turn and accepts
//! each run that answered, holding the store's `drain` file locked, so a
//! second drain on the store is refused. It reads `HOME`, its directory, and
//! its arguments once, here: the store is `--store DIR`'s, or the nearest
//! from here up (PD53), and the machine the one executable in
//! `~/.praxis/machines/` (PD49). It prints how each machine ended, and exits
//! 0 when every run answered.

use praxis_core::delegate::{Abort, End};
use praxis_core::run::{self, Runner};
use praxis_core::store;
use std::error::Error;
use std::fs::{File, TryLockError};
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;
use std::{env, fs};

/// A run's limit (PD46). User, 2026-11-11: "let's cap a run at 90 minutes
/// for now."
const LIMIT: Duration = Duration::from_secs(90 * 60);

const USAGE: &str = "usage: praxis run [--store DIR] <id>\n       praxis work [--store DIR]";

enum Command {
    Run(String),
    Work,
}

fn main() -> ExitCode {
    // How a machine ended, as a line says it.
    let ended = |end: End| match end {
        End::Answered => "answered, proved".to_owned(),
        End::Unanswered(Abort::Exit(code)) => format!("exit {code}, unproved"),
        End::Unanswered(Abort::Signal(signal)) => format!("signal {signal}, unproved"),
        End::Unanswered(Abort::Timeout(_)) => "timed out, unproved".to_owned(),
    };
    // The lines to print, and whether every run answered.
    let ran = (|| -> Result<(Vec<String>, bool), Box<dyn Error>> {
        let home = PathBuf::from(env::var_os("HOME").ok_or("HOME is not set")?);
        let (store, command) = match env::args().skip(1).collect::<Vec<_>>().as_slice() {
            [verb, claim] if verb == "run" => Ok((None, Command::Run(claim.clone()))),
            [verb, flag, dir, claim] if verb == "run" && flag == "--store" => {
                Ok((Some(PathBuf::from(dir)), Command::Run(claim.clone())))
            }
            [verb] if verb == "work" => Ok((None, Command::Work)),
            [verb, flag, dir] if verb == "work" && flag == "--store" => {
                Ok((Some(PathBuf::from(dir)), Command::Work))
            }
            _ => Err(USAGE),
        }?;
        let root = match store {
            Some(dir) => dir,
            None => store::find(&env::current_dir()?, &home),
        };
        let dir = root.join(".praxis");
        fs::create_dir_all(&dir)?;
        let mut conn = store::open(&dir.join("praxis.db"))?;
        // Naming one machine among several waits on a second machine.
        let machines = home.join(".praxis").join("machines");
        let machine = fs::read_dir(&machines)
            .and_then(|entries| {
                entries
                    .map(|entry| entry.map(|entry| entry.path()))
                    .collect::<io::Result<Vec<PathBuf>>>()
            })
            .map_err(|e| format!("{}: {e}", machines.display()))
            .and_then(|found| match found.as_slice() {
                [machine] => Ok(machine.clone()),
                others => Err(format!(
                    "{} machines in {}; a run needs exactly one",
                    others.len(),
                    machines.display()
                )),
            })?;
        let runner = Runner {
            holder: env!("CARGO_PKG_NAME").to_owned(),
            limit: LIMIT,
        };
        match command {
            Command::Run(claim) => {
                let end = run::run(&mut conn, &runner, &machine, &claim)?.end;
                Ok((vec![ended(end)], end == End::Answered))
            }
            // The lock is the kernel's, on an open file, so it ends with the
            // drain's process however that ends; `held` keeps it to the end
            // of the drain.
            Command::Work => {
                let path = dir.join("drain");
                let held = File::create(&path)?;
                held.try_lock().map_err(|e| match &e {
                    TryLockError::WouldBlock => {
                        format!("another drain holds {}: {e}", path.display())
                    }
                    TryLockError::Error(_) => format!("{}: {e}", path.display()),
                })?;
                let drained = run::drain(&mut conn, &runner, &machine)?;
                let lines: Vec<String> = drained
                    .iter()
                    .map(|(claim, end)| match end {
                        End::Answered => format!("{claim}: {}, accepted", ended(*end)),
                        End::Unanswered(_) => format!("{claim}: {}", ended(*end)),
                    })
                    .collect();
                Ok((
                    if lines.is_empty() {
                        vec!["nothing runnable".to_owned()]
                    } else {
                        lines
                    },
                    drained.iter().all(|(_, end)| *end == End::Answered),
                ))
            }
        }
    })();
    // The handler returns the exit and its lines, and the lines are written
    // after it (D55).
    let (code, out, err) = ran.map_or_else(
        |e| (ExitCode::FAILURE, String::new(), format!("praxis: {e}\n")),
        |(lines, answered)| {
            (
                if answered {
                    ExitCode::SUCCESS
                } else {
                    ExitCode::FAILURE
                },
                lines.iter().map(|line| format!("{line}\n")).collect(),
                String::new(),
            )
        },
    );
    // Whoever started the run may have gone, a TUI that quit, and taken the
    // pipes' read ends with it; the work is recorded by now, and the exit
    // says the lines went unread.
    io::stdout()
        .write_all(out.as_bytes())
        .and_then(|()| io::stderr().write_all(err.as_bytes()))
        .map_or(ExitCode::FAILURE, |()| code)
}
