use praxis::Trusted;
use praxis::strategy::{self, Options};
use praxis_core::{Claim, Store, View, discover, hash, last, open};
use praxis_z3::{Answer, Formula, Z3};
use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::path::Path;
use std::process::ExitCode;
use std::time::Instant;

const USAGE: &str = "usage: wardrobe [--store DIR] [--key NAME] [--view NAME]";

#[derive(Clone, Copy)]
struct Slot {
    piece: &'static str,
    layer: &'static str,
}

const SLOTS: [Slot; 3] = [
    Slot {
        piece: "top",
        layer: "torso",
    },
    Slot {
        piece: "bottom",
        layer: "legs",
    },
    Slot {
        piece: "shoes",
        layer: "feet",
    },
];

const DAILY: [&str; 8] = [
    "temp-1",
    "rain-1",
    "wind-1",
    "sun-1",
    "formal-1",
    "sport-1",
    "outdoor-1",
    "wants-1",
];

const WISHES: &str = "wants";

const WEEKDAYS: [&str; 7] = [
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
];

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

const SHIFTS: [u32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];

struct Week {
    name: String,
    read: View,
    impossible: BTreeSet<u32>,
}

struct Held {
    facts: Vec<String>,
    wishes: Vec<String>,
    pieces: Vec<String>,
    decided: BTreeSet<(u32, &'static str)>,
    wished: BTreeSet<u32>,
}

struct Step {
    statement: String,
    premises: BTreeSet<String>,
    said: String,
}

enum Ended {
    Wrote { claim: String, said: String },
    Dressed(String),
    Stuck(String),
}

fn given<'a>(options: &'a Options, flag: &str) -> Option<&'a str> {
    options.given.chunks(2).find_map(|pair| match pair {
        [named, value] if named == flag => Some(value.as_str()),
        _ => None,
    })
}

fn related(read: &View, name: &str) -> BTreeMap<String, String> {
    read.relations
        .get(name)
        .into_iter()
        .flatten()
        .map(|(claim, value)| (claim.clone(), value.clone()))
        .collect()
}

fn whole(value: &str) -> Option<u32> {
    value.trim().parse().ok()
}

fn numbered(read: &View, ids: impl IntoIterator<Item = String>) -> Vec<String> {
    ids.into_iter()
        .map(|id| (read.numbers.get(&id).copied().unwrap_or(usize::MAX), id))
        .collect::<BTreeSet<(usize, String)>>()
        .into_iter()
        .map(|(_, id)| id)
        .collect()
}

fn dated(date: u32) -> String {
    let (year, month, day) = (date / 10_000, date / 100 % 100, date % 100);
    let index = usize::try_from(month.saturating_sub(1)).unwrap_or(0);
    let shifted = if month < 3 {
        year.saturating_sub(1)
    } else {
        year
    };
    let weekday = (shifted + shifted / 4 - shifted / 100
        + shifted / 400
        + SHIFTS.get(index).copied().unwrap_or(0)
        + day)
        % 7;
    format!(
        "{} {day} {} {year}",
        WEEKDAYS
            .get(usize::try_from(weekday).unwrap_or(0))
            .copied()
            .unwrap_or_default(),
        MONTHS.get(index).copied().unwrap_or_default()
    )
}

fn called(garment: &str) -> String {
    garment.replace('-', " ")
}

fn worn(slot: Slot, day: u32, date: u32, garment: &str) -> String {
    format!(
        "; On {} the wearer wears the {} on the {}.\n(declare-sort Garment 0)\n\
         (declare-const {garment} Garment)\n(declare-fun {} (Int) Garment)\n\
         (assert (= ({} {day}) {garment}))",
        dated(date),
        called(garment),
        slot.layer,
        slot.piece,
        slot.piece
    )
}

fn accepted(read: &View) -> BTreeSet<String> {
    read.sets.get("accepted").cloned().unwrap_or_default()
}

