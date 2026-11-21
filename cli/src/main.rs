use praxis_core::delegate::{Abort, End};
use praxis_core::run::{self, Runner};
use praxis_core::standing::{self, Reason};
use praxis_core::store;
use std::collections::BTreeSet;
use std::error::Error;
use std::fs::{File, TryLockError};
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::{Duration, Instant};
use std::{env, fs};

const LIMIT: Duration = Duration::from_secs(90 * 60);

const USAGE: &str = "usage: praxis run [--store DIR] <id>\n       praxis work [--store DIR]\n       praxis diff [--store DIR] <earlier seq> <later seq>";

fn main() -> ExitCode {
    let ended = |end: End| match end {
        End::Answered => "accepted".to_owned(),
        End::Unanswered(Abort::Exit(code)) => format!("exit {code}, not accepted"),
        End::Unanswered(Abort::Signal(signal)) => format!("signal {signal}, no execution"),
        End::Unanswered(Abort::Timeout(_)) => "timed out, no execution".to_owned(),
    };
    let ran = (|| -> Result<(Vec<String>, bool), Box<dyn Error>> {
        let home = PathBuf::from(env::var_os("HOME").ok_or("HOME is not set")?);
        let args: Vec<String> = env::args().skip(1).collect();
        let (verb, store, rest) = match args.as_slice() {
            [verb, flag, dir, rest @ ..] if flag == "--store" => {
                Ok((verb.as_str(), Some(PathBuf::from(dir)), rest))
            }
            [verb, rest @ ..] => Ok((verb.as_str(), None, rest)),
            [] => Err(USAGE),
        }?;
        let root = match store {
            Some(dir) => dir,
            None => store::find(&env::current_dir()?, &home),
        };
        let dir = root.join(".praxis");
        fs::create_dir_all(&dir)?;
        let mut conn = store::open(&dir.join("praxis.db"))?;
        let folder = home.join(".praxis").join("machines");
        let machines =
            || store::machines(&folder).map_err(|e| format!("{}: {e}", folder.display()));
        let runner = Runner {
            holder: env!("CARGO_PKG_NAME").to_owned(),
            limit: LIMIT,
            now: Instant::now,
        };
        let log = store::log(&conn)?;
        let graph = standing::at(&log, i64::MAX, &|_| true);
        match (verb, rest) {
            ("run", [name]) => {
                let found = machines()?;
                let machine = match found.values().collect::<Vec<_>>().as_slice() {
                    [machine] => Ok((*machine).clone()),
                    others => Err(format!(
                        "{} machines in {}; a run needs exactly one",
                        others.len(),
                        folder.display()
                    )),
                }?;
                let claim =
                    standing::named(&graph, name).ok_or_else(|| format!("no claim {name}"))?;
                let end = run::run(&mut conn, &runner, &machine, &claim)?.end;
                Ok((vec![ended(end)], end == End::Answered))
            }
            ("work", []) => {
                let found = machines()?;
                let path = dir.join("drain");
                let held = File::create(&path)?;
                held.try_lock().map_err(|e| match &e {
                    TryLockError::WouldBlock => {
                        format!("another drain holds {}: {e}", path.display())
                    }
                    TryLockError::Error(_) => format!("{}: {e}", path.display()),
                })?;
                let ran = run::reconcile(&mut conn, &runner, &found)?;
                let lines: Vec<String> = ran
                    .iter()
                    .map(|ran| {
                        format!(
                            "{} {}: {}",
                            standing::number(&graph, &ran.claim)
                                .map_or_else(|| ran.claim.clone(), |n| format!("px-{n}")),
                            found
                                .get(&ran.machine)
                                .and_then(|path| path.file_name())
                                .map_or_else(
                                    || ran.machine.clone(),
                                    |name| name.to_string_lossy().into_owned()
                                ),
                            ended(ran.end)
                        )
                    })
                    .collect();
                Ok((
                    if lines.is_empty() {
                        vec!["nothing queued".to_owned()]
                    } else {
                        lines
                    },
                    ran.iter().all(|ran| ran.end == End::Answered),
                ))
            }
            ("diff", [earlier, later]) => {
                let later = standing::at(&log, later.parse()?, &|_| true);
                let violations =
                    standing::violations(&standing::at(&log, earlier.parse()?, &|_| true), &later);
                let statement = |claim: &String| {
                    later.claims.get(claim).map_or_else(String::new, |parts| {
                        String::from_utf8_lossy(&parts.statement).into_owned()
                    })
                };
                let stated = |claims: &BTreeSet<String>| {
                    claims
                        .iter()
                        .map(statement)
                        .collect::<BTreeSet<_>>()
                        .into_iter()
                        .collect::<Vec<_>>()
                        .join(" · ")
                };
                let lines: Vec<String> = violations
                    .iter()
                    .filter(|violation| match &violation.reason {
                        Reason::NoLongerFollows => true,
                        Reason::Contradiction { not, .. } => {
                            violations
                                .iter()
                                .filter(|other| {
                                    matches!(&other.reason, Reason::Contradiction { not: same, .. } if same == not)
                                })
                                .max_by_key(|other| standing::number(&later, &other.claim))
                                .is_some_and(|head| head.claim == violation.claim)
                        }
                    })
                    .flat_map(|violation| {
                        [
                            format!("violation: {}", statement(&violation.claim)),
                            match &violation.reason {
                                Reason::NoLongerFollows => "  no longer follows".to_owned(),
                                Reason::Contradiction { with, .. } => {
                                    format!("  cannot stand with: {}", stated(with))
                                }
                            },
                            format!("  cause: {}", stated(&violation.cause)),
                        ]
                    })
                    .collect();
                Ok((
                    if lines.is_empty() {
                        vec!["no violations".to_owned()]
                    } else {
                        lines
                    },
                    violations.is_empty(),
                ))
            }
            _ => Err(USAGE.into()),
        }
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
