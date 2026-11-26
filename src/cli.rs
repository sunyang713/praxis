use praxis_core::{
    Abort, End, Graph, Place, Reason, Term, Worker, assign, at, declare, diff, open, reconcile,
};
use std::collections::BTreeSet;
use std::env;
use std::error::Error;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{Duration, Instant};

const USAGE: &str = "usage: praxis reconcile [--store DIR] [--at EVENT] [--environment ENV] [QUERY]
       praxis diff [--store DIR] [--environment ENV] <earlier event> <later event>
       praxis declare [--store DIR] [--at EVENT] [--me] <machine file or hash>...
       praxis assign [--store DIR] [--at EVENT] <claim> <machine file or hash>";

const LIMIT: Duration = Duration::from_secs(90 * 60);

#[derive(Clone, Debug, Default)]
struct Options {
    store: Option<String>,
    at: Option<String>,
    environment: Option<String>,
    me: Me,
    rest: Vec<String>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Me {
    #[default]
    Absent,
    Among,
}

fn options(args: &[String], parsed: Options) -> Options {
    match args {
        [flag, value, rest @ ..] if flag == "--store" => options(
            rest,
            Options {
                store: Some(value.clone()),
                ..parsed
            },
        ),
        [flag, value, rest @ ..] if flag == "--at" => options(
            rest,
            Options {
                at: Some(value.clone()),
                ..parsed
            },
        ),
        [flag, value, rest @ ..] if flag == "--environment" => options(
            rest,
            Options {
                environment: Some(value.clone()),
                ..parsed
            },
        ),
        [flag, rest @ ..] if flag == "--me" => options(
            rest,
            Options {
                me: Me::Among,
                ..parsed
            },
        ),
        [arg, rest @ ..] => options(
            rest,
            Options {
                rest: parsed.rest.iter().cloned().chain([arg.clone()]).collect(),
                ..parsed
            },
        ),
        [] => parsed,
    }
}

fn statement(graph: &Graph, claim: &str) -> String {
    graph.claims.get(claim).map_or_else(
        || crate::short(claim),
        |parts| String::from_utf8_lossy(&parts.statement).into_owned(),
    )
}

enum Clean {
    Yes,
    No,
}

type Ran = Result<(Vec<String>, Clean), Box<dyn Error>>;

pub fn main(verb: &str, args: &[String]) -> ExitCode {
    let ran = (|| -> Ran {
        let home = PathBuf::from(env::var_os("HOME").ok_or("HOME is not set")?);
        let start = env::current_dir()?;
        let options = options(args, Options::default());
        let mut store = open(options.store.as_deref().map_or(
            Place::Nearest {
                start: &start,
                home: &home,
            },
            |dir| Place::At(Path::new(dir)),
        ))?;
        let parents: Vec<String> = crate::followed(&store, options.at.as_deref(), None)?
            .event
            .into_iter()
            .collect();
        match (verb, options.rest.as_slice()) {
            ("reconcile", rest) => {
                let graph = crate::followed(
                    &store,
                    options.at.as_deref(),
                    options.environment.as_deref(),
                )?;
                let environment = graph
                    .environment
                    .clone()
                    .ok_or("no environment: praxis declare declares one")?;
                let term: Term = match rest {
                    [] => "*".parse()?,
                    [query] => query.parse()?,
                    _ => Err(USAGE)?,
                };
                let done = reconcile(
                    &mut store,
                    graph.event.as_deref(),
                    &environment,
                    &term,
                    &Worker {
                        name: &format!("praxis reconcile {}", std::process::id()),
                        limit: LIMIT,
                        now: Instant::now,
                    },
                )?;
                let after = at(&store, done.event.as_deref(), Some(&environment))?;
                let lines: Vec<String> = done
                    .ended
                    .iter()
                    .map(|run| {
                        format!(
                            "{} {}: {}",
                            crate::label(&after, &run.claim),
                            crate::short(&run.machine),
                            match run.end {
                                End::Answered => "accepted".to_owned(),
                                End::Unanswered(Abort::Exit(code)) => {
                                    format!("exit {code}, not accepted")
                                }
                                End::Unanswered(Abort::Signal(signal)) => {
                                    format!("signal {signal}, no execution")
                                }
                                End::Unanswered(Abort::Timeout(_)) => {
                                    "timed out, no execution".to_owned()
                                }
                            }
                        )
                    })
                    .collect();
                Ok((
                    if lines.is_empty() {
                        vec!["nothing pending".to_owned()]
                    } else {
                        lines
                    }
                    .into_iter()
                    .chain(done.event.iter().map(|event| format!("at {event}")))
                    .collect(),
                    if done.ended.iter().all(|run| run.end == End::Answered) {
                        Clean::Yes
                    } else {
                        Clean::No
                    },
                ))
            }
            ("diff", [earlier, later]) => {
                let environment = options.environment.clone().map_or_else(
                    || crate::followed(&store, Some(later), None).map(|graph| graph.environment),
                    |environment| Ok(Some(environment)),
                )?;
                let earlier = at(&store, Some(earlier), environment.as_deref())?;
                let later = at(&store, Some(later), environment.as_deref())?;
                let violations = diff(&earlier, &later);
                let stated = |claims: &BTreeSet<String>| {
                    claims
                        .iter()
                        .map(|claim| statement(&later, claim))
                        .collect::<BTreeSet<_>>()
                        .into_iter()
                        .collect::<Vec<_>>()
                        .join(" · ")
                };
                let lines: Vec<String> = violations
                    .iter()
                    .filter(|violation| match &violation.reason {
                        Reason::NoLongerFollows => true,
                        Reason::Contradiction { not, .. } => violations
                            .iter()
                            .filter(|other| {
                                matches!(&other.reason, Reason::Contradiction { not: same, .. } if same == not)
                            })
                            .max_by_key(|other| {
                                later.order.iter().position(|id| *id == other.claim)
                            })
                            .is_some_and(|head| head.claim == violation.claim),
                    })
                    .flat_map(|violation| {
                        [
                            format!("violation: {}", statement(&later, &violation.claim)),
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
                Ok(if lines.is_empty() {
                    (vec!["no violations".to_owned()], Clean::Yes)
                } else {
                    (lines, Clean::No)
                })
            }
            ("declare", machines) => {
                let machines = machines
                    .iter()
                    .map(|text| crate::machine(text, &start))
                    .chain(
                        (options.me == Me::Among)
                            .then(|| crate::person(&home).map(praxis_core::Machine::Hash)),
                    )
                    .collect::<Result<Vec<_>, String>>()?;
                Ok((
                    vec![declare(&mut store, &parents, &machines)?.id],
                    Clean::Yes,
                ))
            }
            ("assign", [claim, machine]) => {
                let machine = crate::machine(machine, &start)?;
                Ok((
                    vec![assign(&mut store, &parents, claim, &machine)?.id],
                    Clean::Yes,
                ))
            }
            _ => Err(USAGE.into()),
        }
    })();
    let (code, out, err) = ran.map_or_else(
        |e| (ExitCode::FAILURE, String::new(), format!("praxis: {e}\n")),
        |(lines, clean)| {
            (
                match clean {
                    Clean::Yes => ExitCode::SUCCESS,
                    Clean::No => ExitCode::FAILURE,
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
