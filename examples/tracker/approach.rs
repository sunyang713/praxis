use praxis_log::{Exit, View, provenance};
use praxis_scene::{Applies, Item, Mark, Surface, item, real, staged};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

const WORK: &str = "done-1";

const APPROVAL: &str = "approved-1";

const READY: &str = concat!(
    "(minus (union (minus * (union (image (converse premise) *) ",
    "(image conclusion (minus * aside)))) ",
    "(image conclusion (minus (image (converse premise) *) ",
    "(union (image (converse premise) (minus * accepted)) ",
    "(union aside (image (converse reject) (image reject *))))))) ",
    "(union accepted (union aside (image (converse reject) (image reject *)))))"
);

const FIT: f64 = 1.9;

const ACROSS: f64 = 700.0;

const ROW: f64 = 18.0;

const LINE: f64 = 14.0;

const HEAD: f64 = 13.0;

const FOOT: f64 = 11.0;

const WAITING: f64 = 6.0;

const PERSON: f64 = 209.0;

const READIED: f64 = 381.0;

const LANDED: f64 = 508.0;

const RECENT: usize = 24;

const SHOWN: usize = 6;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Ask {
    Work,
    Approval,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Place {
    Conflict,
    Doubt,
    Revise,
    Approve,
    Ready,
    Blocked,
    Landed,
    Shelved,
}

impl Place {
    fn word(self) -> &'static str {
        match self {
            Self::Conflict => "conflict",
            Self::Doubt => "doubt",
            Self::Revise => "revise",
            Self::Approve => "approve",
            Self::Ready => "ready",
            Self::Blocked => "blocked",
            Self::Landed => "landed",
            Self::Shelved => "shelved",
        }
    }

    fn verb(self) -> &'static str {
        match self {
            Self::Conflict => "resolve",
            Self::Doubt => "decide",
            Self::Revise => "revise",
            Self::Approve => "approve",
            Self::Ready | Self::Blocked | Self::Landed | Self::Shelved => "",
        }
    }
}

struct Twig<'a> {
    id: &'a String,
    x: f64,
    line: usize,
}

#[derive(Clone)]
struct Todo<'a> {
    id: &'a String,
    depth: usize,
    stems: Vec<(f64, usize)>,
}

struct Wood<'a> {
    twigs: Vec<Twig<'a>>,
    stubs: Vec<Twig<'a>>,
    joins: Vec<[f64; 4]>,
    drawn: BTreeSet<&'a String>,
    todo: Vec<Todo<'a>>,
}

struct Plea<'a> {
    id: &'a String,
    kind: Place,
    premises: Vec<&'a String>,
    y: f64,
    tall: f64,
}

struct Band<'a> {
    top: f64,
    wood: Wood<'a>,
    pleas: Vec<Plea<'a>>,
    done: Vec<&'a String>,
    lines: usize,
    bottom: f64,
}

struct Plan<'a> {
    claims: Vec<&'a String>,
    statements: Vec<&'a String>,
    nots: Vec<&'a String>,
    steps: BTreeMap<&'a String, Vec<&'a String>>,
    premises: BTreeMap<&'a String, Vec<&'a String>>,
    users: BTreeMap<&'a String, Vec<&'a String>>,
    rank: BTreeMap<&'a String, usize>,
}

fn bare(value: &str) -> String {
    value
        .strip_prefix('"')
        .and_then(|rest| rest.strip_suffix('"'))
        .map_or_else(|| value.to_owned(), |inner| inner.replace("\"\"", "\""))
}

fn calls(end: &View) -> BTreeMap<&String, (String, Ask)> {
    [(WORK, Ask::Work), (APPROVAL, Ask::Approval)]
        .into_iter()
        .flat_map(|(relation, ask)| {
            end.relations
                .get(relation)
                .into_iter()
                .flatten()
                .map(move |(id, value)| (id, (bare(value), ask)))
        })
        .collect()
}

fn ranked<'a>(
    rank: &BTreeMap<&String, usize>,
    ids: impl IntoIterator<Item = &'a String>,
) -> Vec<&'a String> {
    ids.into_iter()
        .map(|id| (rank.get(id).copied().unwrap_or(usize::MAX), id))
        .collect::<BTreeSet<(usize, &String)>>()
        .into_iter()
        .map(|(_, id)| id)
        .collect()
}

fn grouped<'a>(
    rank: &BTreeMap<&String, usize>,
    pairs: impl Iterator<Item = (&'a String, &'a String)>,
) -> BTreeMap<&'a String, Vec<&'a String>> {
    let sorted: Vec<(&'a String, usize, &'a String)> = pairs
        .map(|(key, value)| (key, rank.get(value).copied().unwrap_or(usize::MAX), value))
        .collect::<BTreeSet<(&String, usize, &String)>>()
        .into_iter()
        .collect();
    sorted
        .chunk_by(|one, other| one.0 == other.0)
        .filter_map(|chunk| {
            chunk
                .first()
                .map(|(key, ..)| (*key, chunk.iter().map(|(.., value)| *value).collect()))
        })
        .collect()
}

fn plan(end: &View) -> Plan<'_> {
    let claims: Vec<&String> = end
        .order
        .iter()
        .filter(|id| end.claims.contains_key(*id))
        .collect();
    let rank: BTreeMap<&String, usize> = claims
        .iter()
        .enumerate()
        .map(|(at, id)| (*id, at))
        .collect();
    Plan {
        statements: claims
            .iter()
            .copied()
            .filter(|id| {
                end.claims
                    .get(*id)
                    .is_some_and(|entry| entry.premises.is_empty())
            })
            .collect(),
        nots: claims
            .iter()
            .copied()
            .filter(|id| {
                end.claims.get(*id).is_some_and(|entry| {
                    !entry.premises.is_empty() && entry.conclusion.is_none()
                })
            })
            .collect(),
        steps: grouped(
            &rank,
            end.conclusion
                .iter()
                .map(|(step, concluded)| (concluded, step)),
        ),
        premises: grouped(
            &rank,
            end.premise.iter().map(|(claim, premise)| (claim, premise)),
        ),
        users: grouped(
            &rank,
            end.premise.iter().map(|(claim, premise)| (premise, claim)),
        ),
        claims,
        rank,
    }
}

fn reach<'a>(
    plan: &Plan<'a>,
    from: &String,
    follows: &dyn Fn(&String) -> bool,
) -> BTreeSet<&'a String> {
    let grow = |held: &BTreeSet<&'a String>| -> BTreeSet<&'a String> {
        held.iter()
            .copied()
            .flat_map(|id| {
                plan.steps
                    .get(id)
                    .into_iter()
                    .flatten()
                    .copied()
                    .filter(|step| follows(step))
                    .chain(plan.premises.get(id).into_iter().flatten().copied())
                    .collect::<Vec<&'a String>>()
            })
            .chain(held.iter().copied())
            .collect()
    };
    let start: BTreeSet<&'a String> = plan
        .rank
        .get_key_value(from)
        .map(|(key, _)| *key)
        .into_iter()
        .collect();
    std::iter::successors(Some(start), |held| {
        let more = grow(held);
        (more.len() > held.len()).then_some(more)
    })
    .last()
    .unwrap_or_default()
}

