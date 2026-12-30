use praxis_log::{View, provenance};
use praxis_scene::{Applies, Context, Item, Mark, Surface, item, real, staged};
use std::collections::{BTreeMap, BTreeSet};

const REACH: usize = 9;

const WIDE: f64 = 368.0;

const HIGH: f64 = 221.0;

const FROM: f64 = 10.0;

const CLEAR: f64 = 5.0;

const OUT: [f64; 2] = [12.0, 11.0];

const DOT: f64 = 5.0;

const INSET: f64 = 3.2;

const GAUGE: f64 = 6.6;

const LEGEND: &str = "A bold digit is proved by a machine, and a regular digit is derived, with a bar \
                      as tall as the chain of steps beneath it. A hollow digit is written and not \
                      yet accepted, and a struck digit is set aside. The dots of an empty cell are \
                      the digits that its row, column, and box still allow. The cell in focus, or \
                      the cell of the current action, opens into its digits: a line runs from each \
                      premise in its row, column, or box to the digit that the premise rules out, \
                      a ring marks each premise, a dashed ring a premise beyond them, and a dotted \
                      strike a digit that the rule rules out through those. The box lines are the \
                      rule and the board's outer edge is the goal, and the two buttons above this \
                      text name them. A bar at a cell's right marks the cell of the current action, \
                      and a notched corner marks a cell that would stop being accepted if the focus \
                      were set aside. Zooming in moves the cells apart under digits of one size.";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Spot {
    down: usize,
    across: usize,
}

#[derive(Clone, Copy)]
enum Unit {
    Row,
    Column,
    Box,
}

impl Unit {
    fn word(self) -> &'static str {
        match self {
            Self::Row => "row",
            Self::Column => "column",
            Self::Box => "box",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Role {
    Focus,
    Now,
}

struct Board<'a> {
    rows: Vec<String>,
    columns: Vec<String>,
    side: usize,
    digit: BTreeMap<&'a String, String>,
    spot: BTreeMap<&'a String, Spot>,
    held: BTreeMap<Spot, Vec<&'a String>>,
}

struct Subject<'a> {
    claim: &'a String,
    step: Option<&'a String>,
    role: Role,
}

#[derive(Clone, Copy)]
struct Opened<'a> {
    claim: &'a String,
    at: Spot,
    digit: usize,
}

fn root(count: usize) -> usize {
    (1..=count)
        .find(|side| side * side >= count)
        .filter(|side| side * side == count)
        .unwrap_or(0)
}

fn placed<'a>(stated: &BTreeMap<String, &'a String>) -> Vec<(&'a String, [usize; 3])> {
    (1..=REACH)
        .flat_map(|down| {
            (1..=REACH)
                .flat_map(move |across| (1..=REACH).map(move |digit| [down, across, digit]))
        })
        .flat_map(|[down, across, digit]| {
            match stated.get(&format!(
                "The cell at row {down}, column {across} of the puzzle holds {digit}."
            )) {
                Some(id) => vec![(*id, [down, across, digit])],
                None => Vec::new(),
            }
        })
        .collect()
}

fn number(value: &str, side: usize) -> Option<usize> {
    value
        .parse::<usize>()
        .ok()
        .filter(|digit| (1..=side * side).contains(digit))
}

fn unit(side: usize, one: Spot, other: Spot) -> Option<Unit> {
    let boxed = side > 0
        && one.down / side == other.down / side
        && one.across / side == other.across / side;
    match (one.down == other.down, one.across == other.across, boxed) {
        (true, true, _) | (false, false, false) => None,
        (true, false, _) => Some(Unit::Row),
        (false, true, _) => Some(Unit::Column),
        (false, false, true) => Some(Unit::Box),
    }
}

fn corner([across, down]: [f64; 2], at: Spot) -> [f64; 2] {
    [real(at.across) * across, real(at.down) * down]
}

