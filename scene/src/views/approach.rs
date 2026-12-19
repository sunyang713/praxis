use crate::draw::{Item, item, real};
use crate::state::Order;
use crate::views::{Applies, Context, Relations, Surface};
use crate::world::{Kind, Mark};
use praxis_log::{Action, Exit, Term, Type, View, provenance, query};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

pub const VIEW: Surface = Surface {
    name: "approach",
    sheet: include_str!("approach.css"),
    applies,
    draw,
};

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

const DERIVATION: &str = "(sort (topo (union (converse premise) conclusion)) *)";

const WIDE: f64 = 560.0;

const ROW: f64 = 24.0;

const STRIP: f64 = 20.0;

const DOT: f64 = 10.0;

const PITCH: f64 = 13.0;

const HEAD: f64 = 24.0;

const GAP: f64 = 16.0;

const WAITING: f64 = 146.0;

const READIED: f64 = 156.0;

const ACROSS: f64 = 180.0;

const LINE: f64 = 344.0;

const LANDED: f64 = 354.0;

const BEYOND: f64 = 206.0;

const NAMED: f64 = 250.0;

const FIGURES: f64 = 254.0;

const SPARK: f64 = 420.0;

const SPARKS: f64 = 140.0;

const CHIP: f64 = 134.0;

const CLASH: f64 = 150.0;

const SAMPLES: usize = 36;

const RECENT: usize = 24;

const SHOWN: usize = 6;

const HOLD: usize = 6;

const SHELF: usize = 4;

const LEGEND: &str = "Each band is a goal, and each claim that the goal needs has one place, its \
                      state, which moves as the log does. Left of the ready column, a dashed \
                      square waits on other work, the farther left the more steps it is from \
                      done. In the ready column, a strip with a solid edge can be worked now. Past \
                      the line, a filled square has landed, newest first, and a half-filled one \
                      follows from what it needs. At the top is what waits for a person: a diamond \
                      to approve, a cross to revise, an amber dashed edge where machines disagree, \
                      and a red edge where claims cannot all be true. The line through a band is \
                      its goal's critical path, heavier where more open work lies under it, and \
                      the bars beside a goal are its distance across the log, dark where it \
                      changed.";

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
            Self::Doubt => "decide on",
            Self::Revise => "revise",
            Self::Approve => "approve",
            Self::Ready | Self::Blocked | Self::Landed | Self::Shelved => "",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Form {
    Flight,
    Dot,
}

struct Spot<'a> {
    id: &'a String,
    place: Place,
    form: Form,
    at: [f64; 4],
    verb: &'static str,
    note: String,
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

fn applies(relations: &Relations) -> Applies {
    if relations.get(WORK).is_some_and(|pairs| !pairs.is_empty()) {
        Applies::Yes
    } else {
        Applies::No
    }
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

fn distances<'a>(
    plan: &Plan<'a>,
    present: &BTreeSet<&String>,
    accepted: &BTreeSet<String>,
    aside: &BTreeSet<String>,
) -> BTreeMap<&'a String, usize> {
    let cap = plan.statements.len() + 1;
    let start: BTreeMap<&'a String, usize> = plan
        .statements
        .iter()
        .copied()
        .filter(|id| present.contains(*id))
        .map(|id| (id, usize::from(!accepted.contains(id))))
        .collect();
    let next = |known: &BTreeMap<&'a String, usize>| -> BTreeMap<&'a String, usize> {
        known
            .keys()
            .copied()
            .map(|id| {
                let far = match (accepted.contains(id), aside.contains(id)) {
                    (true, _) => 0,
                    (false, true) => cap,
                    (false, false) => plan
                        .steps
                        .get(id)
                        .and_then(|steps| {
                            steps
                                .iter()
                                .copied()
                                .filter(|step| present.contains(*step) && !aside.contains(*step))
                                .map(|step| {
                                    let under = plan.premises.get(step).map_or(0, |premises| {
                                        premises
                                            .iter()
                                            .map(|premise| {
                                                known.get(*premise).copied().unwrap_or(cap)
                                            })
                                            .max()
                                            .unwrap_or(0)
                                    });
                                    (usize::from(!accepted.contains(step)) + under).min(cap)
                                })
                                .min()
                        })
                        .unwrap_or(1),
                };
                (id, far)
            })
            .collect()
    };
    std::iter::successors(Some(start), |known| {
        let later = next(known);
        (later != *known).then_some(later)
    })
    .take(cap + 1)
    .last()
    .unwrap_or_default()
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

