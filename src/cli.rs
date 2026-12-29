use praxis_core::{
    Cause, Claim, Reason, Term, View, action, claim, context, diff, discover, entries, last,
    open, query, sign,
};
use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::error::Error;
use std::fs::OpenOptions;
use std::io::{self, Write};
use std::os::fd::AsRawFd;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

#[derive(Clone, Debug, Default)]
struct Options {
    store: Option<String>,
    key: Option<String>,
    view: Option<String>,
    with: Option<String>,
    narrow: Option<String>,
    premises: Vec<String>,
    conclusion: Vec<String>,
    remove: Vec<String>,
    rest: Vec<String>,
    to: Vec<String>,
    full: Vec<String>,
    limit: String,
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
        [flag, value, rest @ ..] if ["--to".to_owned()].contains(flag) => options(
            rest,
            Options {
                to: parsed.to.iter().cloned().chain([value.clone()]).collect(),
                ..parsed
            },
        ),
        [flag, rest @ ..] if ["--full".to_owned()].contains(flag) => options(
            rest,
            Options {
                full: vec![flag.clone()],
                ..parsed
            },
        ),
        [flag, value, rest @ ..] if ["--limit".to_owned()].contains(flag) => options(
            rest,
            Options {
                limit: value.clone(),
                ..parsed
            },
        ),
        [flag, value, rest @ ..] if flag == "--conclusion" => options(
            rest,
            Options {
                conclusion: vec![value.clone()],
                ..parsed
            },
        ),
        [flag, rest @ ..] if flag == "--remove" => options(
            rest,
            Options {
                remove: vec![flag.clone()],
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

pub fn main(
    verb: &str,
    args: &[String],
    disk: crate::choices::Disk<'_>,
    lease: crate::run::Lease<'_>,
    pair: &dyn Fn(&std::path::Path, &[u8]) -> (String, String),
    limit: &(Vec<Duration>, String),
) -> ExitCode {
    let ran = (|| -> Ran {
        let start = env::current_dir()?;
        let usage = crate::manual::usage().trim_end().to_owned();
        if args
            .iter()
            .take_while(|arg| *arg != "--")
            .any(|arg| arg == "--help" || arg == "-h")
        {
            return Ok((vec![usage], Clean::Yes));
        }
        let options = options(args, Options::default())?;
        let named: Vec<PathBuf> = match &options.store {
            Some(dir) => vec![start.join(dir)],
            None => Vec::new(),
        };
        let (held, lacking): (PathBuf, Vec<String>) = match verb {
            "init" => (
                named.iter().cloned().chain([start.clone()]).next().unwrap(),
                Vec::new(),
            ),
            _ => discover(
                &start,
                &named,
                |dir| (dir.to_owned(), Vec::new()),
                |said| (start.clone(), vec![said]),
            ),
        };
        let place = held.as_path();
        let found = place.join(".praxis").join("praxis.db").is_file();
        let opened = || open(place);
        let me = crate::signer(
            place,
            options.key.as_deref().unwrap_or_default(),
            disk,
            Ok,
            Err,
        );
        let view = options.view.as_deref().unwrap_or(crate::FIRST_VIEW);
        let told = |line: &str, trace: &str| {
            let mut out = io::stdout().lock();
            out.write_all(format!("{line}\n").as_bytes())
                .and_then(|()| out.flush())
                .and_then(|()| match trace {
                    "" => Ok(()),
                    trace => io::stderr().write_all(format!("{trace}\n").as_bytes()),
                })
        };
        match (verb, options.rest.as_slice()) {
            _ if !lacking.is_empty() => {
                Err(Box::<dyn Error>::from(lacking.into_iter().next().unwrap()))
            }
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
                let stated: Result<Vec<u8>, Box<dyn Error>> = match (
                    rest,
                    options.premises.is_empty() && options.conclusion.is_empty(),
                ) {
                    ([statement], _) => Ok(statement.clone().into_bytes()),
                    ([], true) => io::Read::bytes(io::stdin().lock())
                        .collect::<io::Result<Vec<u8>>>()
                        .map_err(Into::into),
                    ([], false) => Ok(Vec::new()),
                    _ => Err::<Vec<u8>, Box<dyn Error>>(usage.clone().into()),
                };
                match stated {
                    Ok(statement) => {
                        let entry = Claim {
                            statement,
                            premises: options.premises.iter().cloned().collect(),
                            conclusion: match options.conclusion.as_slice() {
                                [given, ..] => Some(given.clone()),
                                [] => None,
                            },
                        };
                        let made = crate::by(&me?, |by| claim(&mut store, &entry, by))?;
                        Ok((vec![made], Clean::Yes))
                    }
                    Err(e) => Err(e),
                }
            }
            ("context", [name]) => {
                let store = opened()?;
                let read = crate::read(&store, &last(&store)?, &crate::trusted(place, view)?)?;
                let mut out = io::stdout().lock();
                out.write_all(
                    &context(&read, &crate::named(&read, name)?)
                        .ok_or_else(|| format!("no claim {name}"))?,
                )
                .and_then(|()| out.flush())?;
                Ok((Vec::new(), Clean::Yes))
            }
            ("sign", [name, code]) => {
                let mut store = opened()?;
                let on = crate::named(
                    &crate::read(&store, &last(&store)?, &crate::trusted(place, view)?)?,
                    name,
                )?;
                let exits: Vec<u8> = match code.as_str() {
                    "0" => vec![0x00],
                    "1" => vec![0x01],
                    _ => Vec::new(),
                };
                match exits.as_slice() {
                    &[exit] => Ok((
                        vec![crate::by(&me?, |by| sign(&mut store, &on, exit, by))?],
                        Clean::Yes,
                    )),
                    _ => Err(Box::<dyn Error>::from(format!(
                        "{code:?} is no exit that a sign records: name 0 for proved, or 1 for \
                         not proved"
                    ))),
                }
            }
            ("view goal" | "view aside", names @ [_, ..]) => {
                let store = opened()?;
                let before = crate::trusted(place, view)?;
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
                let after = match options.remove.as_slice() {
                    [_, ..] => crate::parted(&before, &named),
                    [] => crate::joined(&before, &named),
                };
                crate::trust(place, view, &after)?;
                Ok((crate::lines(&after), Clean::Yes))
            }
            ("view assign" | "view machine", texts @ [_, ..]) => {
                let named: Result<crate::Trusted, String> = match (
                    verb,
                    texts,
                    options.remove.as_slice(),
                ) {
                    ("view machine", [key, hash], _) => Ok(crate::Trusted {
                        machines: BTreeMap::from([(key.clone(), hash.clone())]),
                        ..crate::Trusted::default()
                    }),
                    ("view machine", _, _) => Err(usage.clone()),
                    (_, [key, text], []) => crate::key_of(
                        place,
                        &start,
                        key,
                        disk,
                        pair,
                        |key| match <Term as std::str::FromStr>::from_str(text) {
                            Ok(term) => Ok(crate::Trusted {
                                assigned: BTreeMap::from([(key, term.to_string())]),
                                ..crate::Trusted::default()
                            }),
                            Err(e) => Err(format!(
                                "{text:?} is no query: {e}. praxis view assign takes one key and \
                                 one query, as in `praxis view assign KEY '*'`"
                            )),
                        },
                        Err,
                    ),
                    (_, _, []) => Err(
                        "praxis view assign takes one key and one query, as in `praxis view \
                         assign KEY '*'`, and with --remove it takes keys and no query"
                            .to_owned(),
                    ),
                    (_, keys, [_, ..]) => crate::keys_of(
                        place,
                        &start,
                        keys,
                        disk,
                        pair,
                        |keys| {
                            Ok(crate::Trusted {
                                assigned: keys
                                    .into_iter()
                                    .map(|key| (key, "*".to_owned()))
                                    .collect(),
                                ..crate::Trusted::default()
                            })
                        },
                        Err,
                    ),
                };
                match (named, crate::trusted(place, view)) {
                    (Ok(named), Ok(before)) => {
                        let after = match options.remove.as_slice() {
                            [_, ..] => crate::parted(&before, &named),
                            [] => crate::joined(&before, &named),
                        };
                        match crate::trust(place, view, &after) {
                            Ok(()) => Ok((crate::lines(&after), Clean::Yes)),
                            Err(why) => Err(Box::<dyn Error>::from(why)),
                        }
                    }
                    (Err(why), _) | (Ok(_), Err(why)) => Err(Box::<dyn Error>::from(why)),
                }
            }
            ("log", []) => match &options.view {
                None => match opened() {
                    Ok(store) => match entries(&store) {
                        Ok(log) => Ok((
                            match options.full.as_slice() {
                                [_, ..] => {
                                    let name = |id: &str| id.to_owned();
                                    crate::logged(&log, &name, &name)
                                }
                                [] => {
                                    let pool: Vec<&String> = log
                                        .actions
                                        .iter()
                                        .flat_map(|action| [&action.id, &action.key])
                                        .chain(log.claims.keys())
                                        .collect::<BTreeSet<_>>()
                                        .into_iter()
                                        .collect();
                                    let names: BTreeMap<String, String> = (8..=64_usize)
                                        .rev()
                                        .flat_map(|digits| {
                                            let cut: Vec<String> = pool
                                                .iter()
                                                .map(|name| format!("{name:.digits$}"))
                                                .collect();
                                            let repeated: BTreeSet<String> = cut
                                                .iter()
                                                .zip(cut.iter().skip(1))
                                                .filter(|(one, next)| [*one].contains(next))
                                                .map(|(one, _)| one.clone())
                                                .collect();
                                            pool.iter()
                                                .map(|name| (*name).clone())
                                                .zip(cut)
                                                .filter(|(_, prefix)| !repeated.contains(prefix))
                                                .collect::<Vec<_>>()
                                        })
                                        .collect();
                                    let id = |name: &str| match names.get(name) {
                                        Some(digits) => digits.clone(),
                                        None => crate::abbrev(name),
                                    };
                                    crate::logged(&log, &id, &|claim: &str| {
                                        match log.numbers.get(claim) {
                                            Some(number) => format!("px-{number}"),
                                            None => id(claim),
                                        }
                                    })
                                }
                            },
                            Clean::Yes,
                        )),
                        Err(e) => Err(Box::<dyn Error>::from(e)),
                    },
                    Err(e) => Err(Box::<dyn Error>::from(e)),
                },
                Some(_) => Err(Box::<dyn Error>::from(usage.clone())),
            },
            ("query", [text]) => {
                let store = opened()?;
                let read = crate::read(&store, &last(&store)?, &crate::trusted(place, view)?)?;
                Ok((
                    query(&read, &text.parse::<Term>()?)?
                        .iter()
                        .map(|id| crate::listed(&read, id))
                        .collect(),
                    Clean::Yes,
                ))
            }
            ("work", queries) => {
                let fed: Vec<(Vec<Claim>, String)> = queries
                    .iter()
                    .map(|text| match text.as_str() {
                        "-" => {
                            let entry = Claim {
                                statement: disk(&PathBuf::from("/dev/stdin"))
                                    .0
                                    .into_iter()
                                    .next()
                                    .unwrap(),
                                ..Claim::default()
                            };
                            let term = format!("\"{}\"", entry.id());
                            (vec![entry], term)
                        }
                        _ => (Vec::new(), text.clone()),
                    })
                    .collect();
                let given: Vec<Claim> = fed.iter().flat_map(|(given, _)| given.clone()).collect();
                let queries: Vec<String> = fed.into_iter().map(|(_, term)| term).collect();
                let opened = || match opened() {
                    Ok(store) => Ok(praxis_core::Store {
                        given: given.clone(),
                        ..store
                    }),
                    Err(e) => Err(e),
                };
                let store = opened()?;
                let terms = queries
                    .iter()
                    .map(|text| text.parse::<Term>())
                    .collect::<Result<Vec<_>, _>>()?;
                let choices = crate::trusted(place, view)?;
                let within: Result<Duration, String> =
                    match (options.limit.as_str(), limit.0.as_slice()) {
                        ("", _) => Ok(crate::run::LIMIT),
                        (_, [given, ..]) => Ok(*given),
                        (_, []) => Err(limit.1.clone()),
                    };
                match (within, crate::assigned(place, &choices, disk, Ok, Err)?.as_slice()) {
                    (Ok(limit), named @ [_, ..]) => {
                        let terminal = match OpenOptions::new().read(true).write(true).open("/dev/tty") {
                            Ok(tty) => {
                                Ok((unsafe { libc::tcgetpgrp(tty.as_raw_fd()) == libc::getpgrp() }).then_some(tty))
                            }
                            Err(e) if matches!(e.raw_os_error(), Some(libc::ENXIO | libc::ENOTTY)) => Ok(None),
                            Err(e) => Err(e),
                        };
                        match terminal {
                            Ok(terminal) => crate::run::worked(
                                store,
                                &|| (vec![choices.clone()], String::new()),
                                view,
                                &terms,
                                named,
                                &match terminal {
                                    Some(tty) => vec![tty],
                                    None => Vec::new(),
                                },
                                limit,
                                disk,
                                lease,
                                &|line, traced| match told(line, traced) {
                                    Ok(()) => Vec::new(),
                                    Err(e) => vec![e.to_string()],
                                },
                                |count| {
                                    Ok((
                                        match count {
                                            0 => vec!["nothing to work".to_owned()],
                                            _ => Vec::new(),
                                        },
                                        Clean::Yes,
                                    ))
                                },
                                |why| Err(Box::<dyn Error>::from(why)),
                            ),
                            Err(e) => Err(Box::<dyn Error>::from(e)),
                        }
                    }
                    (Ok(_), []) => Ok((Vec::new(), Clean::Yes)),
                    (Err(why), _) => Err(Box::<dyn Error>::from(why)),
                }
            }
            ("diff", actions @ ([] | [_] | [_, _])) => {
                let store = opened()?;
                let trusted = crate::trusted(place, view)?;
                let wider = options.with.as_deref().map_or_else(
                    || Ok(trusted.clone()),
                    |with| crate::trusted(place, with).map(|other| crate::joined(&trusted, &other)),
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
                                Cause::Sign { claim, key } | Cause::Key { claim, key } => {
                                    (stated(claim), Some(crate::abbrev(key)))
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
                let named = match crate::keys_of(place, &start, texts, disk, pair, Ok, Err) {
                    Ok(keys) => crate::Trusted {
                        keys: keys.into_iter().collect(),
                        ..crate::Trusted::default()
                    },
                    Err(why) => return Err(Box::<dyn Error>::from(why)),
                };
                let before = crate::trusted(place, view)?;
                let found: Vec<(Vec<String>, Vec<String>)> = match options.to.as_slice() {
                    names @ [_, ..] => match opened() {
                        Ok(store) => names
                            .iter()
                            .map(|name| match action(&store, name) {
                                Ok(id) => (vec![id], Vec::new()),
                                Err(e) => (Vec::new(), vec![e.to_string()]),
                            })
                            .collect(),
                        Err(e) => vec![(Vec::new(), vec![e.to_string()])],
                    },
                    [] => Vec::new(),
                };
                let limit: BTreeSet<String> =
                    found.iter().flat_map(|(ids, _)| ids.clone()).collect();
                let unfound: Vec<String> = found.into_iter().flat_map(|(_, whys)| whys).collect();
                let planned = match (
                    unfound.into_iter().next(),
                    options.remove.as_slice(),
                    limit.is_empty(),
                ) {
                    (Some(why), _, _) => Err(why),
                    (None, [_, ..], false) => Err(
                        "--to gives the limit of a key that praxis view trust adds, and \
                         --remove removes a key's trust with its limit: run praxis view trust \
                         --remove <key> without --to"
                            .to_owned(),
                    ),
                    (None, [_, ..], true) => Ok(crate::parted(&before, &named)),
                    (None, [], _) => {
                        let joined = crate::joined(&before, &named);
                        Ok(crate::Trusted {
                            limits: named
                                .keys
                                .iter()
                                .flat_map(|key| {
                                    limit.iter().map(move |id| (key.clone(), id.clone()))
                                })
                                .chain(joined.limits.iter().cloned())
                                .collect(),
                            ..joined
                        })
                    }
                };
                match planned {
                    Ok(after) => {
                        crate::trust(place, view, &after)?;
                        Ok((crate::lines(&after), Clean::Yes))
                    }
                    Err(why) => Err(Box::<dyn Error>::from(why)),
                }
            }
            ("view name", [word, noun]) if options.remove.is_empty() => {
                match crate::key_of(
                    place,
                    &start,
                    word,
                    disk,
                    pair,
                    |key| {
                        crate::choices::renamed(
                            place,
                            view,
                            &key,
                            noun,
                            |_, after| Ok(after),
                            Err,
                        )
                    },
                    Err,
                ) {
                    Ok(after) => match crate::trust(place, view, &after) {
                        Ok(()) => Ok((crate::lines(&after), Clean::Yes)),
                        Err(why) => Err(Box::<dyn Error>::from(why)),
                    },
                    Err(why) => Err(Box::<dyn Error>::from(why)),
                }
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
