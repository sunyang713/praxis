use crate::draw::{Item, item, real};
use crate::views::{Applies, Context, Relations, Surface};
use crate::world::{Mark, Read};
use praxis_log::{Action, Claim, View, provenance};
use std::collections::{BTreeMap, BTreeSet};

pub const VIEW: Surface = Surface {
    name: "elimination",
    sheet: include_str!("elimination.css"),
    applies,
    draw,
};

const NAMES: [&str; 5] = ["cause", "cause-1", "entails-1", "entails-2", "observed-1"];

const HOLDS: &str = "true";

const FAILS: &str = "false";

const SIDE: f64 = 540.0;

const RIM: f64 = 228.0;

const ORBITS: [f64; 3] = [106.0, 128.0, 150.0];

const CROWD: usize = 5;

const BODY: [f64; 2] = [104.0, 72.0];

const SHAPE: [f64; 3] = [52.0, 17.0, 14.0];

const FACET: f64 = 8.0;

const CORE: f64 = 14.0;

const SPAN: [f64; 2] = [20.0, 340.0];

const STEP: f64 = 6.0;

const BEYOND: f64 = 18.0;

const HAND: [f64; 2] = [14.0, 26.0];

const GAP: f64 = 3.0;

const HUB: f64 = 56.0;

const RULE: f64 = 12.0;

const MARK: [f64; 2] = [10.0, 6.0];

const STATUS: [(&str, &str); 6] = [
    ("unborn", "not in the log at this position"),
    ("contradiction", "in a contradiction"),
    ("aside", "set aside"),
    ("contested", "contested"),
    ("derived", "derived"),
    ("accepted", "accepted"),
];

const LEGEND: &str = "Each body is a hypothesis, and each side of its shape is a fact that it \
                      entails. The rim is the investigation's clock: each mark on it is an item \
                      of evidence, placed by when it arrived and larger the more hypotheses it \
                      refutes, solid when accepted, hollow while no trusted source confirms it, \
                      struck when set aside, half amber when its sources disagree, and red in a \
                      contradiction. A line runs from an item to each hypothesis that it \
                      contradicts and breaks the side that failed. A refuted hypothesis falls to \
                      the outer circle, and the one that alone stands moves to the centre. Not \
                      trusting a source, or setting an item aside, takes its cuts away, and what \
                      they cut stands again. The squares at the top are the rules: that one cause \
                      holds, and that a cause entails its facts.";

type Rank = (i64, String);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Standing {
    Stands,
    Fallen,
    Concluded,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Role {
    Focus,
    Now,
}

struct Hypothesis<'a> {
    rank: Rank,
    claim: Option<&'a String>,
    denial: Option<&'a String>,
    facts: Vec<&'a String>,
}

struct Cut<'a> {
    step: &'a String,
    evidence: Option<&'a String>,
    fact: Option<&'a String>,
    hypothesis: usize,
}

struct Case<'a> {
    hypotheses: Vec<Hypothesis<'a>>,
    evidence: Vec<&'a String>,
    rules: Vec<&'a String>,
    cuts: Vec<Cut<'a>>,
    eliminations: Vec<(&'a String, usize)>,
    conflicts: Vec<(&'a String, Vec<&'a String>)>,
    exhausted: Option<&'a String>,
}

#[derive(Clone, Copy)]
enum Subject<'a> {
    Hypothesis {
        at: usize,
        fact: Option<&'a String>,
        step: Option<&'a String>,
        concluding: bool,
    },
    Evidence(&'a String),
    Rule(&'a String),
    Conflict(usize),
    Exhausted(&'a String),
}

fn applies(relations: &Relations) -> Applies {
    if NAMES
        .iter()
        .all(|name| relations.get(*name).is_some_and(|pairs| !pairs.is_empty()))
    {
        Applies::Yes
    } else {
        Applies::No
    }
}

fn ranked(value: &str) -> Rank {
    (value.parse().unwrap_or(i64::MAX), value.to_owned())
}

fn related<'a>(end: &'a View, name: &str) -> BTreeMap<&'a String, &'a String> {
    end.relations
        .get(name)
        .into_iter()
        .flatten()
        .map(|(claim, value)| (claim, value))
        .collect()
}

fn logged<'a>(end: &'a View, ids: &BTreeSet<&'a String>) -> Vec<&'a String> {
    end.order.iter().filter(|id| ids.contains(id)).collect()
}

fn case(end: &View) -> Case<'_> {
    let cause = related(end, "cause");
    let number = related(end, "cause-1");
    let of = related(end, "entails-1");
    let place = related(end, "entails-2");
    let observes = related(end, "observed-1");
    let stated = |value: &str| {
        cause
            .iter()
            .filter(|(_, held)| held.as_str() == value)
            .filter_map(|(id, _)| Some((ranked(number.get(id)?), *id)))
            .collect::<BTreeMap<Rank, &String>>()
    };
    let (holds, fails) = (stated(HOLDS), stated(FAILS));
    let hypotheses: Vec<Hypothesis<'_>> = holds
        .keys()
        .chain(fails.keys())
        .cloned()
        .chain(of.values().map(|hypothesis| ranked(hypothesis)))
        .collect::<BTreeSet<Rank>>()
        .into_iter()
        .map(|rank| Hypothesis {
            claim: holds.get(&rank).copied(),
            denial: fails.get(&rank).copied(),
            facts: of
                .iter()
                .filter(|(_, hypothesis)| ranked(hypothesis) == rank)
                .map(|(id, _)| {
                    (
                        place.get(id).map_or_else(|| ranked(""), |at| ranked(at)),
                        *id,
                    )
                })
                .collect::<BTreeSet<(Rank, &String)>>()
                .into_iter()
                .map(|(_, id)| id)
                .collect(),
            rank,
        })
        .collect();
    let named: BTreeSet<&String> = cause
        .keys()
        .chain(of.keys())
        .chain(observes.keys())
        .copied()
        .collect();
    let ruling: BTreeSet<&String> = end
        .relations
        .get("uses")
        .into_iter()
        .flatten()
        .filter(|(id, symbol)| {
            symbol.as_str() == "cause"
                && !named.contains(id)
                && end
                    .claims
                    .get(id)
                    .is_some_and(|entry| entry.premises.is_empty())
        })
        .map(|(id, _)| id)
        .collect();
    let evidence = logged(end, &observes.keys().copied().collect());
    let held: BTreeSet<&String> = evidence.iter().copied().collect();
    let entailed: BTreeSet<&String> = hypotheses
        .iter()
        .flat_map(|hypothesis| hypothesis.facts.iter().copied())
        .collect();
    let denied: BTreeMap<&String, usize> = hypotheses
        .iter()
        .enumerate()
        .filter_map(|(at, hypothesis)| hypothesis.denial.map(|denial| (denial, at)))
        .collect();
    let claimed: BTreeMap<&String, usize> = hypotheses
        .iter()
        .enumerate()
        .filter_map(|(at, hypothesis)| hypothesis.claim.map(|claim| (claim, at)))
        .collect();
    let steps: Vec<(&String, &Claim)> = end
        .order
        .iter()
        .filter_map(|id| end.claims.get_key_value(id))
        .filter(|(_, entry)| !entry.premises.is_empty())
        .collect();
    Case {
        cuts: steps
            .iter()
            .filter_map(|&(step, entry)| {
                Some(Cut {
                    hypothesis: *denied.get(entry.conclusion.as_ref()?)?,
                    step,
                    evidence: entry.premises.iter().find(|premise| held.contains(premise)),
                    fact: entry
                        .premises
                        .iter()
                        .find(|premise| entailed.contains(premise)),
                })
            })
            .collect(),
        eliminations: steps
            .iter()
            .filter_map(|&(step, entry)| Some((step, *claimed.get(entry.conclusion.as_ref()?)?)))
            .collect(),
        conflicts: steps
            .iter()
            .filter(|(_, entry)| {
                entry.conclusion.is_none()
                    && entry.premises.iter().all(|premise| held.contains(premise))
            })
            .map(|&(step, entry)| (step, logged(end, &entry.premises.iter().collect())))
            .collect(),
        exhausted: steps
            .iter()
            .find(|(_, entry)| {
                entry.conclusion.is_none()
                    && entry
                        .premises
                        .iter()
                        .any(|premise| denied.contains_key(premise))
            })
            .map(|&(step, _)| step),
        rules: logged(end, &ruling),
        hypotheses,
        evidence,
    }
}