fn claimed(action: &Action) -> &String {
    match &action.r#type {
        Type::Claim { claim } | Type::Sign { claim, .. } => claim,
    }
}

fn sequence(whole: &View, order: Order) -> Result<Vec<&String>, String> {
    let ranks: BTreeMap<String, usize> = match order {
        Order::Log => BTreeMap::new(),
        Order::Derivation => {
            let term = DERIVATION.parse::<Term>().map_err(|e| e.to_string())?;
            query(whole, &term)
                .map_err(|e| e.to_string())?
                .into_iter()
                .enumerate()
                .map(|(at, id)| (id, at))
                .collect()
        }
    };
    Ok(whole
        .actions
        .iter()
        .enumerate()
        .map(|(index, action)| {
            (
                (
                    ranks.get(claimed(action)).copied().unwrap_or(usize::MAX),
                    index,
                ),
                claimed(action),
            )
        })
        .collect::<BTreeMap<(usize, usize), &String>>()
        .into_values()
        .collect())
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

fn fitted(wide: f64) -> usize {
    (1..=64)
        .take_while(|fit| real(*fit) * PITCH <= wide)
        .count()
        .max(1)
}

fn dotted<'a>(ids: &[(&'a String, Place)], [x, y, wide]: [f64; 3]) -> Vec<Spot<'a>> {
    let per = fitted(wide);
    ids.iter()
        .enumerate()
        .map(|(index, (claim, kind))| Spot {
            id: claim,
            place: *kind,
            form: Form::Dot,
            at: [
                x + real(index % per) * PITCH,
                y + real((index / per).min(1)) * 12.0,
                DOT,
                DOT,
            ],
            verb: "",
            note: String::new(),
        })
        .collect()
}

fn stacked<'a>(
    ids: &[(&'a String, Place, String)],
    [x, y, wide]: [f64; 3],
    rows: usize,
) -> Vec<Spot<'a>> {
    let flights = if ids.len() <= rows {
        ids.len()
    } else {
        rows.saturating_sub(1)
    };
    ids.iter()
        .take(flights)
        .enumerate()
        .map(|(index, (claim, kind, note))| Spot {
            id: claim,
            place: *kind,
            form: Form::Flight,
            at: [x, y + real(index) * ROW, wide, STRIP],
            verb: "",
            note: note.clone(),
        })
        .chain(dotted(
            &ids.iter()
                .skip(flights)
                .map(|(claim, kind, _)| (*claim, *kind))
                .collect::<Vec<(&String, Place)>>(),
            [x, y + real(flights) * ROW + 1.0, wide],
        ))
        .collect()
}

fn waiting<'a>(ids: &[(&'a String, usize)], y: f64, rows: usize, farthest: usize) -> Vec<Spot<'a>> {
    let step = ((WAITING - DOT) / real(farthest.saturating_sub(1).max(1))).min(30.0);
    let per = fitted(real(rows) * ROW - 2.0);
    ids.iter()
        .enumerate()
        .map(|(index, (claim, distance))| {
            let stack = ids
                .iter()
                .take(index)
                .filter(|(_, other)| other == distance)
                .count();
            Spot {
                id: claim,
                place: Place::Blocked,
                form: Form::Dot,
                at: [
                    (WAITING
                        - DOT
                        - real((*distance).clamp(1, farthest) - 1) * step
                        - real(stack / per) * 12.0)
                        .max(0.0),
                    y + 2.0 + real(stack % per) * PITCH,
                    DOT,
                    DOT,
                ],
                verb: "",
                note: String::new(),
            }
        })
        .collect()
}

