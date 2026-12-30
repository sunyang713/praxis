use praxis_log::{Action, Exit, Log, View, provenance};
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

const CLEAR: f64 = 4.0;

const BESIDE: [f64; 3] = [0.17, 6.0, 4.0];

const HALVES: i32 = 12;

const LANES: [(&str, f64); 7] = [
    ("middle", 0.0),
    ("right-1", 1.0),
    ("left-1", -1.0),
    ("right-2", 2.0),
    ("left-2", -2.0),
    ("right-3", 3.0),
    ("left-3", -3.0),
];

const BREAK: [f64; 2] = [0.4, 0.6];

const LEGEND: &str = "Each school of the debate stands at a corner of the map, and the chip at \
                      the map's top-left corner is the student, who wrote the statements and \
                      stands at no corner. A statement lies \
                      toward the schools whose ground holds it, and nearer the centre the more \
                      of them there are: each ring inward is one more school, so the centre is \
                      the ground that every school stands on, the rim is ground that one school \
                      holds alone, and below the map lies what no school's ground holds. Where \
                      two statements would share a place, the later takes the nearest free \
                      place beside it, and zooming in moves the statements apart under marks \
                      of one size. A \
                      school's ground is what its key signs as held, with what follows from that \
                      by arguments that a machine proved valid. A tick on a statement points to \
                      each school whose ground holds it, dark while this view trusts that school, \
                      and a school's name or the student's chip trusts it or stops trusting it. A \
                      filled disc is held by a trusted school or written by a key that this view \
                      trusts, a \
                      ring with a dot follows here by a valid argument, a \
                      dashed ring is not accepted here, a dotted ring with a bar is set aside, a \
                      dashed ring half tinted is contested, held by one trusted school and denied \
                      by another, and a diamond is in a contradiction. A zigzag joins positions \
                      that a machine proved cannot all be true: dotted while they are not all \
                      accepted, and a solid red fault line where they are. A zigzag runs straight \
                      from one position to the other, and bends round the centre of the map \
                      where neither position lies there. The statement in \
                      focus, or of the current action, draws each argument that concludes it, a \
                      line from each premise that breaks where the premise is not accepted here; \
                      a ring marks each premise and a double ring the conclusion, a notched \
                      corner marks each statement that would stop being accepted if the focus \
                      were set aside, and a dashed ring marks a goal.";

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

fn signed(actions: &[Action]) -> Vec<Signed<'_>> {
    actions
        .iter()
        .map(|action| Signed {
            claim: &action.claim,
            key: &action.key,
            exit: action.exit,
        })
        .collect()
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
    let signs: Vec<Signed<'_>> = signed(&whole.actions)
        .into_iter()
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