fn dropped(read: &View) -> (BTreeSet<String>, BTreeSet<u32>) {
    let held = accepted(read);
    let wishes: BTreeSet<String> = related(read, WISHES).into_keys().collect();
    let daily: Vec<(String, u32)> = DAILY
        .iter()
        .flat_map(|name| related(read, name))
        .filter_map(|(claim, day)| Some((claim, whole(&day)?)))
        .collect();
    read.claims
        .iter()
        .filter(|(id, entry)| {
            !entry.premises.is_empty()
                && entry.conclusion.is_none()
                && held.contains(*id)
                && entry.premises.is_subset(&held)
        })
        .fold(
            (BTreeSet::new(), BTreeSet::new()),
            |(aside, days), (_, entry)| {
                let wished: BTreeSet<String> = &entry.premises & &wishes;
                if wished.is_empty() {
                    let lost: BTreeSet<u32> = daily
                        .iter()
                        .filter(|(claim, _)| entry.premises.contains(claim))
                        .map(|(_, day)| *day)
                        .collect();
                    let facts: BTreeSet<String> = daily
                        .iter()
                        .filter(|(_, day)| lost.contains(day))
                        .map(|(claim, _)| claim.clone())
                        .collect();
                    (&aside | &facts, &days | &lost)
                } else {
                    (&aside | &wished, days)
                }
            },
        )
}

fn viewed(store: &Store, at: &BTreeSet<String>, trusted: &Trusted) -> Result<View, Box<dyn Error>> {
    match praxis_core::view(store, at, &trusted.keys, &trusted.limits, &trusted.aside) {
        Ok(seen) => {
            let every: BTreeSet<String> = seen.claims.keys().cloned().collect();
            let rejected: BTreeSet<&String> = seen.reject.iter().map(|(claim, _)| claim).collect();
            let contested: BTreeSet<String> = seen
                .accept
                .iter()
                .map(|(claim, _)| claim)
                .filter(|claim| rejected.contains(claim))
                .cloned()
                .collect();
            let sets = [
                ("accepted".to_owned(), praxis_core::accepted(&seen, &every)),
                ("contested".to_owned(), contested),
            ]
            .into();
            Ok(praxis_kit::within(
                &praxis_kit::statements(&seen.claims),
                View { sets, ..seen },
            ))
        }
        Err(e) => Err(e.into()),
    }
}

fn week(
    store: &Store,
    at: &BTreeSet<String>,
    name: String,
    trusted: &Trusted,
) -> Result<Week, Box<dyn Error>> {
    let first = viewed(store, at, trusted)?;
    let (aside, impossible) = dropped(&first);
    let read = if aside.is_empty() {
        first
    } else {
        viewed(
            store,
            at,
            &Trusted {
                aside: &trusted.aside | &aside,
                ..trusted.clone()
            },
        )?
    };
    Ok(Week {
        name,
        read,
        impossible,
    })
}

fn weeks(
    store: &Store,
    at: &BTreeSet<String>,
    trusted: &Trusted,
) -> Result<Vec<Week>, Box<dyn Error>> {
    let base = viewed(store, at, trusted)?;
    let contested = base.sets.get("contested").cloned().unwrap_or_default();
    let first: BTreeMap<String, usize> = base
        .actions
        .iter()
        .enumerate()
        .rev()
        .map(|(index, action)| (action.key.clone(), index))
        .collect();
    let disputing: Vec<String> = base
        .accept
        .iter()
        .filter(|(claim, _)| contested.contains(claim))
        .map(|(_, machine)| {
            (
                first.get(machine).copied().unwrap_or(usize::MAX),
                machine.clone(),
            )
        })
        .collect::<BTreeSet<(usize, String)>>()
        .into_iter()
        .map(|(_, machine)| machine)
        .collect();
    let chosen: Vec<(String, Trusted)> = match disputing.as_slice() {
        [] | [_] => vec![("the week".to_owned(), trusted.clone())],
        several => several
            .iter()
            .map(|machine| {
                (
                    format!(
                        "the week of {}",
                        trusted
                            .names
                            .get(machine)
                            .map_or("an unnamed machine", String::as_str)
                    ),
                    Trusted {
                        keys: trusted
                            .keys
                            .iter()
                            .filter(|other| *other == machine || !several.contains(other))
                            .cloned()
                            .collect(),
                        ..trusted.clone()
                    },
                )
            })
            .collect(),
    };
    chosen
        .into_iter()
        .map(|(name, trust)| week(store, at, name, &trust))
        .collect()
}