fn slot([across, down]: [f64; 2], side: usize, digit: usize) -> [f64; 2] {
    let width = side.max(1);
    let index = digit.saturating_sub(1);
    let share = |place: usize, spread: f64| -> f64 {
        0.5 + (real(place) - real(width - 1) / 2.0) * spread / real(width)
    };
    [
        across * share(index % width, 0.75),
        down * share(index / width, 0.9),
    ]
}

fn about([x, y]: [f64; 2], [wide, high]: [f64; 2]) -> [f64; 4] {
    [x - wide / 2.0, y - high / 2.0, wide, high]
}

fn ray(from: [f64; 2], to: [f64; 2]) -> Option<[f64; 4]> {
    let [across, down] = [to[0] - from[0], to[1] - from[1]];
    let length = across.hypot(down);
    (length > FROM + CLEAR).then(|| {
        let [x, y] = [across / length, down / length];
        [
            from[0] + x * FROM,
            from[1] + y * FROM,
            to[0] - x * CLEAR,
            to[1] - y * CLEAR,
        ]
    })
}

fn listed(words: &[String]) -> String {
    match words {
        [] => String::new(),
        [only] => only.clone(),
        [first, second] => format!("{first} and {second}"),
        [rest @ .., last] => format!("{}, and {last}", rest.join(", ")),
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

fn worded(states: &[&str]) -> String {
    let has = |state: &str| states.contains(&state);
    [
        (has("unborn"), "Not in the log at this position."),
        (has("contradiction"), "In a contradiction."),
        (has("aside"), "Set aside."),
        (has("contested"), "Contested."),
        (has("derived"), "Derived."),
        (has("accepted") && !has("derived"), "Accepted."),
        (has("open") && !has("aside"), "Not yet accepted."),
    ]
    .into_iter()
    .filter_map(|(holds, words)| holds.then_some(words))
    .collect::<Vec<&str>>()
    .join(" ")
}

fn statement<'a>(end: &'a View, id: &'a String) -> &'a String {
    end.claims
        .get(id)
        .filter(|entry| !entry.premises.is_empty())
        .and_then(|entry| entry.conclusion.as_ref())
        .and_then(|concluded| end.claims.get_key_value(concluded))
        .map_or(id, |(concluded, _)| concluded)
}

fn subject<'a>(context: &Context<'a>) -> Option<Subject<'a>> {
    let (end, read) = (&context.end.view, &context.read.view);
    let focus = (context.id)(&context.state.focus);
    let now = read.actions.last().map(|action| action.claim.clone());
    let (chosen, role) = end
        .claims
        .get_key_value(&focus)
        .map(|(id, _)| (id, Role::Focus))
        .or_else(|| {
            now.and_then(|claim| {
                end.claims
                    .get_key_value(&claim)
                    .map(|(id, _)| (id, Role::Now))
            })
        })?;
    let claim = statement(end, chosen);
    let named = (chosen != claim)
        .then_some(chosen)
        .filter(|step| read.claims.contains_key(*step));
    let concluding: Vec<&String> = end
        .conclusion
        .iter()
        .filter(|(step, concluded)| concluded == claim && read.claims.contains_key(step))
        .map(|(step, _)| step)
        .collect();
    let number = |id: &String| context.whole.numbers.get(id).copied().unwrap_or(usize::MAX);
    let step = named.or_else(|| match concluding.as_slice() {
        [] => None,
        [only] => Some(*only),
        several => {
            let supporting: BTreeSet<String> = provenance(read, &context.read.accepted, claim)
                .rests
                .into_iter()
                .filter(|(from, _)| from == claim)
                .map(|(_, to)| to)
                .collect();
            several
                .iter()
                .copied()
                .min_by_key(|step| (!supporting.contains(*step), number(step)))
        }
    });
    Some(Subject { claim, step, role })
}