fn about<'a>(case: &Case<'a>, id: &str) -> Option<Subject<'a>> {
    let claimed = case
        .hypotheses
        .iter()
        .position(|hypothesis| hypothesis.claim.is_some_and(|claim| claim == id));
    let denied = case
        .hypotheses
        .iter()
        .position(|hypothesis| hypothesis.denial.is_some_and(|denial| denial == id));
    let fact = case
        .hypotheses
        .iter()
        .enumerate()
        .find_map(|(at, hypothesis)| {
            hypothesis
                .facts
                .iter()
                .find(|fact| fact.as_str() == id)
                .map(|fact| (at, *fact))
        });
    [
        claimed.map(|at| Subject::Hypothesis {
            at,
            fact: None,
            step: None,
            concluding: true,
        }),
        denied.map(|at| Subject::Hypothesis {
            at,
            fact: None,
            step: None,
            concluding: false,
        }),
        fact.map(|(at, fact)| Subject::Hypothesis {
            at,
            fact: Some(fact),
            step: None,
            concluding: false,
        }),
        case.cuts
            .iter()
            .find(|cut| cut.step == id)
            .map(|cut| Subject::Hypothesis {
                at: cut.hypothesis,
                fact: cut.fact,
                step: Some(cut.step),
                concluding: false,
            }),
        case.eliminations
            .iter()
            .find(|(step, _)| *step == id)
            .map(|(step, at)| Subject::Hypothesis {
                at: *at,
                fact: None,
                step: Some(*step),
                concluding: true,
            }),
        case.evidence
            .iter()
            .find(|item| item.as_str() == id)
            .copied()
            .map(Subject::Evidence),
        case.rules
            .iter()
            .find(|rule| rule.as_str() == id)
            .copied()
            .map(Subject::Rule),
        case.conflicts
            .iter()
            .position(|(not, _)| *not == id)
            .map(Subject::Conflict),
        case.exhausted
            .filter(|not| not.as_str() == id)
            .map(Subject::Exhausted),
    ]
    .into_iter()
    .flatten()
    .next()
}

fn polar(angle: f64, radius: f64) -> [f64; 2] {
    let turned = angle.to_radians();
    [
        SIDE / 2.0 + radius * turned.sin(),
        SIDE / 2.0 - radius * turned.cos(),
    ]
}

fn slot(at: usize, count: usize) -> f64 {
    match count {
        0 | 1 => 180.0,
        _ => SPAN[0] + (SPAN[1] - SPAN[0]) * real(at) / real(count - 1),
    }
}

fn home(at: usize, count: usize) -> f64 {
    360.0 * real(at) / real(count.max(1))
}

fn corner(side: usize, sides: usize) -> [f64; 2] {
    let turned = std::f64::consts::TAU * real(side) / real(sides.max(3));
    [
        SHAPE[0] + SHAPE[2] * turned.sin(),
        SHAPE[1] - SHAPE[2] * turned.cos(),
    ]
}

fn between(one: [f64; 2], other: [f64; 2], share: f64) -> [f64; 2] {
    [
        one[0] + (other[0] - one[0]) * share,
        one[1] + (other[1] - one[1]) * share,
    ]
}

fn unit(from: [f64; 2], to: [f64; 2]) -> [f64; 2] {
    let [across, down] = [to[0] - from[0], to[1] - from[1]];
    let length = across.hypot(down).max(f64::EPSILON);
    [across / length, down / length]
}

fn listed(words: &[String]) -> String {
    match words {
        [] => String::new(),
        [only] => only.clone(),
        [first, second] => format!("{first} and {second}"),
        [rest @ .., last] => format!("{}, and {last}", rest.join(", ")),
    }
}

