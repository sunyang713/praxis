use praxis::strategy::{self, Options};
use praxis_core::{Claim, View, discover, last, open};
use praxis_z3::{Answer, Formula, Z3};
use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::path::Path;
use std::process::ExitCode;

const USAGE: &str = "usage: refute [--store DIR] [--key NAME] [--view NAME]";

const HOLDS: &str = "true";

const FAILS: &str = "false";

type Rank = (i64, String);

type Step<'a> = (&'a BTreeSet<String>, Option<&'a String>);

struct Case<'a> {
    hypotheses: BTreeMap<Rank, &'a String>,
    denials: BTreeMap<Rank, &'a String>,
    entailed: BTreeMap<Rank, Vec<&'a String>>,
    evidence: Vec<&'a String>,
    observes: BTreeMap<&'a String, &'a String>,
    rules: Vec<&'a String>,
}

struct Wanted<'a> {
    offered: Vec<&'a String>,
    conclusion: Option<&'a String>,
    needs: Option<&'a String>,
    said: String,
}

enum Ended {
    Wrote(Vec<(String, String)>),
    Stuck(String),
}

fn given<'a>(options: &'a Options, flag: &str) -> Option<&'a str> {
    options.given.chunks(2).find_map(|pair| match pair {
        [named, value] if named == flag => Some(value.as_str()),
        _ => None,
    })
}

fn ranked(value: &str) -> Rank {
    (value.parse().unwrap_or(i64::MAX), value.to_owned())
}

fn related<'a>(read: &'a View, name: &str) -> BTreeMap<&'a String, &'a String> {
    read.relations
        .get(name)
        .into_iter()
        .flatten()
        .map(|(claim, value)| (claim, value))
        .collect()
}

fn logged<'a>(read: &'a View, ids: &BTreeSet<&'a String>) -> Vec<&'a String> {
    read.order.iter().filter(|id| ids.contains(id)).collect()
}

fn case(read: &View) -> Case<'_> {
    let cause = related(read, "cause");
    let number = related(read, "cause-1");
    let of = related(read, "entails-1");
    let place = related(read, "entails-2");
    let observes = related(read, "observed-1");
    let stated = |value: &str| {
        cause
            .iter()
            .filter(|(_, held)| held.as_str() == value)
            .filter_map(|(id, _)| Some((ranked(number.get(id)?), *id)))
            .collect::<BTreeMap<Rank, &String>>()
    };
    let entailed = of
        .values()
        .map(|hypothesis| ranked(hypothesis))
        .collect::<BTreeSet<Rank>>()
        .into_iter()
        .map(|hypothesis| {
            let facts = of
                .iter()
                .filter(|(_, held)| ranked(held) == hypothesis)
                .map(|(id, _)| {
                    (
                        place.get(id).map_or_else(|| ranked(""), |at| ranked(at)),
                        *id,
                    )
                })
                .collect::<BTreeSet<(Rank, &String)>>()
                .into_iter()
                .map(|(_, id)| id)
                .collect();
            (hypothesis, facts)
        })
        .collect();
    let named: BTreeSet<&String> = cause
        .keys()
        .chain(of.keys())
        .chain(observes.keys())
        .copied()
        .collect();
    let ruling: BTreeSet<&String> = read
        .relations
        .get("uses")
        .into_iter()
        .flatten()
        .filter(|(id, symbol)| {
            symbol.as_str() == "cause"
                && !named.contains(id)
                && read
                    .claims
                    .get(id)
                    .is_some_and(|entry| entry.premises.is_empty())
        })
        .map(|(id, _)| id)
        .collect();
    Case {
        hypotheses: stated(HOLDS),
        denials: stated(FAILS),
        entailed,
        evidence: logged(read, &observes.keys().copied().collect()),
        rules: logged(read, &ruling),
        observes,
    }
}

