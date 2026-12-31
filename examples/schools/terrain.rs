use praxis_log::{Action, Exit, Log, View};
use praxis_scene::{Applies, Item, Mark, Surface, glyph, item, real, staged};
use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

const VOCABULARY: [&str; 2] = ["Case", "actual"];

const WIDE: f64 = 350.0;

const HIGH: f64 = 220.0;

const MIDDLE: [f64; 2] = [175.0, 111.0];

const RADIUS: [f64; 2] = [160.0, 93.0];

const FIT: f64 = 1.9;

const RIM: f64 = 9.0;

const LABEL: [f64; 2] = [132.0, 48.0];

const GAP: f64 = 8.0;

const DESK: [f64; 2] = [240.0, 24.0];

const TICK: f64 = 16.0;

const MARK: f64 = 14.0;

const HALO: f64 = 26.0;

const TARGET: f64 = 36.0;

const SPACE: f64 = 34.0;

const NEAREST: f64 = 32.0;

const NOTCH: [f64; 2] = [3.0, 8.0];

const SWAY: f64 = 1.5;

const BESIDE: [f64; 3] = [0.17, 6.0, 4.0];

const LANES: [f64; 7] = [0.0, 1.0, -1.0, 2.0, -2.0, 3.0, -3.0];

const BREAK: [f64; 2] = [0.4, 0.6];

const SAID: [&str; 7] = [
    "written by",
    "held by",
    "denied by",
    "proved by",
    "not proved by",
    "signed by",
    "refused by",
];

const LEGEND: [[&str; 2]; 12] = [
    ["mark accepted", "accepted on a sign"],
    ["mark accepted derived", "follows by an argument"],
    ["mark open", "not accepted"],
    ["mark accepted contested", "held and denied"],
    ["mark accepted contradiction", "in a contradiction"],
    ["mark open aside", "set aside"],
    ["now", "this step"],
    ["halo", "a premise"],
    ["halo conclusion", "a conclusion"],
    ["target", "a goal"],
    ["stroke heavy", "cannot both be true"],
    ["stroke cable", "an argument"],
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    Statement,
    Argument,
    Not,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Footing {
    Held,
    Broken,
}

#[derive(Clone, Copy)]
struct Signed<'a> {
    claim: &'a String,
    key: &'a String,
    exit: Exit,
}

struct Debate<'a> {
    statements: Vec<&'a String>,
    schools: Vec<&'a String>,
    writers: Vec<&'a String>,
    written: BTreeSet<(&'a String, &'a String)>,
    signs: Vec<Signed<'a>>,
    grounds: Vec<BTreeSet<String>>,
}

type Placed<'a> = BTreeMap<&'a String, [f64; 2]>;

type Sets<'a> = BTreeMap<&'a String, Vec<usize>>;

fn shape(view: &View, id: &str) -> Option<Shape> {
    view.claims.get(id).map(|entry| {
        match (entry.premises.is_empty(), entry.conclusion.is_some()) {
            (true, _) => Shape::Statement,
            (false, true) => Shape::Argument,
            (false, false) => Shape::Not,
        }
    })
}

fn ordered<'a>(whole: &View, ids: impl IntoIterator<Item = &'a String>) -> Vec<&'a String> {
    ids.into_iter()
        .map(|id| (whole.numbers.get(id).copied().unwrap_or(usize::MAX), id))
        .collect::<BTreeSet<(usize, &String)>>()
        .into_iter()
        .map(|(_, id)| id)
        .collect()
}

fn premises<'a>(whole: &'a View, id: &str) -> Vec<&'a String> {
    ordered(
        whole,
        whole
            .claims
            .get(id)
            .into_iter()
            .flat_map(|entry| entry.premises.iter()),
    )
}

fn concluding<'a>(whole: &'a View, id: &str) -> Vec<&'a String> {
    ordered(
        whole,
        whole
            .conclusion
            .iter()
            .filter(|(_, to)| to.as_str() == id)
            .map(|(step, _)| step),
    )
}

fn conclusion<'a>(whole: &'a View, id: &str) -> Option<&'a String> {
    whole
        .claims
        .get(id)
        .and_then(|entry| entry.conclusion.as_ref())
}

fn nots(whole: &View) -> Vec<&String> {
    whole
        .order
        .iter()
        .filter(|id| shape(whole, id) == Some(Shape::Not))
        .collect()
}

fn denial<'a>(
    whole: &'a View,
    disputes: &[&'a String],
    goal: &str,
) -> Option<(&'a String, &'a String)> {
    disputes
        .iter()
        .find_map(|not| match premises(whole, not).as_slice() {
            [one, other] if one.as_str() == goal => Some((*not, *other)),
            [one, other] if other.as_str() == goal => Some((*not, *one)),
            _ => None,
        })
}

fn signers<'a>(
    signs: &[Signed<'a>],
    schools: &[&'a String],
    id: &str,
    chosen: &dyn for<'s> Fn(&'s Signed<'a>) -> Vec<&'s Signed<'a>>,
    counted: &dyn Fn(&Signed<'a>) -> bool,
) -> Vec<&'a String> {
    schools
        .iter()
        .copied()
        .filter(|key| {
            signs.iter().flat_map(chosen).any(|sign| {
                sign.claim.as_str() == id && sign.key == *key && counted(sign)
            })
        })
        .collect()
}

fn grounds(whole: &View, schools: &[&String], writers: &[&String]) -> Vec<BTreeSet<String>> {
    let log = Log {
        actions: whole.actions.clone(),
        claims: whole.claims.clone(),
        numbers: whole.numbers.clone(),
    };
    let others: BTreeSet<String> = whole
        .actions
        .iter()
        .map(|action| &action.key)
        .filter(|key| !schools.contains(key) && !writers.contains(key))
        .cloned()
        .collect();
    let every: BTreeSet<String> = whole.claims.keys().cloned().collect();
    schools
        .iter()
        .map(|school| {
            let keys: BTreeSet<String> = others
                .iter()
                .cloned()
                .chain([school.to_string()])
                .collect();
            praxis_log::accepted(
                &praxis_log::seen(
                    &log,
                    log.actions.clone(),
                    &keys,
                    &whole.limits,
                    &BTreeSet::new(),
                ),
                &every,
            )
        })
        .collect()
}

fn firsts<'a>(keys: impl Iterator<Item = &'a String>) -> Vec<&'a String> {
    keys.fold(Vec::new(), |found: Vec<&String>, key| {
        match found.contains(&key) {
            true => found,
            false => found.into_iter().chain([key]).collect(),
        }
    })
}