fn rise<'a>(
    plan: &Plan<'a>,
    end: &'a View,
    from: &String,
    follows: &dyn Fn(&String) -> bool,
) -> BTreeSet<&'a String> {
    let grow = |held: &BTreeSet<&'a String>| -> BTreeSet<&'a String> {
        held.iter()
            .copied()
            .flat_map(|id| {
                plan.users
                    .get(id)
                    .into_iter()
                    .flatten()
                    .copied()
                    .filter(|claim| follows(claim))
                    .filter_map(|claim| {
                        end.claims
                            .get(claim)
                            .and_then(|entry| entry.conclusion.as_ref())
                    })
                    .collect::<Vec<&'a String>>()
            })
            .chain(held.iter().copied())
            .collect()
    };
    let start: BTreeSet<&'a String> = plan
        .rank
        .get_key_value(from)
        .map(|(key, _)| *key)
        .into_iter()
        .collect();
    std::iter::successors(Some(start), |held| {
        let more = grow(held);
        (more.len() > held.len()).then_some(more)
    })
    .last()
    .unwrap_or_default()
}

fn listed(words: &[String]) -> String {
    match words {
        [] => String::new(),
        [only] => only.clone(),
        [first, second] => format!("{first} and {second}"),
        [rest @ .., last] => format!("{}, and {last}", rest.join(", ")),
    }
}

fn few(words: &[String]) -> String {
    match words.len().saturating_sub(SHOWN) {
        0 => listed(words),
        more => format!(
            "{}, and {more} more",
            words
                .iter()
                .take(SHOWN)
                .cloned()
                .collect::<Vec<String>>()
                .join(", ")
        ),
    }
}

fn counted(count: usize, noun: &str) -> String {
    format!("{count} {noun}{}", if count == 1 { "" } else { "s" })
}

fn capitalised(text: &str) -> String {
    text.chars().next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(text.chars().skip(1)).collect()
    })
}

fn when(back: usize) -> String {
    match back {
        0 | 1 => "now".to_owned(),
        2 => "1 action ago".to_owned(),
        more => format!("{} actions ago", more - 1),
    }
}

fn stopped(text: &str) -> String {
    if text.ends_with(['.', '!', '?']) {
        text.to_owned()
    } else {
        format!("{text}.")
    }
}