fn plural(count: usize) -> String {
    match count {
        1 => "1 hypothesis".to_owned(),
        _ => format!("{count} hypotheses"),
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

fn status(states: &[&str]) -> &'static str {
    match STATUS.iter().find(|(state, _)| states.contains(state)) {
        Some((_, words)) => words,
        None => "not yet proved",
    }
}

fn joined<'w>(parts: impl IntoIterator<Item = &'w str>) -> String {
    parts.into_iter().collect::<Vec<&str>>().join(" ")
}

fn voices<'a>(read: &'a Read, claim: &str, sign: &dyn Fn(&'a Action) -> Vec<&'a Action>) -> Vec<(&'a String, bool)> {
    read.view
        .actions
        .iter()
        .filter(|action| action.claim == *claim).flat_map(sign)
        .map(|action| (&action.key, read.view.keys.contains(&action.key)))
        .fold(
            Vec::new(),
            |found: Vec<(&String, bool)>, (machine, counts)| match found
                .iter()
                .any(|(seen, _)| *seen == machine)
            {
                true => found
                    .into_iter()
                    .map(|(seen, was)| (seen, was || (seen == machine && counts)))
                    .collect(),
                false => found.into_iter().chain([(machine, counts)]).collect(),
            },
        )
}

fn draw(context: &Context<'_>) -> Result<Item, String> {
    let read = context.read;
    let end = &context.end.view;
    let case = case(end);
    let count = case.hypotheses.len();
    let items = case.evidence.len();
    let sound = read.upheld();
    let accepted = |id: &String| read.accepted.contains(id);
    let born = |id: &String| read.view.claims.contains_key(id);
    let present: Vec<bool> = case
        .hypotheses
        .iter()
        .map(|hypothesis| hypothesis.claim.or(hypothesis.denial).is_some_and(born))
        .collect();
    let fallen: Vec<bool> = case
        .hypotheses
        .iter()
        .map(|hypothesis| hypothesis.denial.is_some_and(accepted))
        .collect();
    let left = present
        .iter()
        .zip(&fallen)
        .filter(|(here, down)| **here && !**down)
        .count();
    let standing: Vec<Standing> = case
        .hypotheses
        .iter()
        .zip(&fallen)
        .map(|(hypothesis, down)| {
            match (*down, left == 1 && hypothesis.claim.is_some_and(accepted)) {
                (true, _) => Standing::Fallen,
                (false, true) => Standing::Concluded,
                (false, false) => Standing::Stands,
            }
        })
        .collect();
    let stand = |at: usize| standing.get(at).copied().unwrap_or(Standing::Stands);
    let live = |cut: &Cut<'_>| sound.contains(cut.step);
    let orbit = if count > CROWD { ORBITS[1] } else { ORBITS[0] };
    let centre = |at: usize| match stand(at) {
        Standing::Concluded => [SIDE / 2.0, SIDE / 2.0],
        Standing::Stands => polar(home(at, count), orbit),
        Standing::Fallen => polar(home(at, count), ORBITS[2]),
    };
    let cutting = |item: &String, held: bool| {
        case.cuts
            .iter()
            .filter(|cut| cut.evidence == Some(item) && born(cut.step) && live(cut) == held)
            .map(|cut| cut.hypothesis)
            .collect::<BTreeSet<usize>>()
    };
    let weight = |item: &String| cutting(item, true).len();
    let size = |item: &String| MARK[0] + MARK[1] * real(weight(item).min(3));
    let angle = |item: &String| {
        case.evidence
            .iter()
            .position(|held| *held == item)
            .map(|at| slot(at, items))
    };
    let premises_of = |step: &String| {
        end.claims.get(step).map_or_else(Vec::new, |entry| {
            entry.premises.iter().collect::<Vec<&String>>()
        })
    };
    let focus = (context.id)(&context.state.focus);
    let now = read.view.actions.last().map(|action| action.claim.clone());
    let chosen = std::iter::once((focus.as_str(), Role::Focus))
        .chain(now.as_deref().map(|claim| (claim, Role::Now)))
        .find_map(|(id, role)| about(&case, id).map(|found| (found, role)));
    let focusing = chosen.is_some_and(|(_, role)| role == Role::Focus);
    let (lit_steps, premised, lit_bodies, own): (
        Vec<&String>,
        BTreeSet<&String>,
        BTreeSet<usize>,
        BTreeSet<&String>,
    ) = match chosen.map(|(subject, _)| subject) {
        Some(Subject::Hypothesis {
            at,
            fact,
            step,
            concluding,
        }) => {
            let steps: Vec<&String> = step.map_or_else(
                || {
                    case.cuts
                        .iter()
                        .filter(|cut| {
                            cut.hypothesis == at
                                && born(cut.step)
                                && fact.is_none_or(|fact| cut.fact == Some(fact))
                        })
                        .map(|cut| cut.step)
                        .chain(
                            case.eliminations
                                .iter()
                                .filter(|(elimination, of)| {
                                    *of == at
                                        && concluding
                                        && born(elimination)
                                        && stand(at) == Standing::Concluded
                                })
                                .map(|(elimination, _)| *elimination),
                        )
                        .collect()
                },
                |step| vec![step],
            );
            let premised: BTreeSet<&String> =
                steps.iter().flat_map(|step| premises_of(step)).collect();
            let bodies = std::iter::once(at)
                .chain(
                    case.hypotheses
                        .iter()
                        .enumerate()
                        .filter(|(_, hypothesis)| {
                            hypothesis
                                .denial
                                .is_some_and(|denial| premised.contains(denial))
                        })
                        .map(|(other, _)| other),
                )
                .collect();
            let own = case
                .hypotheses
                .get(at)
                .map_or_else(BTreeSet::new, |hypothesis| {
                    hypothesis
                        .claim
                        .into_iter()
                        .chain(hypothesis.denial)
                        .chain(fact)
                        .collect()
                });
            (steps, premised, bodies, own)
        }
        Some(Subject::Evidence(item_id)) => {
            let steps: Vec<&String> = case
                .cuts
                .iter()
                .filter(|cut| cut.evidence == Some(item_id) && born(cut.step))
                .map(|cut| cut.step)
                .collect();
            let premised = steps
                .iter()
                .flat_map(|step| premises_of(step))
                .filter(|premise| *premise != item_id)
                .collect();
            let bodies = case
                .cuts
                .iter()
                .filter(|cut| steps.contains(&cut.step))
                .map(|cut| cut.hypothesis)
                .collect();
            (steps, premised, bodies, BTreeSet::from([item_id]))
        }
        Some(Subject::Rule(rule)) => (
            Vec::new(),
            BTreeSet::new(),
            BTreeSet::new(),
            BTreeSet::from([rule]),
        ),
        Some(Subject::Conflict(at)) => case.conflicts.get(at).map_or_else(
            || {
                (
                    Vec::new(),
                    BTreeSet::new(),
                    BTreeSet::new(),
                    BTreeSet::new(),
                )
            },
            |(not, held)| {
                (
                    vec![*not],
                    held.iter().copied().collect(),
                    BTreeSet::new(),
                    BTreeSet::from([*not]),
                )
            },
        ),
        Some(Subject::Exhausted(not)) => (
            vec![not],
            premises_of(not).into_iter().collect(),
            (0..count).collect(),
            BTreeSet::from([not]),
        ),
        None => (
            Vec::new(),
            BTreeSet::new(),
            BTreeSet::new(),
            BTreeSet::new(),
        ),
    };
    let lit_ids: BTreeSet<&String> = own
        .iter()
        .chain(&premised)
        .copied()
        .chain(
            case.cuts
                .iter()
                .filter(|cut| lit_steps.contains(&cut.step))
                .flat_map(|cut| cut.evidence.into_iter().chain(cut.fact)),
        )
        .collect();
    let flags = |id: &String| {
        [
            premised.contains(id).then_some("premise"),
            own.contains(id).then_some("subject"),
            (focus == *id).then_some("focus"),
            lit_ids.contains(id).then_some("lit"),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<&'static str>>()
    };
    let classed = |kind: &'static str, id: &String, more: Option<&'static str>| {
        joined(
            std::iter::once(kind)
                .chain(read.states(id))
                .chain(flags(id))
                .chain(more),
        )
    };
    let quoted = |id: &String| format!("“{}”", (context.reading)(id));
    let told = |id: &String| {
        let state = status(&read.states(id));
        match accepted(id) {
            true => format!("{} It is {state}.", (context.reading)(id)),
            false => format!("{}: {}", capitalised(state), (context.reading)(id)),
        }
    };
    let machine = |hash: &String| (context.named)(hash);
    let sources = |id: &String| {
        voices(read, id, &|action| praxis_log::exit(action.exit, || vec![action], Vec::new))
            .into_iter()
            .map(|(hash, counts)| match counts {
                true => machine(hash),
                false => format!("{} (not trusted here)", machine(hash)),
            })
            .collect::<Vec<String>>()
    };
    let doubters = |id: &String| {
        listed(
            &voices(read, id, &|action| praxis_log::exit(action.exit, Vec::new, || vec![action]))
                .into_iter()
                .map(|(hash, _)| machine(hash))
                .collect::<Vec<String>>(),
        )
    };
    let reported = |id: &String| match sources(id).as_slice() {
        [] => format!("No source has confirmed {}", quoted(id)),
        names => format!("{} reported {}", capitalised(&listed(names)), quoted(id)),
    };
    let called = |at: usize| {
        case.hypotheses
            .get(at)
            .and_then(|hypothesis| hypothesis.claim.or(hypothesis.denial))
            .map_or_else(String::new, &quoted)
    };
    let idle = |cut: &Cut<'_>| {
        let untrusted = |id: &String| {
            voices(read, id, &|action| praxis_log::exit(action.exit, || vec![action], Vec::new))
                .into_iter()
                .filter(|(_, counts)| !counts)
                .map(|(hash, _)| machine(hash))
                .collect::<Vec<String>>()
        };
        [
            cut.evidence
                .filter(|id| read.view.aside.contains(*id))
                .map(|_| "the item is set aside here".to_owned()),
            cut.evidence
                .filter(|id| !accepted(id))
                .map(|id| match untrusted(id).as_slice() {
                    [] => "no trusted source has confirmed the item".to_owned(),
                    [only] => format!("{only} is not trusted here"),
                    names => format!("{} are not trusted here", listed(names)),
                }),
            cut.fact
                .filter(|fact| !accepted(fact))
                .map(|_| "the fact is not accepted here".to_owned()),
            (!accepted(cut.step)).then(|| "no trusted machine has proved the cut".to_owned()),
        ]
        .into_iter()
        .flatten()
        .next()
        .unwrap_or_else(|| "a premise of the cut is not accepted here".to_owned())
    };
    let restored = |change: &str| -> Result<Vec<String>, String> {
        let marks = (context.probe)(change)?;
        Ok(case
            .hypotheses
            .iter()
            .filter(|hypothesis| {
                hypothesis
                    .denial
                    .is_some_and(|denial| marks.get(denial) == Some(&Mark::Unaccepted))
            })
            .filter_map(|hypothesis| hypothesis.claim.or(hypothesis.denial))
            .map(&quoted)
            .collect())
    };
    let traced = |id: &String| {
        voices(read, id, &|action| praxis_log::exit(action.exit, || vec![action], Vec::new))
            .into_iter()
            .filter(|(_, counts)| *counts)
            .map(|(hash, _)| hash)
            .collect::<Vec<&String>>()
    };
    let hypothesis_said = |at: usize, fact: Option<&String>| -> Result<Vec<String>, String> {
        let name = called(at);
        let facts = case
            .hypotheses
            .get(at)
            .map_or(0, |hypothesis| hypothesis.facts.len());
        let (cutting, waiting): (Vec<&Cut<'_>>, Vec<&Cut<'_>>) = case
            .cuts
            .iter()
            .filter(|cut| cut.hypothesis == at && born(cut.step))
            .partition(|cut| live(cut));
        let broken = cutting
            .iter()
            .filter_map(|cut| cut.fact)
            .collect::<BTreeSet<&String>>()
            .len();
        let denial = case
            .hypotheses
            .get(at)
            .and_then(|hypothesis| hypothesis.denial);
        let head = match (stand(at), broken) {
            (Standing::Concluded, _) => format!(
                "{name} alone stands, so it is concluded: every other hypothesis is refuted, and \
                 the rule of one cause leaves only it."
            ),
            (Standing::Fallen, 0) => format!(
                "{name} is refuted: its denial is {}.",
                denial.map_or("accepted", |denial| status(&read.states(denial)))
            ),
            (Standing::Fallen, broken) => format!(
                "{name} is refuted: accepted evidence contradicts {broken} of the {facts} facts \
                 that it entails."
            ),
            (Standing::Stands, _) => format!(
                "{name} stands: no accepted evidence contradicts any of the {facts} facts that it \
                 entails."
            ),
        };
        let focused = fact.map(|fact| {
            let against: Vec<String> = cutting
                .iter()
                .filter(|cut| cut.fact == Some(fact))
                .filter_map(|cut| cut.evidence)
                .map(&quoted)
                .collect();
            match against.as_slice() {
                [] => format!(
                    "The fact in focus, {}, is contradicted by no accepted evidence.",
                    quoted(fact)
                ),
                _ => format!(
                    "The fact in focus, {}, is contradicted by {}.",
                    quoted(fact),
                    listed(&against)
                ),
            }
        });
        let cuts: Vec<String> = cutting
            .iter()
            .filter_map(|cut| {
                let id = cut.evidence?;
                let against = cut
                    .fact
                    .map_or_else(String::new, |fact| format!(", against {}", quoted(fact)));
                let doubted = match read.states(id).contains(&"contested") {
                    true => format!(", though {} did not confirm it", doubters(id)),
                    false => String::new(),
                };
                Some(format!("{}{against}{doubted}.", reported(id)))
            })
            .collect();
        let provers: Vec<String> = cutting
            .iter()
            .flat_map(|cut| traced(cut.step))
            .map(&machine)
            .collect::<BTreeSet<String>>()
            .into_iter()
            .collect();
        let proved = (!provers.is_empty()).then(|| {
            format!(
                "{} proved each cut from the item, the fact, and the rule that a cause entails \
                 its facts.",
                capitalised(&listed(&provers))
            )
        });
        let would: Vec<String> = waiting
            .iter()
            .filter_map(|cut| {
                let id = cut.evidence?;
                Some(format!(
                    "{} would cut it too, but {}.",
                    quoted(id),
                    idle(cut)
                ))
            })
            .collect();
        let accepted_items = case.evidence.iter().filter(|id| accepted(id)).count();
        let fits = (stand(at) == Standing::Stands).then(|| match accepted_items {
            0 => "No item of evidence is accepted yet. An item that fits it will add nothing to \
                  it: it stands only while nothing refutes it."
                .to_owned(),
            _ => format!(
                "Of the {} accepted, none cuts it, and an item that fits it adds nothing to it: \
                 it stands only because nothing has refuted it.",
                counted(accepted_items, "item")
            ),
        });
        let rests: Vec<String> = match (
            stand(at),
            case.hypotheses
                .get(at)
                .and_then(|hypothesis| hypothesis.claim),
        ) {
            (Standing::Concluded, Some(claim)) => {
                let reached: BTreeSet<String> = provenance(&read.view, &read.accepted, claim)
                    .rests
                    .into_iter()
                    .flat_map(|(from, to)| [from, to])
                    .collect();
                let hashes: Vec<&String> = case
                    .evidence
                    .iter()
                    .filter(|id| reached.contains(id.as_str()))
                    .flat_map(|id| traced(id))
                    .fold(Vec::new(), |seen: Vec<&String>, hash| {
                        match seen.contains(&hash) {
                            true => seen,
                            false => seen.into_iter().chain([hash]).collect(),
                        }
                    });
                let names: Vec<String> = hashes.iter().map(|hash| machine(hash)).collect();
                let sensitive = hashes
                    .iter()
                    .map(|hash| restored(&format!("trust {hash}")).map(|back| (hash, back)))
                    .collect::<Result<Vec<_>, String>>()?
                    .into_iter()
                    .filter(|(_, back)| !back.is_empty())
                    .map(|(hash, back)| {
                        format!(
                            "If {} were not trusted, {} would stand again.",
                            machine(hash),
                            listed(&back)
                        )
                    });
                std::iter::once(format!("It rests on evidence from {}.", listed(&names)))
                    .chain(sensitive)
                    .collect()
            }
            _ => Vec::new(),
        };
        let cutters: BTreeSet<&String> = cutting
            .iter()
            .filter_map(|cut| cut.evidence)
            .flat_map(&traced)
            .collect();
        let lone = match (stand(at), cutters.iter().next(), cutters.len()) {
            (Standing::Fallen, Some(hash), 1) => {
                let back = restored(&format!("trust {hash}"))?;
                (!back.is_empty()).then(|| {
                    format!(
                        "Every cut comes from {}: if it were not trusted, {name} would stand \
                         again.",
                        machine(hash)
                    )
                })
            }
            _ => None,
        };
        Ok(focused
            .into_iter()
            .chain([head])
            .chain(cuts)
            .chain(proved)
            .chain(would)
            .chain(fits)
            .chain(rests)
            .chain(lone)
            .collect())
    };
    let evidence_said = |id: &String| -> Result<Vec<String>, String> {
        let state = [
            (!born(id)).then(|| "It is not in the log at this position.".to_owned()),
            read.view
                .aside
                .contains(id)
                .then(|| "It is set aside here, so it cuts nothing.".to_owned()),
            read.states(id).contains(&"contested").then(|| {
                format!(
                    "It is contested: {} did not confirm it, and it counts until it is set aside \
                     or its source is not trusted.",
                    doubters(id)
                )
            }),
            (born(id) && !accepted(id) && !read.view.aside.contains(id))
                .then(|| "It is not accepted here, so it cuts nothing.".to_owned()),
        ];
        let clashes: Vec<String> = case
            .conflicts
            .iter()
            .filter(|(not, held)| born(not) && held.contains(&id))
            .flat_map(|(not, held)| {
                let clash = sound.contains(*not);
                held.iter()
                    .filter(|other| **other != id)
                    .map(|other| {
                        format!(
                            "{} {} from {}{}.",
                            if accepted(not) {
                                "It cannot be true together with"
                            } else {
                                "Not yet proved here: that it cannot be true together with"
                            },
                            quoted(other),
                            listed(&sources(other)),
                            if clash {
                                ", and both are accepted here: a contradiction"
                            } else {
                                ""
                            }
                        )
                    })
                    .collect::<Vec<String>>()
            })
            .collect();
        let all: Vec<&Cut<'_>> = case
            .cuts
            .iter()
            .filter(|cut| cut.evidence == Some(id))
            .collect();
        let (cutting, waiting): (Vec<&Cut<'_>>, Vec<&Cut<'_>>) = all
            .iter()
            .copied()
            .filter(|cut| born(cut.step))
            .partition(|cut| live(cut));
        let names = |cuts: &[&Cut<'_>]| {
            listed(
                &cuts
                    .iter()
                    .map(|cut| called(cut.hypothesis))
                    .collect::<Vec<String>>(),
            )
        };
        let verdict = match (all.is_empty(), cutting.is_empty(), waiting.first()) {
            (true, _, _) => {
                "It fits every hypothesis, so it cuts none: it is no evidence for any of them."
                    .to_owned()
            }
            (false, false, _) => format!("It cuts {}.", names(&cutting)),
            (false, true, Some(first)) => {
                format!("It would cut {}, but {}.", names(&waiting), idle(first))
            }
            (false, true, None) => {
                "What it cuts is not yet in the log at this position.".to_owned()
            }
        };
        let back = match cutting.is_empty() {
            true => Vec::new(),
            false => restored(&format!("aside {}", (context.label)(id)))?,
        };
        let spared = (!back.is_empty())
            .then(|| format!("If it were set aside, {} would stand again.", listed(&back)));
        Ok(std::iter::once(format!("{}.", reported(id)))
            .chain(state.into_iter().flatten())
            .chain(clashes)
            .chain([verdict])
            .chain(spared)
            .collect())
    };
    let rule_said = |rule: &String| {
        let cuts = case
            .cuts
            .iter()
            .filter(|cut| born(cut.step) && premises_of(cut.step).contains(&rule))
            .count();
        let ends = case
            .eliminations
            .iter()
            .filter(|(step, _)| born(step) && premises_of(step).contains(&rule))
            .count();
        vec![
            format!("{} It is {}.", quoted(rule), status(&read.states(rule))),
            format!(
                "It is a premise of {} and of {}.",
                counted(cuts, "cut"),
                counted(ends, "conclusion")
            ),
        ]
    };
    let conflict_said = |at: usize| {
        match case.conflicts.get(at) {
            None => Vec::new(),
            Some((not, held)) => {
            let clash = sound.contains(*not);
            let pairs: Vec<String> = held
                .iter()
                .map(|id| format!("{} from {}", quoted(id), listed(&sources(id))))
                .collect();
            vec![
                format!(
                    "{}{} cannot {} be true.",
                    if accepted(not) { "" } else { "Not yet proved here: that " },
                    listed(&pairs),
                    if held.len() == 2 { "both" } else { "all" }
                ),
                match (clash, accepted(not)) {
                    (true, _) => "All are accepted here: a contradiction, which setting one \
                                  aside, or not trusting its source, ends."
                        .to_owned(),
                    (false, true) => {
                        "They are not all accepted here, so no contradiction stands.".to_owned()
                    }
                    (false, false) => {
                        "No trusted machine has proved it here, so no contradiction stands."
                            .to_owned()
                    }
                },
            ]
            }
        }
    };
    let exhausted_said = |not: &String| {
        let clash = sound.contains(not);
        vec![
            "If every hypothesis were refuted, none would stand, against the rule of one cause."
                .to_owned(),
            match (clash, left) {
                (true, _) => "Every hypothesis is refuted here: a hypothesis is missing, or an \
                              item of evidence is wrong."
                    .to_owned(),
                (false, 1) => "1 hypothesis stands here.".to_owned(),
                (false, many) => format!("{many} hypotheses stand here."),
            },
        ]
    };
    let summary = || {
        let concluded = standing
            .iter()
            .position(|held| *held == Standing::Concluded);
        let shown = present.iter().filter(|here| **here).count();
        vec![match (left, concluded) {
            (0, _) => "No hypothesis stands.".to_owned(),
            (_, Some(at)) => format!("{} alone stands.", called(at)),
            (1, None) => "One hypothesis stands, and it is not yet concluded.".to_owned(),
            (many, None) => format!("{many} of the {} stand.", plural(shown)),
        }]
    };
    let said: Vec<String> = match chosen.map(|(subject, _)| subject) {
        Some(Subject::Hypothesis { at, fact, .. }) => hypothesis_said(at, fact)?,
        Some(Subject::Evidence(id)) => evidence_said(id)?,
        Some(Subject::Rule(rule)) => rule_said(rule),
        Some(Subject::Conflict(at)) => conflict_said(at),
        Some(Subject::Exhausted(not)) => exhausted_said(not),
        None => summary(),
    };
    let focused = |id: &String| (context.to)(&format!("focus {}", (context.label)(id)));
    let blades: Vec<Item> = case
        .cuts
        .iter()
        .filter(|cut| born(cut.step))
        .filter_map(|cut| {
            let id = cut.evidence?;
            let start = polar(angle(id)?, RIM - size(id) / 2.0 - 1.0);
            let shape = case.hypotheses.get(cut.hypothesis)?;
            let sides = shape.facts.len();
            let target = cut
                .fact
                .and_then(|fact| shape.facts.iter().position(|held| *held == fact))
                .map_or([SHAPE[0], SHAPE[1]], |side| {
                    between(corner(side, sides), corner(side + 1, sides), 0.5)
                });
            let [x, y] = centre(cut.hypothesis);
            let classes = joined(
                [
                    Some("blade"),
                    Some(if live(cut) { "live" } else { "idle" }),
                    (live(cut) && read.states(id).contains(&"contested")).then_some("contested"),
                    lit_steps.contains(&cut.step).then_some("lit"),
                ]
                .into_iter()
                .flatten(),
            );
            Some(item("line", &classes).key(cut.step).place([
                start[0],
                start[1],
                x - BODY[0] / 2.0 + target[0],
                y - BODY[1] / 2.0 + target[1],
            ]))
        })
        .collect();
    let arcs: Vec<Item> = case
        .conflicts
        .iter()
        .filter(|(not, _)| born(not))
        .flat_map(|(not, held)| {
            let ends: Vec<(f64, f64)> = held
                .iter()
                .filter_map(|id| Some((angle(id)?, size(id))))
                .collect();
            let from = ends
                .iter()
                .map(|(turn, _)| *turn)
                .fold(f64::INFINITY, f64::min);
            let to = ends
                .iter()
                .map(|(turn, _)| *turn)
                .fold(f64::NEG_INFINITY, f64::max);
            let pieces = (1..=60)
                .find(|pieces| (to - from) / real(*pieces) <= STEP)
                .unwrap_or(60);
            let clash = sound.contains(*not);
            let classes = joined(
                [
                    Some("arc"),
                    clash.then_some("contradiction"),
                    lit_steps.contains(not).then_some("lit"),
                ]
                .into_iter()
                .flatten(),
            );
            let turned = |piece: usize| from + (to - from) * real(piece) / real(pieces);
            match ends.len() {
                0 | 1 => Vec::new(),
                _ => (0..pieces)
                    .map(|piece| {
                        let [a, b] = [
                            polar(turned(piece), RIM + BEYOND),
                            polar(turned(piece + 1), RIM + BEYOND),
                        ];
                        item("line", &classes)
                            .key(&format!("{not}-{piece}"))
                            .place([a[0], a[1], b[0], b[1]])
                    })
                    .chain(ends.iter().enumerate().map(|(at, (turn, across))| {
                        let [a, b] = [
                            polar(*turn, RIM + across / 2.0 + 1.0),
                            polar(*turn, RIM + BEYOND),
                        ];
                        item("line", &classes)
                            .key(&format!("{not}-end-{at}"))
                            .place([a[0], a[1], b[0], b[1]])
                    }))
                    .collect(),
            }
        })
        .collect();
    let anchor = now
        .as_ref()
        .and_then(|claim| {
            angle(claim)
                .or_else(|| {
                    case.cuts
                        .iter()
                        .find(|cut| cut.step == claim)
                        .and_then(|cut| angle(cut.evidence?))
                })
                .or_else(|| {
                    case.conflicts
                        .iter()
                        .find(|(not, _)| *not == claim)
                        .and_then(|(_, held)| {
                            held.iter().filter_map(|id| angle(id)).reduce(f64::max)
                        })
                })
        })
        .unwrap_or(0.0);
    let hand = {
        let [a, b] = [polar(anchor, RIM + HAND[0]), polar(anchor, RIM + HAND[1])];
        item("line", "hand")
            .key("hand")
            .place([a[0], a[1], b[0], b[1]])
    };
    let words = match left {
        0 => "none stands".to_owned(),
        1 => "1 stands".to_owned(),
        many => format!("{many} stand"),
    };
    let under = standing.contains(&Standing::Concluded);
    let hub = match case.exhausted {
            None => {
                item(
                    "span",
                    &joined(std::iter::once("hub").chain(under.then_some("under"))),
                )
                .key("hub")
            }
            Some(not) => {
                let clash = sound.contains(not);
                item(
                    "button",
                    &joined(
                        std::iter::once("hub")
                            .chain(read.states(not))
                            .chain(flags(not))
                            .chain(clash.then_some("contradiction"))
                            .chain(under.then_some("under")),
                    ),
                )
                .key(not)
                .title(&format!(
                    "{}: where every hypothesis is refuted, none stands, against the rule of one \
                     cause. It is {}.",
                    capitalised(&words),
                    status(&read.states(not))
                ))
                .to(&focused(not))
            }
        }
        .text(&words)
        .place([SIDE / 2.0 - HUB / 2.0, SIDE / 2.0 - HUB / 2.0, HUB, HUB]);
    let top = polar(0.0, RIM);
    let rules: Vec<Item> = case
        .rules
        .iter()
        .enumerate()
        .map(|(at, rule)| {
            let shift = (real(at) - real(case.rules.len().saturating_sub(1)) / 2.0) * (RULE + 6.0);
            item("button", &classed("rule", rule, None))
                .key(rule)
                .title(&told(rule))
                .to(&focused(rule))
                .place([top[0] + shift - RULE / 2.0, top[1] - RULE / 2.0, RULE, RULE])
        })
        .collect();
    let marks: Vec<Item> = case
        .evidence
        .iter()
        .enumerate()
        .map(|(at, id)| {
            let across = size(id);
            let [x, y] = polar(slot(at, items), RIM);
            item("button", &classed("evidence", id, None))
                .key(id)
                .title(&format!(
                    "{}. It is {}. {}",
                    reported(id),
                    status(&read.states(id)),
                    match (
                        weight(id),
                        cutting(id, false).difference(&cutting(id, true)).count(),
                    ) {
                        (0, 0) => "It refutes no hypothesis here.".to_owned(),
                        (cuts, 0) => format!("It refutes {}.", plural(cuts)),
                        (0, waits) => format!(
                            "Its refutation of {} is not yet proved here.",
                            plural(waits)
                        ),
                        (cuts, waits) => format!(
                            "It refutes {}. Its refutation of {} is not yet proved here.",
                            plural(cuts),
                            plural(waits)
                        ),
                    }
                ))
                .to(&focused(id))
                .place([x - across / 2.0, y - across / 2.0, across, across])
        })
        .collect();
    let bodies: Vec<Item> = case
        .hypotheses
        .iter()
        .enumerate()
        .map(|(at, hypothesis)| {
            let [x, y] = centre(at);
            let sides = hypothesis.facts.len();
            let broken: BTreeSet<&String> = case
                .cuts
                .iter()
                .filter(|cut| cut.hypothesis == at && born(cut.step) && live(cut))
                .filter_map(|cut| cut.fact)
                .collect();
            let lines: Vec<Item> = hypothesis
                .facts
                .iter()
                .enumerate()
                .filter(|(_, fact)| born(fact))
                .flat_map(|(side, fact)| {
                    let (from, to) = (corner(side, sides), corner(side + 1, sides));
                    let middle = between(from, to, 0.5);
                    let [along, across] = unit(from, to);
                    match broken.contains(fact) {
                        true => vec![
                            item("line", "side cut")
                                .key(&format!("{fact}-near"))
                                .place([
                                    from[0],
                                    from[1],
                                    middle[0] - along * GAP,
                                    middle[1] - across * GAP,
                                ]),
                            item("line", "side cut").key(&format!("{fact}-far")).place([
                                middle[0] + along * GAP,
                                middle[1] + across * GAP,
                                to[0],
                                to[1],
                            ]),
                            item("line", "slash").key(&format!("{fact}-slash")).place([
                                middle[0] + across * 5.0 - along * 2.0,
                                middle[1] - along * 5.0 - across * 2.0,
                                middle[0] - across * 5.0 + along * 2.0,
                                middle[1] + along * 5.0 + across * 2.0,
                            ]),
                        ],
                        false => vec![
                            item("line", "side")
                                .key(fact)
                                .place([from[0], from[1], to[0], to[1]]),
                        ],
                    }
                })
                .collect();
            let facets: Vec<Item> = hypothesis
                .facts
                .iter()
                .enumerate()
                .map(|(side, fact)| {
                    let middle = between(corner(side, sides), corner(side + 1, sides), 0.5);
                    let out = unit([SHAPE[0], SHAPE[1]], middle);
                    let [across, down] = [middle[0] + out[0] * 4.0, middle[1] + out[1] * 4.0];
                    let against: Vec<String> = case
                        .cuts
                        .iter()
                        .filter(|cut| cut.fact == Some(*fact) && born(cut.step) && live(cut))
                        .filter_map(|cut| cut.evidence)
                        .map(&quoted)
                        .collect();
                    let contradicted = match against.as_slice() {
                        [] => String::new(),
                        _ => format!(" Contradicted by {}.", listed(&against)),
                    };
                    item(
                        "button",
                        &classed("facet", fact, broken.contains(fact).then_some("cut")),
                    )
                    .key(fact)
                    .title(&format!("{}{contradicted}", told(fact)))
                    .to(&focused(fact))
                    .place([
                        across - FACET / 2.0,
                        down - FACET / 2.0,
                        FACET,
                        FACET,
                    ])
                })
                .collect();
            let core = match hypothesis.denial {
                None => item("span", "core").key("core"),
                Some(denial) => item("button", &classed("core", denial, None))
                    .key(denial)
                    .title(&told(denial))
                    .to(&focused(denial)),
            }
            .place([SHAPE[0] - CORE / 2.0, SHAPE[1] - CORE / 2.0, CORE, CORE]);
            let verdict = match stand(at) {
                Standing::Concluded => "It alone stands, and it is concluded.",
                Standing::Fallen => "It is refuted.",
                Standing::Stands => "It stands.",
            };
            let shown = hypothesis
                .claim
                .or(hypothesis.denial)
                .map_or_else(String::new, |id| (context.reading)(id));
            let name = hypothesis
                .claim
                .map_or_else(
                    || item("span", "name").key("name"),
                    |claim| {
                        item("button", &classed("name", claim, None))
                            .key(claim)
                            .title(&format!("{} {verdict}", (context.reading)(claim)))
                            .to(&focused(claim))
                    },
                )
                .text(&shown)
                .place([2.0, 32.0, BODY[0] - 4.0, BODY[1] - 34.0]);
            let kind = match stand(at) {
                Standing::Stands => "stands",
                Standing::Fallen => "fallen",
                Standing::Concluded => "concluded",
            };
            item(
                "div",
                &joined(
                    [
                        Some("body"),
                        Some(kind),
                        present.get(at).is_none_or(|here| !here).then_some("unborn"),
                        lit_bodies.contains(&at).then_some("lit"),
                    ]
                    .into_iter()
                    .flatten(),
                ),
            )
            .key(&format!("body-{}", hypothesis.rank.1))
            .place([x - BODY[0] / 2.0, y - BODY[1] / 2.0, BODY[0], BODY[1]])
            .with(
                std::iter::once(
                    item("svg", "shape")
                        .key("shape")
                        .place([0.0, 0.0, BODY[0], BODY[1]])
                        .with(lines),
                )
                .chain([core])
                .chain(facets)
                .chain([name]),
            )
        })
        .collect();
    let field = item("div", if focusing { "field focused" } else { "field" })
        .key("field")
        .place([0.0, 0.0, SIDE, SIDE])
        .with(
            std::iter::once(
                item("svg", "blades")
                    .key("blades")
                    .place([0.0, 0.0, SIDE, SIDE])
                    .with(blades.into_iter().chain(arcs).chain([hand])),
            )
            .chain([hub])
            .chain(rules)
            .chain(marks)
            .chain(bodies),
        );
    Ok(crate::draw::staged("trial", field, [
        item("div", "why").key("why").with(
            said.iter()
                .enumerate()
                .map(|(at, line)| item("p", "say").key(&format!("say-{at}")).text(line)),
        ),
        item("p", "legend").key("legend").text(LEGEND),
    ]))
}
