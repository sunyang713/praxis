use praxis_core::{Place, Point, Reason, at, diff, enqueue, open};
use std::collections::BTreeSet;
use std::env;
use std::error::Error;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str = "usage: praxis enqueue [--store DIR] <claim>\n       praxis diff [--store DIR] <earlier seq> <later seq>";

pub fn main(verb: &str, args: &[String]) -> ExitCode {
    let ran = (|| -> Result<(Vec<String>, bool), Box<dyn Error>> {
        let home = PathBuf::from(env::var_os("HOME").ok_or("HOME is not set")?);
        let start = env::current_dir()?;
        let (place, rest) = match args {
            [flag, dir, rest @ ..] if flag == "--store" => (Place::At(Path::new(dir)), rest),
            rest => (
                Place::Nearest {
                    start: &start,
                    home: &home,
                },
                rest,
            ),
        };
        let mut store = open(place)?;
        match (verb, rest) {
            ("enqueue", [claim]) => {
                let machines = at(&store, Point::Live, &|_| true)?.machines;
                if machines.is_empty() {
                    Err(format!(
                        "no machine in {} to queue for",
                        store.dir.join("machines").display()
                    ))?;
                }
                enqueue(
                    &mut store,
                    &machines
                        .keys()
                        .map(|machine| (claim.clone(), machine.clone()))
                        .collect::<Vec<_>>(),
                )?;
                Ok((Vec::new(), true))
            }
            ("diff", [earlier, later]) => {
                let earlier = at(&store, Point::At(earlier.parse()?), &|_| true)?;
                let later = at(&store, Point::At(later.parse()?), &|_| true)?;
                let violations = diff(&earlier, &later);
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
                                .max_by_key(|other| {
                                    later.order.iter().position(|id| *id == other.claim)
                                })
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