fn spread<'a>(
    wood: Wood<'a>,
    needs: &[&'a String],
    (depth, x, line): (usize, f64, usize),
    ends: &dyn Fn(&String, &BTreeSet<&'a String>) -> Vec<f64>,
) -> Wood<'a> {
    let Wood {
        twigs,
        stubs,
        joins,
        drawn,
        todo,
    } = wood;
    let beside: Vec<(usize, &'a String, f64)> = needs
        .iter()
        .copied()
        .enumerate()
        .flat_map(|(at, need)| {
            ends(need, &drawn)
                .into_iter()
                .map(move |end| (at, need, end))
        })
        .take(1)
        .collect();
    Wood {
        twigs: twigs
            .into_iter()
            .chain(beside.iter().map(|(_, need, end)| Twig {
                id: *need,
                x: *end,
                line,
            }))
            .collect(),
        stubs,
        joins: joins
            .into_iter()
            .chain(
                beside
                    .iter()
                    .map(|(_, _, end)| [x, real(line), *end, real(line)]),
            )
            .collect(),
        todo: needs
            .iter()
            .copied()
            .enumerate()
            .filter(|(at, _)| !beside.iter().any(|(taken, ..)| taken == at))
            .map(|(_, need)| Todo {
                id: need,
                depth: depth + 1,
                stems: vec![(x, line)],
            })
            .chain(todo)
            .collect(),
        drawn: drawn
            .into_iter()
            .chain(beside.iter().map(|(_, need, _)| *need))
            .collect(),
    }
}

pub const VIEW: Surface = Surface {
    name: "approach",
    sheet: include_str!("approach.css"),
    applies: |relations| {
        if relations.get(WORK).is_some_and(|pairs| !pairs.is_empty()) {
            Applies::Yes
        } else {
            Applies::No
        }
    },
    draw: |context| {
    let (end, read) = (&context.end.view, context.read);
    let plan = plan(end);
    let calls = calls(end);
    let cap = plan.statements.len() + 1;
    let count = read.view.actions.len();
    let (accepted, aside) = (&read.accepted, &read.view.aside);
    let ready: BTreeSet<String> = (context.query)(READY)?.into_iter().collect();
    let present: BTreeSet<&String> = read.view.claims.keys().collect();
    let near: BTreeMap<&String, usize> = (0..cap).fold(
        plan.statements
            .iter()
            .copied()
            .filter(|id| present.contains(*id))
            .map(|id| (id, usize::from(!accepted.contains(id))))
            .collect::<BTreeMap<&String, usize>>(),
        |known, _| {
            known
                .keys()
                .copied()
                .map(|id| {
                    (
                        id,
                        match (accepted.contains(id), aside.contains(id), plan.steps.get(id)) {
                            (true, _, _) => 0,
                            (false, true, _) => cap,
                            (false, false, None) => 1,
                            (false, false, Some(steps)) => {
                                let fars: Vec<usize> = steps
                                    .iter()
                                    .copied()
                                    .filter(|step| {
                                        present.contains(*step) && !aside.contains(*step)
                                    })
                                    .map(|step| {
                                        (usize::from(!accepted.contains(step))
                                            + match plan.premises.get(step) {
                                                Some(premises) => {
                                                    premises.iter().fold(0, |most, premise| {
                                                        most.max(match known.get(*premise) {
                                                            Some(far) => *far,
                                                            None => cap,
                                                        })
                                                    })
                                                }
                                                None => 0,
                                            })
                                        .min(cap)
                                    })
                                    .collect();
                                match fars.iter().min() {
                                    Some(least) => *least,
                                    None => 1,
                                }
                            }
                        },
                    )
                })
                .collect()
        },
    );
    let rank = |id: &String| plan.rank.get(id).copied().unwrap_or(usize::MAX);
    let live = |claim: &String| read.view.claims.contains_key(claim) && !aside.contains(claim);
    let within = |set: &str, id: &String| {
        read.view
            .sets
            .get(set)
            .is_some_and(|members| members.contains(id))
    };
    let is_not = |id: &String| plan.nots.contains(&id);
    let rejected = |id: &String| {
        read.view.reject.iter().any(|(on, _)| on == id) && !accepted.contains(id)
    };
    let refused = |id: &String| {
        rejected(id)
            || plan
                .steps
                .get(id)
                .is_some_and(|steps| steps.iter().any(|step| live(step) && rejected(step)))
    };
    let asked = |id: &String| calls.get(id).map_or(Ask::Work, |(_, ask)| *ask);
    let place = |id: &String| {
        [
            (aside.contains(id), Place::Shelved),
            (within("contradiction", id), Place::Conflict),
            (within("contested", id), Place::Doubt),
            (accepted.contains(id), Place::Landed),
            (
                ready.contains(id) && asked(id) == Ask::Approval,
                Place::Approve,
            ),
            (ready.contains(id), Place::Ready),
            (refused(id), Place::Revise),
        ]
        .into_iter()
        .find_map(|(holds, found)| holds.then_some(found))
        .unwrap_or(Place::Blocked)
    };
    let placed: BTreeMap<&String, Place> = plan
        .statements
        .iter()
        .copied()
        .filter(|id| present.contains(*id))
        .map(|id| (id, place(id)))
        .collect();
    let open = |id: &String| present.contains(id) && !accepted.contains(id) && !aside.contains(id);
    let far = |id: &String| near.get(id).copied().unwrap_or(cap);
    let chosen = |id: &String| {
        plan.steps.get(id).and_then(|steps| {
            steps
                .iter()
                .copied()
                .filter(|step| live(step))
                .min_by_key(|step| {
                    let under = plan.premises.get(*step).map_or(0, |premises| {
                        premises
                            .iter()
                            .map(|premise| far(premise))
                            .max()
                            .unwrap_or(0)
                    });
                    (usize::from(!accepted.contains(*step)) + under, rank(step))
                })
        })
    };
    let needs = |id: &String| {
        chosen(id)
            .and_then(|step| plan.premises.get(step))
            .map_or_else(Vec::new, |premises| {
                premises
                    .iter()
                    .copied()
                    .filter(|premise| open(premise))
                    .collect::<Vec<&String>>()
            })
    };
    let above = |id: &String| {
        ranked(
            &plan.rank,
            rise(&plan, end, id, &live)
                .into_iter()
                .filter(|other| *other != id && placed.contains_key(*other) && open(other)),
        )
    };
    let waiting_on = |id: &String| {
        reach(&plan, id, &live)
            .into_iter()
            .filter(|other| *other != id && placed.contains_key(*other) && open(other))
            .map(|other| ((far(other), rank(other)), other))
            .collect::<BTreeMap<(usize, usize), &String>>()
            .into_values()
            .collect::<Vec<&String>>()
    };
    let reading = |id: &String| stopped(&(context.reading)(id));
    let name = |id: &String| {
        calls.get(id).map_or_else(
            || match is_not(id) {
                true => "cannot all be true".to_owned(),
                false => (context.reading)(id).trim_end_matches('.').to_owned(),
            },
            |(call, ask)| match ask {
                Ask::Work => call.clone(),
                Ask::Approval => format!("approval of {call}"),
            },
        )
    };
    let bare_of = |id: &String| calls.get(id).map_or_else(|| name(id), |(call, _)| call.clone());
    let tag = |id: &String| match calls.contains_key(id) || is_not(id) {
        true => name(id),
        false => (context.label)(id),
    };
    let short = |id: &String| match calls.get(id) {
        Some((call, _)) => call.clone(),
        None => tag(id),
    };
    let names = |ids: &[&String]| ids.iter().map(|id| name(id)).collect::<Vec<String>>();
    let signed = |id: &String, wanted: &dyn Fn(Exit) -> bool| {
        read.view
            .actions
            .iter()
            .filter(|action| {
                action.claim == *id
                    && wanted(action.exit)
                    && read.view.keys.contains(&action.key)
            })
            .map(|action| (context.named)(&action.key))
            .collect::<BTreeSet<String>>()
    };
    let machines =
        |names: &BTreeSet<String>| listed(&names.iter().cloned().collect::<Vec<String>>());
    let vouched = machines;
    let refusers = |id: &String| {
        machines(
            &std::iter::once(id)
                .chain(
                    plan.steps
                        .get(id)
                        .into_iter()
                        .flatten()
                        .copied()
                        .filter(|step| live(step)),
                )
                .flat_map(|claim| signed(claim, &|byte| praxis_log::exit(byte, || false, || true)))
                .collect::<BTreeSet<String>>(),
        )
    };
    let clashes: Vec<&String> = plan
        .nots
        .iter()
        .copied()
        .filter(|not| {
            present.contains(*not)
                && accepted.contains(*not)
                && plan.premises.get(*not).is_some_and(|premises| {
                    premises.iter().all(|premise| accepted.contains(*premise))
                })
        })
        .collect();
    let against = |id: &String| {
        ranked(
            &plan.rank,
            clashes
                .iter()
                .filter_map(|not| plan.premises.get(*not))
                .filter(|premises| premises.contains(&id))
                .flatten()
                .copied()
                .filter(|other| *other != id)
                .collect::<BTreeSet<&String>>(),
        )
    };
    let accepted_at = |at: usize| -> Result<BTreeSet<String>, String> {
        if at == count {
            Ok(accepted.clone())
        } else {
            (context.probe)(&format!("at {at}")).map(|marks| {
                if at < count {
                    accepted
                        .iter()
                        .filter(|id| marks.get(*id) != Some(&Mark::Unaccepted))
                        .cloned()
                        .collect()
                } else {
                    accepted
                        .iter()
                        .cloned()
                        .chain(
                            marks
                                .iter()
                                .filter(|(_, mark)| {
                                    matches!(mark, Mark::Accepted | Mark::Contradicted)
                                })
                                .map(|(id, _)| id.clone()),
                        )
                        .collect()
                }
            })
        }
    };
    let window = RECENT.min(count.saturating_sub(1));
    let earlier = (1..=window)
        .map(|back| accepted_at(count - back))
        .collect::<Result<Vec<BTreeSet<String>>, String>>()?;
    let age = |id: &String| {
        earlier
            .iter()
            .position(|then| !then.contains(id))
            .map(|at| at + 1)
    };
    let goals: Vec<&String> = plan
        .claims
        .iter()
        .copied()
        .filter(|id| within("goals", id))
        .collect();
    let reached: Vec<(&String, BTreeSet<&String>)> = goals
        .iter()
        .map(|goal| (*goal, reach(&plan, goal, &|_: &String| true)))
        .collect();
    let owner = |id: &String| {
        reached
            .iter()
            .find(|(_, held)| held.contains(id))
            .map(|(goal, _)| *goal)
    };
    let seat = |not: &String| match plan.premises.get(not) {
        Some(premises) => match premises.first() {
            Some(first) => owner(first),
            None => None,
        },
        None => None,
    };
    let orphans = plan.statements.iter().any(|id| owner(id).is_none())
        || clashes.iter().any(|not| seat(not) == None);
    let bands: Vec<Option<&String>> = goals
        .iter()
        .copied()
        .map(Some)
        .chain(orphans.then_some(None))
        .collect();
    let east = |x: f64| x / FIT;
    let wanted = |id: &String| match placed.get(id) {
        Some(Place::Blocked) => match chosen(id) {
            Some(step) => match plan.premises.get(step) {
                Some(premises) => premises
                    .iter()
                    .copied()
                    .filter(|premise| {
                        placed.contains_key(*premise) && !accepted.contains(*premise)
                    })
                    .collect::<Vec<&String>>(),
                None => Vec::new(),
            },
            None => Vec::new(),
        },
        Some(Place::Ready | Place::Approve | Place::Revise) => {
            match plan.rank.get_key_value(id) {
                Some((key, _)) => vec![*key],
                None => Vec::new(),
            }
        }
        Some(Place::Conflict | Place::Doubt | Place::Landed | Place::Shelved) | None => {
            Vec::new()
        }
    };
    let woods: Vec<Wood> = bands
        .iter()
        .map(|band| {
            let full = |id: &String, drawn: &BTreeSet<&String>| {
                owner(id) == *band && !drawn.contains(id)
            };
            let ends = |id: &String, drawn: &BTreeSet<&String>| {
                match (full(id, drawn), placed.get(id)) {
                    (true, Some(Place::Ready)) => vec![READIED],
                    (true, Some(Place::Approve | Place::Revise)) => vec![PERSON],
                    (
                        true,
                        Some(
                            Place::Blocked
                            | Place::Conflict
                            | Place::Doubt
                            | Place::Landed
                            | Place::Shelved,
                        )
                        | None,
                    )
                    | (false, _) => Vec::new(),
                }
            };
            let seeded = Wood {
                twigs: Vec::new(),
                stubs: Vec::new(),
                joins: Vec::new(),
                drawn: BTreeSet::new(),
                todo: plan
                    .statements
                    .iter()
                    .copied()
                    .filter(|id| {
                        owner(id) == *band
                            && Some(*id) != *band
                            && matches!(
                                placed.get(*id),
                                Some(
                                    Place::Blocked
                                        | Place::Ready
                                        | Place::Approve
                                        | Place::Revise
                                )
                            )
                    })
                    .map(|id| Todo {
                        id,
                        depth: 1,
                        stems: Vec::new(),
                    })
                    .collect(),
            };
            (0..plan.statements.len() + end.premise.len()).fold(
                match band {
                    Some(goal) => spread(seeded, &wanted(goal), (0, WAITING, 0), &ends),
                    None => seeded,
                },
                |wood, _| {
                    let Wood {
                        twigs,
                        stubs,
                        joins,
                        drawn,
                        todo,
                    } = wood;
                    match todo.split_first() {
                        Some((next, rest)) => {
                            let line = twigs
                                .iter()
                                .chain(&stubs)
                                .fold(1, |most, twig| most.max(twig.line + 1));
                            let wait = WAITING + 12.0 * real(next.depth);
                            let joined = |x: f64| {
                                joins
                                    .iter()
                                    .copied()
                                    .chain(next.stems.iter().flat_map(|(from, row)| {
                                        [
                                            [*from, real(*row), *from, real(line)],
                                            [*from, real(line), x, real(line)],
                                        ]
                                    }))
                                    .collect::<Vec<[f64; 4]>>()
                            };
                            let leaf = ends(next.id, &drawn);
                            let opened = match (full(next.id, &drawn), placed.get(next.id)) {
                                (true, Some(Place::Blocked)) => vec![wanted(next.id)],
                                (
                                    true,
                                    Some(
                                        Place::Ready
                                        | Place::Approve
                                        | Place::Revise
                                        | Place::Conflict
                                        | Place::Doubt
                                        | Place::Landed
                                        | Place::Shelved,
                                    )
                                    | None,
                                )
                                | (false, _) => Vec::new(),
                            };
                            let rest = rest.to_vec();
                            match (
                                next.stems.is_empty() && drawn.contains(next.id),
                                leaf.as_slice(),
                                opened.as_slice(),
                            ) {
                                (true, _, _) => Wood {
                                    twigs,
                                    stubs,
                                    joins,
                                    drawn,
                                    todo: rest,
                                },
                                (false, [x, ..], _) => Wood {
                                    joins: joined(*x),
                                    twigs: twigs
                                        .into_iter()
                                        .chain([Twig {
                                            id: next.id,
                                            x: *x,
                                            line,
                                        }])
                                        .collect(),
                                    stubs,
                                    drawn: drawn.into_iter().chain([next.id]).collect(),
                                    todo: rest,
                                },
                                (false, [], [needs, ..]) => spread(
                                    Wood {
                                        joins: joined(wait),
                                        twigs: twigs
                                            .into_iter()
                                            .chain([Twig {
                                                id: next.id,
                                                x: wait,
                                                line,
                                            }])
                                            .collect(),
                                        stubs,
                                        drawn: drawn.into_iter().chain([next.id]).collect(),
                                        todo: rest,
                                    },
                                    needs,
                                    (next.depth, wait, line),
                                    &ends,
                                ),
                                (false, [], []) => Wood {
                                    joins: joined(wait),
                                    twigs,
                                    stubs: stubs
                                        .into_iter()
                                        .chain([Twig {
                                            id: next.id,
                                            x: wait,
                                            line,
                                        }])
                                        .collect(),
                                    drawn,
                                    todo: rest,
                                },
                            }
                        }
                        None => Wood {
                            twigs,
                            stubs,
                            joins,
                            drawn,
                            todo,
                        },
                    }
                },
            )
        })
        .collect();
    let clash_rows = clashes.iter().fold(
        Vec::<(&String, Vec<&String>)>::new(),
        |rows, not| {
            let used: BTreeSet<&String> = rows
                .iter()
                .flat_map(|(_, held)| held.iter().copied())
                .collect();
            let fresh: Vec<&String> = plan
                .premises
                .get(*not)
                .into_iter()
                .flatten()
                .copied()
                .filter(|premise| {
                    !used.contains(*premise) && placed.get(*premise) == Some(&Place::Conflict)
                })
                .collect();
            rows.into_iter().chain([(*not, fresh)]).collect()
        },
    );
    let clashed: BTreeSet<&String> = clash_rows
        .iter()
        .flat_map(|(_, held)| held.iter().copied())
        .collect();
    let singles: Vec<(&String, Place)> = [
        Place::Conflict,
        Place::Doubt,
        Place::Revise,
        Place::Approve,
    ]
    .into_iter()
    .flat_map(|wanted| {
        plan.statements
            .iter()
            .copied()
            .filter(|id| placed.get(*id) == Some(&wanted) && !clashed.contains(*id))
            .map(|id| (id, wanted))
            .collect::<Vec<(&String, Place)>>()
    })
    .collect();
    let asks: Vec<Vec<(&String, Place, &'static str)>> = clash_rows
        .iter()
        .map(|(not, premises)| {
            std::iter::once((*not, Place::Conflict, "⊥"))
                .chain(
                    premises
                        .iter()
                        .map(|premise| (*premise, Place::Conflict, "")),
                )
                .collect::<Vec<(&String, Place, &'static str)>>()
        })
        .chain(
            singles
                .iter()
                .map(|(id, kind)| vec![(*id, *kind, kind.verb())]),
        )
        .collect();
    let pending = |band: Option<&String>| {
        clash_rows
            .iter()
            .filter(|(not, _)| seat(not) == band)
            .map(|(not, premises)| (*not, Place::Conflict, premises.clone()))
            .chain(
                singles
                    .iter()
                    .filter(|(id, kind)| {
                        owner(id) == band && matches!(kind, Place::Conflict | Place::Doubt)
                    })
                    .map(|(id, kind)| (*id, *kind, Vec::new())),
            )
            .collect::<Vec<(&String, Place, Vec<&String>)>>()
    };
    let laid = bands
        .iter()
        .zip(woods)
        .fold(Vec::<Band>::new(), |laid, (goal, wood)| {
            let top = match laid.last() {
                Some(over) => over.bottom + 7.0,
                None => 0.0,
            };
            let first = top
                + HEAD
                + ROW
                    * real(wood.twigs.iter().chain(&wood.stubs).fold(
                        match goal {
                            Some(_) => 1,
                            None => 0,
                        },
                        |most, twig| most.max(twig.line + 1),
                    ));
            let pleas = pending(*goal).into_iter().fold(
                Vec::<Plea>::new(),
                |pleas, (id, kind, premises)| {
                    let y = match pleas.last() {
                        Some(before) => before.y + ROW + before.tall,
                        None => first,
                    };
                    let tall = match premises.is_empty() {
                        true => 0.0,
                        false => {
                            4.0 + premises
                                .iter()
                                .map(|premise| match calls.contains_key(*premise) {
                                    true => LINE,
                                    false => 2.0 * LINE,
                                })
                                .sum::<f64>()
                        }
                    };
                    pleas
                        .into_iter()
                        .chain([Plea {
                            id,
                            kind,
                            premises,
                            y,
                            tall,
                        }])
                        .collect()
                },
            );
            let done: Vec<&String> = plan
                .statements
                .iter()
                .copied()
                .filter(|id| {
                    owner(id) == *goal
                        && Some(*id) != *goal
                        && placed.get(*id) == Some(&Place::Landed)
                })
                .collect();
            let lines = (7 * done.len()).div_ceil(10);
            let bottom = match pleas.last() {
                Some(last) => last.y + last.tall + FOOT,
                None => first - ROW + FOOT,
            }
            .max(top + HEAD + FOOT)
            .max(top + 6.0 + LINE * real(lines));
            laid.into_iter()
                .chain([Band {
                    top,
                    wood,
                    pleas,
                    done,
                    lines,
                    bottom,
                }])
                .collect()
        });
    let down = match laid.last() {
        Some(last) => last.bottom,
        None => ROW,
    };
    let pace = (420.0 / down).clamp(1.0, 1.75) / FIT;
    let south = |y: f64| y * pace;
    let shelved: Vec<&String> = plan
        .statements
        .iter()
        .copied()
        .filter(|id| placed.get(*id) == Some(&Place::Shelved))
        .collect();
    let focus = (context.id)(&context.state.focus);
    let focused: Option<&String> = plan.rank.get_key_value(&focus).map(|(id, _)| *id);
    let subject: Option<&String> = focused.map(|id| {
        end.claims
            .get(id)
            .and_then(|entry| entry.conclusion.as_ref())
            .and_then(|concluded| plan.rank.get_key_value(concluded).map(|(key, _)| *key))
            .unwrap_or(id)
    });
    let stepped: Option<&String> = focused.filter(|id| Some(*id) != subject);
    let between: BTreeSet<&String> = subject
        .filter(|id| open(id))
        .map_or_else(BTreeSet::new, |id| waiting_on(id).into_iter().collect());
    let support: BTreeSet<&String> = subject
        .filter(|id| accepted.contains(*id))
        .map_or_else(BTreeSet::new, |id| {
            provenance(&read.view, accepted, id)
                .rests
                .iter()
                .flat_map(|(from, to)| [from, to])
                .filter_map(|other| plan.rank.get_key_value(other).map(|(key, _)| *key))
                .filter(|other| *other != id && placed.contains_key(*other))
                .collect()
        });
    let direct: Vec<&String> = subject.map_or_else(Vec::new, |id| match is_not(id) {
        true => plan.premises.get(id).map_or_else(Vec::new, |premises| {
            premises
                .iter()
                .copied()
                .filter(|premise| open(premise))
                .collect()
        }),
        false => needs(id),
    });
    let sentence = |id: &String| -> String {
        match placed.get(id) {
            None if is_not(id) => match clashes.contains(&id) {
                true => "In a contradiction: a person sets one of them aside.".to_owned(),
                false => String::new(),
            },
            None => "Not in the log at this position.".to_owned(),
            Some(Place::Landed) => {
                let proved = signed(id, &|byte| praxis_log::exit(byte, || true, || false));
                let how = match proved.is_empty() {
                    true => "Done: it follows from what it needs.".to_owned(),
                    false => format!("Done: proved by {}.", vouched(&proved)),
                };
                age(id).map_or_else(
                    || how.clone(),
                    |back| format!("{how} It landed {}.", when(back)),
                )
            }
            Some(Place::Ready) => "Ready now: everything it needs is done.".to_owned(),
            Some(Place::Approve) => {
                "Waits for a person to approve it: everything it needs is done.".to_owned()
            }
            Some(Place::Revise) => format!(
                "{} did not prove it: a person revises it.",
                capitalised(&refusers(id))
            ),
            Some(Place::Doubt) => format!(
                "{} proved it and {} did not: a person decides which to trust.",
                capitalised(&machines(&signed(id, &|byte| praxis_log::exit(byte, || true, || false)))),
                machines(&signed(id, &|byte| praxis_log::exit(byte, || false, || true)))
            ),
            Some(Place::Conflict) => format!(
                "It cannot be true together with {}: a person sets one of them aside.",
                listed(&names(&against(id)))
            ),
            Some(Place::Blocked) if far(id) >= cap => {
                "It waits on work that is set aside.".to_owned()
            }
            Some(Place::Blocked) => match needs(id).as_slice() {
                [] => format!(
                    "{} from done; it waits on other work.",
                    capitalised(&counted(far(id), "step"))
                ),
                waiting => format!(
                    "{} from done; it waits on {}.",
                    capitalised(&counted(far(id), "step")),
                    listed(&names(waiting))
                ),
            },
            Some(Place::Shelved) => "Set aside in this view.".to_owned(),
        }
    };
    let title = |id: &String| {
        let said = match (is_not(id), calls.get(id)) {
            (true, _) => format!(
                "These cannot all be true: {}.",
                listed(&names(&plan.premises.get(id).cloned().unwrap_or_default()))
            ),
            (false, Some((call, _))) => format!("{call}: {}", reading(id)),
            (false, None) => reading(id),
        };
        [said, sentence(id)]
            .into_iter()
            .filter(|part| !part.is_empty())
            .collect::<Vec<String>>()
            .join(" ")
    };
    let described = |id: &String| {
        let suffix = match placed.get(id) {
            Some(Place::Ready) => " (ready now)",
            Some(Place::Approve) => " (waits for a person to approve it)",
            Some(Place::Revise) => " (a machine did not prove it)",
            Some(
                Place::Conflict | Place::Doubt | Place::Blocked | Place::Landed | Place::Shelved,
            )
            | None => "",
        };
        format!("{}{suffix}", name(id))
    };
    let freed = |id: &String| match above(id).as_slice() {
        [] => String::new(),
        waiting => format!(
            " {} {} on it: {}.",
            waiting.len(),
            if waiting.len() == 1 {
                "open claim waits"
            } else {
                "open claims wait"
            },
            few(&names(waiting))
        ),
    };
    let told = |id: &String| -> String {
        let call = capitalised(&name(id));
        match (present.contains(id), is_not(id), placed.get(id)) {
            (false, ..) => format!("{call} is not in the log at this position."),
            (true, true, _) => {
                let premises: Vec<&String> = plan.premises.get(id).cloned().unwrap_or_default();
                let all = listed(&names(&premises));
                let missing: Vec<&String> = premises
                    .iter()
                    .copied()
                    .filter(|premise| !accepted.contains(*premise))
                    .collect();
                match (clashes.contains(&id), accepted.contains(id)) {
                    (true, _) => format!(
                        "These cannot all be true: {all}. {} proved it, and each of them is \
                         done, so they are in a contradiction. A person sets one of them aside, \
                         or stops trusting what proved it.",
                        capitalised(&machines(&signed(id, &|byte| praxis_log::exit(byte, || true, || false))))
                    ),
                    (false, true) => format!(
                        "These cannot all be true: {all}. They are in no contradiction here, \
                         since {} {} not done.",
                        listed(&names(&missing)),
                        if missing.len() == 1 { "is" } else { "are" }
                    ),
                    (false, false) => format!(
                        "This claim says that these cannot all be true: {all}. No trusted \
                         machine has proved it."
                    ),
                }
            }
            (true, false, Some(kind)) => match kind {
                Place::Landed => {
                    let proved = signed(id, &|byte| praxis_log::exit(byte, || true, || false));
                    let landed = age(id)
                        .map_or_else(String::new, |back| format!(" It landed {}.", when(back)));
                    match proved.is_empty() {
                        true => match provenance(&read.view, accepted, id)
                            .rests
                            .into_iter()
                            .find(|(from, _)| from == id)
                        {
                            Some((_, step)) => {
                                    format!(
                                        "{call} is done: it follows from {}, by the step of the \
                                         plan that {} proved.{landed}",
                                        listed(&names(
                                            &plan.premises.get(&step).cloned().unwrap_or_default()
                                        )),
                                        machines(&signed(&step, &|byte| praxis_log::exit(byte, || true, || false)))
                                    )
                            }
                            None => format!(
                                "{call} is done: it follows from what it needs.{landed}"),
                        },
                        false => format!("{call} is done: proved by {}.{landed}", vouched(&proved)),
                    }
                }
                Place::Conflict => format!(
                    "{call} is done, but it cannot be true together with {}. A person sets one \
                     of them aside, or stops trusting what proved it.",
                    listed(&names(&against(id)))
                ),
                Place::Doubt => format!(
                    "{call} is done for now, but the machines disagree: {} proved it, and {} did \
                     not. A person decides which to trust.",
                    machines(&signed(id, &|byte| praxis_log::exit(byte, || true, || false))),
                    machines(&signed(id, &|byte| praxis_log::exit(byte, || false, || true)))
                ),
                Place::Revise => format!(
                    "{} did not prove {}. A person revises it: divides it into what it needs, or \
                     writes another claim in its place.",
                    capitalised(&refusers(id)),
                    name(id)
                ),
                Place::Approve => format!(
                    "{} waits for a person to approve it: everything it needs is done.{}",
                    capitalised(&bare_of(id)),
                    freed(id)
                ),
                Place::Ready => format!(
                    "{call} is ready now: everything it needs is done.{}",
                    freed(id)
                ),
                Place::Blocked if far(id) >= cap => format!(
                    "{call} waits on work that is set aside: {}.",
                    listed(&names(&ranked(
                        &plan.rank,
                        reach(&plan, id, &|_: &String| true)
                            .into_iter()
                            .filter(|other| aside.contains(*other) && placed.contains_key(*other)),
                    )))
                ),
                Place::Blocked => format!(
                    "{call} is {} from done. Between it and done: {}.",
                    counted(far(id), "step"),
                    few(&waiting_on(id)
                        .into_iter()
                        .map(&described)
                        .collect::<Vec<String>>())
                ),
                Place::Shelved => format!(
                    "{call} is set aside in this view, so nothing that needs it can land."
                ),
            },
            (true, false, None) => String::new(),
        }
    };
    let prefix = match stepped { Some(step) => {
        let state = match (accepted.contains(step), rejected(step)) {
            (true, _) => format!("{} proved it", machines(&signed(step, &|byte| praxis_log::exit(byte, || true, || false)))),
            (false, true) => format!("{} did not prove it", machines(&signed(step, &|byte| praxis_log::exit(byte, || false, || true)))),
            (false, false) => "no trusted machine has proved it yet".to_owned(),
        };
        format!(
            "The step of the plan for {}: it needs {}, and {state}. ",
            subject.map_or_else(String::new, &name),
            listed(&names(&plan.premises.get(step).cloned().unwrap_or_default()))
        )
    } None => String::new() };
    let lately: Vec<String> = plan
        .statements
        .iter()
        .copied()
        .filter(|id| accepted.contains(*id))
        .filter_map(|id| age(id).map(|back| ((back, Reverse(rank(id))), id)))
        .collect::<BTreeMap<(usize, Reverse<usize>), &String>>()
        .into_iter()
        .map(|((back, _), id)| format!("{} ({})", name(id), when(back)))
        .collect();
    let late = match lately.as_slice() {
        [] => "Nothing landed lately.".to_owned(),
        some => format!("Landed lately: {}.", few(some)),
    };
    let to_focus = |id: &String| (context.to)(&format!("focus {}", (context.label)(id)));
    let glyph = |id: &String| match placed.get(id) {
        Some(Place::Landed) => vec![("sign", "✓")],
        Some(Place::Conflict) => vec![("sign", "⊥")],
        Some(Place::Doubt) => vec![("sign", "±")],
        Some(Place::Revise) => vec![("sign", "✗")],
        Some(Place::Shelved) => vec![("sign", "⊖")],
        Some(Place::Approve | Place::Ready | Place::Blocked) | None => Vec::new(),
    };
    let shown = |tag: &'static str, base: &str, id: &String| {
        item(
            tag,
            &std::iter::once(base)
                .chain(match placed.get(id) {
                    Some(kind) => vec![kind.word()],
                    None => Vec::new(),
                })
                .chain(read.states(id))
                .chain(
                    [
                        (subject == Some(id)).then_some("focus"),
                        between.contains(id).then_some("between"),
                        support.contains(id).then_some("support"),
                    ]
                    .into_iter()
                    .flatten(),
                )
                .collect::<Vec<&str>>()
                .join(" "),
        )
        .key(id)
        .title(&title(id))
        .to(&to_focus(id))
    };
    let spans = |leads: &[(&str, &str)], call: &str| {
        leads
            .iter()
            .map(|(class, text)| item("span", class).text(text))
            .chain([item("span", "call").text(call)])
            .collect::<Vec<Item>>()
    };
    let entry = |id: &String| shown("button", "name", id).with(spans(&glyph(id), &name(id)));
    let rowed = |row: Item, [x, y]: [f64; 2]| row.place([x - 5.0, y - ROW / 2.0, 0.0, ROW]);
    let level = |top: f64, line: f64| south(top + HEAD + ROW * line);
    let tally = |goal: &String| {
        let under: Vec<&String> = reach(&plan, goal, &live)
            .difference(&BTreeSet::from([goal]))
            .copied()
            .filter(|other| placed.contains_key(*other) && !aside.contains(*other))
            .collect();
        (
            under
                .iter()
                .copied()
                .filter(|other| accepted.contains(*other))
                .count(),
            under.len(),
        )
    };
    let titles: Vec<Item> = bands
        .iter()
        .zip(&laid)
        .map(|(goal, band)| {
            rowed(
                item("div", "band").key(&match goal {
                    Some(goal) => format!("band {goal}"),
                    None => "band none".to_owned(),
                }),
                [east(WAITING), level(band.top, 0.0)],
            )
            .with(match goal {
                Some(goal) => {
                    let (did, of) = tally(goal);
                    vec![
                        shown("button", "goal", goal).with(spans(
                            &match placed.get(*goal) {
                                Some(Place::Blocked | Place::Ready | Place::Approve) | None => {
                                    vec![("mark", "")]
                                }
                                Some(
                                    Place::Landed
                                    | Place::Conflict
                                    | Place::Doubt
                                    | Place::Revise
                                    | Place::Shelved,
                                ) => glyph(goal),
                            },
                            &name(goal),
                        )),
                        item("span", "count")
                            .key("count")
                            .text(&match present.contains(*goal) {
                                true => format!("{did} of {of} done"),
                                false => "not in the log yet".to_owned(),
                            }),
                    ]
                }
                None => vec![item("span", "lone").key("lone").text("needed by no goal")],
            })
        })
        .collect();
    let bars: Vec<Item> = bands
        .iter()
        .zip(&laid)
        .flat_map(|(goal, band)| {
            let y = south(band.top);
            match goal {
                Some(goal) => {
                    let (did, of) = tally(goal);
                    let share = east(match accepted.contains(*goal) {
                        true => ACROSS,
                        false => ACROSS * real(did) / real(of.max(1)),
                    });
                    vec![
                        item("line", "did")
                            .key(&format!("did {goal}"))
                            .place([0.0, y, share, y]),
                        item("line", "left")
                            .key(&format!("left {goal}"))
                            .place([share, y, east(ACROSS), y]),
                    ]
                }
                None => vec![
                    item("line", "none")
                        .key("none")
                        .place([0.0, y, east(ACROSS), y]),
                ],
            }
        })
        .collect();
    let marks: Vec<Item> = laid
        .iter()
        .enumerate()
        .flat_map(|(at, band)| {
            band.wood
                .twigs
                .iter()
                .map(|twig| {
                    let (id, point) = (
                        twig.id,
                        [east(twig.x), level(band.top, real(twig.line))],
                    );
                    match placed.get(id) {
                        Some(Place::Ready) => rowed(shown("button", "row ready", id), point)
                            .with(spans(&[("mark", "")], &name(id))),
                        Some(Place::Approve) => rowed(shown("button", "row act", id), point)
                            .with(spans(&[("verb", Place::Approve.verb())], &short(id))),
                        Some(Place::Revise) => rowed(shown("button", "row act", id), point).with(
                            spans(
                                &[vec![("verb", Place::Revise.verb())], glyph(id)].concat(),
                                &name(id),
                            ),
                        ),
                        Some(
                            Place::Blocked
                            | Place::Conflict
                            | Place::Doubt
                            | Place::Landed
                            | Place::Shelved,
                        )
                        | None => rowed(shown("button", "row wait", id), point)
                            .with(spans(&[("mark", "")], &name(id))),
                    }
                })
                .chain(band.wood.stubs.iter().map(|stub| {
                    rowed(
                        item("div", "row stub").key(&format!("see {at} {}", stub.line)),
                        [east(stub.x), level(band.top, real(stub.line))],
                    )
                    .with([shown("button", "see", stub.id)
                        .text(&format!("see {}", name(stub.id)))])
                }))
                .collect::<Vec<Item>>()
        })
        .collect();
    let joins: Vec<Item> = laid
        .iter()
        .enumerate()
        .flat_map(|(at, band)| {
            band.wood
                .joins
                .iter()
                .enumerate()
                .map(|(index, [x1, row1, x2, row2])| {
                    item("line", "join")
                        .key(&format!("join {at} {index}"))
                        .place([
                            east(*x1),
                            level(band.top, *row1),
                            east(*x2),
                            level(band.top, *row2),
                        ])
                })
                .collect::<Vec<Item>>()
        })
        .collect();
    let acts: Vec<Item> = laid
        .iter()
        .flat_map(|band| {
            band.pleas
                .iter()
                .flat_map(|plea| {
                    let (id, point) = (plea.id, [east(PERSON), south(plea.y)]);
                    std::iter::once(
                        rowed(
                            shown("button", &format!("row act {}", plea.kind.word()), id),
                            point,
                        )
                        .with(match is_not(id) {
                            true => spans(
                                &[("verb", plea.kind.verb()), ("sign", "⊥")],
                                "these cannot all be true",
                            ),
                            false => spans(
                                &[vec![("verb", plea.kind.verb())], glyph(id)].concat(),
                                &name(id),
                            ),
                        }),
                    )
                    .chain((!plea.premises.is_empty()).then(|| {
                        item("div", "clash")
                            .key(&format!("clash {id}"))
                            .place([point[0], point[1], east(ACROSS - PERSON), plea.tall])
                            .with([item("div", "flow")
                                .key("flow")
                                .with(plea.premises.iter().map(|premise| entry(premise)))])
                    }))
                    .collect::<Vec<Item>>()
                })
                .collect::<Vec<Item>>()
        })
        .collect();
    let dones: Vec<Item> = bands
        .iter()
        .zip(&laid)
        .filter(|(_, band)| !band.done.is_empty())
        .map(|(goal, band)| {
            item("div", "done")
                .key(&match goal {
                    Some(goal) => format!("done {goal}"),
                    None => "done none".to_owned(),
                })
                .place([
                    east(LANDED),
                    south(band.top),
                    east(ACROSS - LANDED),
                    LINE * real(band.lines),
                ])
                .with([item("div", "flow")
                    .key("flow")
                    .with(band.done.iter().map(|id| entry(id)))])
        })
        .collect();
    let shelf = item("div", "shelf")
        .key("shelf")
        .place([0.0, south(down), east(ACROSS), ROW])
        .with([item("div", "flow").key("flow").with(
            std::iter::once(item("span", "lone").key("lone").text(
                match shelved.is_empty() {
                    true => "set aside: nothing",
                    false => "set aside:",
                },
            ))
            .chain(shelved.iter().map(|id| entry(id))),
        )]);
    let centres: BTreeMap<&String, [f64; 2]> = bands
        .iter()
        .zip(&laid)
        .flat_map(|(goal, band)| {
            match goal {
                Some(goal) => vec![(*goal, [east(WAITING), level(band.top, 0.0)])],
                None => Vec::new(),
            }
            .into_iter()
            .chain(band.wood.twigs.iter().map(|twig| {
                (
                    twig.id,
                    [east(twig.x), level(band.top, real(twig.line))],
                )
            }))
                .chain(
                    band.pleas
                        .iter()
                        .map(|plea| (plea.id, [east(PERSON), south(plea.y)])),
                )
                .collect::<Vec<(&String, [f64; 2])>>()
        })
        .collect();
    let need_lines: Vec<Item> = subject
        .and_then(|id| centres.get(id).map(|target| (id, target)))
        .map_or_else(Vec::new, |(id, [x2, y2])| {
            direct
                .iter()
                .filter_map(|need| {
                    centres.get(*need).map(|[x1, y1]| {
                        item("line", "need")
                            .key(&format!("need {need} {id}"))
                            .place([*x1, *y1, *x2, *y2])
                    })
                })
                .collect()
        });
    let standing = |sought: Place| placed.values().filter(|kind| **kind == sought).count();
    let heads = [
        (
            "head",
            "waits",
            0.0,
            format!("waits on other work: {}", standing(Place::Blocked)),
        ),
        (
            "head person",
            "person",
            PERSON - 5.0,
            format!("for a person: {}", asks.len()),
        ),
        (
            "head",
            "ready",
            READIED - 5.0,
            format!("ready to work: {}", standing(Place::Ready)),
        ),
        (
            "head",
            "done",
            LANDED,
            format!("done: {}", standing(Place::Landed)),
        ),
    ]
    .map(|(class, key, x, text)| {
        item("span", class)
            .key(&format!("head {key}"))
            .text(&text)
            .place([east(x), 0.0, 0.0, ROW])
    });
    let field = item("div", "field")
        .key("field")
        .place([0.0, 0.0, east(ACROSS), south(down)])
        .with(
            heads
                .into_iter()
                .chain([item("svg", "lines")
                    .key("lines")
                    .place([0.0, 0.0, east(ACROSS), south(down)])
                    .with(
                        [PERSON - 9.0, READIED - 9.0, LANDED - 4.0]
                            .into_iter()
                            .map(|x| {
                                item("line", "lane")
                                    .key(&format!("lane {x}"))
                                    .place([east(x), 0.0, east(x), south(down)])
                            })
                            .chain(bars)
                            .chain(joins)
                            .chain(need_lines),
                    )])
                .chain(titles)
                .chain(marks)
                .chain(acts)
                .chain(dones)
                .chain([shelf]),
        );
    let proved = |id: &String| {
        machines(&signed(id, &|byte| praxis_log::exit(byte, || true, || false)))
    };
    let prompts: Vec<Item> = asks
        .iter()
        .filter_map(|line| line.first())
        .map(|(id, kind, _)| {
            item("button", "plea")
                .key(id)
                .to(&to_focus(id))
                .text(&capitalised(&match kind {
                    Place::Approve => format!("approve {}: {}", bare_of(id), reading(id)),
                    Place::Revise => {
                        format!("revise {}: {} did not prove it.", name(id), refusers(id))
                    }
                    Place::Doubt => format!(
                        "decide on {}: {} proved it, and {} did not.",
                        name(id),
                        proved(id),
                        machines(&signed(id, &|byte| praxis_log::exit(
                            byte,
                            || false,
                            || true
                        )))
                    ),
                    Place::Conflict => match is_not(id) {
                        true => format!(
                            "resolve: {} proved that these cannot all be true.",
                            proved(id)
                        ),
                        false => format!(
                            "resolve {}: it cannot be true together with {}.",
                            name(id),
                            listed(&names(&against(id)))
                        ),
                    },
                    Place::Ready | Place::Blocked | Place::Landed | Place::Shelved => name(id),
                }))
        })
        .collect();
    let notes: Vec<Item> = match subject {
        Some(id) => vec![
            item("p", "caption")
                .key("caption")
                .text(&format!("{prefix}{}", told(id))),
        ],
        None => std::iter::once(item("p", "lead").key("lead").text(
            match prompts.is_empty() {
                true => "Nothing waits for a person.",
                false => "For a person:",
            },
        ))
        .chain(prompts)
        .chain([item("p", "late").key("late").text(&late)])
        .collect(),
    };
    Ok(staged(
        "approach",
        field,
        notes
            .into_iter()
            .chain([item("p", "hint")
                .key("hint")
                .text("Press a claim to read why it stands where it does.")]),
    ))
    },
};