fn debated(whole: &View) -> Debate<'_> {
    let signs: Vec<Signed<'_>> = whole
        .actions
        .iter()
        .map(|action| Signed {
            claim: &action.claim,
            key: &action.key,
            exit: action.exit,
        })
        .filter(|sign| shape(whole, sign.claim) == Some(Shape::Statement))
        .collect();
    let written: BTreeSet<(&String, &String)> = signs
        .iter()
        .rev()
        .map(|sign| (sign.claim, sign.key))
        .collect::<BTreeMap<&String, &String>>()
        .into_iter()
        .collect();
    let every = firsts(signs.iter().map(|sign| sign.key));
    let signing = firsts(
        signs
            .iter()
            .filter(|sign| !written.contains(&(sign.claim, sign.key)))
            .map(|sign| sign.key),
    );
    let schools: Vec<&String> = match signing.is_empty() {
        true => every.clone(),
        false => signing,
    };
    let writers: Vec<&String> = every
        .into_iter()
        .filter(|key| !schools.contains(key))
        .collect();
    Debate {
        statements: whole
            .order
            .iter()
            .filter(|id| shape(whole, id) == Some(Shape::Statement))
            .collect(),
        grounds: grounds(whole, &schools, &writers),
        schools,
        writers,
        written,
        signs,
    }
}

fn unit(index: usize, count: usize) -> [f64; 2] {
    let angle = TAU * real(index) / real(count.max(1)) - FRAC_PI_2;
    [angle.cos(), angle.sin()]
}

fn corner(index: usize, count: usize) -> [f64; 2] {
    let [x, y] = unit(index, count);
    [MIDDLE[0] + x * RADIUS[0], MIDDLE[1] + y * RADIUS[1]]
}

fn lift(index: usize, count: usize) -> f64 {
    match unit(index, count)[1] > 0.3 {
        true => GAP,
        false => -GAP - LABEL[1],
    }
}

fn seed(set: &[usize], count: usize, at: usize, size: usize) -> [f64; 2] {
    let spread = (real(at) - (real(size) - 1.0) / 2.0) * SPACE / FIT;
    let [sx, sy] = set.iter().fold([0.0, 0.0], |[x, y], index| {
        let [u, v] = unit(*index, count);
        [x + u, y + v]
    });
    let length = sx.hypot(sy);
    match (set.is_empty(), length > 1e-6, size > 1) {
        (true, ..) => [MIDDLE[0] + spread, MIDDLE[1] + RADIUS[1] + RIM],
        (false, false, false) => MIDDLE,
        (false, false, true) => {
            let ring = SPACE / FIT / 2.0 / (PI / real(size)).sin();
            let angle = TAU * real(at) / real(size) - FRAC_PI_2;
            [MIDDLE[0] + ring * angle.cos(), MIDDLE[1] + ring * angle.sin()]
        }
        (false, true, _) => {
            let [x, y] = [sx / length, sy / length];
            let part =
                (real(count.saturating_sub(set.len())) + 0.5) / real(count.max(1));
            let [tx, ty] = [-y * RADIUS[0], x * RADIUS[1]];
            let along = spread / tx.hypot(ty).max(1e-6);
            [
                MIDDLE[0] + x * RADIUS[0] * part + tx * along,
                MIDDLE[1] + y * RADIUS[1] * part + ty * along,
            ]
        }
    }
}

fn places<'a>(debate: &Debate<'a>) -> (Placed<'a>, Sets<'a>) {
    let count = debate.schools.len();
    let sets: Vec<Vec<usize>> = debate
        .statements
        .iter()
        .map(|id| {
            debate
                .grounds
                .iter()
                .enumerate()
                .filter(|(_, ground)| ground.contains(id.as_str()))
                .map(|(index, _)| index)
                .collect()
        })
        .collect();
    let seeds: Vec<[f64; 2]> = sets
        .iter()
        .enumerate()
        .map(|(at, set)| {
            let fellows: Vec<usize> = sets
                .iter()
                .enumerate()
                .filter(|(_, other)| *other == set)
                .map(|(index, _)| index)
                .collect();
            seed(
                set,
                count,
                fellows.iter().position(|index| *index == at).unwrap_or(0),
                fellows.len(),
            )
        })
        .collect();
    let blocks: Vec<[f64; 4]> = (0..count)
        .map(|index| {
            let [x, y] = corner(index, count);
            [
                x - LABEL[0] / 2.0 / FIT,
                y + lift(index, count) / FIT,
                LABEL[0] / FIT,
                LABEL[1] / FIT,
            ]
        })
        .chain([[0.0, 0.0, DESK[0] / FIT, DESK[1] / FIT]])
        .collect();
    let keep = 12.0 / FIT;
    let settled = seeds
        .into_iter()
        .fold(Vec::new(), |placed: Vec<[f64; 2]>, seed| {
            let found = std::iter::once(seed)
                .chain((1_usize..24).flat_map(|ring| {
                    let around = 6 * ring;
                    (0..around).map(move |at| {
                        let angle = TAU * real(at) / real(around) - FRAC_PI_2;
                        let far = real(ring) * NEAREST / FIT / 2.0;
                        [seed[0] + far * angle.cos(), seed[1] + far * angle.sin()]
                    })
                }))
                .find(|[x, y]| {
                    *x >= keep
                        && *x <= WIDE - keep
                        && *y >= keep
                        && *y <= HIGH - keep
                        && blocks.iter().all(|[left, top, wide, high]| {
                            *x <= left - keep
                                || *x >= left + wide + keep
                                || *y <= top - keep
                                || *y >= top + high + keep
                        })
                        && placed
                            .iter()
                            .all(|[px, py]| (x - px).hypot(y - py) >= NEAREST / FIT)
                });
            let chosen = match found {
                Some(offer) => offer,
                None => seed,
            };
            placed.into_iter().chain([chosen]).collect()
        });
    (
        debate.statements.iter().copied().zip(settled).collect(),
        debate.statements.iter().copied().zip(sets).collect(),
    )
}

fn pieces(ends: [f64; 4], footing: Footing) -> Vec<[f64; 4]> {
    let [x1, y1, x2, y2] = ends;
    let at = |part: f64| [x1 + (x2 - x1) * part, y1 + (y2 - y1) * part];
    match footing {
        Footing::Broken => {
            let ([a, b], [c, d]) = (at(BREAK[0]), at(BREAK[1]));
            vec![[x1, y1, a, b], [c, d, x2, y2]]
        }
        Footing::Held => vec![ends],
    }
}

fn joined<'s>(parts: impl IntoIterator<Item = &'s str>) -> String {
    parts.into_iter().collect::<Vec<&str>>().join(" ")
}