fn wanted<'a>(
    case: &Case<'a>,
    steps: &[Step<'_>],
    label: &dyn Fn(&str) -> String,
) -> Vec<Wanted<'a>> {
    let concludes = |claim: &String| steps.iter().any(|(_, concluded)| *concluded == Some(claim));
    let eliminations = case
        .hypotheses
        .iter()
        .filter(|(_, hypothesis)| !concludes(hypothesis))
        .filter_map(|(rank, hypothesis)| {
            let others = case
                .hypotheses
                .keys()
                .filter(|other| *other != rank)
                .map(|other| case.denials.get(other).copied())
                .collect::<Option<Vec<&String>>>()?;
            Some(Wanted {
                offered: others
                    .into_iter()
                    .chain(case.rules.iter().copied())
                    .collect(),
                conclusion: Some(*hypothesis),
                needs: None,
                said: format!(
                    "{}: hypothesis {} stands where every other one is refuted",
                    label(hypothesis),
                    rank.1
                ),
            })
        });
    let denied: BTreeSet<&String> = case.denials.values().copied().collect();
    let none = (!denied.is_empty()
        && case.denials.len() == case.hypotheses.len()
        && !steps.iter().any(|(premises, concluded)| {
            concluded.is_none() && premises.iter().any(|premise| denied.contains(premise))
        }))
    .then(|| Wanted {
        offered: case
            .denials
            .values()
            .copied()
            .chain(case.rules.iter().copied())
            .collect(),
        conclusion: None,
        needs: None,
        said: "no hypothesis stands where every one is refuted".to_owned(),
    });
    let refutations = case.evidence.iter().flat_map(|item| {
        case.denials.iter().filter_map(move |(rank, denial)| {
            let facts = case.entailed.get(rank)?;
            (!steps.iter().any(|(premises, concluded)| {
                *concluded == Some(*denial) && premises.contains(*item)
            }))
            .then(|| Wanted {
                offered: std::iter::once(*item)
                    .chain(facts.iter().copied())
                    .chain(case.rules.iter().copied())
                    .collect(),
                conclusion: Some(*denial),
                needs: Some(*item),
                said: format!("{} against hypothesis {}", label(item), rank.1),
            })
        })
    });
    let conflicts = case.evidence.iter().enumerate().flat_map(|(at, first)| {
        case.evidence
            .iter()
            .skip(at + 1)
            .filter(move |second| {
                case.observes.get(first) == case.observes.get(*second)
                    && !steps.iter().any(|(premises, concluded)| {
                        concluded.is_none()
                            && premises.contains(*first)
                            && premises.contains(**second)
                    })
            })
            .map(move |second| Wanted {
                offered: vec![*first, *second],
                conclusion: None,
                needs: None,
                said: format!("{} against {}", label(first), label(second)),
            })
    });
    eliminations
        .chain(none)
        .chain(refutations)
        .chain(conflicts)
        .collect()
}

