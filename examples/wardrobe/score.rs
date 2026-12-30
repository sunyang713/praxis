use praxis_log::{Name, Relation, Set, Term, View, query};
use praxis_scene::{Applies, Item, Read, State, Surface, item, real, staged};
use std::collections::{BTreeMap, BTreeSet};

pub const VIEW: Surface = Surface {
    name: "score",
    sheet: include_str!("score.css"),
    applies: |relations| {
        if ["date-1", "temp-1", "layer-1", "warmth-1"]
            .iter()
            .all(|name| match relations.get(*name) {
                Some(pairs) => !pairs.is_empty(),
                None => false,
            })
        {
            Applies::Yes
        } else {
            Applies::No
        }
    },
    draw: |context| {
        Ok(Item::from(Score {
            state: context.state,
            read: context.read,
            end: context.end,
            whole: context.whole,
            to: context.to,
            id: context.id,
            label: context.label,
            reading: context.reading,
            named: context.named,
        }))
    },
};

struct Score<'a> {
    state: &'a State,
    read: &'a Read,
    end: &'a Read,
    whole: &'a View,
    to: &'a dyn Fn(&str) -> String,
    id: &'a dyn Fn(&str) -> String,
    label: &'a dyn Fn(&str) -> String,
    reading: &'a dyn Fn(&str) -> String,
    named: &'a dyn Fn(&str) -> String,
}

const SKIES: [(&str, &str); 3] = [("rain", "mm"), ("wind", "km/h"), ("sun", "h")];

const FACTS: [(&str, f64, f64); 4] = [
    ("colour", 102.0, 46.0),
    ("formality", 150.0, 48.0),
    ("water", 200.0, 34.0),
    ("clean", 236.0, 34.0),
];

const GUTTER: f64 = 276.0;

const COLUMN: f64 = 76.0;

const HEAD: f64 = 18.0;

const LEAF: f64 = 16.0;

const CELL: f64 = 15.0;

const LANE: f64 = 22.0;

const BAND: f64 = 14.0;

const ROW: f64 = 22.0;

const GAP: f64 = 10.0;

const LINE: f64 = 10.0;

const SIGN: f64 = 16.0;

struct Dated {
    claim: String,
    day: String,
    value: String,
}

struct Garment {
    claim: String,
    name: String,
    band: String,
}

type Leaves = Vec<(String, BTreeSet<String>)>;

fn rank(numbers: &BTreeMap<String, usize>, id: &String) -> usize {
    match numbers.get(id) {
        Some(number) => *number,
        None => usize::MAX,
    }
}

fn pairs(view: &View, name: &str) -> BTreeMap<String, String> {
    match view.relations.get(name) {
        Some(members) => members.iter().cloned().collect(),
        None => BTreeMap::new(),
    }
}

fn ordered(
    numbers: &BTreeMap<String, usize>,
    related: BTreeMap<String, String>,
) -> Vec<(String, String)> {
    related
        .into_iter()
        .map(|(claim, value)| ((rank(numbers, &claim), claim), value))
        .collect::<BTreeMap<(usize, String), String>>()
        .into_iter()
        .map(|((_, claim), value)| (claim, value))
        .collect()
}

fn distinct(values: impl IntoIterator<Item = String>) -> Vec<String> {
    values
        .into_iter()
        .fold(
            (Vec::<String>::new(), BTreeSet::<String>::new()),
            |(kept, seen), value| {
                if seen.contains(&value) {
                    (kept, seen)
                } else {
                    (
                        kept.into_iter().chain([value.clone()]).collect(),
                        seen.into_iter().chain([value]).collect(),
                    )
                }
            },
        )
        .0
}

fn grouped<K: Ord, T: Clone>(items: impl IntoIterator<Item = (K, T)>) -> BTreeMap<K, Vec<T>> {
    items
        .into_iter()
        .fold(BTreeMap::<K, Vec<T>>::new(), |groups, (key, value)| {
            let held: Vec<T> = match groups.get(&key) {
                Some(members) => members.clone(),
                None => Vec::new(),
            };
            groups
                .into_iter()
                .chain([(key, held.into_iter().chain([value]).collect())])
                .collect()
        })
}