fn draw(context: &Context<'_>) -> Result<Item, String> {
    let (end, read) = (&context.end.view, context.read);
    let plan = plan(end);
    let calls = calls(end);
    let cap = plan.statements.len() + 1;
    let count = read.view.actions.len();
    let total = context.whole.actions.len();
    let (accepted, aside) = (&read.accepted, &read.view.aside);
    let ready: BTreeSet<String> = (context.query)(READY)?.into_iter().collect();
    let present: BTreeSet<&String> = read.view.claims.keys().collect();
    let near = distances(&plan, &present, accepted, aside);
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
    let under = |id: &String| {
        reach(&plan, id, &live)
            .into_iter()
            .filter(|other| placed.contains_key(*other) && open(other))
            .count()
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
    let names = |ids: &[&String]| ids.iter().map(|id| name(id)).collect::<Vec<String>>();
    let signed = |id: &String, wanted: Exit| {
        read.view
            .actions
            .iter()
            .filter_map(|action| match &action.r#type {
                Type::Sign {
                    claim,
                    machine,
                    exit,
                } if claim == id
                    && *exit == wanted
                    && read.view.machines.contains(machine)
                    && read.view.keys.contains(&action.key) =>
                {
                    Some((
                        (context.named)(Kind::Machine, machine),
                        (context.named)(Kind::Key, &action.key),
                    ))
                }
                Type::Sign { .. } | Type::Claim { .. } => None,
            })
            .collect::<BTreeSet<(String, String)>>()
    };
    let machines = |pairs: &BTreeSet<(String, String)>| {
        listed(
            &pairs
                .iter()
                .map(|(machine, _)| machine.clone())
                .collect::<BTreeSet<String>>()
                .into_iter()
                .collect::<Vec<String>>(),
        )
    };
    let vouched = |pairs: &BTreeSet<(String, String)>| {
        listed(
            &pairs
                .iter()
                .map(|(machine, key)| format!("{machine}, signed by {key}"))
                .collect::<Vec<String>>(),
        )
    };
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
                .flat_map(|claim| signed(claim, Exit::NotProved))
                .collect::<BTreeSet<(String, String)>>(),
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
    let seen = sequence(context.whole, context.state.order)?;
    let sampled = SAMPLES.min(total);
    let samples: Vec<usize> = (1..=sampled)
        .map(|step| (step * total).div_ceil(sampled))
        .collect::<BTreeSet<usize>>()
        .into_iter()
        .collect();
    let traced = samples
        .iter()
        .map(|at| {
            let there: BTreeSet<&String> = seen.iter().take(*at).copied().collect();
            accepted_at(*at).map(|then| (*at, distances(&plan, &there, &then, aside)))
        })
        .collect::<Result<Vec<(usize, BTreeMap<&String, usize>)>, String>>()?;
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
    let orphans = plan.statements.iter().any(|id| owner(id).is_none());
    let bands: Vec<Option<&String>> = goals
        .iter()
        .copied()
        .map(Some)
        .chain(orphans.then_some(None))
        .collect();
    let everything: BTreeSet<&String> = plan.rank.keys().copied().collect();
    let farthest = distances(&plan, &everything, &BTreeSet::new(), aside)
        .values()
        .copied()
        .filter(|steps| *steps < cap)
        .max()
        .unwrap_or(1)
        .max(2);
    let tallest = goals
        .iter()
        .flat_map(|goal| {
            traced
                .iter()
                .filter_map(|(_, distance)| distance.get(*goal).copied())
        })
        .filter(|steps| *steps < cap)
        .max()
        .unwrap_or(1)
        .max(1);
    let doubted = context
        .whole
        .actions
        .iter()
        .filter(|action| {
            matches!(
                action.r#type,
                Type::Sign {
                    exit: Exit::NotProved,
                    ..
                }
            )
        })
        .map(claimed)
        .collect::<BTreeSet<&String>>()
        .len();
    let held_rows = (calls
        .values()
        .filter(|(_, ask)| *ask == Ask::Approval)
        .count()
        + plan.nots.len()
        + doubted)
        .clamp(1, HOLD);
    let rows = |band: Option<&String>| {
        plan.statements
            .iter()
            .filter(|id| owner(id) == band)
            .count()
            .div_ceil(4)
            .clamp(2, 6)
    };
    let axis = HEAD + real(held_rows) * ROW + GAP / 2.0;
    let laid = bands.iter().fold(
        Vec::<(Option<&String>, f64, usize)>::new(),
        |laid, band| {
            let top = laid.last().map_or(axis + HEAD, |(_, top, tall)| {
                top + HEAD + real(*tall) * ROW + GAP
            });
            laid.into_iter()
                .chain([(*band, top, rows(*band))])
                .collect()
        },
    );
    let shelf = laid.last().map_or(axis + HEAD, |(_, top, tall)| {
        top + HEAD + real(*tall) * ROW + GAP
    });
    let high = shelf + HEAD + ROW;
    let note = |id: &String, kind: Place| -> String {
        match kind {
            Place::Landed => age(id).map_or_else(String::new, when),
            Place::Ready => match above(id).len() {
                0 => String::new(),
                waiting => format!("{waiting} wait on it"),
            },
            Place::Approve => "everything it needs is done".to_owned(),
            Place::Revise => format!("{} did not prove it", refusers(id)),
            Place::Doubt => format!(
                "{} proved it, {} did not",
                machines(&signed(id, Exit::Proved)),
                machines(&signed(id, Exit::NotProved))
            ),
            Place::Conflict | Place::Blocked | Place::Shelved => String::new(),
        }
    };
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
    let shown = if asks.len() <= held_rows {
        asks.len()
    } else {
        held_rows.saturating_sub(1)
    };
    let hold_spots: Vec<Spot> = asks
        .iter()
        .take(shown)
        .enumerate()
        .flat_map(|(row, line)| {
            let y = HEAD + real(row) * ROW;
            match line.as_slice() {
                [] => Vec::new(),
                [one] => {
                    let (id, kind, said) = *one;
                    vec![Spot {
                        id,
                        place: kind,
                        form: Form::Flight,
                        at: [0.0, y, WIDE, STRIP],
                        verb: said,
                        note: note(id, kind),
                    }]
                }
                [first, rest @ ..] => {
                    let (not, kind, said) = *first;
                    let wide = (WIDE - CLASH - 6.0 - 4.0 * real(rest.len() - 1)) / real(rest.len());
                    std::iter::once(Spot {
                        id: not,
                        place: kind,
                        form: Form::Flight,
                        at: [0.0, y, CLASH, STRIP],
                        verb: said,
                        note: String::new(),
                    })
                    .chain(rest.iter().enumerate().map(|(index, other)| {
                        let (id, held, word) = *other;
                        Spot {
                            id,
                            place: held,
                            form: Form::Flight,
                            at: [CLASH + 6.0 + real(index) * (wide + 4.0), y, wide, STRIP],
                            verb: word,
                            note: String::new(),
                        }
                    }))
                    .collect()
                }
            }
        })
        .chain(dotted(
            &asks
                .iter()
                .skip(shown)
                .flatten()
                .map(|(id, kind, _)| (*id, *kind))
                .collect::<Vec<(&String, Place)>>(),
            [
                0.0,
                HEAD + real(held_rows.saturating_sub(1)) * ROW + 1.0,
                WIDE,
            ],
        ))
        .collect();
    let band_spots: Vec<Spot> = laid
        .iter()
        .flat_map(|(band, top, tall)| {
            let track = top + HEAD;
            let mine = |wanted: Place| {
                plan.statements
                    .iter()
                    .copied()
                    .filter(|id| owner(id) == *band && placed.get(*id) == Some(&wanted))
                    .collect::<Vec<&String>>()
            };
            let landed: Vec<(&String, Place, String)> = mine(Place::Landed)
                .into_iter()
                .map(|id| ((age(id).unwrap_or(usize::MAX), Reverse(rank(id))), id))
                .collect::<BTreeMap<(usize, Reverse<usize>), &String>>()
                .into_values()
                .map(|id| (id, Place::Landed, note(id, Place::Landed)))
                .collect();
            let readied: Vec<(&String, Place, String)> = mine(Place::Ready)
                .into_iter()
                .map(|id| (id, Place::Ready, note(id, Place::Ready)))
                .collect();
            let blocked: Vec<(&String, usize)> = mine(Place::Blocked)
                .into_iter()
                .map(|id| (id, far(id)))
                .collect();
            stacked(&landed, [LANDED, track, BEYOND], *tall)
                .into_iter()
                .chain(stacked(&readied, [READIED, track, ACROSS], *tall))
                .chain(waiting(&blocked, track, *tall, farthest))
                .collect::<Vec<Spot>>()
        })
        .collect();
    let shelved: Vec<&String> = plan
        .statements
        .iter()
        .copied()
        .filter(|id| placed.get(*id) == Some(&Place::Shelved))
        .collect();
    let shelf_spots: Vec<Spot> = if shelved.len() <= SHELF {
        shelved
            .iter()
            .copied()
            .enumerate()
            .map(|(index, id)| Spot {
                id,
                place: Place::Shelved,
                form: Form::Flight,
                at: [real(index) * (CHIP + 8.0), shelf + HEAD, CHIP, STRIP],
                verb: "",
                note: String::new(),
            })
            .collect()
    } else {
        dotted(
            &shelved
                .iter()
                .map(|id| (*id, Place::Shelved))
                .collect::<Vec<(&String, Place)>>(),
            [0.0, shelf + HEAD + 1.0, WIDE],
        )
    };
    let spots: Vec<Spot> = hold_spots
        .into_iter()
        .chain(band_spots)
        .chain(shelf_spots)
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
                let proved = signed(id, Exit::Proved);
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
                capitalised(&machines(&signed(id, Exit::Proved))),
                machines(&signed(id, Exit::NotProved))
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
                        capitalised(&machines(&signed(id, Exit::Proved)))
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
            (true, false, None) => String::new(),
            (true, false, Some(kind)) => match kind {
                Place::Landed => {
                    let proved = signed(id, Exit::Proved);
                    let landed = age(id)
                        .map_or_else(String::new, |back| format!(" It landed {}.", when(back)));
                    match proved.is_empty() {
                        false => format!("{call} is done: proved by {}.{landed}", vouched(&proved)),
                        true => provenance(&read.view, accepted, id)
                            .rests
                            .into_iter()
                            .find(|(from, _)| from == id)
                            .map(|(_, step)| step)
                            .map_or_else(
                                || format!("{call} is done: it follows from what it needs.{landed}"),
                                |step| {
                                    format!(
                                        "{call} is done: it follows from {}, by the step of the \
                                         plan that {} proved.{landed}",
                                        listed(&names(
                                            &plan.premises.get(&step).cloned().unwrap_or_default()
                                        )),
                                        machines(&signed(&step, Exit::Proved))
                                    )
                                },
                            ),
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
                    machines(&signed(id, Exit::Proved)),
                    machines(&signed(id, Exit::NotProved))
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
        }
    };
    let prefix = stepped.map_or_else(String::new, |step| {
        let state = match (accepted.contains(step), rejected(step)) {
            (true, _) => format!("{} proved it", machines(&signed(step, Exit::Proved))),
            (false, true) => format!("{} did not prove it", machines(&signed(step, Exit::NotProved))),
            (false, false) => "no trusted machine has proved it yet".to_owned(),
        };
        format!(
            "The step of the plan for {}: it needs {}, and {state}. ",
            subject.map_or_else(String::new, &name),
            listed(&names(&plan.premises.get(step).cloned().unwrap_or_default()))
        )
    });
    let readied: Vec<&String> = plan
        .statements
        .iter()
        .copied()
        .filter(|id| placed.get(*id) == Some(&Place::Ready))
        .collect();
    let asking: Vec<String> = asks
        .iter()
        .filter_map(|line| line.split_first())
        .map(|(first, rest)| {
            let (id, kind, _) = *first;
            match (is_not(id), rest.len()) {
                (true, 0) => "resolve a contradiction".to_owned(),
                (true, many) => format!("resolve {many} claims that cannot all be true"),
                (false, _) => format!("{} {}", kind.verb(), bare_of(id)),
            }
        })
        .collect();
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
    let answers = [
        match readied.as_slice() {
            [] => "Nothing is ready now.".to_owned(),
            some => format!("Ready now: {}.", few(&names(some))),
        },
        match asking.as_slice() {
            [] => "Nothing waits for a person.".to_owned(),
            some => format!("Waits for a person: {}.", some.join("; ")),
        },
        match lately.as_slice() {
            [] => "Nothing landed lately.".to_owned(),
            some => format!("Landed lately: {}.", few(some)),
        },
    ]
    .join(" ");
    let caption = subject.map_or_else(|| answers.clone(), |id| format!("{prefix}{}", told(id)));
    let to_focus = |id: &String| (context.to)(&format!("focus {}", (context.label)(id)));
    let classed = |spot: &Spot| {
        let form = match spot.form {
            Form::Flight => "flight",
            Form::Dot => "dot",
        };
        ["item", form, spot.place.word()]
            .into_iter()
            .chain(read.states(spot.id))
            .chain(
                [
                    (subject == Some(spot.id)).then_some("focus"),
                    between.contains(spot.id).then_some("between"),
                    support.contains(spot.id).then_some("support"),
                    (spot.place == Place::Approve).then_some("ready"),
                ]
                .into_iter()
                .flatten(),
            )
            .collect::<Vec<&str>>()
            .join(" ")
    };
    let made: Vec<Item> = spots
        .iter()
        .map(|spot| {
            let shown = item("button", &classed(spot))
                .key(spot.id)
                .title(&title(spot.id))
                .to(&to_focus(spot.id))
                .place(spot.at);
            let call = match spot.place {
                Place::Approve => bare_of(spot.id),
                Place::Conflict
                | Place::Doubt
                | Place::Revise
                | Place::Ready
                | Place::Blocked
                | Place::Landed
                | Place::Shelved => name(spot.id),
            };
            match spot.form {
                Form::Dot => shown,
                Form::Flight => shown.with(
                    [
                        Some(item("span", "block")),
                        (!spot.verb.is_empty()).then(|| item("span", "verb").text(spot.verb)),
                        Some(item("span", "call").text(&call)),
                        (!spot.note.is_empty()).then(|| item("span", "note").text(&spot.note)),
                    ]
                    .into_iter()
                    .flatten(),
                ),
            }
        })
        .collect();
    let centres: BTreeMap<&String, [f64; 2]> = spots
        .iter()
        .map(|spot| {
            let [x, y, wide, tall] = spot.at;
            (
                spot.id,
                match spot.form {
                    Form::Dot => [x + wide / 2.0, y + tall / 2.0],
                    Form::Flight => [x + 11.0, y + tall / 2.0],
                },
            )
        })
        .collect();
    let path = |goal: &String| {
        std::iter::successors(plan.rank.get_key_value(goal).map(|(key, _)| *key), |id| {
            (far(id) > 1 && far(id) < cap)
                .then(|| chosen(id))
                .flatten()
                .and_then(|step| {
                    plan.premises
                        .get(step)?
                        .iter()
                        .copied()
                        .filter(|premise| open(premise))
                        .max_by_key(|premise| (far(premise), Reverse(rank(premise))))
                })
        })
        .take(cap)
        .collect::<Vec<&String>>()
    };
    let paths: BTreeMap<String, Item> = goals
        .iter()
        .copied()
        .filter(|goal| open(goal))
        .flat_map(|goal| {
            let chain = path(goal);
            let whole = under(goal).max(1);
            chain
                .iter()
                .copied()
                .zip(chain.iter().copied().skip(1))
                .take_while(|(_, lower)| owner(lower) == Some(goal))
                .filter_map(|(upper, lower)| {
                    let ([x1, y1], [x2, y2]) = (centres.get(upper)?, centres.get(lower)?);
                    let weight = (1 + (3 * under(upper) + whole / 2) / whole).min(4);
                    let key = format!("path {upper} {lower}");
                    Some((
                        key.clone(),
                        item("line", &format!("path w{weight}"))
                            .key(&key)
                            .place([*x1, *y1, *x2, *y2]),
                    ))
                })
                .collect::<Vec<(String, Item)>>()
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
    let figures = |goal: &String| -> String {
        match (present.contains(goal), placed.get(goal)) {
            (false, _) => "not in the log yet".to_owned(),
            (true, None) => String::new(),
            (true, Some(Place::Landed | Place::Conflict | Place::Doubt)) => "done".to_owned(),
            (true, Some(Place::Shelved)) => "set aside".to_owned(),
            (true, Some(Place::Ready | Place::Approve | Place::Revise | Place::Blocked))
                if far(goal) >= cap =>
            {
                "waits on set-aside work".to_owned()
            }
            (true, Some(Place::Ready | Place::Approve | Place::Revise | Place::Blocked)) => {
                format!("{} · {} open", counted(far(goal), "step"), under(goal))
            }
        }
    };
    let sparks = |goal: &String| {
        let values: Vec<(usize, Option<usize>)> = traced
            .iter()
            .map(|(at, distance)| (*at, distance.get(goal).copied()))
            .collect();
        let slot = SPARKS / real(values.len().max(1));
        values
            .iter()
            .enumerate()
            .filter_map(|(index, (at, value))| {
                let value = (*value)?;
                let changed = index
                    .checked_sub(1)
                    .and_then(|back| values.get(back))
                    .and_then(|(_, before)| *before)
                    .is_some_and(|before| before != value);
                let tall = 2.0 + 14.0 * real(value.min(tallest)) / real(tallest);
                let classes = ["bar", if *at <= count { "past" } else { "after" }]
                    .into_iter()
                    .chain(changed.then_some("tick"))
                    .chain((value >= cap).then_some("stuck"))
                    .collect::<Vec<&str>>()
                    .join(" ");
                let bar = item(if changed { "button" } else { "span" }, &classes)
                    .key(&format!("bar {index}"))
                    .place([
                        SPARK + real(index) * slot,
                        18.0 - tall,
                        (slot - 1.0).max(1.0),
                        tall,
                    ]);
                Some(match changed {
                    true => bar
                        .title(&format!(
                            "At action {at}, {} became {} from done.",
                            name(goal),
                            counted(value, "step")
                        ))
                        .to(&(context.to)(&format!("at {at}"))),
                    false => bar,
                })
            })
            .chain([item("span", "cursor").key("cursor").place([
                SPARK + SPARKS * real(count) / real(total.max(1)),
                0.0,
                1.0,
                STRIP,
            ])])
            .collect::<Vec<Item>>()
    };
    let hold = item("div", "frame hold")
        .key("hold")
        .place([0.0, 0.0, WIDE, HEAD + real(held_rows) * ROW])
        .with(
            std::iter::once(
                item("span", "head")
                    .text("Waits for a person")
                    .place([0.0, 0.0, WIDE, STRIP]),
            )
            .chain(asks.is_empty().then(|| {
                item("span", "empty")
                    .text("Nothing waits for a person.")
                    .place([0.0, HEAD, WIDE, STRIP])
            })),
        );
    let ruler = item("div", "frame axis")
        .key("axis")
        .place([0.0, axis, WIDE, HEAD])
        .with([
            item("span", "head")
                .text("waiting on work")
                .place([0.0, 0.0, WAITING, STRIP]),
            item("span", "head")
                .text("ready now")
                .place([READIED, 0.0, ACROSS, STRIP]),
            item("span", "head")
                .text("done, newest first")
                .place([LANDED, 0.0, BEYOND, STRIP]),
        ]);
    let band_frames: Vec<Item> = laid
        .iter()
        .map(|(band, top, tall)| {
            let deep = real(*tall) * ROW;
            let heading: Vec<Item> = match band {
                Some(goal) => std::iter::once(
                    item(
                        "button",
                        &std::iter::once("goal")
                            .chain(read.states(goal))
                            .collect::<Vec<&str>>()
                            .join(" "),
                    )
                    .key(goal)
                    .text(&name(goal))
                    .title(&title(goal))
                    .to(&to_focus(goal))
                    .place([0.0, 0.0, NAMED, STRIP]),
                )
                .chain([item("span", "figures").text(&figures(goal)).place([
                    FIGURES,
                    0.0,
                    SPARK - FIGURES - 8.0,
                    STRIP,
                ])])
                .chain(sparks(goal))
                .collect(),
                None => vec![
                    item("span", "head")
                        .text("Needed by no goal")
                        .place([0.0, 0.0, NAMED, STRIP]),
                    item("span", "figures")
                        .text(&format!(
                            "{} open",
                            plan.statements
                                .iter()
                                .filter(|id| owner(id).is_none() && open(id))
                                .count()
                        ))
                        .place([FIGURES, 0.0, SPARK - FIGURES - 8.0, STRIP]),
                ],
            };
            item("div", "frame band")
                .key(&format!("band {}", band.map_or("none", String::as_str)))
                .place([0.0, *top, WIDE, HEAD + deep])
                .with(heading.into_iter().chain([
                    item("span", "lane")
                        .key("lane")
                        .place([READIED - 4.0, HEAD, ACROSS + 8.0, deep]),
                    item("span", "line")
                        .key("line")
                        .place([LINE, HEAD, 2.0, deep]),
                ]))
        })
        .collect();
    let shelf_frame = item("div", "frame shelf")
        .key("shelf")
        .place([0.0, shelf, WIDE, HEAD + ROW])
        .with(
            std::iter::once(
                item("span", "head")
                    .text("Set aside in this view")
                    .place([0.0, 0.0, WIDE, STRIP]),
            )
            .chain(shelved.is_empty().then(|| {
                item("span", "empty")
                    .text("Nothing is set aside.")
                    .place([0.0, HEAD, WIDE, STRIP])
            })),
        );
    let field = item("div", "field")
        .key("field")
        .place([0.0, 0.0, WIDE, high])
        .with(
            [hold, ruler]
                .into_iter()
                .chain(band_frames)
                .chain([
                    shelf_frame,
                    item("svg", "lines")
                        .key("lines")
                        .place([0.0, 0.0, WIDE, high])
                        .with(paths.into_values().chain(need_lines)),
                ])
                .chain(made),
        );
    Ok(item("div", "approach").with([
        item("p", "caption").key("caption").text(&caption),
        field,
        item("p", "legend").key("legend").text(LEGEND),
    ]))
}