fn held(read: &View) -> Held {
    let kept = accepted(read);
    let stated: BTreeSet<String> = read
        .relations
        .get(praxis_kit::DECLARES)
        .into_iter()
        .flatten()
        .map(|(claim, _)| claim.clone())
        .collect();
    let worn: BTreeMap<String, (u32, &'static str)> = SLOTS
        .iter()
        .flat_map(|slot| {
            let piece = slot.piece;
            related(read, &format!("{piece}-1"))
                .into_iter()
                .filter_map(move |(claim, day)| Some((claim, (whole(&day)?, piece))))
        })
        .collect();
    let wishing: BTreeMap<String, String> = related(read, &format!("{WISHES}-1"));
    let ordered = numbered(read, stated.into_iter().filter(|id| kept.contains(id)));
    let (pieces, rest): (Vec<String>, Vec<String>) =
        ordered.into_iter().partition(|id| worn.contains_key(id));
    let (wishes, facts): (Vec<String>, Vec<String>) =
        rest.into_iter().partition(|id| wishing.contains_key(id));
    Held {
        decided: pieces
            .iter()
            .filter_map(|id| worn.get(id).copied())
            .collect(),
        wished: wishes
            .iter()
            .filter_map(|id| wishing.get(id).and_then(|day| whole(day)))
            .collect(),
        facts,
        wishes,
        pieces,
    }
}

fn formula<'z>(z3: &'z Z3, read: &View, id: &str) -> Result<Formula<'z>, String> {
    read.claims
        .get(id)
        .ok_or_else(|| "no such statement in the view".to_owned())
        .and_then(|entry| std::str::from_utf8(&entry.statement).map_err(|e| e.to_string()))
        .and_then(|text| z3.read(text))
        .map_err(|e| format!("{}: {e}", praxis::label(read, id)))
}

fn picked<'z>(parsed: &BTreeMap<&String, Formula<'z>>, ids: &[&String]) -> Vec<Formula<'z>> {
    ids.iter()
        .filter_map(|id| parsed.get(*id).copied())
        .collect()
}

fn named(ids: &[&String], core: &[usize]) -> BTreeSet<String> {
    core.iter()
        .filter_map(|at| ids.get(*at))
        .map(|id| (*id).clone())
        .collect()
}

fn plan(week: &Week, z3: &Z3) -> Result<Option<Step>, String> {
    let read = &week.read;
    let held = held(read);
    let parsed: BTreeMap<&String, Formula<'_>> = held
        .facts
        .iter()
        .chain(&held.wishes)
        .chain(&held.pieces)
        .map(|id| formula(z3, read, id).map(|parsed| (id, parsed)))
        .collect::<Result<_, String>>()?;
    let unsat = |ids: &[&String], what: &str| -> Result<Option<Step>, String> {
        match z3.decide(&picked(&parsed, ids), None)? {
            Answer::Unsatisfiable(core) => {
                let premises = named(ids, &core);
                Ok(Some(Step {
                    said: format!(
                        "{}: {what} cannot all be true, by {} of {} statements",
                        week.name,
                        premises.len(),
                        ids.len()
                    ),
                    premises,
                    statement: String::new(),
                }))
            }
            Answer::Satisfiable => Ok(None),
            Answer::Unknown(reason) => Err(format!(
                "z3 answered unknown ({reason}) on whether {what} can all be true in {}",
                week.name
            )),
        }
    };
    let dates: BTreeMap<u32, u32> = {
        let (days, values) = (related(read, "date-1"), related(read, "date"));
        days.iter()
            .filter_map(|(claim, day)| Some((whole(day)?, whole(values.get(claim)?)?)))
            .collect()
    };
    let (layers, owners) = (related(read, "layer"), related(read, "layer-1"));
    let rail = |slot: Slot| -> Vec<String> {
        numbered(
            read,
            layers
                .iter()
                .filter(|(_, layer)| layer.as_str() == slot.layer)
                .map(|(claim, _)| claim.clone()),
        )
        .iter()
        .filter_map(|claim| owners.get(claim).cloned())
        .collect()
    };
    let open: Vec<(u32, u32, Slot, String)> = dates
        .iter()
        .filter(|(day, _)| !week.impossible.contains(*day))
        .flat_map(|(day, date)| SLOTS.iter().map(move |slot| (*day, *date, *slot)))
        .filter(|(day, _, slot)| !held.decided.contains(&(*day, slot.piece)))
        .flat_map(|(day, date, slot)| {
            rail(slot)
                .into_iter()
                .map(move |garment| (day, date, slot, garment))
        })
        .collect();
    let hoped: Vec<(u32, u32, Slot, String)> = open
        .iter()
        .filter(|(day, ..)| held.wished.contains(day))
        .chain(open.iter().filter(|(day, ..)| !held.wished.contains(day)))
        .cloned()
        .collect();
    let forced = |ids: &[&String],
                  order: &[(u32, u32, Slot, String)],
                  how: &str|
     -> Result<Option<Step>, String> {
        let given = picked(&parsed, ids);
        order
            .iter()
            .find_map(|(day, date, slot, garment)| {
                let text = worn(*slot, *day, *date, garment);
                match z3
                    .read(&text)
                    .and_then(|denied| z3.decide(&given, Some(denied)))
                {
                    Ok(Answer::Unsatisfiable(core)) => {
                        let premises = named(ids, &core);
                        Some(Ok(Step {
                            said: format!(
                                "{}: {}, the {} on the {}, {how} by {} of {} statements",
                                week.name,
                                dated(*date),
                                called(garment),
                                slot.layer,
                                premises.len(),
                                ids.len()
                            ),
                            premises,
                            statement: text,
                        }))
                    }
                    Ok(Answer::Satisfiable) => None,
                    Ok(Answer::Unknown(reason)) => Some(Err(format!(
                        "z3 answered unknown ({reason}) on {} in {}",
                        dated(*date),
                        week.name
                    ))),
                    Err(e) => Some(Err(e)),
                }
            })
            .transpose()
    };
    let facts: Vec<&String> = held.facts.iter().collect();
    let wished: Vec<&String> = held.facts.iter().chain(&held.wishes).collect();
    let pieced: Vec<&String> = held.facts.iter().chain(&held.pieces).collect();
    let every: Vec<&String> = held
        .facts
        .iter()
        .chain(&held.wishes)
        .chain(&held.pieces)
        .collect();
    match unsat(&facts, "the facts of the week")? {
        Some(step) => Ok(Some(step)),
        None => match unsat(&wished, "the facts and the wishes of the week")? {
            Some(step) => Ok(Some(step)),
            None => match forced(&pieced, &open, "forced")? {
                Some(step) => Ok(Some(step)),
                None => {
                    if held.wishes.is_empty() {
                        Ok(None)
                    } else {
                        forced(&every, &hoped, "chosen with the wishes")
                    }
                }
            },
        },
    }
}