fn listed(words: &[String]) -> String {
    let last = words.len().saturating_sub(1);
    words
        .iter()
        .enumerate()
        .fold(String::new(), |said, (index, word)| {
            match (index, index == last, words.len()) {
                (0, ..) => word.clone(),
                (_, true, 2) => format!("{said} and {word}"),
                (_, true, _) => format!("{said}, and {word}"),
                (_, false, _) => format!("{said}, {word}"),
            }
        })
}

fn many(count: usize, noun: &str) -> String {
    match count {
        1 => format!("1 {noun}"),
        _ => format!("{count} {noun}s"),
    }
}

fn upper(text: &str) -> String {
    text.chars()
        .take(1)
        .flat_map(char::to_uppercase)
        .chain(text.chars().skip(1))
        .collect()
}

fn agreeing(count: usize, one: &'static str, several: &'static str) -> &'static str {
    match count {
        1 => one,
        _ => several,
    }
}

fn worded(states: &[&str]) -> String {
    let has = |state: &str| states.contains(&state);
    [
        (has("unborn"), "Not yet in the log."),
        (has("contradiction"), "In a contradiction here."),
        (has("aside"), "Set aside here."),
        (has("contested"), "Contested here."),
        (has("derived"), "Follows here by a valid argument."),
        (
            has("accepted") && !has("derived"),
            "Accepted here on a trusted sign.",
        ),
        (has("open") && !has("aside"), "Not accepted here."),
    ]
    .into_iter()
    .filter_map(|(holds, words)| holds.then_some(words))
    .collect::<Vec<&str>>()
    .join(" ")
}

