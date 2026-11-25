use praxis_core::{Abort, End, Place, Point, at, open, reconcile};
use std::env;
use std::error::Error;
use std::fs::{File, TryLockError};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{Duration, Instant};

const LIMIT: Duration = Duration::from_secs(90 * 60);

pub fn main(args: &[String]) -> ExitCode {
    let ran = (|| -> Result<(Vec<String>, bool), Box<dyn Error>> {
        let home = PathBuf::from(env::var_os("HOME").ok_or("HOME is not set")?);
        let start = env::current_dir()?;
        let mut store = open(match args {
            [] => Ok(Place::Nearest {
                start: &start,
                home: &home,
            }),
            [flag, dir] if flag == "--store" => Ok(Place::At(Path::new(dir))),
            _ => Err("usage: praxis work [--store DIR]"),
        }?)?;
        let path = store.dir.join("drain");
        let held = File::create(&path)?;
        held.try_lock().map_err(|e| match &e {
            TryLockError::WouldBlock => {
                format!("another reconciliation holds {}: {e}", path.display())
            }
            TryLockError::Error(_) => format!("{}: {e}", path.display()),
        })?;
        let ended = reconcile(&mut store, "work", LIMIT, Instant::now)?;
        let graph = at(&store, Point::Live, &|_| true)?;
        let lines: Vec<String> = ended
            .iter()
            .map(|(claim, machine, end)| {
                format!(
                    "{} {}: {}",
                    graph
                        .order
                        .iter()
                        .position(|id| id == claim)
                        .map_or_else(|| claim.clone(), |n| format!("px-{}", n + 1)),
                    graph
                        .machines
                        .get(machine)
                        .and_then(|path| path.file_name())
                        .map_or_else(
                            || machine.clone(),
                            |name| name.to_string_lossy().into_owned()
                        ),
                    match end {
                        End::Answered => "accepted".to_owned(),
                        End::Unanswered(Abort::Exit(code)) => format!("exit {code}, not accepted"),
                        End::Unanswered(Abort::Signal(signal)) => {
                            format!("signal {signal}, no execution")
                        }
                        End::Unanswered(Abort::Timeout(_)) => "timed out, no execution".to_owned(),
                    }
                )
            })
            .collect();
        Ok((
            if lines.is_empty() {
                vec!["nothing queued".to_owned()]
            } else {
                lines
            },
            ended.iter().all(|(_, _, end)| *end == End::Answered),
        ))
    })();
    let (code, out, err) = ran.map_or_else(
        |e| (ExitCode::FAILURE, String::new(), format!("praxis: {e}\n")),
        |(lines, clean)| {
            (
                if clean {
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