fn related(name: &str) -> Relation {
    Relation::Named(<Name as std::str::FromStr>::from_str(name).unwrap())
}

fn image(name: &str, of: Set) -> Set {
    Set::Image(related(name), Box::new(of))
}

fn preimage(name: &str, of: Set) -> Set {
    Set::Image(Relation::Converse(Box::new(related(name))), Box::new(of))
}

fn union(sets: Vec<Set>) -> Set {
    sets.into_iter().fold(
        Set::Minus(Box::new(Set::All), Box::new(Set::All)),
        |met, set| Set::Union(Box::new(met), Box::new(set)),
    )
}

fn answered(view: &View, set: Set) -> Vec<String> {
    query(view, &Term::Set(set)).unwrap()
}

impl From<Score<'_>> for Item {
    fn from(score: Score<'_>) -> Self {
        let end = &score.end.view;
        let read = score.read;
        let numbers = &score.whole.numbers;
        let dated = |name: &str| -> Vec<Dated> {
            let values = pairs(end, name);
            ordered(numbers, pairs(end, &format!("{name}-1")))
                .into_iter()
                .flat_map(|(claim, day)| match values.get(&claim) {
                    Some(value) => vec![Dated {
                        value: value.clone(),
                        claim,
                        day,
                    }],
                    None => Vec::new(),
                })
                .collect()
        };
        let fact = |name: &str| -> BTreeMap<String, (String, String)> {
            let values = pairs(end, name);
            pairs(end, &format!("{name}-1"))
                .into_iter()
                .flat_map(|(claim, owner)| match values.get(&claim) {
                    Some(value) => vec![(owner, (claim, value.clone()))],
                    None => Vec::new(),
                })
                .collect()
        };
        let days = ordered(numbers, pairs(end, "date-1"));
        let dates = pairs(end, "date");
        let hours = distinct(
            ordered(numbers, pairs(end, "temp-2"))
                .into_iter()
                .map(|(_, hour)| hour),
        );
        let timed = hours.len();
        let hourly: BTreeMap<&String, usize> = hours
            .iter()
            .enumerate()
            .map(|(at, hour)| (hour, at))
            .collect();
        let slots: BTreeMap<String, usize> = pairs(end, "temp-2")
            .into_iter()
            .flat_map(|(claim, hour)| match hourly.get(&hour) {
                Some(row) => vec![(claim, *row)],
                None => Vec::new(),
            })
            .chain(SKIES.iter().enumerate().flat_map(|(at, (name, _))| {
                pairs(end, &format!("{name}-1"))
                    .into_keys()
                    .map(move |claim| (claim, timed + at))
            }))
            .collect();
        let readings: Vec<(usize, Dated)> = std::iter::once("temp")
            .chain(SKIES.iter().map(|(name, _)| *name))
            .flat_map(|name| dated(name))
            .flat_map(|reading| match slots.get(&reading.claim) {
                Some(row) => vec![(*row, reading)],
                None => Vec::new(),
            })
            .collect();
        let labels: Vec<String> = hours
            .iter()
            .map(|hour| format!("{hour}:00 °C"))
            .chain(SKIES.iter().map(|(name, unit)| format!("{name} {unit}")))
            .collect();
        let events: Vec<(&str, Dated)> = [("formal", "▣"), ("sport", "△"), ("outdoor", "∿")]
            .iter()
            .flat_map(|(name, glyph)| dated(name).into_iter().map(move |event| (*glyph, event)))
            .collect();
        let pieces: Vec<Dated> = ["top", "bottom", "shoes"]
            .iter()
            .flat_map(|name| dated(name))
            .collect();
        let wishes = dated("wants");
        let layers = pairs(end, "layer");
        let garments: Vec<Garment> = ordered(numbers, pairs(end, "layer-1"))
            .into_iter()
            .flat_map(|(claim, name)| match layers.get(&claim) {
                Some(band) => vec![Garment {
                    band: band.clone(),
                    claim,
                    name,
                }],
                None => Vec::new(),
            })
            .collect();
        let leaves_of = |day: &String| -> Leaves {
            let readings = union(
                ["temp-1", "rain-1", "wind-1", "sun-1"]
                    .iter()
                    .filter(|name| end.relations.contains_key(**name))
                    .map(|name| preimage(name, Set::Literal(day.clone())))
                    .collect(),
            );
            let keys = answered(
                end,
                Set::Intersect(vec![
                    image("accept", readings.clone()),
                    image("reject", readings.clone()),
                ]),
            );
            let against = |one: &String, other: &String| {
                !answered(
                    end,
                    Set::Intersect(vec![
                        readings.clone(),
                        preimage("accept", Set::Literal(one.clone())),
                        preimage("reject", Set::Literal(other.clone())),
                    ]),
                )
                .is_empty()
            };
            let forking: Vec<&String> = keys
                .iter()
                .enumerate()
                .filter(|(at, one)| {
                    keys.iter().enumerate().any(|(to, other)| {
                        *at != to && against(one, other) && against(other, one)
                    })
                })
                .map(|(_, key)| key)
                .collect();
            forking
                .iter()
                .enumerate()
                .map(|(at, key)| {
                    let only = Set::Minus(
                        Box::new(preimage("accept", Set::Literal((*key).clone()))),
                        Box::new(union(
                            forking
                                .iter()
                                .enumerate()
                                .filter(|(to, _)| *to != at)
                                .map(|(_, other)| {
                                    preimage("accept", Set::Literal((*other).clone()))
                                })
                                .collect(),
                        )),
                    );
                    (
                        (*key).clone(),
                        answered(
                            end,
                            Set::Union(
                                Box::new(only.clone()),
                                Box::new(Set::Image(
                                    Relation::Closure(Box::new(Relation::Union(
                                        Box::new(Relation::Converse(Box::new(related("premise")))),
                                        Box::new(related("conclusion")),
                                    ))),
                                    Box::new(only),
                                )),
                            ),
                        )
                        .into_iter()
                        .collect::<BTreeSet<String>>(),
                    )
                })
                .collect()
        };
        let forks: BTreeMap<String, Leaves> = days
            .iter()
            .map(|(_, day)| (day.clone(), leaves_of(day)))
            .filter(|(_, leaves)| !leaves.is_empty())
            .collect();
        let strip = HEAD + LEAF;
        let calendar = strip + real(labels.len()) * CELL + 2.0;
        let lane = calendar + CELL;
        let first = lane + LANE;
        let (right, columns) = days.iter().fold(
            (GUTTER, BTreeMap::<String, [f64; 2]>::new()),
            |(x, done), (_, day)| match done.contains_key(day) {
                true => (x, done),
                false => {
                    let wide = COLUMN
                        * real(match forks.get(day) {
                            Some(leaves) => leaves.len(),
                            None => 1,
                        });
                    (
                        x + wide,
                        done.into_iter().chain([(day.clone(), [x, wide])]).collect(),
                    )
                }
            },
        );
        let hung = grouped(
            garments
                .iter()
                .map(|garment| (garment.band.clone(), garment)),
        );
        let (bottom, shelves) = distinct(garments.iter().map(|garment| garment.band.clone()))
            .into_iter()
            .fold(
                (first, Vec::<(String, f64, Vec<&Garment>)>::new()),
                |(y, done), band| {
                    let on: Vec<&Garment> = match hung.get(&band) {
                        Some(on) => on.clone(),
                        None => Vec::new(),
                    };
                    (
                        y + BAND + real(on.len()) * ROW + GAP,
                        done.into_iter().chain([(band, y, on)]).collect(),
                    )
                },
            );
        let rows: BTreeMap<String, f64> = shelves
            .iter()
            .flat_map(|(_, y, on)| {
                on.iter()
                    .enumerate()
                    .map(|(at, garment)| (garment.name.clone(), y + BAND + real(at) * ROW))
                    .collect::<Vec<(String, f64)>>()
            })
            .collect();
        let holding = |claim: &String, day: &String| -> Vec<usize> {
            match forks.get(day) {
                Some(leaves) => leaves
                    .iter()
                    .enumerate()
                    .filter(|(_, (_, rests))| rests.contains(claim))
                    .map(|(at, _)| at)
                    .collect(),
                None => Vec::new(),
            }
        };
        let span = |claim: &String, day: &String| -> Vec<[f64; 2]> {
            match columns.get(day) {
                Some([x, wide]) => match holding(claim, day).as_slice() {
                    [only] => vec![[x + real(*only) * COLUMN, COLUMN]],
                    _ => vec![[*x, *wide]],
                },
                None => Vec::new(),
            }
        };
        let focus = (score.id)(&score.state.focus);
        let born = |id: &String| read.view.claims.contains_key(id);
        let chosen: Vec<String> = match (end.claims.contains_key(&focus), read.view.actions.last())
        {
            (true, _) => vec![focus.clone()],
            (false, Some(action)) => match end.claims.contains_key(&action.claim) {
                true => vec![action.claim.clone()],
                false => Vec::new(),
            },
            (false, None) => Vec::new(),
        };
        let stated: Vec<String> = chosen
            .iter()
            .map(|claim| match end.claims.get(claim) {
                Some(entry) => match (&entry.conclusion, entry.premises.is_empty()) {
                    (Some(concluded), false) => concluded.clone(),
                    (Some(_), true) | (None, _) => claim.clone(),
                },
                None => claim.clone(),
            })
            .collect();
        let subjects: BTreeSet<&String> = stated.iter().collect();
        let focused: BTreeSet<&String> = BTreeSet::from([&focus]);
        let sound = read.upheld();
        let direct: Vec<String> = chosen
            .iter()
            .filter(|claim| {
                born(claim)
                    && match end.claims.get(*claim) {
                        Some(entry) => !entry.premises.is_empty(),
                        None => false,
                    }
            })
            .cloned()
            .collect();
        let step: Vec<String> = match direct.is_empty() {
            false => direct,
            true => end
                .conclusion
                .iter()
                .filter(|(step, concluded)| subjects.contains(concluded) && born(step))
                .map(|(step, _)| ((!sound.contains(step), rank(numbers, step)), step.clone()))
                .collect::<BTreeMap<(bool, usize), String>>()
                .into_values()
                .take(1)
                .collect(),
        };
        let premises: BTreeSet<String> = step
            .iter()
            .flat_map(|step| match end.claims.get(step) {
                Some(entry) => entry.premises.iter().cloned().collect::<Vec<String>>(),
                None => Vec::new(),
            })
            .collect();
        let classed = |kind: &str, id: &String| -> String {
            format!(
                "{kind}{}{}{}{}",
                read.states(id)
                    .iter()
                    .map(|state| format!(" {state}"))
                    .collect::<String>(),
                if premises.contains(id) { " premise" } else { "" },
                if focused.contains(id) { " focus" } else { "" },
                if subjects.contains(id) && !focused.contains(id) {
                    " subject"
                } else {
                    ""
                }
            )
        };
        let titled = |id: &String| -> String {
            format!(
                "{}{}{}",
                (score.reading)(id),
                read.states(id)
                    .iter()
                    .map(|state| match *state {
                        "unborn" => " Not in the log at this position.",
                        "contradiction" => " In a contradiction.",
                        "aside" => " Set aside.",
                        "contested" => " Contested.",
                        "derived" => " Derived from accepted statements.",
                        "accepted" => " Accepted.",
                        "open" => " Not yet accepted.",
                        _ => "",
                    })
                    .collect::<String>(),
                forks
                    .iter()
                    .flat_map(|(day, leaves)| match holding(id, day).as_slice() {
                        [only] => match leaves.get(*only) {
                            Some((key, _)) => vec![format!(
                                " Of the keys that fork day {day}, only {} proved it or a \
                                 statement that it rests on.",
                                (score.named)(key)
                            )],
                            None => Vec::new(),
                        },
                        _ => Vec::new(),
                    })
                    .collect::<String>()
            )
        };
        let focusing = |id: &String| (score.to)(&format!("focus {}", (score.label)(id)));
        let claimed = |kind: &str, id: &String, place: [f64; 4]| -> Item {
            item("button", &classed(kind, id))
                .key(id)
                .title(&titled(id))
                .to(&focusing(id))
                .place(place)
        };
        let headed: Vec<Item> = days
            .iter()
            .flat_map(|(claim, day)| match columns.get(day) {
                Some([x, wide]) => vec![
                    claimed("tok date", claim, [x + 1.0, 0.0, wide - 2.0, HEAD - 2.0]).text(
                        &match dates.get(claim) {
                            Some(date) => format!("{day} · {date}"),
                            None => day.clone(),
                        },
                    ),
                ],
                None => Vec::new(),
            })
            .collect();
        let leaved: Vec<Item> = forks
            .iter()
            .flat_map(|(day, leaves)| match columns.get(day) {
                Some([x, _]) => leaves
                    .iter()
                    .enumerate()
                    .map(|(at, (key, _))| {
                        let name = (score.named)(key);
                        let act = format!("trust {key}");
                        item("button", "leaf")
                            .key(&format!("leaf {day} {key}"))
                            .text(&name)
                            .title(&format!(
                                "The leaf of {name}: each statement of day {day} that, of the \
                                 keys that fork the day, only {name} proved, and each that rests \
                                 on one. Press to stop trusting {name}."
                            ))
                            .to(&(score.to)(&act))
                            .probe(&act)
                            .place([x + real(at) * COLUMN + 1.0, HEAD, COLUMN - 2.0, LEAF - 2.0])
                    })
                    .collect::<Vec<Item>>(),
                None => Vec::new(),
            })
            .collect();
        let labelled: Vec<Item> = labels
            .iter()
            .enumerate()
            .map(|(at, text)| (format!("label {at}"), text.clone(), strip + real(at) * CELL))
            .chain([("label calendar".to_owned(), "calendar".to_owned(), calendar)])
            .map(|(key, text, y)| {
                item("span", "label")
                    .key(&key)
                    .text(&text)
                    .place([GUTTER - 96.0, y, 90.0, CELL])
            })
            .collect();
        let cells: Vec<Item> = grouped(readings.iter().map(|(row, reading)| {
            (
                (
                    reading.day.clone(),
                    *row,
                    holding(&reading.claim, &reading.day),
                ),
                (*row, reading),
            )
        }))
        .into_values()
        .flat_map(|mates| {
            let count = real(mates.len());
            mates
                .into_iter()
                .enumerate()
                .flat_map(|(at, (row, reading))| {
                    span(&reading.claim, &reading.day)
                        .into_iter()
                        .map(|[x, wide]| {
                            claimed("tok reading", &reading.claim, [
                                x + real(at) * wide / count + 1.0,
                                strip + real(row) * CELL + 1.0,
                                wide / count - 2.0,
                                CELL - 2.0,
                            ])
                            .text(&reading.value)
                        })
                        .collect::<Vec<Item>>()
                })
                .collect::<Vec<Item>>()
        })
        .collect();
        let appointed: Vec<Item> = grouped(
            events
                .iter()
                .map(|(glyph, event)| (event.day.clone(), (*glyph, event))),
        )
        .into_iter()
        .flat_map(|(day, mates)| match columns.get(&day) {
            Some([x, wide]) => {
                let part = wide / real(mates.len());
                mates
                    .into_iter()
                    .enumerate()
                    .map(|(at, (glyph, event))| {
                        claimed("tok event", &event.claim, [
                            x + real(at) * part + 1.0,
                            calendar + 1.0,
                            part - 2.0,
                            CELL - 2.0,
                        ])
                        .text(&format!("{glyph} {}", event.value))
                    })
                    .collect::<Vec<Item>>()
            }
            None => Vec::new(),
        })
        .collect();
        let banded: Vec<Item> = shelves
            .iter()
            .map(|(band, y, _)| {
                item("span", "band")
                    .key(&format!("band {band}"))
                    .text(band)
                    .place([0.0, *y, right, BAND])
            })
            .chain(FACTS.iter().map(|(name, x, wide)| {
                item("span", "head")
                    .key(&format!("head {name}"))
                    .text(name)
                    .place([*x, first, *wide, BAND])
            }))
            .collect();
        let bars: Vec<Item> = columns
            .iter()
            .map(|(day, [x, _])| (format!("bar {day}"), *x, "bar"))
            .chain([("bar end".to_owned(), right, "bar")])
            .chain(forks.iter().flat_map(|(day, leaves)| match columns.get(day) {
                Some([x, _]) => (1..leaves.len())
                    .map(|at| (format!("bar {day} {at}"), x + real(at) * COLUMN, "bar inner"))
                    .collect::<Vec<(String, f64, &str)>>(),
                None => Vec::new(),
            }))
            .map(|(key, x, class)| {
                item("span", class)
                    .key(&key)
                    .place([x, HEAD, 0.0, bottom - HEAD - GAP])
            })
            .collect();
        let named: Vec<Item> = garments
            .iter()
            .flat_map(|garment| match rows.get(&garment.name) {
                Some(y) => vec![
                    claimed("tok name", &garment.claim, [0.0, y + 3.0, 100.0, ROW - 6.0])
                        .text(&garment.name),
                ],
                None => Vec::new(),
            })
            .collect();
        let facted: Vec<Item> = FACTS
            .iter()
            .flat_map(|(name, x, wide)| {
                let values = fact(name);
                garments
                    .iter()
                    .flat_map(
                        |garment| match (rows.get(&garment.name), values.get(&garment.name)) {
                            (Some(y), Some((claim, value))) => vec![
                                claimed("tok fact", claim, [*x, y + 3.0, wide - 2.0, ROW - 6.0])
                                    .text(value),
                            ],
                            (Some(_), None) | (None, _) => Vec::new(),
                        },
                    )
                    .collect::<Vec<Item>>()
            })
            .collect();
        let warmths = fact("warmth");
        let lines: Vec<Item> = garments
            .iter()
            .flat_map(|garment| match rows.get(&garment.name) {
                Some(y) => {
                    let place = [GUTTER, y + (ROW - LINE) / 2.0, right - GUTTER, LINE];
                    vec![match warmths.get(&garment.name) {
                        Some((claim, value)) => claimed(
                            match value.as_str() {
                                "1" => "line w1",
                                "2" => "line w2",
                                "3" => "line w3",
                                "4" => "line w4",
                                _ => "line w0",
                            },
                            claim,
                            place,
                        ),
                        None => item("span", "line bare")
                            .key(&format!("line {}", garment.name))
                            .place(place),
                    }]
                }
                None => Vec::new(),
            })
            .collect();
        let mark = |kind: &str, worn: &Dated, size: f64| -> Vec<Item> {
            match rows.get(&worn.value) {
                Some(y) => span(&worn.claim, &worn.day)
                    .into_iter()
                    .map(|[x, wide]| {
                        claimed(kind, &worn.claim, [
                            x + (COLUMN - size) / 2.0,
                            y + (ROW - size) / 2.0,
                            wide - (COLUMN - size),
                            size,
                        ])
                    })
                    .collect(),
                None => Vec::new(),
            }
        };
        let wished: Vec<Item> = wishes
            .iter()
            .flat_map(|wish| mark("wish", wish, 22.0))
            .collect();
        let worn: Vec<Item> = pieces
            .iter()
            .flat_map(|piece| mark("piece", piece, 14.0))
            .collect();
        let washed: Vec<&(String, f64, Vec<&Garment>)> = shelves
            .iter()
            .filter(|(band, ..)| match band.as_str() {
                "torso" | "legs" => true,
                _ => false,
            })
            .collect();
        let laundered: Vec<Item> = ordered(numbers, pairs(end, "laundry"))
            .iter()
            .flat_map(
                |(claim, day)| match (columns.get(day), washed.first(), washed.last()) {
                    (Some([x, wide]), Some((_, top, _)), Some((_, low, on))) => {
                        vec![claimed("laundry", claim, [
                            x + wide - 3.0,
                            top + BAND,
                            6.0,
                            low + real(on.len()) * ROW - top,
                        ])]
                    }
                    _ => Vec::new(),
                },
            )
            .collect();
        let anchor = |drawn: &Item, across: f64| -> Vec<(String, [f64; 2])> {
            match drawn.place {
                Some([x, y, w, h]) => vec![(drawn.key.clone(), [x + w * across, y + h / 2.0])],
                None => Vec::new(),
            }
        };
        let daily: BTreeSet<&String> = cells
            .iter()
            .chain(&appointed)
            .chain(&wished)
            .chain(&worn)
            .chain(&laundered)
            .map(|drawn| &drawn.key)
            .collect();
        let anchors: BTreeMap<String, [f64; 2]> = lines
            .iter()
            .flat_map(|drawn| anchor(drawn, 0.01))
            .chain(
                headed
                    .iter()
                    .chain(&named)
                    .chain(&facted)
                    .chain(&cells)
                    .chain(&appointed)
                    .chain(&wished)
                    .chain(&worn)
                    .chain(&laundered)
                    .flat_map(|drawn| anchor(drawn, 0.5)),
            )
            .collect();
        let (signs, joins): (Vec<Item>, Vec<Vec<Item>>) = end
            .claims
            .iter()
            .filter(|(_, entry)| {
                !entry.premises.is_empty()
                    && match entry.conclusion {
                        None => true,
                        Some(_) => false,
                    }
            })
            .map(|(id, entry)| ((rank(numbers, id), id), entry))
            .collect::<BTreeMap<(usize, &String), _>>()
            .into_iter()
            .enumerate()
            .map(|(at, ((_, id), entry))| {
                let ends: Vec<(&String, [f64; 2])> = entry
                    .premises
                    .iter()
                    .flat_map(|premise| match anchors.get(premise) {
                        Some(place) => vec![(premise, *place)],
                        None => Vec::new(),
                    })
                    .collect();
                let core: Vec<f64> = ends
                    .iter()
                    .filter(|(premise, _)| daily.contains(premise))
                    .map(|(_, [x, _])| *x)
                    .collect();
                let among: Vec<f64> = match core.is_empty() {
                    true => ends.iter().map(|(_, [x, _])| *x).collect(),
                    false => core,
                };
                let middle = match among.is_empty() {
                    true => GUTTER,
                    false => among.iter().sum::<f64>() / real(among.len()),
                };
                let [x, y] = [middle + real(at) * (SIGN + 2.0), lane + LANE / 2.0];
                let clash = sound.contains(id);
                (
                    item(
                        "button",
                        &format!(
                            "{}{}",
                            classed("not", id),
                            if clash { " clash" } else { "" }
                        ),
                    )
                    .key(id)
                    .text("⊥")
                    .title(&format!(
                        "{}{}",
                        titled(id),
                        if clash {
                            " A trusted key proved it and each of its statements is accepted \
                             here, so they are in a contradiction."
                        } else {
                            ""
                        }
                    ))
                    .to(&focusing(id))
                    .place([x - SIGN / 2.0, y - SIGN / 2.0, SIGN, SIGN]),
                    ends.iter()
                        .map(|(premise, [px, py])| {
                            item("line", if clash { "join live" } else { "join" })
                                .key(&format!("join {id} {premise}"))
                                .place([x, y, *px, *py])
                        })
                        .collect::<Vec<Item>>(),
                )
            })
            .unzip();
        let equated: BTreeSet<&String> = end
            .relations
            .iter()
            .flat_map(|(name, members)| match name.as_str() {
                "uses" | "declares" | "reading" => Vec::new(),
                _ => members
                    .iter()
                    .map(|(claim, _)| claim)
                    .collect::<Vec<&String>>(),
            })
            .collect();
        let rules: Vec<Item> = match end.relations.get("uses") {
            Some(members) => members
                .iter()
                .map(|(claim, _)| claim)
                .filter(|claim| !equated.contains(claim))
                .map(|claim| (rank(numbers, claim), claim))
                .collect::<BTreeSet<(usize, &String)>>()
                .into_iter()
                .map(|(_, id)| {
                    item("button", &classed("tok rule", id))
                        .key(id)
                        .text(&(score.reading)(id))
                        .title(&titled(id))
                        .to(&focusing(id))
                })
                .collect(),
            None => Vec::new(),
        };
        let caption: String = match (stated.first(), step.first()) {
            (None, _) => String::new(),
            (Some(said), None) => titled(said),
            (Some(said), Some(step)) => {
                let denies = match end.claims.get(step) {
                    Some(entry) => match entry.conclusion {
                        None => true,
                        Some(_) => false,
                    },
                    None => false,
                };
                format!(
                    "{} {}",
                    titled(if denies { step } else { said }),
                    match (denies, sound.contains(step), read.accepted.contains(step)) {
                        (true, true, _) => {
                            "A trusted key proved that these statements cannot all be true, and \
                             each of them is accepted here, so they are in a contradiction."
                        }
                        (true, false, true) => {
                            "A trusted key proved that these statements cannot all be true, and \
                             not all of them are accepted here."
                        }
                        (true, false, false) => {
                            "Not yet proved here: that these statements cannot all be true."
                        }
                        (false, true, _) => {
                            "A ring marks each statement that its step rests on, and each of \
                             them is accepted here."
                        }
                        (false, false, true) => {
                            "A ring marks each statement that its step rests on, and not all of \
                             them are accepted here."
                        }
                        (false, false, false) => {
                            "A ring marks each statement that its step rests on, and the step is \
                             not yet proved here."
                        }
                    }
                )
            }
        };
        staged(
            "score",
            item("div", "sheet")
                .key("sheet")
                .place([0.0, 0.0, right + 8.0, bottom])
                .with(
                    banded
                        .into_iter()
                        .chain(bars)
                        .chain(labelled)
                        .chain(lines)
                        .chain(headed)
                        .chain(leaved)
                        .chain(cells)
                        .chain(appointed)
                        .chain(named)
                        .chain(facted)
                        .chain(laundered)
                        .chain(wished)
                        .chain(worn)
                        .chain([item("svg", "joins")
                            .key("joins")
                            .place([0.0, 0.0, right + 8.0, bottom])
                            .with(joins.into_iter().flatten())])
                        .chain(signs),
                ),
            [
                item("p", "caption").key("caption").text(&caption),
                item("div", "rules").key("rules").with(rules),
                item("p", "legend").key("legend").text(
                    "Each garment is one line across the days of the week, in a band for each \
                     layer, with its name at its left and its other facts after the name. The \
                     line is the garment's warmth: the warmer, the heavier, in five steps. A \
                     mark on a line is a piece of that day's outfit: filled when a trusted key \
                     signed it, a ring with a dot when it is derived, a dashed ring when it is \
                     not accepted, a dotted ring with a bar when it is set aside, a dashed ring \
                     half filled when it is contested, and a square in a contradiction. A hollow \
                     ring with a flag is a wish. The double bar is the laundry, after its \
                     evening. Above each day stand its readings, a row for each hour of the \
                     temperature and a row each for the rain, the wind and the sun, and under \
                     them a glyph for each appointment with its hour: ▣ formal, △ sport, ∿ \
                     outdoors. Where two trusted keys each proved a reading of a day on which \
                     the other signed exit 1, the day forks into a leaf for each key: a \
                     statement that rests on what only one of them proved stands on that key's \
                     leaf, and every other statement crosses the leaves. The sign ⊥ is a claim \
                     that its statements cannot all be true, and lines join it to them where \
                     all of them are accepted. With a statement in focus, a ring marks each \
                     statement that its step rests on.",
                ),
            ],
        )
    }
}