fn turn(
    options: &Options,
    start: &Path,
    disk: praxis::Disk<'_>,
) -> Result<Ended, Box<dyn Error>> {
    let (dir, lacking) = discover(
        start,
        &match given(options, "--store") {
            Some(dir) => vec![start.join(dir)],
            None => Vec::new(),
        },
        |dir| (dir.to_owned(), Vec::new()),
        |said| (start.to_owned(), vec![said]),
    );
    if let [said, ..] = lacking.as_slice() {
        return Err(Box::<dyn Error>::from(said.clone()));
    }
    let me = praxis::signer(
        &dir,
        given(options, "--key").unwrap_or_default(),
        disk,
        Ok,
        Err,
    );
    let trusted = praxis::trusted(&dir, given(options, "--view").unwrap_or(praxis::FIRST_VIEW))?;
    let mut store = open(&dir)?;
    let read = praxis_kit::relations(praxis::read(&store, &last(&store)?, &trusted)?);
    let case = case(&read);
    let steps: Vec<Step<'_>> = read
        .claims
        .values()
        .filter(|entry| !entry.premises.is_empty())
        .map(|entry| (&entry.premises, entry.conclusion.as_ref()))
        .collect();
    let label = |id: &str| praxis::label(&read, id);
    let wants = wanted(&case, &steps, &label);
    let z3 = Z3::new()?;
    let formulas: BTreeMap<&String, Formula<'_>> = wants
        .iter()
        .flat_map(|want| want.offered.iter().copied().chain(want.conclusion))
        .collect::<BTreeSet<&String>>()
        .into_iter()
        .map(|id| {
            read.claims
                .get(id)
                .ok_or_else(|| format!("no claim {}", label(id)))
                .and_then(|entry| {
                    std::str::from_utf8(&entry.statement).map_err(|e| format!("{}: {e}", label(id)))
                })
                .and_then(|text| {
                    z3.read(text)
                        .map_err(|e| format!("{} is not SMT-LIB that z3 reads: {e}", label(id)))
                })
                .map(|formula| (id, formula))
        })
        .collect::<Result<_, String>>()?;
    let mut wrote = |entry: Claim| -> Result<String, Box<dyn Error>> {
        let me = me.as_ref().map_err(Clone::clone)?;
        Ok(praxis::by(me, |by| {
            praxis_core::claim(&mut store, &entry, by)
        })?)
    };
    match case.hypotheses.is_empty() {
        true => Ok(Ended::Stuck(
            "no statement asserts that a hypothesis is the cause, as (= (cause 1) true)".to_owned(),
        )),
        false => wants
            .into_iter()
            .map(|want| -> Result<Option<(String, String)>, Box<dyn Error>> {
                let premises: Vec<Formula<'_>> = want
                    .offered
                    .iter()
                    .filter_map(|id| formulas.get(id).copied())
                    .collect();
                let concluded = want.conclusion.and_then(|id| formulas.get(id).copied());
                match z3.decide(&premises, concluded)? {
                    Answer::Unsatisfiable(core) => {
                        let used: BTreeSet<String> = core
                            .iter()
                            .filter_map(|at| want.offered.get(*at))
                            .map(|id| (*id).clone())
                            .collect();
                        match want.needs.filter(|needed| !used.contains(*needed)) {
                            Some(needed) => Err(format!(
                                "the statements of a hypothesis refute it without {}: {}",
                                label(needed),
                                want.said
                            )
                            .into()),
                            None => wrote(Claim {
                                statement: Vec::new(),
                                premises: used,
                                conclusion: want.conclusion.cloned(),
                            })
                            .map(|id| Some((id, want.said))),
                        }
                    }
                    Answer::Satisfiable => Ok(None),
                    Answer::Unknown(reason) => {
                        Err(format!("z3 answered unknown ({reason}) on {}", want.said).into())
                    }
                }
            })
            .collect::<Result<Vec<Option<(String, String)>>, Box<dyn Error>>>()
            .map(|written| Ended::Wrote(written.into_iter().flatten().collect())),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    strategy::main(
        "refute",
        USAGE,
        &args,
        &std::env::current_dir().unwrap(),
        &|file| match std::fs::read(file) {
            Ok(bytes) => (vec![bytes], String::new()),
            Err(e) => (Vec::new(), format!("{}: {e}", file.display())),
        },
        &|dir, name| {
            std::fs::create_dir_all(dir).unwrap();
            let held = std::fs::File::options()
                .append(true)
                .create(true)
                .open(dir.join(name))
                .unwrap();
            held.lock().unwrap();
            (vec![held], String::new())
        },
        &|line| println!("{line}"),
        &|said| eprintln!("{said}"),
        &|options, start, disk, wrote, ended| match turn(options, start, disk) {
            Ok(Ended::Wrote(written)) => match written.as_slice() {
                [] => ended(
                    ExitCode::SUCCESS,
                    "refute: every pair of evidence and hypothesis is decided".to_owned(),
                ),
                _ => wrote(
                    written.iter().map(|(claim, _)| claim.clone()).collect(),
                    written
                        .iter()
                        .map(|(_, said)| format!("refute: wrote {said}"))
                        .collect::<Vec<String>>()
                        .join("\n"),
                ),
            },
            Ok(Ended::Stuck(why)) => ended(ExitCode::FAILURE, format!("stuck: {why}")),
            Err(e) => ended(ExitCode::from(2), format!("refute: {e}")),
        },
    )
}