pub const VIEW: Surface = Surface {
    name: "deduction",
    sheet: include_str!("deduction.css"),
    applies: |relations| match relations.get("statement") {
        Some(pairs) => match placed(&pairs.iter().map(|(id, text)| (text.clone(), id)).collect())
            .as_slice()
        {
            [] => Applies::No,
            _ => Applies::Yes,
        },
        None => Applies::No,
    },
    draw: |context| {
    let (end, read) = (&context.end.view, context.read);
    let placed = placed(
        &end.claims
            .iter()
            .filter(|(_, entry)| entry.premises.is_empty())
            .map(|(id, entry)| (String::from_utf8_lossy(&entry.statement).into_owned(), id))
            .collect(),
    );
    let axis = |of: fn(&[usize; 3]) -> usize| -> Vec<usize> {
        placed
            .iter()
            .map(|(_, numbers)| of(numbers))
            .collect::<BTreeSet<usize>>()
            .into_iter()
            .collect()
    };
    let (down, across) = (axis(|[row, _, _]| *row), axis(|[_, column, _]| *column));
    let spot: BTreeMap<&String, Spot> = placed
        .iter()
        .map(|(id, [row, column, _])| {
            (
                *id,
                Spot {
                    down: down.iter().position(|value| value == row).unwrap(),
                    across: across.iter().position(|value| value == column).unwrap(),
                },
            )
        })
        .collect();
    let held = spot
        .values()
        .copied()
        .collect::<BTreeSet<Spot>>()
        .into_iter()
        .map(|at| {
            (
                at,
                end.order
                    .iter()
                    .filter(|id| spot.get(*id) == Some(&at))
                    .collect(),
            )
        })
        .collect();
    let side = if down.len() == across.len() {
        root(down.len())
    } else {
        0
    };
    let board = Board {
        rows: down.iter().map(ToString::to_string).collect(),
        columns: across.iter().map(ToString::to_string).collect(),
        side,
        digit: placed
            .iter()
            .map(|(id, [_, _, digit])| (*id, digit.to_string()))
            .collect(),
        spot,
        held,
    };
    let side = board.side;
    let digits = side * side;
    let size = [
        WIDE / real(board.columns.len().max(1)),
        HIGH / real(board.rows.len().max(1)),
    ];
    let subject = subject(context);
    let here = subject
        .as_ref()
        .and_then(|subject| board.spot.get(subject.claim).copied());
    let step = subject.as_ref().and_then(|subject| subject.step);
    let premises: BTreeSet<&String> = step
        .and_then(|step| end.claims.get(step))
        .map_or_else(BTreeSet::new, |entry| entry.premises.iter().collect());
    let concluding: BTreeMap<&String, &String> = end
        .conclusion
        .iter()
        .map(|(step, concluded)| (concluded, step))
        .collect();
    let premises: BTreeSet<&String> = premises
        .iter()
        .flat_map(|premise| {
            match (
                board.spot.contains_key(*premise),
                concluding.get(*premise),
            ) {
                (false, Some(step)) => match end.claims.get(*step) {
                    Some(entry) => entry.premises.iter().collect::<Vec<&String>>(),
                    None => vec![*premise],
                },
                (true, _) | (false, None) => vec![*premise],
            }
        })
        .collect();
    let reach = |premise: &String| -> Option<Unit> {
        here.zip(board.spot.get(premise).copied())
            .and_then(|(at, there)| unit(side, at, there))
    };
    let near: Vec<(&String, Unit)> = premises
        .iter()
        .filter_map(|premise| Some((*premise, reach(premise)?)))
        .collect();
    let cells_used = premises
        .iter()
        .filter(|premise| board.spot.contains_key(**premise))
        .count();
    let opened: Option<Opened> = subject
        .as_ref()
        .filter(|_| step.is_some())
        .and_then(|subject| {
            Some(Opened {
                claim: subject.claim,
                at: here?,
                digit: number(board.digit.get(subject.claim)?, side)?,
            })
        });
    let direct: BTreeMap<usize, (&String, Unit)> = near
        .iter()
        .filter_map(|(premise, way)| {
            Some((number(board.digit.get(*premise)?, side)?, (*premise, *way)))
        })
        .collect();
    let live = step.is_some_and(|step| {
        read.accepted.contains(step)
            && end
                .claims
                .get(step)
                .is_some_and(|entry| entry.premises.is_subset(&read.accepted))
    });
    let focus = (context.id)(&context.state.focus);
    let fall: BTreeSet<String> = if read.accepted.contains(&focus) {
        (context.probe)(&format!("aside {}", (context.label)(&focus)))
            .unwrap()
            .iter()
            .filter(|(id, mark)| **mark == Mark::Unaccepted && **id != focus)
            .map(|(id, _)| id.clone())
            .collect()
    } else {
        BTreeSet::new()
    };
    let now = read.view.actions.last().and_then(|action| {
        end.claims
            .get_key_value(&action.claim)
            .map(|(id, _)| statement(end, id))
    });
    let current = now.and_then(|id| board.spot.get(id).copied());
    let taken: Vec<(Spot, usize)> = board
        .spot
        .iter()
        .filter(|(id, _)| read.accepted.contains(**id))
        .filter_map(|(id, at)| Some((*at, number(board.digit.get(*id)?, side)?)))
        .collect();
    let left = |at: Spot| -> Vec<usize> {
        let ruled: BTreeSet<usize> = taken
            .iter()
            .filter(|(there, _)| unit(side, at, *there).is_some())
            .map(|(_, digit)| *digit)
            .collect();
        (1..=digits)
            .filter(|digit| !ruled.contains(digit))
            .collect()
    };
    let deepest = board
        .spot
        .keys()
        .filter_map(|id| context.depths.get(*id))
        .max()
        .copied()
        .unwrap_or(0)
        .max(1);
    let named = |at: Spot| -> String {
        format!(
            "row {}, column {}",
            board.rows.get(at.down).map_or("", |value| value.as_str()),
            board
                .columns
                .get(at.across)
                .map_or("", |value| value.as_str())
        )
    };
    let titled = |id: &String| -> String {
        let states = read.states(id);
        let proved: Vec<String> = read
            .view
            .accept
            .iter()
            .filter(|(claim, _)| claim == id)
            .map(|(_, machine)| (context.named)(machine))
            .collect();
        let how = match (states.contains(&"derived"), proved.is_empty()) {
            (true, _) => format!(
                " It ends a chain of {} beneath it.",
                counted(context.depths.get(id).copied().unwrap_or(0) / 2, "step")
            ),
            (false, false) => format!(" Proved by {}.", listed(&proved)),
            (false, true) => String::new(),
        };
        format!("{} {}{how}", (context.reading)(id), worded(&states))
    };
    let ruled = |other: usize| -> (&'static str, String) {
        match direct.get(&other) {
            Some((premise, way)) => (
                "direct",
                format!(
                    "{other} is ruled out here by the {other} at {}, in the same {}",
                    board
                        .spot
                        .get(*premise)
                        .map_or_else(String::new, |at| named(*at)),
                    way.word()
                ),
            ),
            None => (
                "far",
                format!(
                    "{other} is ruled out here by the rule, through premises beyond this \
                     cell's row, column, and box"
                ),
            ),
        }
    };
    let born = |id: &String| read.view.claims.contains_key(id);
    let figure = |id: &String| -> Vec<usize> {
        match board.digit.get(id) {
            Some(digit) => match number(digit, side) {
                Some(digit) => vec![digit],
                None => Vec::new(),
            },
            None => Vec::new(),
        }
    };
    let stated: BTreeSet<usize> = match opened {
        Some(opened) => board
            .spot
            .iter()
            .filter(|(id, at)| **at == opened.at && born(id))
            .flat_map(|(id, _)| figure(id))
            .collect(),
        None => BTreeSet::new(),
    };
    let glyph = |id: &String, index: usize, count: usize| -> Item {
        let open: Vec<(bool, usize)> = match opened {
            Some(opened) => figure(id)
                .into_iter()
                .filter(|_| board.spot.get(id) == Some(&opened.at) && born(id))
                .map(|digit| (opened.claim == id, digit))
                .collect(),
            None => Vec::new(),
        };
        let (place, kinds, said) = match open.as_slice() {
            [(true, digit), ..] => (
                about(slot(size, side, *digit), [14.0, 13.0]),
                vec!["keyed"],
                String::new(),
            ),
            [(false, digit), ..] => {
                let (kind, title) = ruled(*digit);
                (
                    about(slot(size, side, *digit), OUT),
                    vec!["struck", kind],
                    format!(" {title}."),
                )
            }
            [] => (
                about(
                    [
                        size[0] / 2.0
                            + (real(index) - real(count.max(1) - 1) / 2.0)
                                * ((size[0] * 0.75 - 9.5) / real(count.max(2) - 1)).min(14.4),
                        size[1] / 2.0,
                    ],
                    [18.0, 28.0],
                ),
                Vec::new(),
                String::new(),
            ),
        };
        let ring = match (premises.contains(id), here.is_some(), reach(id).is_some()) {
            (false, ..) => None,
            (true, true, false) => Some("premise far"),
            (true, ..) => Some("premise"),
        };
        let classes = std::iter::once("digit")
            .chain(read.states(id))
            .chain(ring)
            .chain(kinds)
            .collect::<Vec<&str>>()
            .join(" ");
        item("button", &classes)
            .key(id)
            .text(board.digit.get(id).map_or("", |digit| digit.as_str()))
            .title(&format!("{}{said}", titled(id)))
            .to(&(context.to)(&format!("focus {}", (context.label)(id))))
            .place(place)
    };
    let gauge = |at: Spot| -> Vec<Item> {
        match board
            .spot
            .iter()
            .filter(|(id, there)| **there == at && read.states(id).contains(&"derived"))
            .filter_map(|(id, _)| context.depths.get(*id))
            .max()
        {
            Some(depth) => {
                let [x, y] = corner(size, at);
                let foot = y + size[1] - GAUGE / 2.0;
                vec![
                    item("line", "gauge")
                        .key(&format!("gauge {} {}", at.down, at.across))
                        .place([
                            x + INSET,
                            foot,
                            x + INSET,
                            foot - (size[1] - GAUGE) * real(*depth) / real(deepest),
                        ]),
                ]
            }
            None => Vec::new(),
        }
    };
    let pips = |open: &[usize]| -> Vec<Item> {
        open.iter()
            .map(|digit| {
                item("span", "pip")
                    .key(&format!("pip {digit}"))
                    .place(about(slot(size, side, *digit), [DOT, DOT]))
            })
            .collect()
    };
    let outs = |opened: Opened| -> Vec<Item> {
        (1..=digits)
            .filter(|other| *other != opened.digit && !stated.contains(other))
            .map(|other| {
                let (kind, title) = ruled(other);
                item("span", &format!("out {kind}"))
                    .key(&format!("out {other}"))
                    .text(&other.to_string())
                    .title(&title)
                    .place(about(slot(size, side, other), OUT))
            })
            .collect()
    };
    let cell = |at: Spot| -> Item {
        let ids: Vec<&String> = board.held.get(&at).cloned().unwrap_or_default();
        let born = ids.iter().any(|id| read.view.claims.contains_key(*id));
        let open: Vec<usize> = if born { Vec::new() } else { left(at) };
        let focused = subject
            .as_ref()
            .is_some_and(|subject| subject.role == Role::Focus);
        let classes = [
            Some("cell"),
            (here == Some(at)).then_some("subject"),
            (here == Some(at) && focused).then_some("focus"),
            (current == Some(at)).then_some("now"),
            ids.iter().any(|id| fall.contains(*id)).then_some("fall"),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<&str>>()
        .join(" ");
        let shown: Vec<String> = open.iter().map(ToString::to_string).collect();
        let title = match (born, digits, shown.is_empty()) {
            (true, ..) => format!("The cell at {}", named(at)),
            (false, 0, _) => format!(
                "The cell at {}: no digit of it is in the log at this position",
                named(at)
            ),
            (false, _, true) => format!(
                "The cell at {}: no digit of it is in the log at this position, and its row, \
                 column, and box leave no digit",
                named(at)
            ),
            (false, _, false) => format!(
                "The cell at {}: no digit of it is in the log at this position, and its row, \
                 column, and box leave {}",
                named(at),
                listed(&shown)
            ),
        };
        item("div", &classes)
            .key(&format!(
                "cell {} {}",
                board.rows.get(at.down).map_or("", |value| value.as_str()),
                board
                    .columns
                    .get(at.across)
                    .map_or("", |value| value.as_str())
            ))
            .title(&title)
            .place([
                corner(size, at)[0],
                corner(size, at)[1],
                size[0],
                size[1],
            ])
            .with(
                std::iter::once(
                    item("span", "face")
                        .key("face")
                        .place([0.0, 0.0, size[0], size[1]])
                        .with([item("span", "inner").key("inner")]),
                )
                .chain(
                    ids.iter()
                        .enumerate()
                        .map(|(index, id)| glyph(id, index, ids.len())),
                )
                .chain(pips(&open))
                .chain(
                    opened
                        .filter(|opened| opened.at == at)
                        .map_or_else(Vec::new, &outs),
                ),
            )
    };
    let spots: Vec<Spot> = (0..board.rows.len())
        .flat_map(|down| (0..board.columns.len()).map(move |across| Spot { down, across }))
        .collect();
    let cells: Vec<Item> = spots.iter().copied().map(&cell).collect();
    let rays: Vec<Item> = match opened {
        Some(opened) => {
            let [x, y] = corner(size, opened.at);
            near.iter()
                .flat_map(|(premise, way)| match board.spot.get(*premise) {
                    Some(there) => {
                        let [across, down] = corner(size, *there);
                        let [left, top] = match figure(premise).as_slice() {
                            [digit, ..] => slot(size, side, *digit),
                            [] => [size[0] / 2.0, size[1] / 2.0],
                        };
                        match ray(
                            [across + size[0] / 2.0, down + size[1] / 2.0],
                            [x + left, y + top],
                        ) {
                            Some(ends) => vec![
                                item(
                                    "line",
                                    &format!(
                                        "ray {}{}",
                                        way.word(),
                                        if live { " live" } else { "" }
                                    ),
                                )
                                .key(&format!("{premise}>{}", opened.claim))
                                .place(ends),
                            ],
                            None => Vec::new(),
                        }
                    }
                    None => Vec::new(),
                })
                .collect()
        }
        None => Vec::new(),
    };
    let bare = |id: &String| -> bool {
        !board.spot.contains_key(id)
            && end
                .claims
                .get(id)
                .is_some_and(|entry| entry.premises.is_empty())
    };
    let supposed: BTreeSet<&String> = end.premise.iter().map(|(_, premise)| premise).collect();
    let ended: BTreeSet<&String> = end
        .conclusion
        .iter()
        .map(|(_, concluded)| concluded)
        .collect();
    let rules: Vec<&String> = end
        .order
        .iter()
        .filter(|id| bare(id) && supposed.contains(*id) && !ended.contains(*id))
        .collect();
    let rule: Option<&String> = match rules
        .iter()
        .filter(|id| premises.contains(**id))
        .chain(&rules)
        .next()
    {
        Some(id) => Some(*id),
        None => None,
    };
    let goals = (context.query)("goals").unwrap();
    let goal: Option<&String> = end
        .order
        .iter()
        .find(|id| goals.contains(*id) && !board.spot.contains_key(*id));
    let framed = |id: &String, kind: &'static str| -> String {
        std::iter::once(kind)
            .chain(read.states(id))
            .chain(
                [
                    premises.contains(id).then_some("premise"),
                    (focus == *id).then_some("focus"),
                    fall.contains(id).then_some("fall"),
                    (now == Some(id)).then_some("now"),
                ]
                .into_iter()
                .flatten(),
            )
            .collect::<Vec<&str>>()
            .join(" ")
    };
    let focusing =
        |id: &String| -> String { (context.to)(&format!("focus {}", (context.label)(id))) };
    let ruling: Vec<(&String, String)> = match rule {
        Some(id) => vec![(
            id,
            format!(
                "The rule{}: {} {}",
                match rules.as_slice() {
                    [_] => "",
                    _ => ", of which this is one statement",
                },
                (context.reading)(id),
                worded(&read.states(id))
            ),
        )],
        None => Vec::new(),
    };
    let aiming: Vec<(&String, String)> = match goal {
        Some(id) => vec![(
            id,
            format!(
                "The goal: {} {}",
                (context.reading)(id),
                worded(&read.states(id))
            ),
        )],
        None => Vec::new(),
    };
    let lines: Vec<Item> = [
        ("down", board.columns.len(), [size[0], 0.0, 0.0, HIGH]),
        ("across", board.rows.len(), [0.0, size[1], WIDE, 0.0]),
    ]
    .into_iter()
    .flat_map(|(word, last, [right, below, wide, high])| {
        (0..=last).map(move |count| {
            (
                format!("{word} {count}"),
                count == 0 || count == last,
                side > 0 && count % side == 0,
                [
                    real(count) * right,
                    real(count) * below,
                    real(count) * right + wide,
                    real(count) * below + high,
                ],
            )
        })
    })
    .flat_map(|(key, outer, boxed, place)| {
        let (kind, shown): (&'static str, &[(&String, String)]) = match (outer, boxed) {
            (true, _) => ("edge", aiming.as_slice()),
            (false, true) => ("seam", ruling.as_slice()),
            (false, false) => ("thin", &[]),
        };
        match shown {
            [(id, title), ..] => vec![
                item("line", &framed(id, kind))
                    .key(&key)
                    .title(title)
                    .to(&focusing(id))
                    .place(place),
                item("line", "hit")
                    .key(&format!("hit {key}"))
                    .title(title)
                    .to(&focusing(id))
                    .place(place),
            ],
            [] => vec![item("line", "thin").key(&key).place(place)],
        }
    })
    .collect();
    let chips: Vec<Item> = [("chip goal", "goal", &aiming), ("chip rule", "rule", &ruling)]
        .into_iter()
        .flat_map(|(kind, word, shown)| {
            shown
                .iter()
                .map(|(id, title)| {
                    item("button", &framed(id, kind))
                        .key(id)
                        .text(word)
                        .title(title)
                        .to(&focusing(id))
                })
                .collect::<Vec<Item>>()
        })
        .collect();
    let lost: String = {
        let cells = fall
            .iter()
            .filter(|id| board.spot.contains_key(*id))
            .count();
        let parts: Vec<String> = [
            (cells > 0).then(|| counted(cells, "cell")),
            goal.filter(|id| fall.contains(*id))
                .map(|_| "the goal".to_owned()),
        ]
        .into_iter()
        .flatten()
        .collect();
        if parts.is_empty() {
            String::new()
        } else {
            format!(
                " If it were set aside, {} would stop being accepted.",
                listed(&parts)
            )
        }
    };
    let rules_used = rules.iter().filter(|id| premises.contains(**id)).count();
    let uses_rule = rules_used > 0;
    let others = premises.len().saturating_sub(cells_used + rules_used);
    let rule: Option<&String> = match rules.as_slice() {
        [only] => Some(*only),
        _ => None,
    };
    let by: Vec<String> = [
        uses_rule.then(|| "the rule".to_owned()),
        (cells_used > 0).then(|| counted(cells_used, "cell")),
        (others > 0).then(|| counted(others, "other statement")),
    ]
    .into_iter()
    .flatten()
    .collect();
    let caption = subject.as_ref().map_or_else(String::new, |subject| {
        let claim = subject.claim;
        let states = read.states(claim);
        let value = board.digit.get(claim).map_or("", |digit| digit.as_str());
        match (board.spot.get(claim), opened) {
            (Some(at), Some(opened)) => {
                let ruled_out: Vec<String> = direct.keys().map(ToString::to_string).collect();
                let through: Vec<String> = (1..=digits)
                    .filter(|other| *other != opened.digit && !direct.contains_key(other))
                    .map(|other| other.to_string())
                    .collect();
                let verb = match (live, step.is_some_and(|step| read.accepted.contains(step))) {
                    (true, _) => "force it",
                    (false, true) => "would force it, but not all of them are accepted here",
                    (false, false) => "force it, by a step that no trusted machine has proved here",
                };
                let beyond = cells_used.saturating_sub(near.len());
                let parts: Vec<String> = [
                    (!ruled_out.is_empty()).then(|| {
                        format!(
                            "{} of its row, column, and box {} out {}",
                            counted(near.len(), "cell"),
                            if near.len() == 1 { "rules" } else { "rule" },
                            listed(&ruled_out)
                        )
                    }),
                    (!through.is_empty()).then(|| match beyond {
                        0 => format!("the rule rules out {}", listed(&through)),
                        _ => format!(
                            "the rule rules out {} through {} beyond them",
                            listed(&through),
                            counted(beyond, "cell")
                        ),
                    }),
                ]
                .into_iter()
                .flatten()
                .collect();
                format!(
                    "{} holds {value}. {} {verb}: {}.{lost}",
                    capitalised(&named(*at)),
                    capitalised(&listed(&by)),
                    parts.join(", and ")
                )
            }
            (Some(at), None) => {
                let place = capitalised(&named(*at));
                let proved: Vec<String> = read
                    .view
                    .accept
                    .iter()
                    .filter(|(proved, _)| proved == claim)
                    .map(|(_, machine)| (context.named)(machine))
                    .collect();
                let said = [
                    (
                        states.contains(&"unborn"),
                        format!("{place}: {value} is not in the log at this position."),
                    ),
                    (
                        states.contains(&"aside"),
                        format!("{place}: the {value} is set aside."),
                    ),
                    (
                        states.contains(&"accepted") && !proved.is_empty(),
                        format!("{place} holds {value}, proved by {}.", listed(&proved)),
                    ),
                    (
                        states.contains(&"accepted"),
                        format!("{place} holds {value}."),
                    ),
                ]
                .into_iter()
                .find_map(|(holds, said)| holds.then_some(said))
                .unwrap_or_else(|| format!("{place}: {value} is written and not yet accepted."));
                format!("{said}{lost}")
            }
            (None, _) => {
                let kind = [
                    (rule == Some(claim), "The rule"),
                    (goal == Some(claim), "The goal"),
                ]
                .into_iter()
                .find_map(|(holds, kind)| holds.then_some(kind))
                .unwrap_or("The claim");
                let from = if by.is_empty() {
                    String::new()
                } else {
                    format!(" It follows from {}.", listed(&by))
                };
                format!("{kind}: {}{from}{lost}", (context.reading)(claim))
            }
        }
    });
    let field = item("div", "field")
        .key("field")
        .place([0.0, 0.0, WIDE, HIGH])
        .with(
            std::iter::once(
                item("svg", "lines")
                    .key("lines")
                    .place([0.0, 0.0, WIDE, HIGH])
                    .with(
                        lines
                            .into_iter()
                            .chain(spots.iter().copied().flat_map(&gauge)),
                    ),
            )
            .chain(cells)
            .chain([item("svg", "rays")
                .key("rays")
                .place([0.0, 0.0, WIDE, HIGH])
                .with(rays)]),
        );
    Ok(staged("puzzle", field, [
        item("div", "marks").key("marks").with(chips),
        item("p", "caption").key("caption").text(&caption),
        item("p", "legend").key("legend").text(LEGEND),
    ]))
    },
};
