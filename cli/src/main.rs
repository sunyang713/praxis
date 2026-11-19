use praxis_core::delegate::{Abort, End};
use praxis_core::run::{self, Runner};
use praxis_core::store;
use std::error::Error;
use std::fs::{File, TryLockError};
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::{Duration, Instant};
use std::{env, fs};

const LIMIT: Duration = Duration::from_secs(90 * 60);

const USAGE: &str = "usage: praxis run [--store DIR] <id>\n       praxis work [--store DIR]";

enum Command {
    Run(String),
    Work,
}

fn main() -> ExitCode {
    let ended = |end: End| match end {
        End::Answered => "answered, proved".to_owned(),
        End::Unanswered(Abort::Exit(code)) => format!("exit {code}, unproved"),
        End::Unanswered(Abort::Signal(signal)) => format!("signal {signal}, unproved"),
        End::Unanswered(Abort::Timeout(_)) => "timed out, unproved".to_owned(),
    };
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
            now: Instant::now,
        };
        match command {
            Command::Run(claim) => {
                let end = run::run(&mut conn, &runner, &machine, &claim)?.end;
                Ok((vec![ended(end)], end == End::Answered))
            }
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
    io::stdout()
        .write_all(out.as_bytes())
        .and_then(|()| io::stderr().write_all(err.as_bytes()))
        .map_or(ExitCode::FAILURE, |()| code)
}