fn turn(
    options: &Options,
    start: &Path,
    clock: &dyn Fn() -> Instant,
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
    let at = last(&store)?;
    let began = clock();
    let weeks = weeks(&store, &at, &trusted)?;
    let read = began.elapsed();
    let z3 = Z3::new()?;
    let asked = clock();
    let found = weeks
        .iter()
        .map(|week| plan(week, &z3))
        .find_map(Result::transpose)
        .transpose()?;
    let took = asked.elapsed();
    let known: BTreeSet<String> = weeks
        .first()
        .map(|week| week.read.claims.keys().cloned().collect())
        .unwrap_or_default();
    match found {
        None => Ok(Ended::Dressed(
            weeks
                .iter()
                .map(|week| format!("{}, {} pieces", week.name, held(&week.read).pieces.len()))
                .collect::<Vec<String>>()
                .join("; "),
        )),
        Some(step) => {
            let conclusion = (!step.statement.is_empty()).then(|| hash(step.statement.as_bytes()));
            let premised = Claim {
                statement: Vec::new(),
                premises: step.premises.clone(),
                conclusion: conclusion.clone(),
            };
            if known.contains(&premised.id()) {
                Ok(Ended::Stuck(format!(
                    "{}: the claim was written before, and no trusted machine has proved it",
                    step.said
                )))
            } else {
                let mut wrote = |entry: Claim| -> Result<String, Box<dyn Error>> {
                    let me = me.as_ref().map_err(Clone::clone)?;
                    Ok(praxis::by(me, |by| praxis_core::claim(&mut store, &entry, by))?)
                };
                let concluded = conclusion
                    .map(|_| {
                        wrote(Claim {
                            statement: step.statement.clone().into_bytes(),
                            premises: BTreeSet::new(),
                            conclusion: None,
                        })
                    })
                    .transpose()?;
                let claim = wrote(Claim {
                    conclusion: concluded,
                    ..premised
                })?;
                Ok(Ended::Wrote {
                    claim,
                    said: format!(
                        "{}; the reads took {:.1} ms, and z3 took {:.1} ms",
                        step.said,
                        read.as_secs_f64() * 1000.0,
                        took.as_secs_f64() * 1000.0
                    ),
                })
            }
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    strategy::main(
        "wardrobe",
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
        &|options, start, disk, wrote, ended| match turn(options, start, &Instant::now, disk) {
            Ok(Ended::Wrote { claim, said }) => wrote(vec![claim], said),
            Ok(Ended::Dressed(weeks)) => ended(ExitCode::SUCCESS, format!("dressed: {weeks}")),
            Ok(Ended::Stuck(why)) => ended(ExitCode::FAILURE, format!("stuck: {why}")),
            Err(e) => ended(ExitCode::from(2), format!("wardrobe: {e}")),
        },
    )
}
