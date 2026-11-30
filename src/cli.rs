use praxis_core::{
    At, Cause, Executed, Exit, GRACE, Leased, Machine, Place, Reason, Reconciliation, Refusal,
    Term, assign, diff, execute, lease, open, query,
};
use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::error::Error;
use std::io::{self, Write};
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::SystemTime;

const USAGE: &str = "usage: praxis work [--store DIR] [--tag TAG] [QUERY]
       praxis diff [--store DIR] [--tag TAG] [--with TAG] [<first action> [<second action>]]
       praxis hold [--tag TAG] <machine file or hash>...
       praxis unhold [--tag TAG] <machine file or hash>...
       praxis assign [--store DIR] <claim> <machine file or hash>";

#[derive(Clone, Debug, Default)]
struct Options {
    store: Option<String>,
    tag: Option<String>,
    with: Option<String>,
    rest: Vec<String>,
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
        [flag, value, rest @ ..] if flag == "--tag" => options(
            rest,
            Options {
                tag: Some(value.clone()),
                ..parsed
            },
        ),
        [flag, value, rest @ ..] if flag == "--with" => options(
            rest,
            Options {
                with: Some(value.clone()),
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

fn statement(read: &Reconciliation, claim: &str) -> String {
    read.claims.get(claim).map_or_else(
        || crate::short(claim),
        |parts| {
            if parts.premises.is_empty() {
                String::from_utf8_lossy(&parts.statement).into_owned()
            } else {
                crate::label(read, claim)
            }
        },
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
        let me = crate::person(&home);
        let tag = options.tag.as_deref().unwrap_or(crate::TAG);
        match (verb, options.rest.as_slice()) {
            ("work", rest @ ([] | [_])) => {
                let term: Term = rest.first().map_or("*", String::as_str).parse()?;
                let machines = crate::held(&home, tag, &me)?;
                let worker = format!("praxis work {}", std::process::id());
                let worked = match std::iter::repeat(()).try_fold(
                    Vec::new(),
                    |done: Vec<(String, String, String)>, ()| {
                        let offered = (|| -> Result<_, Box<dyn Error>> {
                            let read = crate::read(&store, &At::Now(SystemTime::now), &machines)?;
                            let named: BTreeSet<String> =
                                query(&read, &term)?.into_iter().collect();
                            let ready = |claim: &String| {
                                named.contains(claim)
                                    && read
                                        .sets
                                        .get("ready")
                                        .is_some_and(|ready| ready.contains(claim))
                            };
                            let next = read
                                .order
                                .iter()
                                .filter(|claim| ready(claim))
                                .flat_map(|claim| {
                                    read.assignment
                                        .iter()
                                        .filter(move |(on, _)| on == claim)
                                        .cloned()
                                })
                                .find(|pair| {
                                    !read.accept.contains(pair)
                                        && !read.reject.contains(pair)
                                        && !read.lease.contains(pair)
                                        && me.as_ref().map(|me| &me.id) != Ok(&pair.1)
                                        && !done.iter().any(|(claim, machine, _)| {
                                            (claim, machine) == (&pair.0, &pair.1)
                                        })
                                });
                            Ok(next.map(|pair| (crate::label(&read, &pair.0), pair)))
                        })();
                        let Some((label, (claim, machine))) = (match offered {
                            Ok(next) => next,
                            Err(e) => return ControlFlow::Break(Err(e)),
                        }) else {
                            return ControlFlow::Break(Ok(done));
                        };
                        let outcome = lease(
                            &mut store,
                            &claim,
                            &machine,
                            &worker,
                            (crate::LIMIT + GRACE) * 2,
                            SystemTime::now,
                        )
                        .and_then(|leased| match leased {
                            Leased::Held(other) => Ok(format!("leased by {other}")),
                            Leased::Token(_) => {
                                match praxis_core::work(&store, &claim, &machine, crate::LIMIT)
                                    .and_then(|ran| {
                                        execute(
                                            &mut store,
                                            &claim,
                                            &Machine::Hash(machine.clone()),
                                            &ran.printed,
                                            crate::LIMIT,
                                            None,
                                        )
                                    }) {
                                    Ok(Executed::Execution {
                                        exit: Exit::Accept, ..
                                    }) => Ok("accepted".to_owned()),
                                    Ok(Executed::Execution {
                                        exit: Exit::Reject, ..
                                    }) => Ok("rejected".to_owned()),
                                    Ok(Executed::NoAnswer(end)) => Ok(format!("no answer, {end}")),
                                    Err(praxis_core::Error::Refused(
                                        refusal @ Refusal::NoBytes(_),
                                    )) => Ok(format!("no answer, {refusal}")),
                                    Err(e) => Err(e),
                                }
                            }
                        });
                        match outcome {
                            Err(e) => ControlFlow::Break(Err(e.into())),
                            Ok(outcome) => ControlFlow::Continue(
                                done.into_iter()
                                    .chain([(
                                        claim,
                                        machine.clone(),
                                        format!("{label} {}: {outcome}", crate::short(&machine)),
                                    )])
                                    .collect(),
                            ),
                        }
                    },
                ) {
                    ControlFlow::Break(worked) => worked,
                    ControlFlow::Continue(done) => Ok(done),
                }?;
                Ok((
                    if worked.is_empty() {
                        vec!["nothing to work".to_owned()]
                    } else {
                        worked.into_iter().map(|(_, _, line)| line).collect()
                    },
                    Clean::Yes,
                ))
            }
            ("diff", actions @ ([] | [_] | [_, _])) => {
                let machines = crate::held(&home, tag, &me)?;
                let wider = options.with.as_deref().map_or_else(
                    || Ok(machines.clone()),
                    |with| crate::held(&home, with, &me).map(|other| &machines | &other),
                )?;
                let first = crate::read(
                    &store,
                    &actions
                        .first()
                        .map_or(At::Now(SystemTime::now), |action| At::Action(action)),
                    &machines,
                )?;
                let second = crate::read(
                    &store,
                    &actions
                        .get(1)
                        .map_or(At::Now(SystemTime::now), |action| At::Action(action)),
                    &wider,
                )?;
                let worse = diff(&first, &second);
                let stated = |claim: &String| {
                    if second.claims.contains_key(claim) {
                        statement(&second, claim)
                    } else {
                        statement(&first, claim)
                    }
                };
                let lines: Vec<String> = worse
                    .iter()
                    .filter(|one| match &one.reason {
                        Reason::NoLongerAccepted => true,
                        Reason::Contradiction { not, .. } => worse
                            .iter()
                            .filter(|other| {
                                matches!(&other.reason, Reason::Contradiction { not: same, .. } if same == not)
                            })
                            .max_by_key(|other| {
                                second.order.iter().position(|id| *id == other.claim)
                            })
                            .is_some_and(|shown| shown.claim == one.claim),
                    })
                    .flat_map(|one| {
                        let causes: BTreeMap<String, BTreeSet<String>> = one
                            .cause
                            .iter()
                            .map(|cause| match cause {
                                Cause::Revision { revision, .. } => (stated(revision), None),
                                Cause::Execution { claim, machine }
                                | Cause::Machine { claim, machine } => {
                                    (stated(claim), Some(crate::short(machine)))
                                }
                            })
                            .fold(BTreeMap::new(), |causes, (claim, machine)| {
                                let machines: BTreeSet<String> = causes
                                    .get(&claim)
                                    .into_iter()
                                    .flatten()
                                    .cloned()
                                    .chain(machine)
                                    .collect();
                                causes.into_iter().chain([(claim, machines)]).collect()
                            });
                        [
                            stated(&one.claim),
                            match &one.reason {
                                Reason::NoLongerAccepted => "  no longer follows".to_owned(),
                                Reason::Contradiction { with, .. } => format!(
                                    "  cannot stand with: {}",
                                    with.iter().map(stated).collect::<Vec<_>>().join(" · ")
                                ),
                            },
                            format!(
                                "  cause: {}",
                                causes
                                    .iter()
                                    .map(|(claim, machines)| if machines.is_empty() {
                                        claim.clone()
                                    } else {
                                        format!(
                                            "{claim} (accepted by {})",
                                            machines.iter().cloned().collect::<Vec<_>>().join(", ")
                                        )
                                    })
                                    .collect::<Vec<_>>()
                                    .join(" · ")
                            ),
                        ]
                    })
                    .collect();
                Ok(if lines.is_empty() {
                    (vec!["nothing made worse".to_owned()], Clean::Yes)
                } else {
                    (lines, Clean::No)
                })
            }
            ("hold" | "unhold", texts @ [_, ..]) => {
                let named: BTreeSet<String> = texts
                    .iter()
                    .map(|text| crate::machine(text, &start).map(|machine| crate::id(&machine)))
                    .collect::<Result<_, String>>()?;
                let before = crate::held(&home, tag, &me)?;
                let after = if verb == "hold" {
                    &before | &named
                } else {
                    &before - &named
                };
                crate::hold(&home, tag, &after)?;
                Ok((after.into_iter().collect(), Clean::Yes))
            }
            ("assign", [claim, machine]) => {
                let machine = crate::machine(machine, &start)?;
                let wrote = crate::by(&me?, |by| assign(&mut store, claim, &machine, by))?;
                Ok((vec![wrote.id], Clean::Yes))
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