fn trimmed(from: [f64; 2], to: [f64; 2], clear: f64) -> Option<[f64; 4]> {
    let [dx, dy] = [to[0] - from[0], to[1] - from[1]];
    let length = dx.hypot(dy);
    let clear = clear.min(length / 3.0);
    (length > 1e-6).then(|| {
        let [x, y] = [dx / length, dy / length];
        [
            from[0] + x * clear,
            from[1] + y * clear,
            to[0] - x * clear,
            to[1] - y * clear,
        ]
    })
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

fn them(count: usize) -> &'static str {
    agreeing(count, "it", "them")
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
    let present = signed(&read.view.actions);
    let disputes = nots(whole);
    let sound = read.upheld();
    let born = |id: &str| read.view.claims.contains_key(id);
    let held = |id: &str| read.accepted.contains(id);
    let aside = |id: &str| read.view.aside.contains(id);
    let trusted = |key: &str| read.view.keys.contains(key);
    let counts = |sign: &Signed<'_>| read.view.keys.contains(sign.key);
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
    let holding = |id: &str| signers(&present, schools, id, &|sign| praxis_log::exit(sign.exit, || vec![sign], Vec::new), &counts);
    let denying = |id: &str| signers(&present, schools, id, &|sign| praxis_log::exit(sign.exit, Vec::new, || vec![sign]), &counts);
    let writing = |id: &str| signers(&present, &debate.writers, id, &|sign| praxis_log::exit(sign.exit, || vec![sign], Vec::new), &counts);
    let backed = |id: &str| {
        let (counted, penned) = (holding(id), writing(id));
        match (counted.is_empty(), penned.is_empty()) {
            (false, _) => Some((
                format!(
                    "{} {}",
                    names(&counted),
                    agreeing(counted.len(), "holds", "hold")
                ),
                counted.len(),
            )),
            (true, false) => Some((format!("{} wrote", names(&penned)), penned.len())),
            (true, true) => None,
        }
    };
    let proofs = |claim: &str| {
        listed(
            &present
                .iter()
                .filter(|sign| {
                    sign.claim.as_str() == claim && praxis_log::exit(sign.exit, || true, || false) && counts(sign)
                })
                .map(|sign| format!("{} proved it", named(sign.key)))
                .collect::<Vec<String>>(),
        )
    };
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
    let premised: BTreeSet<&String> = spans
        .iter()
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
    let near = |not: &str| {
        subject.is_some_and(|id| {
            id.as_str() == not
                || premises(whole, not)
                    .into_iter()
                    .any(|premise| premise == id)
        })
    };
    let fall: BTreeSet<String> = match held(&focus) {
        true => (context.probe)(&format!("aside {}", (context.label)(&focus)))?
            .iter()
            .filter(|(id, mark)| **mark == Mark::Unaccepted && **id != focus)
            .map(|(id, _)| id.clone())
            .collect(),
        false => BTreeSet::new(),
    };
    let reasons = |id: &str| {
        let (counted, denied, all) = (holding(id), denying(id), holders(id));
        let untrusted: Vec<&String> = all.iter().copied().filter(|key| !trusted(key)).collect();
        let waiting: Vec<&String> = all
            .iter()
            .copied()
            .filter(|key| trusted(key) && !counted.contains(key))
            .collect();
        listed(
            &[
                (!denied.is_empty()).then(|| {
                    format!(
                        "{} {} it",
                        names(&denied),
                        agreeing(denied.len(), "denies", "deny")
                    )
                }),
                (!untrusted.is_empty()).then(|| {
                    format!(
                        "{} {} it, and this view does not trust {}",
                        names(&untrusted),
                        agreeing(untrusted.len(), "holds", "hold"),
                        them(untrusted.len())
                    )
                }),
                (!waiting.is_empty()).then(|| {
                    format!(
                        "{} {} it by a sign that does not count at this position",
                        names(&waiting),
                        agreeing(waiting.len(), "holds", "hold")
                    )
                }),
                all.is_empty().then(|| "no school holds it".to_owned()),
            ]
            .into_iter()
            .flatten()
            .collect::<Vec<String>>(),
        )
    };
    let standing = |id: &str| {
        match (born(id), aside(id), held(id), backed(id)) {
            (false, ..) => "which is not yet in the log at this position".to_owned(),
            (true, true, ..) => "which this view sets aside".to_owned(),
            (true, false, true, Some((said, _))) => format!("which {said}"),
            (true, false, true, None) => "which follows here by a valid argument".to_owned(),
            (true, false, false, _) => format!("which is not accepted here: {}", reasons(id)),
        }
    };
    let phrases = |ids: &[&String]| {
        listed(
            &ids.iter()
                .map(|id| format!("{}, {}", quoted(id), standing(id)))
                .collect::<Vec<String>>(),
        )
    };
    let supported = |id: &str| {
        let rests = provenance(&read.view, &read.accepted, id).rests;
        concluding(whole, id).into_iter().find(|step| {
            rests
                .iter()
                .any(|(from, to)| from.as_str() == id && to == *step)
        })
    };
    let failing = |step: &str| {
        let all = premises(whole, step);
        let missing: Vec<&String> = all
            .iter()
            .copied()
            .filter(|premise| !held(premise))
            .collect();
        match (held(step), missing.is_empty()) {
            (false, _) => format!(
                "An argument concludes it from {}, and no trusted machine has proved that \
                 argument valid at this position.",
                listed(
                    &all.iter()
                        .map(|premise| quoted(premise))
                        .collect::<Vec<String>>()
                )
            ),
            (true, false) => format!(
                "It would follow by a valid argument, which fails here at {}.",
                phrases(&missing)
            ),
            (true, true) => {
                "It would follow by a valid argument from premises that are all accepted here."
                    .to_owned()
            }
        }
    };
    let stated = |id: &str| {
        let states = read.states(id);
        let has = |state: &str| states.contains(&state);
        let denied = denying(id);
        let why = match (born(id), aside(id), held(id), backed(id)) {
            (false, ..) => "It is not yet in the log at this position.".to_owned(),
            (true, true, ..) => "This view sets it aside.".to_owned(),
            (true, false, true, Some((said, size))) => format!(
                "{} it, and this view trusts {}.",
                upper(&said),
                them(size)
            ),
            (true, false, true, None) => supported(id).map_or_else(
                || "It follows here by a valid argument.".to_owned(),
                |step| {
                    format!(
                        "It follows from {}, by a valid argument: {}.",
                        phrases(&premises(whole, step)),
                        proofs(step)
                    )
                },
            ),
            (true, false, false, _) => {
                std::iter::once(format!("It is not accepted here: {}.", reasons(id)))
                    .chain(
                        concluding(whole, id)
                            .into_iter()
                            .filter(|step| born(step))
                            .map(|step| failing(step)),
                    )
                    .collect::<Vec<String>>()
                    .join(" ")
            }
        };
        let contest = has("contested").then(|| {
            format!(
                "{} {} it, and this view trusts {} too, so it is contested.",
                upper(&names(&denied)),
                agreeing(denied.len(), "denies", "deny"),
                them(denied.len())
            )
        });
        let clashes: Vec<String> = disputes
            .iter()
            .copied()
            .filter(|not| {
                held(not)
                    && premises(whole, not)
                        .iter()
                        .any(|premise| premise.as_str() == id)
            })
            .filter_map(|not| {
                let others: Vec<&String> = premises(whole, not)
                    .into_iter()
                    .filter(|other| other.as_str() != id)
                    .collect();
                match (live(not), held(id)) {
                    (true, _) => Some(format!(
                        "It cannot be true together with {}, and all are accepted here, so \
                         they are in a contradiction.",
                        phrases(&others)
                    )),
                    (false, true) => Some(format!(
                        "It would be in a contradiction with {}, were this view to accept {} \
                         too.",
                        phrases(&others),
                        them(others.len())
                    )),
                    (false, false) => None,
                }
            })
            .collect();
        let rests = (focus.as_str() == id && held(id)).then(|| {
            match fall
                .iter()
                .filter(|other| shape(whole, other) == Some(Shape::Statement))
                .count()
            {
                0 => "No other statement rests on it here.".to_owned(),
                lost => format!(
                    "If it were set aside, {} would stop being accepted here.",
                    many(lost, "other statement")
                ),
            }
        });
        std::iter::once(why)
            .chain(contest)
            .chain(clashes)
            .chain(rests)
            .collect::<Vec<String>>()
            .join(" ")
    };
    let argued = |step: &str| {
        let all = premises(whole, step);
        let missing: Vec<&String> = all
            .iter()
            .copied()
            .filter(|premise| !held(premise))
            .collect();
        let proof = match (born(step), aside(step), held(step)) {
            (false, ..) => "It is not yet in the log at this position.".to_owned(),
            (true, true, _) => "This view sets it aside.".to_owned(),
            (true, false, true) => format!("It is valid: {}.", proofs(step)),
            (true, false, false) => {
                "No trusted machine has proved it valid at this position.".to_owned()
            }
        };
        let carried = match (held(step), missing.is_empty()) {
            (true, true) => format!(
                "Its premises are all accepted here, so it carries {} into this view.",
                conclusion(whole, step).map_or_else(String::new, |to| quoted(to))
            ),
            (_, false) => format!("It fails here at {}.", phrases(&missing)),
            (false, true) => "Its premises are all accepted here, and without a counted proof \
                              of its validity it carries nothing."
                .to_owned(),
        };
        let carriers: Vec<&String> = schools
            .iter()
            .copied()
            .zip(&debate.grounds)
            .filter(|(_, ground)| {
                all.iter()
                    .all(|premise| ground.contains(premise.as_str()))
            })
            .map(|(key, _)| key)
            .collect();
        let grounded = match carriers.is_empty() {
            true => "No one school's ground holds all of its premises.".to_owned(),
            false => format!(
                "All of its premises lie in the ground of {}.",
                names(&carriers)
            ),
        };
        [proof, carried, grounded].join(" ")
    };
    let opposed = |not: &str| {
        let all = premises(whole, not);
        let missing: Vec<&String> = all
            .iter()
            .copied()
            .filter(|premise| !held(premise))
            .collect();
        let proof = match (born(not), aside(not), held(not)) {
            (false, ..) => "It is not yet in the log at this position.".to_owned(),
            (true, true, _) => "This view sets it aside.".to_owned(),
            (true, false, true) => format!("They cannot all be true: {}.", proofs(not)),
            (true, false, false) => "No trusted machine has proved, at this position, that \
                                     they cannot all be true."
                .to_owned(),
        };
        let state = match (held(not), missing.is_empty()) {
            (true, true) => format!(
                "All are accepted here, so they are in a contradiction, a fault line between {}.",
                phrases(&all)
            ),
            (_, false) => format!(
                "They are in no contradiction here: {}.",
                phrases(&missing)
            ),
            (false, true) => "All are accepted here, and without a counted proof they are in \
                              no contradiction."
                .to_owned(),
        };
        [proof, state].join(" ")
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
    let heading = subject.map_or_else(String::new, |id| match shape(whole, id) {
        Some(Shape::Statement) => (context.reading)(id),
        Some(Shape::Argument) => argument(id),
        Some(Shape::Not) => format!(
            "These cannot all be true: {}",
            premises(whole, id)
                .into_iter()
                .map(|premise| quoted(premise))
                .collect::<Vec<String>>()
                .join("; ")
        ),
        None => String::new(),
    });
    let verdict = subject.map_or_else(String::new, |id| match shape(whole, id) {
        Some(Shape::Statement) => stated(id),
        Some(Shape::Argument) => argued(id),
        Some(Shape::Not) => opposed(id),
        None => String::new(),
    });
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
                    let leg = |end: [f64; 2], bend: [f64; 2]| match trimmed(end, bend, CLEAR) {
                        Some([x, y, ..]) => vec![[x, y, bend[0], bend[1]]],
                        None => Vec::new(),
                    };
                    let bent = |[x, y]: [f64; 2]| {
                        let bend = [MIDDLE[0] + x * hub, MIDDLE[1] + y * hub];
                        leg(from, bend)
                            .into_iter()
                            .chain(
                                leg(to, bend)
                                    .into_iter()
                                    .map(|[x, y, bx, by]| [bx, by, x, y]),
                            )
                            .collect::<Vec<[f64; 4]>>()
                    };
                    (
                        owner,
                        match (off < hub && outside(from) && outside(to), off > 1e-6) {
                            (false, _) => match trimmed(from, to, CLEAR) {
                                Some(ends) => vec![ends],
                                None => Vec::new(),
                            },
                            (true, true) => bent([ox / off, oy / off]),
                            (true, false) => bent([-dy / length, dx / length]),
                        },
                    )
                })
                .collect::<Vec<(usize, Vec<[f64; 4]>)>>()
        })
        .collect();
    let lanes: Vec<(&str, f64)> =
        ways.iter()
            .fold(Vec::new(), |taken: Vec<(&str, f64)>, (_, way)| {
                let free = LANES.iter().copied().find(|(_, lane)| {
                    ways.iter().zip(&taken).all(|((_, earlier), (_, kept))| {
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
                "div",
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
            .place([0.0, 0.0, 0.0, 0.0])
            .with(
                ways.iter()
                    .zip(&lanes)
                    .filter(|((of, _), _)| *of == owner)
                    .flat_map(|((_, way), (lane, _))| {
                        way.iter().map(move |ends| (*ends, *lane))
                    })
                    .enumerate()
                    .map(|(index, ([x1, y1, x2, y2], lane))| {
                        let turn = ((y2 - y1).atan2(x2 - x1) / TAU
                            + 0.5_f64.powi(HALVES + 1))
                        .rem_euclid(1.0);
                        let (_, halves) = (1..=HALVES).fold(
                            (turn, Vec::new()),
                            |(rest, found): (f64, Vec<String>), half| {
                                let part = 0.5_f64.powi(half);
                                match rest >= part {
                                    true => (
                                        rest - part,
                                        found
                                            .into_iter()
                                            .chain([format!("half-{half}")])
                                            .collect(),
                                    ),
                                    false => (rest, found),
                                }
                            },
                        );
                        item(
                            "span",
                            &joined(
                                std::iter::once("crack")
                                    .chain(halves.iter().map(String::as_str))
                                    .chain([lane]),
                            ),
                        )
                        .key(&format!("crack {index}"))
                        .place([x1, y1, (x2 - x1).hypot(y2 - y1), 0.0])
                        .with([item("span", "teeth").key("teeth")])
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
                    Some((
                        premise,
                        trimmed(placed.get(premise).copied()?, target?, CLEAR)?,
                    ))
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
                (
                    current == Some(id),
                    "now",
                    "now",
                    [at[0] - MARK / 2.0, at[1] + MARK / 2.0 + 4.0, MARK, 2.0],
                ),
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
                .chain(spanned),
        );
    let field = item("div", "field")
        .key("field")
        .place([0.0, 0.0, WIDE, HIGH])
        .with(
            std::iter::once(ground)
                .chain(faults)
                .chain(ticks)
                .chain(decorations)
                .chain(labels)
                .chain([desk])
                .chain(marks),
        );
    Ok(staged("debate", field, [
        item("div", "questions").key("questions").with(questions),
        item("p", "subject").key("subject").text(&heading),
        item("p", "verdict").key("verdict").text(&verdict),
        item("div", "routes").key("routes").with(routes),
        item("p", "legend").key("legend").text(LEGEND),
    ]))
    },
};
