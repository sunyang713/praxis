use praxis_core::{
    Cause, Claim, Exit, Reason, Term, View, action, claim, context, diff, discover, last, open,
    query, sign,
};
use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::error::Error;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[derive(Clone, Debug, Default)]
struct Options {
    store: Option<String>,
    key: Option<String>,
    view: Option<String>,
    with: Option<String>,
    narrow: Option<String>,
    name: Option<String>,
    premises: Vec<String>,
    conclusion: Option<String>,
    remove: bool,
    rest: Vec<String>,
}

fn options(args: &[String], parsed: Options) -> Result<Options, String> {
    match args {
        [flag, value, rest @ ..] if flag == "--store" => options(
            rest,
            Options {
                store: Some(value.clone()),
                ..parsed
            },
        ),
        [flag, value, rest @ ..] if flag == "--key" => options(
            rest,
            Options {
                key: Some(value.clone()),
                ..parsed
            },
        ),
        [flag, value, rest @ ..] if flag == "--view" => options(
            rest,
            Options {
                view: Some(value.clone()),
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
        [flag, value, rest @ ..] if flag == "--narrow" => options(
            rest,
            Options {
                narrow: Some(value.clone()),
                ..parsed
            },
        ),
        [flag, value, rest @ ..] if flag == "--name" => options(
            rest,
            Options {
                name: Some(value.clone()),
                ..parsed
            },
        ),
        [flag, value, rest @ ..] if flag == "--premise" => options(
            rest,
            Options {
                premises: parsed
                    .premises
                    .iter()
                    .cloned()
                    .chain([value.clone()])
                    .collect(),
                ..parsed
            },
        ),
        [flag, value, rest @ ..] if flag == "--conclusion" => options(
            rest,
            Options {
                conclusion: Some(value.clone()),
                ..parsed
            },
        ),
        [flag, rest @ ..] if flag == "--remove" => options(
            rest,
            Options {
                remove: true,
                ..parsed
            },
        ),
        [flag, rest @ ..] if flag == "--" => Ok(Options {
            rest: parsed.rest.iter().chain(rest).cloned().collect(),
            ..parsed
        }),
        [flag, ..] if flag.len() > 1 && flag.starts_with('-') => Err(format!(
            "no option {flag}; put `--` before a statement that begins with `-`\n{}",
            crate::manual::usage().trim_end()
        )),
        [arg, rest @ ..] => options(
            rest,
            Options {
                rest: parsed.rest.iter().cloned().chain([arg.clone()]).collect(),
                ..parsed
            },
        ),
        [] => Ok(parsed),
    }
}

fn statement(read: &View, claim: &str) -> String {
    read.claims.get(claim).map_or_else(
        || crate::abbrev(claim),
        |entry| {
            if entry.premises.is_empty() {
                crate::first_line(&entry.statement)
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
        let temporary = env::temp_dir();
        let usage = crate::manual::usage().trim_end().to_owned();
        if args
            .iter()
            .take_while(|arg| *arg != "--")
            .any(|arg| arg == "--help" || arg == "-h")
        {
            return Ok((vec![usage], Clean::Yes));
        }
        let options = options(args, Options::default())?;
        let place = options.store.as_deref().map_or_else(
            || match verb {
                "init" => start.as_path(),
                _ => discover(&start, &home),
            },
            Path::new,
        );
        let found = place.join(".praxis").join("praxis.db").is_file();
        let opened = || open(place);
        let me = options.key.as_deref().map_or_else(
            || crate::person(&home),
            |file| crate::from_key(&start.join(file)),
        );
        let view = options.view.as_deref().unwrap_or(crate::FIRST_VIEW);
        let installed = crate::machines(&env::current_exe()?)?;
        let mut told = |line: &str, trace: &str| {
            let mut out = io::stdout().lock();
            out.write_all(format!("{line}\n").as_bytes())
                .and_then(|()| out.flush())
                .and_then(|()| match trace {
                    "" => Ok(()),
                    trace => io::stderr().write_all(format!("{trace}\n").as_bytes()),
                })
        };
        match (verb, options.rest.as_slice()) {
            ("init", []) => {
                let folder = std::fs::canonicalize(&opened()?.dir)?;
                Ok((
                    vec![if found {
                        format!("found a store in {}; nothing changed", folder.display())
                    } else {
                        format!("made a store in {}", folder.display())
                    }],
                    Clean::Yes,
                ))
            }
            ("claim", rest) => {
                let mut store = opened()?;
                let entry = match (
                    rest,
                    options.premises.is_empty() && options.conclusion.is_none(),
                ) {
                    ([statement], _) => Ok(statement.clone().into_bytes()),
                    ([], true) => io::Read::bytes(io::stdin().lock())
                        .collect::<io::Result<Vec<u8>>>()
                        .map_err(Into::into),
                    ([], false) => Ok(Vec::new()),
                    _ => Err::<Vec<u8>, Box<dyn Error>>(usage.clone().into()),
                }
                .map(|statement| Claim {
                    statement,
                    premises: options.premises.iter().cloned().collect(),
                    conclusion: options.conclusion.clone(),
                })?;
                let made = crate::by(&me?, |by| claim(&mut store, &entry, by))?;
                Ok((vec![made], Clean::Yes))
            }
            ("run", [name] | [name, _]) => {
                let mut store = opened()?;
                let agent = me.clone()?;
                let (machine, bytes) = match options.rest.get(1) {
                    Some(text) => crate::chosen(&home, &me, text, &start)?,
                    None => (agent.id.clone(), agent.bytes.clone()),
                };
                let read = crate::read(
                    &store,
                    &last(&store)?,
                    &crate::trusted(&home, view, &me)?,
                )?;
                let on = crate::named(&read, name)?;
                let terminal = crate::work::terminal()?;
                let (ended, trace) = crate::ran(
                    &mut store,
                    &read,
                    &on,
                    (&machine, &bytes),
                    &crate::Agent {
                        me: &agent,
                        terminal: terminal.as_ref(),
                        temporary: &temporary,
                    },
                )?;
                crate::told(
                    &mut told,
                    &format!("{} {}", crate::label(&read, &on), crate::abbrev(&machine)),
                    ended,
                    &trace,
                )?;
                Ok((
                    Vec::new(),
                    match ended {
                        crate::Ended::Signed(_) => Clean::Yes,
                        crate::Ended::Unchecked
                        | crate::Ended::Failed(_)
                        | crate::Ended::Already => Clean::No,
                    },
                ))
            }
            ("context", [name]) => {
                let store = opened()?;
                let read = crate::read(
                    &store,
                    &last(&store)?,
                    &crate::trusted(&home, view, &me)?,
                )?;
                let mut out = io::stdout().lock();
                out.write_all(
                    &context(&read, &crate::named(&read, name)?)
                        .ok_or_else(|| format!("no claim {name}"))?,
                )
                .and_then(|()| out.flush())?;
                Ok((Vec::new(), Clean::Yes))
            }
            ("sign", [name, machine, code]) => {
                let mut store = opened()?;
                let on = crate::named(
                    &crate::read(
                        &store,
                        &last(&store)?,
                        &crate::trusted(&home, view, &me)?,
                    )?,
                    name,
                )?;
                let exit = match code.as_str() {
                    "0" => Ok(Exit::Proved),
                    "1" => Ok(Exit::NotProved),
                    other => Err(format!(
                        "{other:?} is no exit that a sign records: name 0 for proved or 1 for \
                         not proved"
                    )),
                }?;
                Ok((
                    vec![crate::by(&me?, |by| sign(&mut store, &on, machine, exit, by))?],
                    Clean::Yes,
                ))
            }
            ("view goal" | "view aside", names @ [_, ..]) => {
                let store = opened()?;
                let before = crate::trusted(&home, view, &me)?;
                let read = crate::read(&store, &last(&store)?, &before)?;
                let claims: BTreeSet<String> = names
                    .iter()
                    .map(|name| crate::named(&read, name))
                    .collect::<Result<_, _>>()?;
                let named = if verb == "view goal" {
                    crate::Trusted {
                        goals: claims,
                        ..crate::Trusted::default()
                    }
                } else {
                    crate::Trusted {
                        aside: claims,
                        ..crate::Trusted::default()
                    }
                };
                let after = if options.remove {
                    crate::parted(&before, &named)
                } else {
                    crate::joined(&before, &named)
                };
                crate::trust(&home, view, &after)?;
                Ok((crate::lines(&after), Clean::Yes))
            }
            ("view order", machines) => {
                let before = crate::trusted(&home, view, &me)?;
                let order: Vec<String> = machines
                    .iter()
                    .map(|text| {
                        crate::chosen(&home, &me, text, &start)
                            .and_then(|(_, bytes)| crate::keep(&home, &bytes))
                    })
                    .collect::<Result<_, _>>()?;
                let after = if options.remove || !order.is_empty() {
                    crate::Trusted { order, ..before }
                } else {
                    before
                };
                crate::trust(&home, view, &after)?;
                Ok((crate::lines(&after), Clean::Yes))
            }
            ("query", [text]) => {
                let store = opened()?;
                let read = crate::read(
                    &store,
                    &last(&store)?,
                    &crate::trusted(&home, view, &me)?,
                )?;
                Ok((
                    query(&read, &text.parse::<Term>()?)?
                        .iter()
                        .map(|id| crate::listed(&read, id))
                        .collect(),
                    Clean::Yes,
                ))
            }
            ("work", rest @ ([] | [_])) => {
                let mut store = opened()?;
                let term: Term = rest.first().map_or("*", String::as_str).parse()?;
                let terminal = crate::work::terminal()?;
                let choices = crate::trusted(&home, view, &me)?;
                let order = crate::ordered(&home, &me, &choices, &installed)?;
                if order.is_empty() {
                    return Err(format!(
                        "the machine order of the named view {view} is empty, and {} contains \
                         none of {}: set the order with `praxis view order <machine file>...`",
                        installed.display(),
                        crate::ORDER.join(", ")
                    )
                    .into());
                }
                let worked = crate::worked(
                    &mut store,
                    &choices,
                    &order,
                    &term,
                    &crate::Agent {
                        me: &me.clone()?,
                        terminal: terminal.as_ref(),
                        temporary: &temporary,
                    },
                    &mut told,
                )?;
                Ok((
                    match worked {
                        0 => vec!["nothing to work".to_owned()],
                        _ => Vec::new(),
                    },
                    Clean::Yes,
                ))
            }
            ("diff", actions @ ([] | [_] | [_, _])) => {
                let store = opened()?;
                let trusted = crate::trusted(&home, view, &me)?;
                let wider = options.with.as_deref().map_or_else(
                    || Ok(trusted.clone()),
                    |with| {
                        crate::trusted(&home, with, &me)
                            .map(|other| crate::joined(&trusted, &other))
                    },
                )?;
                let read = |given: Option<&String>,
                            trusted: &crate::Trusted|
                 -> Result<View, Box<dyn Error>> {
                    match given {
                        None => crate::read(&store, &last(&store)?, trusted),
                        Some(prefix) => crate::read(
                            &store,
                            &BTreeSet::from([action(&store, prefix)?]),
                            trusted,
                        ),
                    }
                };
                let first = read(actions.first(), &trusted)?;
                let second = read(actions.get(1), &wider)?;
                let narrowed: Term = options.narrow.as_deref().unwrap_or("*").parse()?;
                let chosen: BTreeSet<String> = query(&first, &narrowed)?
                    .into_iter()
                    .chain(query(&second, &narrowed)?)
                    .collect();
                let worse: Vec<_> = diff(&first, &second)
                    .into_iter()
                    .filter(|one| chosen.contains(&one.claim))
                    .collect();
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
                                Cause::Aside { claim } => (stated(claim), None),
                                Cause::Sign { claim, machine }
                                | Cause::Machine { claim, machine }
                                | Cause::Key { claim, machine, .. } => {
                                    (stated(claim), Some(crate::abbrev(machine)))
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
                                Reason::NoLongerAccepted => "  no longer derived".to_owned(),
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
                            format!(
                                "  provenance: {}",
                                match &one.reason {
                                    Reason::NoLongerAccepted => &first,
                                    Reason::Contradiction { .. } => &second,
                                }
                                .order
                                .iter()
                                .filter(|claim| {
                                    one.provenance.accepts.iter().any(|(on, _)| on == *claim)
                                })
                                .map(|claim| format!(
                                    "{} (accepted by {})",
                                    stated(claim),
                                    one.provenance
                                        .accepts
                                        .iter()
                                        .filter(|(on, _)| on == claim)
                                        .map(|(_, machine)| crate::abbrev(machine))
                                        .collect::<Vec<_>>()
                                        .join(", ")
                                ))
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
            ("view trust", texts @ [_, ..]) => {
                let members = texts
                    .iter()
                    .try_fold(crate::Trusted::default(), |named, text| {
                        crate::member(text, &start).map(|member| crate::joined(&named, &member))
                    })?;
                let named = match (options.name.as_deref().map(str::trim), options.remove, texts) {
                    (None, ..) => Ok(members),
                    (Some(noun), false, [_]) if !noun.is_empty() && !noun.contains('\n') => {
                        Ok(crate::Trusted {
                            names: members
                                .machines
                                .iter()
                                .chain(&members.keys)
                                .map(|id| (id.clone(), noun.to_owned()))
                                .collect(),
                            ..members
                        })
                    }
                    (Some(_), ..) => Err(
                        "--name gives one machine or one key that praxis view trust adds a name, \
                         a noun phrase on one line: praxis view trust --name NOUN <machine or key>"
                            .to_owned(),
                    ),
                }?;
                let before = crate::trusted(&home, view, &me)?;
                let after = if options.remove {
                    crate::parted(&before, &named)
                } else {
                    crate::joined(&before, &named)
                };
                crate::trust(&home, view, &after)?;
                Ok((crate::lines(&after), Clean::Yes))
            }
            _ => Err(usage.into()),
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