pub const VIEW: Surface = Surface {
    name: "terrain",
    sheet: include_str!("terrain.css"),
    applies: |relations| {
        let declared: BTreeSet<&str> = relations
            .get("declares")
            .into_iter()
            .flatten()
            .map(|(_, symbol)| symbol.as_str())
            .collect();
        match VOCABULARY.iter().all(|word| declared.contains(word)) {
            true => Applies::Yes,
            false => Applies::No,
        }
    },
    draw: |context| {
    let (whole, read) = (context.whole, context.read);
    let debate = debated(whole);
    let schools: &[&String] = &debate.schools;
    let count = schools.len();
    let (placed, sets) = places(&debate);
    let disputes = nots(whole);
    let sound = read.upheld();
    let born = |id: &str| read.view.claims.contains_key(id);
    let held = |id: &str| read.accepted.contains(id);
    let aside = |id: &str| read.view.aside.contains(id);
    let trusted = |key: &str| read.view.keys.contains(key);
    let always = |_: &Signed<'_>| true;
    let named = |key: &str| (context.named)(key);
    let quoted = |id: &str| format!("“{}”", (context.reading)(id));
    let names = |keys: &[&String]| {
        listed(
            &keys
                .iter()
                .map(|key| named(key))
                .collect::<Vec<String>>(),
        )
    };
    let holders = |id: &str| signers(&debate.signs, schools, id, &|sign| praxis_log::exit(sign.exit, || vec![sign], Vec::new), &always);
    let deniers = |id: &str| signers(&debate.signs, schools, id, &|sign| praxis_log::exit(sign.exit, Vec::new, || vec![sign]), &always);
    let focus = (context.id)(&context.state.focus);
    let current: Option<&String> = read.view.actions.last().and_then(|action| {
        whole.claims.get_key_value(&action.claim).map(|(id, _)| id)
    });
    let subject: Option<&String> = whole
        .claims
        .get_key_value(&focus)
        .map(|(id, _)| id)
        .or(current);
    let spans: Vec<&String> = subject.map_or_else(Vec::new, |id| match shape(whole, id) {
        Some(Shape::Statement) => concluding(whole, id),
        Some(Shape::Argument) => vec![id],
        Some(Shape::Not) | None => Vec::new(),
    });
    let chosen: Vec<&String> = Vec::new().into_iter().chain(subject).collect();
    let watched: Vec<&String> = chosen.iter().copied().chain(current).collect();
    let now: Vec<&String> = Vec::new().into_iter().chain(current).collect();
    let premised: BTreeSet<&String> = spans
        .iter()
        .chain(&chosen)
        .flat_map(|step| premises(whole, step))
        .collect();
    let concluded: BTreeSet<&String> = spans
        .iter()
        .filter_map(|step| conclusion(whole, step))
        .collect();
    let goals: BTreeSet<&String> =
        read.view
            .sets
            .get("goals")
            .map_or_else(BTreeSet::new, |chosen| {
                debate
                    .statements
                    .iter()
                    .copied()
                    .filter(|id| chosen.contains(*id))
                    .collect()
            });
    let live = |not: &str| sound.contains(not);
    let near = |not: &String| -> bool {
        watched.contains(&not)
            || premises(whole, not)
                .iter()
                .any(|premise| watched.contains(premise))
    };
    let fall: BTreeSet<String> = match held(&focus) {
        true => (context.probe)(&format!("aside {}", (context.label)(&focus)))?
            .iter()
            .filter(|(id, mark)| **mark == Mark::Unaccepted && **id != focus)
            .map(|(id, _)| id.clone())
            .collect(),
        false => BTreeSet::new(),
    };
    let titled = |id: &str| {
        let (all, against) = (holders(id), deniers(id));
        let parts: Vec<String> = [
            (!all.is_empty()).then(|| format!("held by {}", names(&all))),
            (!against.is_empty()).then(|| format!("denied by {}", names(&against))),
        ]
        .into_iter()
        .flatten()
        .collect();
        let schooled = match parts.is_empty() {
            true => "No school holds or denies it.".to_owned(),
            false => format!("{}.", upper(&parts.join("; "))),
        };
        format!(
            "{} {} {schooled}",
            (context.reading)(id),
            worded(&read.states(id))
        )
    };
    let argument = |step: &str| {
        format!(
            "An argument from {} to {}",
            many(premises(whole, step).len(), "premise"),
            conclusion(whole, step).map_or_else(String::new, |to| quoted(to))
        )
    };
    let focused: Vec<&String> = match whole.claims.get_key_value(&focus) {
        Some((id, _)) => vec![id],
        None => Vec::new(),
    };
    let yes = |action: &Action| -> bool { praxis_log::exit(action.exit, || true, || false) };
    let counted = |action: &Action| -> bool { read.view.counts.contains(&action.id) };
    let first: BTreeMap<&String, &Action> = whole
        .actions
        .iter()
        .rev()
        .map(|action| (&action.claim, action))
        .collect();
    let written: BTreeSet<&String> = first.values().map(|action| &action.id).collect();
    let said = |action: &Action| -> usize {
        match (
            written.contains(&action.id),
            context.machines.contains_key(&action.key),
            yes(action),
            whole.claims[&action.claim].premises.is_empty(),
        ) {
            (true, ..) => 0,
            (false, false, true, true) => 1,
            (false, false, false, true) => 2,
            (false, true, true, _) => 3,
            (false, true, false, _) => 4,
            (false, false, true, false) => 5,
            (false, false, false, false) => 6,
        }
    };
    let signing = |id: &String, wanted: &dyn Fn(&Action) -> bool| -> Vec<&String> {
        firsts(
            read.view
                .actions
                .iter()
                .filter(|action| [id].contains(&&action.claim) && wanted(action))
                .map(|action| &action.key),
        )
    };
    let kind = |id: &String| -> [&'static str; 2] {
        match (
            whole.claims[id].premises.is_empty(),
            &whole.claims[id].conclusion,
        ) {
            (true, _) => ["A statement", "the statement"],
            (false, Some(_)) => ["An argument", "the argument"],
            (false, None) => ["A NOT", "the NOT"],
        }
    };
    let within = |set: &str, id: &String| -> bool {
        match read.view.sets.get(set) {
            Some(members) => members.contains(id),
            None => false,
        }
    };
    let lacking = |id: &String| -> Vec<&String> {
        premises(whole, id)
            .into_iter()
            .filter(|premise| !held(premise))
            .collect()
    };
    let basis = |id: &String| -> Vec<&String> {
        match concluding(whole, id)
            .into_iter()
            .filter(|step| {
                born(step)
                    && !read
                        .view
                        .accept
                        .iter()
                        .any(|(claim, _)| [id].contains(&claim))
            })
            .min_by_key(|step| (!sound.contains(*step), !held(step)))
        {
            Some(step) => vec![step],
            None => Vec::new(),
        }
    };
    let backing = |claim: &String| -> String {
        match signing(claim, &|action| {
            counted(action) && yes(action) && context.machines.contains_key(&action.key)
        })
        .as_slice()
        {
            [] => format!(
                "{} signed",
                names(&signing(claim, &|action| counted(action) && yes(action)))
            ),
            machines => format!("{} proved", names(machines)),
        }
    };
    let rivals = |not: &String, id: &String| -> Vec<String> {
        premises(whole, not)
            .into_iter()
            .filter(|other| ![id].contains(other))
            .map(|other| quoted(other))
            .collect()
    };
    let balked = |id: &String| -> String {
        match signing(id, &|action| counted(action) && !yes(action)).as_slice() {
            [] => String::new(),
            some => format!(" {} ran it and did not prove it.", upper(&names(some))),
        }
    };
    let objected = |missing: &[&String]| -> String {
        let deniers = firsts(
            read.view
                .actions
                .iter()
                .filter(|action| {
                    counted(action) && !yes(action) && missing.contains(&&action.claim)
                })
                .map(|action| &action.key),
        );
        match (
            missing.len(),
            missing
                .iter()
                .filter(|premise| {
                    read.view
                        .reject
                        .iter()
                        .any(|(claim, _)| [**premise].contains(&claim))
                })
                .count(),
        ) {
            (_, 0) => ".".to_owned(),
            (1, _) => format!(
                ", which {} {}.",
                names(&deniers),
                agreeing(deniers.len(), "denies", "deny")
            ),
            (_, denied) => format!(
                ", of which {} {} {denied}.",
                names(&deniers),
                agreeing(deniers.len(), "denies", "deny")
            ),
        }
    };
    let affirmed = |id: &String| -> String {
        let trusting = signing(id, &|action| counted(action) && yes(action));
        match (
            within("contradiction", id),
            within("contested", id),
            trusting.as_slice(),
        ) {
            (true, ..) => match disputes
                .iter()
                .copied()
                .filter(|not| sound.contains(*not) && premises(whole, not).contains(&id))
                .collect::<Vec<&String>>()
                .as_slice()
            {
                [not, ..] => match rivals(not, id).as_slice() {
                    [only] => format!(
                        "A contradiction: this view accepts the statement and {only}, and a NOT \
                         that {} says that the two cannot both be true.",
                        backing(not)
                    ),
                    more => format!(
                        "A contradiction: this view accepts the statement with {}, and a NOT \
                         that {} says that these cannot all be true.",
                        listed(more),
                        backing(not)
                    ),
                },
                [] => "A contradiction: this view accepts the statement and every other \
                       sentence of a NOT over it."
                    .to_owned(),
            },
            (false, true, _) => format!(
                "Contested: {} {} the statement and {} {} it, and this view trusts each of \
                 those keys.",
                names(&trusting),
                agreeing(trusting.len(), "holds", "hold"),
                names(&signing(id, &|action| counted(action) && !yes(action))),
                agreeing(
                    signing(id, &|action| counted(action) && !yes(action)).len(),
                    "denies",
                    "deny"
                )
            ),
            (false, false, []) => match basis(id).as_slice() {
                [] => "Accepted: this view accepts the statement.".to_owned(),
                [step, ..] => format!(
                    "Follows: this view accepts every premise of an argument that {}, and the \
                     argument concludes the statement.",
                    backing(step)
                ),
            },
            (false, false, some) => format!(
                "Accepted: {} {} the statement, and this view trusts {}.",
                names(some),
                agreeing(some.len(), "holds", "hold"),
                agreeing(some.len(), "that key", "those keys")
            ),
        }
    };
    let pending = |id: &String| -> String {
        let against = signing(id, &|action| counted(action) && !yes(action));
        let vouchers = signing(id, &|action| yes(action));
        match (
            disputes
                .iter()
                .copied()
                .filter(|not| {
                    held(not)
                        && match lacking(not).as_slice() {
                            [only] => [id].contains(only),
                            _ => false,
                        }
                })
                .collect::<Vec<&String>>()
                .as_slice(),
            against.as_slice(),
            concluding(whole, id)
                .into_iter()
                .filter(|step| born(step))
                .min_by_key(|step| !held(step)),
            vouchers.as_slice(),
        ) {
            ([not, ..], ..) => match rivals(not, id).as_slice() {
                [only] => format!(
                    "Refuted: this view accepts {only}, and a NOT that {} says that the two \
                     cannot both be true.",
                    backing(not)
                ),
                more => format!(
                    "Refuted: this view accepts {}, and a NOT that {} says that these and the \
                     statement cannot all be true.",
                    listed(more),
                    backing(not)
                ),
            },
            ([], [_, ..], ..) => format!(
                "Denied: {} {} the statement, and no key that this view trusts holds it.",
                names(&against),
                agreeing(against.len(), "denies", "deny")
            ),
            ([], [], Some(step), _) => {
                if held(step) {
                    format!(
                        "Not accepted: an argument that {} concludes the statement, and this \
                         view does not accept {} of the argument's {} premises.",
                        backing(step),
                        lacking(step).len(),
                        premises(whole, step).len()
                    )
                } else {
                    "Not accepted: an argument concludes the statement, and no key that this \
                     view trusts has proved the argument."
                        .to_owned()
                }
            }
            ([], [], None, []) => "Not accepted: no key has signed the statement.".to_owned(),
            ([], [], None, some) => format!(
                "Not accepted: {} signed the statement, and this view does not trust {}.",
                names(some),
                agreeing(some.len(), "that key", "those keys")
            ),
        }
    };
    let meant = |id: &String| -> String {
        let entry = &whole.claims[id];
        let [_, the] = kind(id);
        let total = entry.premises.len();
        let missing = lacking(id);
        let every = match total {
            1 => "its one premise".to_owned(),
            more => format!("all {more} premises"),
        };
        match (
            born(id),
            aside(id),
            entry.premises.is_empty(),
            &entry.conclusion,
            held(id),
        ) {
            (false, ..) => format!("At this position the log does not hold {the} yet."),
            (true, true, ..) => format!("Set aside: this view leaves {the} out."),
            (true, false, true, _, true) => affirmed(id),
            (true, false, true, _, false) => pending(id),
            (true, false, false, Some(to), true) => {
                match (missing.as_slice(), held(to), born(to)) {
                    ([], true, _) => format!(
                        "{} the argument, and this view accepts {every}, so it accepts the \
                         conclusion.",
                        upper(&backing(id))
                    ),
                    ([], false, true) => format!(
                        "{} the argument, and this view accepts {every} and sets the conclusion \
                         aside.",
                        upper(&backing(id))
                    ),
                    ([], false, false) => format!(
                        "{} the argument, and this view accepts {every}, so the conclusion \
                         follows. At this position the log does not hold the conclusion's \
                         sentence yet.",
                        upper(&backing(id))
                    ),
                    (some, ..) => format!(
                        "{} the argument. The conclusion follows once this view accepts every \
                         premise: here it does not accept {} of the {total}{}",
                        upper(&backing(id)),
                        some.len(),
                        objected(some)
                    ),
                }
            }
            (true, false, false, None, true) => match (missing.as_slice(), total) {
                ([], 1) => "A contradiction: this view accepts the sentence, and the NOT says \
                            that it is not true."
                    .to_owned(),
                ([], 2) => "A contradiction: this view accepts both sentences, and they cannot \
                            both be true."
                    .to_owned(),
                ([], _) => format!(
                    "A contradiction: this view accepts all {total} sentences, and they cannot \
                     all be true."
                ),
                ([only], 1) => format!(
                    "Refuted: {} the NOT, so {} cannot be true here.",
                    backing(id),
                    quoted(only)
                ),
                ([only], 2) => format!(
                    "Refuted: this view accepts the other sentence, so {} cannot be true here.",
                    quoted(only)
                ),
                ([only], _) => format!(
                    "Refuted: this view accepts the other {} sentences, so {} cannot be true \
                     here.",
                    total - 1,
                    quoted(only)
                ),
                (_, 2) => "No contradiction here: this view accepts neither sentence.".to_owned(),
                (more, _) => format!(
                    "No contradiction here: this view does not accept {} of the {total} \
                     sentences.",
                    more.len()
                ),
            },
            (true, false, false, _, false) => format!(
                "Stated, not yet proved: no key that this view trusts has signed {the}.{}",
                balked(id)
            ),
        }
    };
    let sentence = |id: &String| -> Item {
        let states = read.states(id);
        item(
            "button",
            &joined(
                std::iter::once("sentence")
                    .chain(states.iter().copied())
                    .chain(focused.contains(&id).then_some("focus")),
            ),
        )
        .key(id)
        .title(&titled(id))
        .to(&(context.to)(&format!("focus {}", (context.label)(id))))
        .with([
            item("span", "glyph").key("glyph").text(glyph(&states)),
            item("span", "words")
                .key("words")
                .text(&(context.reading)(id)),
        ])
    };
    let account: Vec<Item> = chosen
        .iter()
        .copied()
        .flat_map(|id| {
            match (
                whole.claims[id].premises.is_empty(),
                conclusion(whole, id),
            ) {
                (true, _) => std::iter::once((Vec::new(), vec![id]))
                    .chain(basis(id).into_iter().map(|step| {
                        (
                            vec!["which an argument concludes from"],
                            premises(whole, step),
                        )
                    }))
                    .collect::<Vec<(Vec<&'static str>, Vec<&String>)>>(),
                (false, Some(to)) => vec![
                    (vec!["From"], premises(whole, id)),
                    (vec!["it follows that"], vec![to]),
                ],
                (false, None) => vec![(vec!["These cannot all be true:"], premises(whole, id))],
            }
        })
        .flat_map(|(leads, ids)| {
            leads
                .into_iter()
                .map(|words| item("p", "lead").key(words).text(words))
                .chain(ids.into_iter().map(|id| sentence(id)))
                .collect::<Vec<Item>>()
        })
        .collect();
    let who: Vec<Item> = chosen
        .iter()
        .map(|id| {
            let [a, _] = kind(id);
            let signs: Vec<String> = (0..SAID.len())
                .flat_map(|turn| {
                    match signing(id, &|action| said(action) == turn).as_slice() {
                        [] => Vec::new(),
                        keys => vec![format!("{} {}", SAID[turn], names(keys))],
                    }
                })
                .collect();
            item("p", "who").key("who").text(
                &match (
                    focused.as_slice(),
                    read.view.actions.last(),
                    signs.as_slice(),
                ) {
                    ([], Some(action), _) => match said(action) {
                        0 => format!("{a}, {} {}:", SAID[0], named(&action.key)),
                        turn => format!(
                            "{a} that {} wrote, {} {}:",
                            named(&first[&action.claim].key),
                            SAID[turn],
                            named(&action.key)
                        ),
                    },
                    (_, _, []) => format!("{a} in focus, outside the log at this position:"),
                    (_, _, some) => format!("{a} in focus, {}:", some.join("; ")),
                },
            )
        })
        .collect();
    let means: Vec<Item> = chosen
        .iter()
        .map(|id| {
            item(
                "p",
                match (sound.contains(*id), within("contradiction", id)) {
                    (false, false) => "means",
                    _ => "means contradiction",
                },
            )
            .key("means")
            .text(&meant(id))
        })
        .collect();
    let rests: Vec<Item> = focused
        .iter()
        .filter(|id| held(id))
        .map(|_| {
            item("p", "rests").key("rests").text(
                &match debate
                    .statements
                    .iter()
                    .filter(|other| fall.contains(**other))
                    .count()
                {
                    0 => "No other statement rests on it here.".to_owned(),
                    lost => format!(
                        "If it were set aside, {} would stop being accepted here.",
                        many(lost, "other statement")
                    ),
                },
            )
        })
        .collect();
    let spokes: Vec<Item> = schools
        .iter()
        .copied()
        .enumerate()
        .map(|(index, key)| {
            let [x, y] = corner(index, count);
            item(
                "line",
                &joined(std::iter::once("spoke").chain(trusted(key).then_some("on"))),
            )
            .key(&format!("spoke {index}"))
            .place([MIDDLE[0], MIDDLE[1], x, y])
        })
        .collect();
    let ticks: Vec<Item> = debate
        .statements
        .iter()
        .copied()
        .map(|id| {
            let at = placed.get(id).copied().unwrap_or(MIDDLE);
            let hidden = (!born(id)).then_some("unborn");
            item("svg", "ticks")
                .key(&format!("ticks {id}"))
                .place([at[0] - TICK, at[1] - TICK, 2.0 * TICK, 2.0 * TICK])
                .with(sets.get(id).into_iter().flatten().filter_map(|index| {
                    let key = *schools.get(*index)?;
                    let [cx, cy] = corner(*index, count);
                    let [dx, dy] = [cx - at[0], cy - at[1]];
                    let length = dx.hypot(dy).max(1e-6);
                    let [x, y] = [dx / length, dy / length];
                    let [inner, outer] = [MARK / 2.0 + NOTCH[0], MARK / 2.0 + NOTCH[1]];
                    Some(
                        item(
                            "line",
                            &joined(
                                std::iter::once("notch")
                                    .chain(trusted(key).then_some("on"))
                                    .chain(hidden),
                            ),
                        )
                        .key(&format!("notch {index}"))
                        .place([
                            TICK + x * inner,
                            TICK + y * inner,
                            TICK + x * outer,
                            TICK + y * outer,
                        ]),
                    )
                }))
        })
        .collect();
    let hub = debate
        .statements
        .iter()
        .copied()
        .flat_map(|id| match sets.get(id) {
            Some(set) => match placed.get(id) {
                Some([x, y]) => vec![(set.len(), (x - MIDDLE[0]).hypot(y - MIDDLE[1]))],
                None => Vec::new(),
            },
            None => Vec::new(),
        })
        .filter(|(size, _)| *size == count)
        .map(|(_, far)| far)
        .fold(0.0, f64::max)
        + 16.0 / FIT;
    let ways: Vec<(usize, Vec<[f64; 4]>)> = disputes
        .iter()
        .copied()
        .enumerate()
        .flat_map(|(owner, not)| {
            let ends: Vec<[f64; 2]> = premises(whole, not)
                .into_iter()
                .flat_map(|premise| match placed.get(premise) {
                    Some(at) => vec![*at],
                    None => Vec::new(),
                })
                .collect();
            let pairs: Vec<([f64; 2], [f64; 2])> = match ends.as_slice() {
                [one, other] => vec![(*one, *other)],
                [_, _, _, ..] => ends
                    .iter()
                    .copied()
                    .zip(ends.iter().copied().cycle().skip(1))
                    .collect(),
                _ => Vec::new(),
            };
            pairs
                .into_iter()
                .map(|(from, to)| {
                    let [dx, dy] = [to[0] - from[0], to[1] - from[1]];
                    let length = dx.hypot(dy).max(1e-6);
                    let part = (((MIDDLE[0] - from[0]) * dx + (MIDDLE[1] - from[1]) * dy)
                        / (length * length))
                        .clamp(0.0, 1.0);
                    let [ox, oy] = [
                        from[0] + dx * part - MIDDLE[0],
                        from[1] + dy * part - MIDDLE[1],
                    ];
                    let off = ox.hypot(oy);
                    let outside =
                        |[x, y]: [f64; 2]| (x - MIDDLE[0]).hypot(y - MIDDLE[1]) >= hub;
                    let bent = |[x, y]: [f64; 2]| {
                        let bend = [MIDDLE[0] + x * hub, MIDDLE[1] + y * hub];
                        vec![
                            [from[0], from[1], bend[0], bend[1]],
                            [bend[0], bend[1], to[0], to[1]],
                        ]
                    };
                    (
                        owner,
                        match (off < hub && outside(from) && outside(to), off > 1e-6) {
                            (false, _) => vec![[from[0], from[1], to[0], to[1]]],
                            (true, true) => bent([ox / off, oy / off]),
                            (true, false) => bent([-dy / length, dx / length]),
                        },
                    )
                })
                .collect::<Vec<(usize, Vec<[f64; 4]>)>>()
        })
        .collect();
    let lanes: Vec<f64> =
        ways.iter()
            .fold(Vec::new(), |taken: Vec<f64>, (_, way)| {
                let free = LANES.iter().copied().find(|lane| {
                    ways.iter().zip(&taken).all(|((_, earlier), kept)| {
                        way.iter().all(|[x1, y1, x2, y2]| {
                            let length = (x2 - x1).hypot(y2 - y1).max(1e-6);
                            let [ux, uy] = [(x2 - x1) / length, (y2 - y1) / length];
                            let at = |x: f64, y: f64| {
                                [
                                    (x - x1) * ux + (y - y1) * uy,
                                    (y - y1) * ux - (x - x1) * uy,
                                ]
                            };
                            earlier.iter().all(|[x3, y3, x4, y4]| {
                                let [ex, ey] = [x4 - x3, y4 - y3];
                                let ([a, p], [b, q]) = (at(*x3, *y3), at(*x4, *y4));
                                let [low, high] = [a.min(b).max(0.0), a.max(b).min(length)];
                                ((ux * ey - uy * ex) / ex.hypot(ey).max(1e-6)).abs()
                                    >= BESIDE[0]
                                    || high - low <= BESIDE[1]
                                    || (p + (q - p) * ((low + high) / 2.0 - a) / (b - a)).abs()
                                        >= BESIDE[2]
                                    || (kept * (ux * ex + uy * ey).signum() - lane).abs() > 0.5
                            })
                        })
                    })
                });
                taken
                    .into_iter()
                    .chain([match free {
                        Some(lane) => lane,
                        None => LANES[0],
                    }])
                    .collect()
            });
    let faults: Vec<Item> = disputes
        .iter()
        .copied()
        .enumerate()
        .map(|(owner, not)| {
            let state = match (born(not), held(not), live(not)) {
                (false, ..) => "unborn",
                (true, true, true) => "live",
                (true, true, false) => "latent",
                (true, false, _) => "unproved",
            };
            item(
                "svg",
                &joined(["fault", state].into_iter().chain(near(not).then_some("near"))),
            )
            .key(not)
            .title(&format!(
                "These cannot all be true: {}. {}",
                premises(whole, not)
                    .into_iter()
                    .map(|premise| quoted(premise))
                    .collect::<Vec<String>>()
                    .join("; "),
                worded(&read.states(not))
            ))
            .to(&(context.to)(&format!("focus {}", (context.label)(not))))
            .with(
                ways.iter()
                    .zip(&lanes)
                    .filter(|((of, _), _)| *of == owner)
                    .flat_map(|((_, way), lane)| {
                        way.iter().flat_map(move |&[x1, y1, x2, y2]| {
                            let [dx, dy] = [x2 - x1, y2 - y1];
                            let length = dx.hypot(dy).max(1e-6);
                            let teeth = (1_usize..64)
                                .take_while(|teeth| real(*teeth) * 5.0 < length)
                                .count()
                                .max(2);
                            let [nx, ny] = [-dy / length, dx / length];
                            let point = move |index: usize| {
                                let part = real(index) / real(teeth);
                                let sway = match (
                                    index == 0 || index == teeth,
                                    index.is_multiple_of(2),
                                ) {
                                    (true, _) => 0.0,
                                    (false, true) => -SWAY,
                                    (false, false) => SWAY,
                                };
                                let aside = sway
                                    + lane * 4.0 * real(index.min(teeth - index).min(2)) / 2.0;
                                [x1 + dx * part + nx * aside, y1 + dy * part + ny * aside]
                            };
                            (0..teeth).map(move |index| {
                                let ([a, b], [c, d]) = (point(index), point(index + 1));
                                [a, b, c, d]
                            })
                        })
                    })
                    .enumerate()
                    .map(|(index, ends)| {
                        item("line", "crack")
                            .key(&format!("crack {index}"))
                            .place(ends)
                    }),
            )
        })
        .collect();
    let spanned: Vec<Item> = spans
        .iter()
        .copied()
        .map(|step| {
            let target = conclusion(whole, step).and_then(|to| placed.get(to).copied());
            let lines: Vec<Item> = premises(whole, step)
                .into_iter()
                .filter_map(|premise| {
                    let (from, to) = (placed.get(premise).copied()?, target?);
                    let [dx, dy] = [to[0] - from[0], to[1] - from[1]];
                    let length = dx.hypot(dy);
                    let clear = 4.0_f64.min(length / 3.0);
                    (length > 1e-6).then(|| {
                        let [x, y] = [dx / length, dy / length];
                        (
                            premise,
                            [
                                from[0] + x * clear,
                                from[1] + y * clear,
                                to[0] - x * clear,
                                to[1] - y * clear,
                            ],
                        )
                    })
                })
                .flat_map(|(premise, ends)| {
                    let footing = match held(premise) {
                        true => Footing::Held,
                        false => Footing::Broken,
                    };
                    pieces(ends, footing)
                        .into_iter()
                        .enumerate()
                        .map(|(index, piece)| {
                            item(
                                "line",
                                match footing {
                                    Footing::Held => "cable held",
                                    Footing::Broken => "cable broken",
                                },
                            )
                            .key(&format!("cable {premise} {index}"))
                            .place(piece)
                        })
                        .collect::<Vec<Item>>()
                })
                .collect();
            item(
                "svg",
                &joined(
                    std::iter::once("span")
                        .chain(held(step).then_some("valid"))
                        .chain((!born(step)).then_some("unborn")),
                ),
            )
            .key(step)
            .title(&format!(
                "{}. {}",
                argument(step),
                worded(&read.states(step))
            ))
            .to(&(context.to)(&format!("focus {}", (context.label)(step))))
            .with(lines)
        })
        .collect();
    let decorations: Vec<Item> = debate
        .statements
        .iter()
        .copied()
        .flat_map(|id| {
            let at = placed.get(id).copied().unwrap_or(MIDDLE);
            let hidden = (!born(id)).then_some("unborn");
            let square = |size: f64| [at[0] - size / 2.0, at[1] - size / 2.0, size, size];
            [
                (premised.contains(id), "halo", "premise", square(HALO)),
                (
                    concluded.contains(id),
                    "halo conclusion",
                    "conclusion",
                    square(HALO),
                ),
                (goals.contains(id), "target", "target", square(TARGET)),
                (
                    fall.contains(id.as_str()),
                    "fall",
                    "fall",
                    [at[0] + 2.0, at[1] + 2.0, 8.0, 8.0],
                ),
                (now.contains(&id), "now", "now", square(32.0)),
            ]
            .into_iter()
            .filter(|(shown, ..)| *shown)
            .map(|(_, class, kind, place)| {
                item("span", &joined(std::iter::once(class).chain(hidden)))
                    .key(&format!("{kind} {id}"))
                    .place(place)
            })
            .collect::<Vec<Item>>()
        })
        .collect();
    let labels: Vec<Item> = schools
        .iter()
        .copied()
        .enumerate()
        .map(|(index, key)| {
            let [x, y] = corner(index, count);
            let rise = lift(index, count);
            let side = match rise > 0.0 {
                true => "below",
                false => "above",
            };
            let on = trusted(key);
            let name = named(key);
            let ground = debate.grounds.get(index).map_or(0, |ground| {
                debate
                    .statements
                    .iter()
                    .filter(|id| ground.contains(id.as_str()))
                    .count()
            });
            let signed_as = |chosen: &dyn Fn(Exit) -> bool| {
                debate
                    .signs
                    .iter()
                    .filter(|sign| sign.key == key && chosen(sign.exit))
                    .count()
            };
            item(
                "button",
                &joined(["school", side].into_iter().chain(on.then_some("on"))),
            )
            .key(key)
            .text(&name)
            .title(&format!(
                "{}: it holds {} and denies {}, and its ground, with what follows from it by \
                 valid arguments, holds {}. This view {}; press to {}.",
                upper(&name),
                many(signed_as(&|byte| praxis_log::exit(byte, || true, || false)), "statement"),
                many(signed_as(&|byte| praxis_log::exit(byte, || false, || true)), "statement"),
                many(ground, "statement"),
                match on {
                    true => "trusts it",
                    false => "does not trust it",
                },
                match on {
                    true => "stop trusting it",
                    false => "trust it",
                }
            ))
            .to(&(context.to)(&format!("trust {key}")))
            .probe(&format!("trust {key}"))
            .place([x - LABEL[0] / 2.0, y + rise, LABEL[0], LABEL[1]])
        })
        .collect();
    let desk = item("div", "desk")
        .key("desk")
        .place([0.0, 0.0, 0.0, 0.0])
        .with(debate.writers.iter().copied().map(|key| {
            let on = trusted(key);
            let name = named(key);
            let wrote = debate
                .statements
                .iter()
                .filter(|id| debate.written.contains(&(**id, key)))
                .count();
            item(
                "button",
                &joined(std::iter::once("writer").chain(on.then_some("on"))),
            )
            .key(key)
            .text(&upper(&format!(
                "{name} wrote {}",
                many(wrote, "statement")
            )))
            .title(&format!(
                "{}: it wrote {}, and each school holds or denies what it wrote. A key that \
                 wrote statements and is no school stands at no corner of the map. This view \
                 {}; press to {}.",
                upper(&name),
                many(wrote, "statement"),
                match on {
                    true => "trusts it",
                    false => "does not trust it",
                },
                match on {
                    true => "stop trusting it",
                    false => "trust it",
                }
            ))
            .to(&(context.to)(&format!("trust {key}")))
            .probe(&format!("trust {key}"))
        }));
    let marks: Vec<Item> = debate
        .statements
        .iter()
        .copied()
        .map(|id| {
            let at = placed.get(id).copied().unwrap_or(MIDDLE);
            item(
                "button",
                &joined(
                    std::iter::once("mark").chain(read.states(id)).chain(
                        [
                            premised.contains(id).then_some("premise"),
                            concluded.contains(id).then_some("conclusion"),
                            (focus == *id).then_some("focus"),
                        ]
                        .into_iter()
                        .flatten(),
                    ),
                ),
            )
            .key(id)
            .title(&titled(id))
            .to(&(context.to)(&format!("focus {}", (context.label)(id))))
            .place([at[0] - MARK / 2.0, at[1] - MARK / 2.0, MARK, MARK])
        })
        .collect();
    let questions: Vec<Item> = debate
        .statements
        .iter()
        .copied()
        .filter(|id| goals.contains(*id))
        .map(|goal| {
            let proved: Vec<&String> = disputes
                .iter()
                .copied()
                .filter(|not| held(not))
                .collect();
            let opposite = denial(whole, &proved, goal);
            let (class, answer) = match (
                match opposite {
                    Some((not, _)) => live(not),
                    None => false,
                },
                held(goal),
                match opposite {
                    Some((_, other)) => held(other),
                    None => false,
                },
            ) {
                (true, ..) => (
                    "both",
                    "In a contradiction here, for it and its denial are both accepted",
                ),
                (false, true, _) => ("yes", "Accepted here"),
                (false, false, true) => ("no", "Denied here, for its denial is accepted"),
                (false, false, false) => ("open", "Open here"),
            };
            item("button", &joined(["question", class]))
                .key(goal)
                .text(&format!("{answer}: {}", quoted(goal)))
                .title(&match (opposite, denial(whole, &disputes, goal)) {
                    (Some((_, other)), _) => format!(
                        "Its denial: {} {}",
                        quoted(other),
                        worded(&read.states(other))
                    ),
                    (None, Some((_, other))) => format!(
                        "Not yet proved to be its denial: {} {}",
                        quoted(other),
                        worded(&read.states(other))
                    ),
                    (None, None) => "No statement of the store is its denial.".to_owned(),
                })
                .to(&(context.to)(&format!("focus {}", (context.label)(goal))))
        })
        .collect();
    let routes: Vec<Item> = subject
        .filter(|id| shape(whole, id) == Some(Shape::Statement))
        .map_or_else(Vec::new, |id| {
            concluding(whole, id)
                .into_iter()
                .chain(
                    disputes
                        .iter()
                        .copied()
                        .filter(|not| premises(whole, not).contains(&id)),
                )
                .map(|claim| {
                    let states = read.states(claim);
                    let others: Vec<String> = premises(whole, claim)
                        .into_iter()
                        .filter(|other| *other != id)
                        .map(|other| quoted(other))
                        .collect();
                    let said = match shape(whole, claim) {
                        Some(Shape::Argument) => format!("From {}", others.join("; ")),
                        Some(Shape::Statement | Shape::Not) | None => {
                            format!("Not with {}", others.join("; "))
                        }
                    };
                    item(
                        "button",
                        &joined(std::iter::once("route").chain(states.iter().copied())),
                    )
                    .key(claim)
                    .text(&format!("{} {said}", glyph(&states)))
                    .title(&format!("{said}. {}", worded(&states)))
                    .to(&(context.to)(&format!("focus {}", (context.label)(claim))))
                })
                .collect()
        });
    let ground = item("svg", "ground")
        .key("ground")
        .place([0.0, 0.0, WIDE, HIGH])
        .with(
            spokes
                .into_iter()
                .chain(faults)
                .chain(spanned),
        );
    let field = item("div", "field")
        .key("field")
        .place([0.0, 0.0, WIDE, HIGH])
        .with(
            std::iter::once(ground)
                .chain(ticks)
                .chain(decorations)
                .chain(labels)
                .chain([desk])
                .chain(marks),
        );
    let headed = |words: &str, among: &[Item]| -> Vec<Item> {
        match among {
            [] => Vec::new(),
            [_, ..] => vec![item("p", "lead").key(words).text(words)],
        }
    };
    let offered = headed("Arguments and NOTs that name it:", &routes);
    let asked = headed("The goals of this view:", &questions);
    Ok(staged(
        "debate",
        field,
        [item("p", "step").key("step").text(&format!(
            "Step {} of {}",
            read.view.actions.len(),
            whole.actions.len()
        ))]
        .into_iter()
        .chain(who)
        .chain([item("div", "account").key("account").with(account)])
        .chain(means)
        .chain(rests)
        .chain(offered)
        .chain([item("div", "routes").key("routes").with(routes)])
        .chain(asked)
        .chain([
            item("div", "questions").key("questions").with(questions),
            item("div", "legend")
                .key("legend")
                .with(LEGEND.map(|[class, words]| {
                    item("span", "entry").key(words).with([
                        item("span", &format!("sample {class}")).key("sample"),
                        item("span", "words").key("words").text(words),
                    ])
                })),
            item("p", "hint").key("hint").text(
                "A tick on a statement points to each school that holds it or whose premises \
                 lead to it. Press a mark or a sentence to read its reasons, and a school's \
                 name to trust it or stop trusting it.",
            ),
        ]),
    ))
    },
};
