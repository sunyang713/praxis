//! The POSIX interface: arguments in, stdout and an exit code out, over
//! `core` alone (PD9). Its one command, `praxis run [--store DIR] <id>`
//! (PD51), runs the machine on the claim in a process of its own, records
//! the work, and exits, so a run outlives whatever started it. It reads
//! `HOME`, its directory, and its arguments once, here: the store is
//! `--store DIR`'s, or the nearest from here up (PD53), and the machine the
//! one executable in `~/.praxis/machines/` (PD49). It prints how the machine
//! ended, and exits 0 when it answered.

use praxis_core::delegate::{Abort, End};
use praxis_core::run::{self, Runner};
use praxis_core::store;
use std::error::Error;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;
use std::{env, fs};

/// A run's limit (PD46). User, 2026-11-11: "let's cap a run at 90 minutes
/// for now."
const LIMIT: Duration = Duration::from_secs(90 * 60);

fn main() -> ExitCode {
    let ran = (|| -> Result<End, Box<dyn Error>> {
        let home = PathBuf::from(env::var_os("HOME").ok_or("HOME is not set")?);
        let (root, claim) = match env::args().skip(1).collect::<Vec<_>>().as_slice() {
            [command, claim] if command == "run" => {
                Ok((store::find(&env::current_dir()?, &home), claim.clone()))
            }
            [command, flag, dir, claim] if command == "run" && flag == "--store" => {
                Ok((PathBuf::from(dir), claim.clone()))
            }
            _ => Err("usage: praxis run [--store DIR] <id>"),
        }?;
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
        Ok(run::run(&mut conn, &runner, &machine, &claim)?.end)
    })();
    // The handler returns the exit and its lines, and the lines are written
    // after it (D55).
    let (code, out, err) = ran.map_or_else(
        |e| (ExitCode::FAILURE, String::new(), format!("praxis: {e}\n")),
        |end| match end {
            End::Answered => (
                ExitCode::SUCCESS,
                "answered, proved\n".to_owned(),
                String::new(),
            ),
            End::Unanswered(abort) => (
                ExitCode::FAILURE,
                match abort {
                    Abort::Exit(code) => format!("exit {code}, unproved\n"),
                    Abort::Signal(signal) => format!("signal {signal}, unproved\n"),
                    Abort::Timeout(_) => "timed out, unproved\n".to_owned(),
                },
                String::new(),
            ),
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
