use praxis_log::{Action, View};
use praxis_scene::{Applies, Item, Mark, Relations, Surface, glyph, item, real, staged};
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::{FRAC_PI_2, TAU};

const SLOTS: [&str; 7] = [
    "frame",
    "motors",
    "propellers",
    "battery",
    "controller",
    "camera",
    "payload",
];

const CHIPS: [&str; 4] = ["frame", "camera", "controller", "payload"];

const KIT: [&str; 3] = ["declares", "uses", "reading"];

const UNITS: [(&str, &str); 15] = [
    ("mass", "g"),
    ("price", "dollars"),
    ("arms", "arms"),
    ("arm-length", "mm from the centre"),
    ("largest-propeller", "inches at most"),
    ("rated-voltage", "V at most"),
    ("diameter", "inches across"),
    ("thrust", "g of thrust"),
    ("current", "A at full throttle"),
    ("efficiency", "g for each watt"),
    ("voltage", "V when full"),
    ("max-current", "A at most"),
    ("energy", "Wh"),
    ("pack-length", "mm long"),
    ("pack-width", "mm wide"),
];

struct Gauge {
    name: &'static str,
    figure: &'static str,
    limit: &'static str,
    factor: &'static str,
    unit: &'static str,
}

const GAUGES: [Gauge; 4] = [
    Gauge {
        name: "lift",
        figure: "full-thrust",
        limit: "thrust-asked",
        factor: "lift-ratio",
        unit: "g",
    },
    Gauge {
        name: "current",
        figure: "peak-current",
        limit: "battery-max-current",
        factor: "",
        unit: "A",
    },
    Gauge {
        name: "voltage",
        figure: "battery-voltage",
        limit: "motors-rated-voltage",
        factor: "",
        unit: "V",
    },
    Gauge {
        name: "price",
        figure: "total-price",
        limit: "budget",
        factor: "",
        unit: "$",
    },
];

const TIME: [&str; 3] = ["flight-time", "minutes-wanted", "hover-power"];

const FIT: f64 = 1.9;

const WIDE: f64 = 700.0;

const HIGH: f64 = 420.0;

const CENTRE: [f64; 2] = [172.0, 208.0];

const REACH: f64 = 112.0;

const BEZEL: f64 = 136.0;

const RING: f64 = 12.0;

const LAP: f64 = 60.0;

const SEGMENTS: usize = 120;

const MM: f64 = 25.4;

const MOTOR: f64 = 12.0;

const PUSH: f64 = 6.0;

const CHIP: [f64; 2] = [70.0, 16.0];

const LEAST: f64 = 10.0;

const INSET: f64 = 4.0;

const LEFT: f64 = 464.0;

const COLUMN: f64 = 44.0;

const PITCH: f64 = 68.0;

const TOP: f64 = 40.0;

const FLOOR: f64 = 322.0;

const BARS: f64 = 36.0;

const TALL: f64 = 16.0;

const NOTE: f64 = 86.0;

const SPAN: f64 = 64.0;

const LINE: f64 = 18.0;

const WORD: [f64; 2] = [58.0, 16.0];

const ROW: usize = 4;

const BAY: f64 = 140.0;

const BAYS: [usize; 2] = [3, 4];

const SAID: [&str; 5] = [
    "written by",
    "proved by",
    "not proved by",
    "signed by",
    "refused by",
];

const LEGEND: [[&str; 3]; 12] = [
    ["part accepted", "", "proved by a trusted key"],
    ["part accepted derived", "", "follows by a step"],
    ["part open", "", "not accepted"],
    ["part accepted contested", "", "proved and not proved"],
    ["part accepted contradiction", "", "in a contradiction"],
    ["part open aside", "", "set aside"],
    ["part accepted now", "", "this step"],
    ["part accepted premise", "", "a premise"],
    ["part accepted concluded", "", "the conclusion"],
    ["part accepted rule", "§", "a rule of the handbook"],
    ["part accepted tray", "", "drawn for this step only"],
    ["stroke fault", "", "cannot all be true"],
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    Statement,
    Step,
    Not,
}

#[derive(Clone)]
struct Fact {
    id: String,
    value: f64,
    text: String,
}

struct Part {
    choice: String,
    name: String,
}

struct Mount {
    choice: String,
    arms: usize,
    length: f64,
    reach: Option<Fact>,
}

struct Rotor {
    choice: String,
    diameter: f64,
}

struct Pack {
    choice: String,
    length: f64,
    width: f64,
    charge: Option<Fact>,
}

struct Drone {
    slots: Vec<(&'static str, Vec<Part>)>,
    parts: BTreeSet<String>,
    mounts: Vec<Mount>,
    rotors: Vec<Rotor>,
    pushes: Vec<String>,
    packs: Vec<Pack>,
    scale: f64,
}

fn rank(whole: &View, id: &str) -> usize {
    whole.numbers.get(id).copied().unwrap_or(usize::MAX)
}

fn sorted(whole: &View, ids: impl IntoIterator<Item = String>) -> Vec<String> {
    ids.into_iter()
        .map(|id| (rank(whole, &id), id))
        .collect::<BTreeSet<(usize, String)>>()
        .into_iter()
        .map(|(_, id)| id)
        .collect()
}

fn valued(relations: &Relations, name: &str, id: &str) -> Option<String> {
    relations
        .get(name)
        .into_iter()
        .flatten()
        .find(|(of, _)| of.as_str() == id)
        .map(|(_, member)| member.clone())
}

fn stating(relations: &Relations, whole: &View, name: &str) -> Vec<String> {
    sorted(
        whole,
        relations
            .get(name)
            .into_iter()
            .flatten()
            .map(|(id, _)| id.clone()),
    )
}

fn fact(relations: &Relations, name: &str, id: &str) -> Option<Fact> {
    valued(relations, name, id).and_then(|text| {
        text.parse::<f64>().ok().map(|value| Fact {
            id: id.to_owned(),
            value,
            text,
        })
    })
}

fn facts(relations: &Relations, whole: &View, name: &str) -> Vec<Fact> {
    stating(relations, whole, name)
        .iter()
        .filter_map(|id| fact(relations, name, id))
        .collect()
}

fn about(relations: &Relations, whole: &View, name: &str, part: &str) -> Option<Fact> {
    let argument = format!("{name}-1");
    facts(relations, whole, name).into_iter().find(|held| {
        valued(relations, &argument, &held.id).is_some_and(|of| of == part)
    })
}

fn owned(relations: &Relations, whole: &View, name: &str, parts: &BTreeSet<String>) -> Vec<Fact> {
    let argument = format!("{name}-1");
    let parted = relations.contains_key(&argument);
    facts(relations, whole, name)
        .into_iter()
        .filter(|held| match parted {
            true => valued(relations, &argument, &held.id).is_some_and(|of| parts.contains(&of)),
            false => true,
        })
        .collect()
}

fn entry(id: &str, name: &str, value: &str) -> (String, String, String) {
    (name.to_owned(), id.to_owned(), value.to_owned())
}

fn count(value: f64) -> usize {
    (0..=24)
        .find(|whole| (real(*whole) - value).abs() < 1e-9)
        .unwrap_or(0)
}

fn slot<'a>(slots: &'a [(&'static str, Vec<Part>)], name: &str) -> &'a [Part] {
    slots
        .iter()
        .find(|(held, _)| *held == name)
        .map_or(&[][..], |(_, parts)| parts.as_slice())
}

fn drone(relations: &Relations, whole: &View) -> Drone {
    let slots: Vec<(&'static str, Vec<Part>)> = SLOTS
        .iter()
        .map(|name| {
            (
                *name,
                stating(relations, whole, name)
                    .into_iter()
                    .flat_map(|choice| match valued(relations, name, &choice) {
                        Some(part) => vec![Part { choice, name: part }],
                        None => Vec::new(),
                    })
                    .collect(),
            )
        })
        .collect();
    let fitted = |name: &str| -> BTreeSet<String> {
        slot(&slots, name)
            .iter()
            .map(|part| part.name.clone())
            .collect()
    };
    let (motors, propellers) = (fitted("motors"), fitted("propellers"));
    let given = |name: &str, part: &Part| -> Vec<Fact> {
        match about(relations, whole, name, &part.name) {
            Some(held) => vec![held],
            None => Vec::new(),
        }
    };
    let rotors: Vec<Rotor> = slot(&slots, "propellers")
        .iter()
        .map(|part| Rotor {
            choice: part.choice.clone(),
            diameter: given("diameter", part)
                .iter()
                .map(|held| held.value)
                .fold(0.0, f64::max),
        })
        .collect();
    let widest = rotors
        .iter()
        .map(|rotor| rotor.diameter)
        .chain(
            slot(&slots, "frame")
                .iter()
                .flat_map(|part| given("largest-propeller", part))
                .map(|held| held.value),
        )
        .fold(0.0, f64::max);
    let scale = if widest > 0.0 { 82.0 / (widest * MM) } else { 1.0 };
    Drone {
        scale,
        parts: slots
            .iter()
            .flat_map(|(_, held)| held.iter().map(|part| part.name.clone()))
            .collect(),
        mounts: slot(&slots, "frame")
            .iter()
            .map(|part| Mount {
                choice: part.choice.clone(),
                arms: given("arms", part)
                    .iter()
                    .map(|held| count(held.value))
                    .fold(0, usize::max),
                length: (REACH - 41.0) / scale,
                reach: about(relations, whole, "largest-propeller", &part.name),
            })
            .collect(),
        pushes: stating(relations, whole, "thrust")
            .into_iter()
            .filter(|id| {
                match (
                    valued(relations, "thrust-1", id),
                    valued(relations, "thrust-2", id),
                ) {
                    (Some(motor), Some(propeller)) => {
                        motors.contains(&motor) && propellers.contains(&propeller)
                    }
                    _ => false,
                }
            })
            .collect(),
        packs: slot(&slots, "battery")
            .iter()
            .map(|part| Pack {
                choice: part.choice.clone(),
                length: 46.0 / scale,
                width: 24.0 / scale,
                charge: about(relations, whole, "energy", &part.name),
            })
            .collect(),
        rotors,
        slots,
    }
}

fn station(mount: &Mount, index: usize, scale: f64) -> [f64; 2] {
    let angle = (real(index) + 0.5) * TAU / real(mount.arms.max(1)) - FRAC_PI_2;
    [
        CENTRE[0] + mount.length * scale * angle.cos(),
        CENTRE[1] + mount.length * scale * angle.sin(),
    ]
}

fn bearing(minutes: f64) -> [f64; 2] {
    let angle = (minutes / LAP).clamp(0.0, 1.0) * TAU - FRAC_PI_2;
    [angle.cos(), angle.sin()]
}

fn polar(radius: f64, minutes: f64) -> [f64; 2] {
    let [across, down] = bearing(minutes);
    [CENTRE[0] + radius * across, CENTRE[1] + radius * down]
}

fn sized([x, y, wide, high]: [f64; 4]) -> [f64; 4] {
    [x / FIT, y / FIT, wide / FIT, high / FIT]
}

fn hold(id: &str, place: [f64; 4], inner: Item) -> Item {
    item("div", "hold")
        .key(&format!("hold {id}"))
        .place(sized(place))
        .with([inner])
}

fn pin(key: &str, [x, y]: [f64; 2], inner: impl IntoIterator<Item = Item>) -> Item {
    item("div", "pin")
        .key(key)
        .place(sized([x, y, 0.0, 0.0]))
        .with(inner)
}

fn rim(centre: [f64; 2], radius: f64, turn: f64) -> [f64; 2] {
    let angle = (centre[1] - CENTRE[1]).atan2(centre[0] - CENTRE[0]) + turn;
    [
        centre[0] + radius * angle.cos(),
        centre[1] + radius * angle.sin(),
    ]
}

fn arc(radius: f64, minutes: f64) -> Vec<[f64; 4]> {
    let end = minutes.clamp(0.0, LAP);
    let step = LAP / real(SEGMENTS);
    (0..SEGMENTS)
        .map(|index| real(index) * step)
        .take_while(|start| *start < end)
        .map(|start| {
            let ([x1, y1], [x2, y2]) = (polar(radius, start), polar(radius, (start + step).min(end)));
            [x1, y1, x2, y2]
        })
        .collect()
}

fn disc([x, y]: [f64; 2], across: f64) -> [f64; 4] {
    [x - across / 2.0, y - across / 2.0, across, across]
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

fn unit(name: &str) -> String {
    UNITS
        .iter()
        .find(|(symbol, _)| *symbol == name)
        .map_or_else(|| name.replace('-', " "), |(_, said)| (*said).to_owned())
}

fn shape(view: &View, id: &str) -> Option<Shape> {
    view.claims.get(id).map(|entry| {
        match (entry.premises.is_empty(), entry.conclusion.is_some()) {
            (true, _) => Shape::Statement,
            (false, true) => Shape::Step,
            (false, false) => Shape::Not,
        }
    })
}

fn premises(whole: &View, id: &str) -> Vec<String> {
    sorted(
        whole,
        whole
            .claims
            .get(id)
            .into_iter()
            .flat_map(|entry| entry.premises.iter().cloned()),
    )
}

fn conclusion(whole: &View, id: &str) -> Option<String> {
    whole
        .claims
        .get(id)
        .and_then(|entry| entry.conclusion.clone())
}

fn concluding(whole: &View, id: &str) -> Vec<String> {
    sorted(
        whole,
        whole
            .conclusion
            .iter()
            .filter(|(_, to)| to.as_str() == id)
            .map(|(step, _)| step.clone()),
    )
}

fn nots(whole: &View) -> Vec<String> {
    whole
        .order
        .iter()
        .filter(|id| shape(whole, id) == Some(Shape::Not))
        .cloned()
        .collect()
}

fn bound(relations: &Relations, whole: &View, one: &str, other: &str) -> Vec<String> {
    let using = |symbol: &str| -> BTreeSet<String> {
        relations
            .get("uses")
            .into_iter()
            .flatten()
            .filter(|(_, used)| used.as_str() == symbol)
            .map(|(id, _)| id.clone())
            .collect()
    };
    let equated: BTreeSet<String> = [one, other]
        .iter()
        .flat_map(|symbol| {
            relations
                .get(*symbol)
                .into_iter()
                .flatten()
                .map(|(id, _)| id.clone())
        })
        .collect();
    let both: Vec<String> = using(one)
        .intersection(&using(other))
        .filter(|id| !equated.contains(*id))
        .cloned()
        .collect();
    sorted(whole, both)
}

fn spots(
    items: &[Item],
    whole: &View,
    origin: [f64; 2],
    room: [f64; 2],
) -> Vec<(String, [f64; 2])> {
    items
        .iter()
        .flat_map(|held| {
            let (at, [wide, high]) = match held.place {
                Some([x, y, wide, high]) => ([origin[0] + x, origin[1] + y], [wide, high]),
                None => (origin, room),
            };
            let own = match (whole.claims.contains_key(&held.key), held.tag) {
                (false, _) => None,
                (true, "svg") => held
                    .children
                    .last()
                    .and_then(|line| line.place)
                    .map(|[_, _, x2, y2]| (held.key.clone(), [at[0] + x2, at[1] + y2])),
                (true, _) => Some((held.key.clone(), [at[0] + wide / 2.0, at[1] + high / 2.0])),
            };
            let inner = match wide > 0.0 || high > 0.0 {
                true => spots(&held.children, whole, at, [wide, high]),
                false => held
                    .children
                    .iter()
                    .filter(|child| whole.claims.contains_key(&child.key))
                    .map(|child| (child.key.clone(), at))
                    .collect(),
            };
            own.into_iter().chain(inner).collect::<Vec<(String, [f64; 2])>>()
        })
        .collect()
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

fn firsts<'a>(keys: impl Iterator<Item = &'a String>) -> Vec<&'a String> {
    keys.fold(Vec::new(), |found: Vec<&String>, key| {
        match found.contains(&key) {
            true => found,
            false => found.into_iter().chain([key]).collect(),
        }
    })
}

pub const VIEW: Surface = Surface {
    name: "airframe",
    sheet: include_str!("airframe.css"),
    applies: |relations| match relations.get("statement") {
        Some(pairs) => match pairs
            .iter()
            .map(|(id, text)| (text.clone(), id))
            .collect::<BTreeMap<String, &String>>()
            .get("The drone flies for at least the minutes that the client asks for.")
        {
            Some(_) => Applies::Yes,
            None => Applies::No,
        },
        None => Applies::No,
    },
    draw: |context| {
    let (whole, read) = (context.whole, context.read);
    let texts: BTreeMap<String, &String> = context
        .end
        .view
        .claims
        .iter()
        .filter(|(_, held)| held.premises.is_empty())
        .map(|(id, held)| (String::from_utf8_lossy(&held.statement).into_owned(), id))
        .collect();
    let found = |sentence: String| match texts.get(&sentence) {
        Some(id) => vec![*id],
        None => Vec::new(),
    };
    let tried = |word: &str| {
        (1..=48)
            .flat_map(|index| match context.parts.get(&format!("{word}-{index}")) {
                Some(value) => vec![value],
                None => Vec::new(),
            })
            .collect::<Vec<&String>>()
    };
    let names = tried("part");
    let [grams, dollars, counts, inches, volts, amperes, hours, watts, works, spans] = [
        "gram",
        "dollar",
        "count",
        "inch",
        "volt",
        "ampere",
        "watt-hour",
        "watt",
        "watt-minute",
        "minute",
    ]
    .map(|word| tried(word));
    let fitted = |head: &str| {
        names
            .iter()
            .copied()
            .filter(|name| match texts.get(&format!("{head}the {name}.")) {
                Some(_) => true,
                None => false,
            })
            .collect::<Vec<&String>>()
    };
    let figures = |before: &str,
                   after: &str,
                   values: &[&String],
                   relation: &str,
                   extra: &[(String, String)]|
     -> Vec<(String, String, String)> {
        values
            .iter()
            .flat_map(|value| {
                found(format!("{before}{value}{after}"))
                    .into_iter()
                    .flat_map(|id| {
                        std::iter::once(entry(id, relation, value))
                            .chain(extra.iter().map(|(name, member)| entry(id, name, member)))
                            .collect::<Vec<(String, String, String)>>()
                    })
                    .collect::<Vec<(String, String, String)>>()
            })
            .collect()
    };
    let used = |sentence: String, symbols: &[&str]| -> Vec<(String, String, String)> {
        found(sentence)
            .into_iter()
            .flat_map(|id| symbols.iter().map(move |symbol| entry(id, "uses", symbol)))
            .collect()
    };
    let said = [
        ("mass", " weighs ", " g.", &grams),
        ("price", " costs ", " dollars.", &dollars),
        ("arms", " has ", " arms.", &counts),
        (
            "largest-propeller",
            " takes propellers of at most ",
            " inches.",
            &inches,
        ),
        ("rated-voltage", " is rated for at most ", " V.", &volts),
        ("diameter", " is ", " inches across.", &inches),
        ("voltage", " gives ", " V when full.", &volts),
        (
            "max-current",
            " gives at most ",
            " A without a pause.",
            &amperes,
        ),
        ("energy", " holds ", " Wh.", &hours),
        (
            "thrust",
            " gives ",
            " g of thrust at full throttle.",
            &grams,
        ),
        ("current", " draws ", " A at full throttle.", &amperes),
        (
            "efficiency",
            " lifts ",
            " g for each watt in a hover.",
            &grams,
        ),
    ];
    let (motors, propellers) = (
        fitted("The drone's motors are "),
        fitted("The drone's propellers are "),
    );
    let told: BTreeSet<(String, String, String)> = [
        ("frame", "The drone's frame is ", "The drone's frame"),
        (
            "motors",
            "The drone's motors are ",
            "Each of the drone's motors",
        ),
        (
            "propellers",
            "The drone's propellers are ",
            "Each of the drone's propellers",
        ),
        ("battery", "The drone's battery is ", "The drone's battery"),
        (
            "controller",
            "The drone's flight controller is ",
            "The drone's flight controller",
        ),
        ("camera", "The drone's camera is ", "The drone's camera"),
        ("payload", "The drone's payload is ", "The drone's payload"),
    ]
    .iter()
    .flat_map(|(slot, head, holder)| {
        names
            .iter()
            .flat_map(|name| {
                found(format!("{head}the {name}."))
                    .into_iter()
                    .map(|id| entry(id, slot, &format!("the {name}")))
                    .collect::<Vec<(String, String, String)>>()
            })
            .chain(said.iter().flat_map(|(relation, lead, tail, values)| {
                figures(
                    &format!("{holder}{lead}"),
                    tail,
                    values,
                    &format!("{slot}-{relation}"),
                    &[],
                )
            }))
            .collect::<Vec<(String, String, String)>>()
    })
    .chain(said.iter().flat_map(|(relation, lead, tail, values)| {
        names
            .iter()
            .flat_map(|name| {
                figures(&format!("The {name}{lead}"), tail, values, relation, &[(
                    format!("{relation}-1"),
                    format!("the {name}"),
                )])
            })
            .chain(motors.iter().flat_map(|motor| {
                propellers
                    .iter()
                    .flat_map(|propeller| {
                        figures(
                            &format!("The {motor} with the {propeller}{lead}"),
                            tail,
                            values,
                            relation,
                            &[
                                (format!("{relation}-1"), format!("the {motor}")),
                                (format!("{relation}-2"), format!("the {propeller}")),
                            ],
                        )
                    })
                    .collect::<Vec<(String, String, String)>>()
            }))
            .chain(figures(
                &format!("Each of the drone's motors with its propeller{lead}"),
                tail,
                values,
                &format!("each-{relation}"),
                &[],
            ))
            .collect::<Vec<(String, String, String)>>()
    }))
    .chain(
        [
            ("full-thrust", "The drone's full thrust is ", " g.", &grams),
            ("peak-current", "The drone's peak current is ", " A.", &amperes),
            ("all-up-mass", "The drone's all-up mass is ", " g.", &grams),
            ("total-price", "The drone's parts cost ", " dollars.", &dollars),
            ("hover-power", "The drone hovers on ", " W.", &watts),
            ("flight-time", "The drone flies for ", " minutes.", &spans),
            ("usable-energy", "The drone flies on ", " Wh.", &hours),
            ("watt-minutes", "The drone flies on ", " watt-minutes.", &works),
            (
                "all-mass",
                "The drone's motors and propellers weigh ",
                " g.",
                &grams,
            ),
            (
                "all-price",
                "The drone's motors and propellers cost ",
                " dollars.",
                &dollars,
            ),
            (
                "lift-ratio",
                "The client asks for a full thrust of at least ",
                " times the drone's all-up mass.",
                &counts,
            ),
            (
                "thrust-asked",
                "The client asks for a full thrust of at least ",
                " g.",
                &grams,
            ),
            (
                "minutes-wanted",
                "The client asks for at least ",
                " minutes of flight.",
                &spans,
            ),
            (
                "budget",
                "The client's budget for the parts is ",
                " dollars.",
                &dollars,
            ),
            (
                "mass-so-far",
                "The mass budget comes to ",
                " g after the motors and propellers.",
                &grams,
            ),
            (
                "mass-so-far",
                "The mass budget comes to ",
                " g after the flight controller.",
                &grams,
            ),
            (
                "mass-so-far",
                "The mass budget comes to ",
                " g after the camera.",
                &grams,
            ),
            (
                "mass-so-far",
                "The mass budget comes to ",
                " g after the payload.",
                &grams,
            ),
            (
                "price-so-far",
                "The price list comes to ",
                " dollars after the motors and propellers.",
                &dollars,
            ),
            (
                "price-so-far",
                "The price list comes to ",
                " dollars after the flight controller.",
                &dollars,
            ),
            (
                "price-so-far",
                "The price list comes to ",
                " dollars after the camera.",
                &dollars,
            ),
            (
                "price-so-far",
                "The price list comes to ",
                " dollars after the payload.",
                &dollars,
            ),
        ]
        .iter()
        .flat_map(|(relation, head, tail, values)| figures(head, tail, values, relation, &[])),
    )
    .chain(
        [
            (
                "The drone's full thrust is the thrust of one motor with its propeller times \
                 the frame's arms.",
                "full-thrust",
            ),
            (
                "The drone's peak current is the current of one motor with its propeller times \
                 the frame's arms.",
                "peak-current",
            ),
            (
                "One motor with its propeller weighs the mass of the motor plus the mass of \
                 the propeller.",
                "all-up-mass",
            ),
            (
                "The drone's motors and propellers weigh the mass of one motor with its \
                 propeller times the frame's arms.",
                "all-up-mass",
            ),
            (
                "The drone's all-up mass is the sum of its mass budget: the mass of its frame, \
                 then of its motors and propellers, of its flight controller, of its camera, \
                 of its payload, and of its battery, each added in that order to the sum \
                 before it.",
                "all-up-mass",
            ),
            (
                "One motor with its propeller costs the price of the motor plus the price of \
                 the propeller.",
                "total-price",
            ),
            (
                "The drone's motors and propellers cost the price of one motor with its \
                 propeller times the frame's arms.",
                "total-price",
            ),
            (
                "The drone's parts cost the sum of its price list: the price of its frame, \
                 then of its motors and propellers, of its flight controller, of its camera, \
                 of its payload, and of its battery, each added in that order to the sum \
                 before it.",
                "total-price",
            ),
            (
                "The drone's power in a hover is its all-up mass divided by the grams that one \
                 motor with its propeller lifts for each watt.",
                "hover-power",
            ),
            (
                "The drone's flight time in minutes is the watt-minutes that it flies on \
                 divided by the watts that it hovers on.",
                "flight-time",
            ),
        ]
        .into_iter()
        .flat_map(|(text, symbol)| used(text.to_owned(), &[symbol])),
    )
    .chain(counts.iter().flat_map(|value| {
        used(
            format!("The drone flies on {value} percent of the energy that its battery holds."),
            &["flight-time"],
        )
        .into_iter()
        .chain(used(
            format!("A watt-hour is {value} watt-minutes."),
            &["flight-time"],
        ))
        .collect::<Vec<(String, String, String)>>()
    }))
    .chain(
        [
            (
                "The drone's full thrust is at least the client's multiple of its all-up mass.",
                ["full-thrust", "thrust-asked"],
            ),
            (
                "The drone flies for at least the minutes that the client asks for.",
                ["flight-time", "minutes-wanted"],
            ),
            (
                "The drone's parts cost at most the client's budget.",
                ["total-price", "budget"],
            ),
            (
                "The battery's full voltage is at most the voltage for which the motors are \
                 rated.",
                ["battery-voltage", "motors-rated-voltage"],
            ),
            (
                "The drone's peak current is at most the current that its battery gives \
                 without a pause.",
                ["peak-current", "battery-max-current"],
            ),
            (
                "The propellers are at most as wide as the largest propeller that the frame \
                 takes.",
                ["largest-propeller", "diameter"],
            ),
        ]
        .into_iter()
        .flat_map(|(text, symbols)| used(text.to_owned(), &symbols)),
    )
    .chain(
        [
            (
                "The drone's full thrust is less than the client's multiple of its all-up \
                 mass.",
                "lift goal",
            ),
            (
                "The drone flies for less than the minutes that the client asks for.",
                "time goal",
            ),
            (
                "The drone's parts cost more than the client's budget.",
                "price goal",
            ),
            (
                "The battery's full voltage is more than the voltage for which the motors are \
                 rated.",
                "voltage goal",
            ),
            (
                "The drone's peak current is more than the current that its battery gives \
                 without a pause.",
                "current goal",
            ),
            (
                "The propellers are wider than the largest propeller that the frame takes.",
                "propeller goal",
            ),
        ]
        .into_iter()
        .flat_map(|(text, word)| {
            found(text.to_owned())
                .into_iter()
                .map(move |id| entry(id, "fails", word))
        }),
    )
    .collect();
    let stated: Relations = told
        .iter()
        .map(|(name, ..)| name.clone())
        .collect::<BTreeSet<String>>()
        .into_iter()
        .map(|name| {
            let members = told
                .range(
                    (name.clone(), String::new(), String::new())
                        ..(format!("{name}\u{0}"), String::new(), String::new()),
                )
                .map(|(_, id, value)| (id.clone(), value.clone()))
                .collect();
            (name, members)
        })
        .collect();
    let relations = &stated;
    let plane = drone(relations, whole);
    let scale = plane.scale;
    let whole_box = sized([0.0, 0.0, WIDE, HIGH]);
    let focus = (context.id)(&context.state.focus);
    let current: Option<String> = read.view.actions.last().map(|action| action.claim.clone());
    let subject: Option<String> = match whole.claims.contains_key(&focus) {
        true => Some(focus.clone()),
        false => current.clone(),
    };
    let held = |id: &str| read.accepted.contains(id);
    let born = |id: &str| read.view.claims.contains_key(id);
    let aside = |id: &str| read.view.aside.contains(id);
    let quoted = |id: &str| format!("“{}”", (context.reading)(id));
    let said = |id: &str| -> String {
        match shape(whole, id) {
            Some(Shape::Statement) => (context.reading)(id),
            Some(Shape::Step) => format!(
                "The step from {} to {}",
                many(premises(whole, id).len(), "claim"),
                conclusion(whole, id).map_or_else(String::new, |to| quoted(&to))
            ),
            Some(Shape::Not) => format!(
                "These cannot all be true: {}",
                premises(whole, id)
                    .iter()
                    .map(|premise| quoted(premise))
                    .collect::<Vec<String>>()
                    .join("; ")
            ),
            None => String::new(),
        }
    };
    let titled = |id: &str| {
        let states = read.states(id);
        format!(
            "{} Here it is {}.",
            said(id),
            [
                ("unborn", "outside the log at this position"),
                ("contradiction", "in a contradiction"),
                ("aside", "set aside"),
                ("contested", "contested"),
                ("accepted", "accepted"),
                ("derived", "derived from accepted claims"),
                ("open", "not accepted"),
            ]
            .iter()
            .filter(|(state, _)| states.contains(state))
            .map(|(_, words)| *words)
            .collect::<Vec<&str>>()
            .join(", ")
        )
    };
    let supporting = |id: &str| -> Option<String> {
        concluding(whole, id).into_iter().find(|step| {
            held(step)
                && premises(whole, step)
                    .iter()
                    .all(|premise| held(premise))
        })
    };
    let span: Option<String> = subject.as_ref().and_then(|id| match shape(whole, id) {
        Some(Shape::Statement) => supporting(id).or_else(|| {
            concluding(whole, id)
                .into_iter()
                .find(|step| born(step))
        }),
        Some(Shape::Step | Shape::Not) => Some(id.clone()),
        None => None,
    });
    let premised: BTreeSet<String> = span
        .as_ref()
        .map(|step| premises(whole, step))
        .unwrap_or_default()
        .into_iter()
        .collect();
    let fall: BTreeSet<String> = match held(&focus) {
        true => (context.probe)(&format!("aside {}", (context.label)(&focus)))?
            .iter()
            .filter(|(id, mark)| **mark == Mark::Unaccepted && id.as_str() != focus)
            .map(|(id, _)| id.clone())
            .collect(),
        false => BTreeSet::new(),
    };
    let chosen: Vec<&String> = Vec::new().into_iter().chain(&subject).collect();
    let spans: Vec<&String> = Vec::new().into_iter().chain(&span).collect();
    let concluded: BTreeSet<String> = spans
        .iter()
        .flat_map(|step| conclusion(whole, step))
        .collect();
    let classed = |id: &str, kind: &'static str| -> String {
        let flags = [
            (premised.contains(id), "premise"),
            (concluded.contains(id), "concluded"),
            (current.as_deref() == Some(id), "now"),
            (fall.contains(id), "falls"),
            (focus == id, "focus"),
        ];
        joined(
            [kind, "part"]
                .into_iter()
                .chain(read.states(id))
                .chain(flags.into_iter().filter_map(|(on, word)| on.then_some(word))),
        )
    };
    let shown = |tag: &'static str, id: &str, kind: &'static str| -> Item {
        item(tag, &classed(id, kind))
            .key(id)
            .title(&titled(id))
            .to(&(context.to)(&format!("focus {}", (context.label)(id))))
    };
    let goals = bound(relations, whole, TIME[0], TIME[1]);
    let bezels: Vec<Item> = goals
        .iter()
        .enumerate()
        .map(|(index, id)| {
            hold(
                id,
                disc(CENTRE, 2.0 * (BEZEL - real(index) * INSET)),
                shown("button", id, "bezel"),
            )
        })
        .collect();
    let minutes = item("svg", "minutes")
        .key("minutes")
        .place(whole_box)
        .with((0..12).map(|index| {
            let at = real(index) * LAP / 12.0;
            let ([x1, y1], [x2, y2]) = (polar(BEZEL - 8.0, at), polar(BEZEL, at));
            item("line", "minute")
                .key(&format!("minute {index}"))
                .place(sized([x1, y1, x2, y2]))
        }));
    let times = facts(relations, whole, TIME[0]);
    let wanted = facts(relations, whole, TIME[1]);
    let hovers = facts(relations, whole, TIME[2]);
    let frames: Vec<Item> = plane
        .mounts
        .iter()
        .map(|mount| {
            shown("svg", &mount.choice, "frame")
                .place(whole_box)
                .with((0..mount.arms).map(|index| {
                    let [x, y] = station(mount, index, scale);
                    item("line", "arm")
                        .key(&format!("arm {index}"))
                        .place(sized([CENTRE[0], CENTRE[1], x, y]))
                }))
        })
        .collect();
    let stations: Vec<Item> = plane
        .mounts
        .iter()
        .enumerate()
        .flat_map(|(at, mount)| (0..mount.arms).map(move |index| (at, mount, index)))
        .map(|(at, mount, index)| {
            let centre = station(mount, index, scale);
            let reach = match &mount.reach {
                Some(held) => vec![hold(
                    &held.id,
                    disc(centre, held.value * MM * scale),
                    shown("button", &held.id, "reach"),
                )],
                None => Vec::new(),
            };
            let rotors = plane.rotors.iter().map(|rotor| {
                hold(
                    &rotor.choice,
                    disc(centre, rotor.diameter * MM * scale),
                    shown("button", &rotor.choice, "rotor"),
                )
            });
            let pushes = plane.pushes.iter().enumerate().map(|(ring, id)| {
                shown("button", id, "push")
                    .place(disc([0.0, 0.0], MOTOR + 2.0 * PUSH * (real(ring) + 1.0)))
            });
            let motors = slot(&plane.slots, "motors");
            let dots = motors.iter().enumerate().map(|(offset, part)| {
                shown("button", &part.choice, "motor").place(disc(
                    [
                        (real(offset) - real(motors.len().saturating_sub(1)) / 2.0)
                            * (MOTOR + 2.0),
                        0.0,
                    ],
                    MOTOR,
                ))
            });
            item("div", "station")
                .key(&format!("station {at} {index}"))
                .place(whole_box)
                .with(
                    reach
                        .into_iter()
                        .chain(rotors)
                        .chain([pin("motors", centre, pushes.chain(dots))]),
                )
        })
        .collect();
    let broad = plane
        .packs
        .iter()
        .map(|pack| pack.width * scale)
        .fold(LEAST, f64::max);
    let packs: Vec<Item> = plane
        .packs
        .iter()
        .enumerate()
        .flat_map(|(index, pack)| {
            let [wide, high] = [
                (pack.width * scale).max(LEAST),
                (pack.length * scale).max(LEAST),
            ];
            let place = [
                CENTRE[0]
                    + (real(index) - real(plane.packs.len().saturating_sub(1)) / 2.0)
                        * (broad + 6.0)
                    - wide / 2.0,
                CENTRE[1] - high / 2.0,
                wide,
                high,
            ];
            std::iter::once(hold(
                &pack.choice,
                place,
                shown("button", &pack.choice, "pack"),
            ))
            .chain(match &pack.charge {
                Some(held) => vec![hold(&held.id, place, shown("button", &held.id, "charge"))],
                None => Vec::new(),
            })
            .collect::<Vec<Item>>()
        })
        .collect();
    let chips: Vec<(Item, [f64; 4])> = CHIPS
        .iter()
        .enumerate()
        .flat_map(|(row, name)| {
            slot(&plane.slots, name)
                .iter()
                .enumerate()
                .map(|(index, part)| {
                    let [x, y] = [
                        416.0 - CHIP[0] / 2.0 - real(index) * (CHIP[0] + INSET),
                        CHIP[1] / 2.0 + real(row) * (CHIP[1] + INSET - 1.0),
                    ];
                    (
                        pin(&format!("pin {}", part.choice), [x, y], [shown(
                            "button",
                            &part.choice,
                            "chip",
                        )
                        .text(name)
                        .place([0.0 - CHIP[0] / 2.0, 0.0 - CHIP[1] / 2.0, CHIP[0], CHIP[1]])]),
                        [x - CHIP[0] / 2.0, y - CHIP[1] / 2.0, CHIP[0], CHIP[1]],
                    )
                })
                .collect::<Vec<(Item, [f64; 4])>>()
        })
        .collect();
    let gauges: Vec<Item> = GAUGES
        .iter()
        .enumerate()
        .map(|(index, gauge)| {
            let middle = LEFT + real(index) * PITCH;
            let figures = owned(relations, whole, gauge.figure, &plane.parts);
            let limits = owned(relations, whole, gauge.limit, &plane.parts);
            let factors = match gauge.factor.is_empty() {
                true => Vec::new(),
                false => facts(relations, whole, gauge.factor),
            };
            let top = figures
                .iter()
                .chain(&limits)
                .map(|held| held.value)
                .fold(0.0, f64::max);
            let per = if top > 0.0 { (FLOOR - TOP) / top } else { 0.0 };
            let bar = (BARS / real(figures.len().max(1)) - 2.0).max(2.0);
            let cases: Vec<Item> = bound(relations, whole, gauge.figure, gauge.limit)
                .iter()
                .enumerate()
                .map(|(ring, id)| {
                    let out = real(ring) * 2.0;
                    hold(
                        id,
                        [
                            middle - COLUMN / 2.0 - out,
                            TOP - 4.0 - out,
                            COLUMN + 2.0 * out,
                            FLOOR - TOP + 8.0 + 2.0 * out,
                        ],
                        shown("button", id, "case"),
                    )
                })
                .collect();
            let bars = figures.iter().enumerate().map(|(at, held)| {
                hold(
                    &held.id,
                    [
                        middle - BARS / 2.0 + 1.0 + real(at) * (bar + 2.0),
                        FLOOR - held.value * per,
                        bar,
                        held.value * per,
                    ],
                    shown("button", &held.id, "figure"),
                )
            });
            let ticks = limits.iter().map(|held| {
                hold(
                    &held.id,
                    [
                        middle - COLUMN / 2.0,
                        FLOOR - held.value * per,
                        COLUMN,
                        0.0,
                    ],
                    shown("button", &held.id, "limit"),
                )
            });
            let values = figures
                .iter()
                .map(|held| (held, format!("▮ {}", held.text)))
                .chain(limits.iter().map(|held| (held, format!("— {}", held.text))))
                .chain(factors.iter().map(|held| (held, format!("× {}", held.text))))
                .enumerate()
                .map(|(at, (held, text))| {
                    shown("button", &held.id, "value")
                        .text(&text)
                        .place([0.0 - SPAN / 2.0, 2.0 + real(at) * LINE, SPAN, TALL])
                });
            item("div", "gauge")
                .key(gauge.name)
                .place(whole_box)
                .with(cases.into_iter().chain(bars).chain(ticks).chain([
                    pin("heading", [middle, TOP - 8.0], [
                        item("span", "heading")
                            .key("heading")
                            .text(gauge.name)
                            .place([0.0 - SPAN / 2.0, -28.0, SPAN, 14.0]),
                        item("span", "unit")
                            .key("unit")
                            .text(gauge.unit)
                            .place([0.0 - SPAN / 2.0, -14.0, SPAN, 14.0]),
                    ]),
                    pin("values", [middle, FLOOR + 8.0], values),
                ]))
        })
        .collect();
    let equations: BTreeSet<&String> = relations
        .iter()
        .filter(|(name, _)| !KIT.contains(&name.as_str()))
        .flat_map(|(_, pairs)| pairs.iter().map(|(id, _)| id))
        .collect();
    let framed: BTreeSet<String> = GAUGES
        .iter()
        .flat_map(|gauge| bound(relations, whole, gauge.figure, gauge.limit))
        .chain(bound(relations, whole, TIME[0], TIME[1]))
        .collect();
    let used: BTreeSet<&String> = relations
        .get("uses")
        .into_iter()
        .flatten()
        .map(|(id, _)| id)
        .collect();
    let rules: Vec<(Item, [f64; 4])> = whole
        .order
        .iter()
        .filter(|id| {
            shape(whole, id) == Some(Shape::Statement)
                && used.contains(id)
                && !equations.contains(id)
                && !framed.contains(id.as_str())
        })
        .enumerate()
        .map(|(index, id)| {
            let [x, y] = [
                NOTE + 6.0 + WORD[0] / 2.0 + real(index % ROW) * (WORD[0] + INSET),
                WORD[1] / 2.0 + real(index / ROW) * (WORD[1] + INSET - 1.0),
            ];
            let word = [
                ("full-thrust", "thrust"),
                ("peak-current", "current"),
                ("total-price", "price"),
                ("flight-time", "time"),
                ("hover-power", "hover"),
                ("all-up-mass", "mass"),
                ("largest-propeller", "propeller"),
            ]
            .into_iter()
            .filter(|(symbol, _)| match relations.get("uses") {
                Some(pairs) => pairs.contains(&(id.clone(), (*symbol).to_owned())),
                None => false,
            })
            .map(|(_, word)| word)
            .chain(["rule"])
            .take(1)
            .collect::<String>();
            (
                pin(&format!("pin {id}"), [x, y], [shown("button", id, "rule")
                    .text(&format!("§ {word}"))
                    .place([0.0 - WORD[0] / 2.0, 0.0 - WORD[1] / 2.0, WORD[0], WORD[1]])]),
                [x - WORD[0] / 2.0, y - WORD[1] / 2.0, WORD[0], WORD[1]],
            )
        })
        .collect();
    let notes: Vec<(Item, [f64; 4])> = hovers
        .iter()
        .enumerate()
        .map(|(index, held)| {
            let text = format!("{} W hover", held.text);
            let top = real(index) * LINE;
            (
                pin(&format!("pin {}", held.id), [0.0, top + TALL / 2.0], [shown(
                    "button",
                    &held.id,
                    "label",
                )
                .text(&text)
                .place([0.0, 0.0 - TALL / 2.0, NOTE, TALL])]),
                [0.0, top, NOTE, TALL],
            )
        })
        .collect();
    let fixed: Vec<[f64; 4]> = chips
        .iter()
        .chain(&rules)
        .chain(&notes)
        .map(|(_, taken)| *taken)
        .collect();
    let side = |value: f64| match wanted.first() {
        Some(asked) => match value.partial_cmp(&asked.value) {
            Some(lean) => lean,
            None => Ordering::Equal,
        },
        None => Ordering::Equal,
    };
    let ring = |index: usize, value: f64| {
        BEZEL
            + RING
                * real(
                    1 + times
                        .iter()
                        .enumerate()
                        .filter(|(other, held)| match held.value.partial_cmp(&value) {
                            Some(Ordering::Greater) => true,
                            Some(Ordering::Equal) => *other < index,
                            Some(Ordering::Less) | None => false,
                        })
                        .count(),
                )
    };
    let base = BEZEL + RING * real(times.len()) + 10.0;
    let tags: Vec<(&Fact, String, Ordering, f64, f64)> = times
        .iter()
        .enumerate()
        .map(|(index, held)| {
            (
                held,
                format!("{} min", held.text),
                side(held.value),
                ring(index, held.value),
                SPAN,
            )
        })
        .chain(wanted.iter().map(|held| {
            (
                held,
                format!("{} min asked", held.text),
                Ordering::Equal,
                BEZEL - 14.0,
                NOTE,
            )
        }))
        .collect();
    let seated = tags.into_iter().fold(
        Vec::new(),
        |seated: Vec<(&Fact, String, f64, f64, [f64; 4])>, (held, text, lean, from, wide)| {
            let free = |place: &[f64; 4]| {
                fixed
                    .iter()
                    .chain(seated.iter().map(|(.., taken)| taken))
                    .all(|[left, top, across, down]| {
                        place[0] >= left + across
                            || *left >= place[0] + place[2]
                            || place[1] >= top + down
                            || *top >= place[1] + place[3]
                    })
            };
            let offered = |level: usize| {
                let radius = base + real(level) * 18.0;
                let ([across, down], [x, y]) = (bearing(held.value), polar(radius, held.value));
                let [east, south] = match (lean, across.abs() >= down.abs()) {
                    (Ordering::Equal, _) => [across, down],
                    (Ordering::Less, true) => [across.signum(), -across.signum()],
                    (Ordering::Greater, true) => [across.signum(), across.signum()],
                    (Ordering::Less, false) => [down.signum(), down.signum()],
                    (Ordering::Greater, false) => [-down.signum(), down.signum()],
                };
                (
                    radius,
                    [
                        x + (east - 1.0) * wide / 2.0,
                        y + (south - 1.0) * TALL / 2.0,
                        wide,
                        TALL,
                    ],
                )
            };
            let (radius, place) = match (0..8).map(&offered).find(|(_, place)| free(place)) {
                Some(found) => found,
                None => offered(0),
            };
            seated
                .into_iter()
                .chain([(held, text, from, radius, place)])
                .collect()
        },
    );
    let arcs: Vec<Item> = seated
        .iter()
        .take(times.len())
        .map(|(held, _, from, radius, _)| {
            let ([x1, y1], [x2, y2]) = (polar(BEZEL, 0.0), polar(*from, 0.0));
            let ([x3, y3], [x4, y4]) = (polar(*from, held.value), polar(*radius, held.value));
            shown("svg", &held.id, "arc").place(whole_box).with(
                std::iter::once(
                    item("line", "lead")
                        .key("lead in")
                        .place(sized([x1, y1, x2, y2])),
                )
                .chain(
                    arc(*from, held.value)
                        .into_iter()
                        .enumerate()
                        .map(|(piece, ends)| {
                            item("line", "sweep")
                                .key(&format!("sweep {piece}"))
                                .place(sized(ends))
                        }),
                )
                .chain([item("line", "lead")
                    .key("lead out")
                    .place(sized([x3, y3, x4, y4]))]),
            )
        })
        .collect();
    let needles: Vec<Item> = seated
        .iter()
        .skip(times.len())
        .map(|(held, _, from, radius, _)| {
            let ([x1, y1], [x2, y2]) = (polar(*from, held.value), polar(*radius, held.value));
            shown("svg", &held.id, "needle")
                .place(whole_box)
                .with([item("line", "pointer")
                    .key("pointer")
                    .place(sized([x1, y1, x2, y2]))])
        })
        .collect();
    let labels: Vec<Item> = seated
        .iter()
        .map(|(held, text, _, radius, [x, y, wide, high])| {
            let [across, down] = polar(*radius, held.value);
            pin(&format!("pin {}", held.id), [across, down], [shown(
                "button",
                &held.id,
                "label",
            )
            .text(text)
            .place([x - across, y - down, *wide, *high])])
        })
        .collect();
    let marked: Vec<(String, [f64; 2])> = goals
        .iter()
        .enumerate()
        .map(|(index, id)| (id.clone(), polar(BEZEL - real(index) * INSET, 52.5)))
        .chain(GAUGES.iter().enumerate().flat_map(|(index, gauge)| {
            bound(relations, whole, gauge.figure, gauge.limit)
                .into_iter()
                .enumerate()
                .map(move |(ring, id)| {
                    (
                        id,
                        [
                            LEFT + real(index) * PITCH - COLUMN / 2.0 - real(ring) * 2.0,
                            (TOP + FLOOR) / 2.0,
                        ],
                    )
                })
        }))
        .chain(plane.mounts.iter().take(1).flat_map(|mount| {
            let centre = station(mount, 0, scale);
            match &mount.reach {
                Some(held) => vec![(
                    held.id.clone(),
                    rim(centre, held.value * MM * scale / 2.0, FRAC_PI_2),
                )],
                None => Vec::new(),
            }
            .into_iter()
            .chain(plane.rotors.iter().map(move |rotor| {
                (
                    rotor.choice.clone(),
                    rim(centre, rotor.diameter * MM * scale / 2.0, 0.0),
                )
            }))
        }))
        .map(|(id, [x, y])| (id, [x / FIT, y / FIT]))
        .collect();
    let drawn: Vec<Item> = bezels
        .into_iter()
        .chain([minutes])
        .chain(frames)
        .chain(stations)
        .chain(packs)
        .chain(gauges)
        .chain(arcs)
        .chain(needles)
        .chain(
            chips
                .into_iter()
                .chain(rules)
                .chain(notes)
                .map(|(mark, _)| mark),
        )
        .chain(labels)
        .collect();
    let located: Vec<(String, [f64; 2])> = marked
        .into_iter()
        .chain(spots(
            &drawn,
            whole,
            [0.0, 0.0],
            [WIDE / FIT, HIGH / FIT],
        ))
        .collect();
    let spot = |id: &str| {
        located
            .iter()
            .find(|(key, _)| key.as_str() == id)
            .map(|(_, at)| *at)
    };
    let faults: Vec<Item> = nots(whole)
        .iter()
        .map(|not| {
            let points: Vec<[f64; 2]> = premises(whole, not)
                .iter()
                .filter_map(|premise| spot(premise))
                .collect();
            let live = held(not)
                && premises(whole, not)
                    .iter()
                    .all(|premise| held(premise));
            item(
                "svg",
                &format!("{}{}", classed(not, "fault"), if live { " live" } else { "" }),
            )
            .key(not)
            .title(&titled(not))
            .to(&(context.to)(&format!("focus {}", (context.label)(not))))
            .place(whole_box)
            .with(
                points
                    .iter()
                    .zip(points.iter().skip(1))
                    .enumerate()
                    .map(|(index, ([x1, y1], [x2, y2]))| {
                        item("line", "crack")
                            .key(&format!("crack {index}"))
                            .place([*x1, *y1, *x2, *y2])
                    }),
            )
        })
        .collect();
    let arguments: BTreeSet<String> = relations
        .keys()
        .flat_map(|base| [format!("{base}-1"), format!("{base}-2")])
        .collect();
    let tag = |id: &str| -> String {
        let stated: Vec<(&String, String)> = relations
            .keys()
            .filter(|name| !KIT.contains(&name.as_str()) && !arguments.contains(*name))
            .flat_map(|name| match valued(relations, name, id) {
                Some(value) => vec![(name, value)],
                None => Vec::new(),
            })
            .collect();
        match stated.first() {
            Some((symbol, _)) if SLOTS.contains(&symbol.as_str()) => (*symbol).clone(),
            Some((symbol, value)) => joined(
                match valued(relations, &format!("{symbol}-1"), id) {
                    Some(part) => SLOTS
                        .iter()
                        .copied()
                        .filter(|name| {
                            slot(&plane.slots, name).iter().any(|fitted| {
                                [&part].contains(&&fitted.name) && held(&fitted.choice)
                            })
                        })
                        .take(1)
                        .collect::<Vec<&str>>(),
                    None => Vec::new(),
                }
                .into_iter()
                .chain([value.as_str(), unit(symbol).as_str()]),
            ),
            None => "§".to_owned(),
        }
    };
    let seen: BTreeSet<&str> = located.iter().map(|(key, _)| key.as_str()).collect();
    let stepped: Vec<String> = chosen
        .iter()
        .copied()
        .filter(|id| shape(whole, id) == Some(Shape::Statement))
        .cloned()
        .chain(concluded.iter().cloned())
        .chain(spans.iter().flat_map(|step| premises(whole, step)))
        .collect();
    let taken: Vec<[f64; 4]> = fixed
        .iter()
        .copied()
        .chain(seated.iter().map(|(.., place)| *place))
        .collect();
    let bays = (0..BAYS[1])
        .flat_map(|row| {
            (0..BAYS[0]).map(move |column| {
                [
                    real(column) * BAY,
                    366.0 + real(row) * LINE,
                    BAY - INSET,
                    TALL,
                ]
            })
        })
        .filter(|bay| {
            taken.iter().all(|[left, top, across, down]| {
                bay[0] >= left + across
                    || *left >= bay[0] + bay[2]
                    || bay[1] >= top + down
                    || *top >= bay[1] + bay[3]
            })
        });
    let tray: Vec<Item> = firsts(stepped.iter())
        .into_iter()
        .filter(|id| !seen.contains(id.as_str()))
        .zip(bays)
        .map(|(id, [x, y, wide, high])| {
            pin(&format!("pin {id}"), [x, y + high / 2.0], [shown(
                "button",
                id,
                "tray",
            )
            .text(&tag(id))
            .place([0.0, 0.0 - high / 2.0, wide, high])])
        })
        .collect();
    let field = item("div", "field")
        .key("field")
        .place(whole_box)
        .with(drawn.into_iter().chain(faults).chain(tray));
    let part_of: Option<String> = subject.as_ref().and_then(|id| {
        SLOTS
            .iter()
            .find_map(|name| valued(relations, name, id))
            .or_else(|| {
                relations
                    .iter()
                    .filter(|(name, _)| name.ends_with("-1"))
                    .find_map(|(_, pairs)| {
                        pairs
                            .iter()
                            .find(|(of, member)| of == id && plane.parts.contains(member))
                            .map(|(_, member)| member.clone())
                    })
            })
    });
    let card: Vec<Item> = part_of
        .iter()
        .flat_map(|part| {
            let found: BTreeSet<(usize, String, String)> = relations
                .iter()
                .filter_map(|(name, pairs)| {
                    name.strip_suffix("-1")
                        .or_else(|| name.strip_suffix("-2"))
                        .filter(|symbol| relations.contains_key(*symbol) && !SLOTS.contains(symbol))
                        .map(|symbol| (symbol, pairs))
                })
                .flat_map(|(symbol, pairs)| {
                    pairs
                        .iter()
                        .filter(|(_, of)| of == part)
                        .map(move |(id, _)| (rank(whole, id), id.clone(), symbol.to_owned()))
                })
                .collect();
            std::iter::once(item("span", "name").key("name").text(part))
                .chain(found.into_iter().map(|(_, id, symbol)| {
                    shown("button", &id, "fact").text(&format!(
                        "{} {}",
                        valued(relations, &symbol, &id).unwrap_or_default(),
                        unit(&symbol)
                    ))
                }))
                .collect::<Vec<Item>>()
        })
        .collect();
    let named = |key: &str| (context.named)(key);
    let names = |keys: &[&String]| {
        listed(
            &keys
                .iter()
                .map(|key| named(key))
                .collect::<Vec<String>>(),
        )
    };
    let yes = |action: &Action| -> bool { praxis_log::exit(action.exit, || true, || false) };
    let counted = |action: &Action| -> bool { read.view.counts.contains(&action.id) };
    let machine = |action: &Action| -> bool { context.machines.contains_key(&action.key) };
    let wrote = |claim: &String| -> Vec<&Action> {
        whole
            .actions
            .iter()
            .filter(|action| [claim].contains(&&action.claim))
            .take(1)
            .collect()
    };
    let said_by = |action: &Action| -> usize {
        match (
            wrote(&action.claim)
                .iter()
                .any(|first| [&first.id].contains(&&action.id)),
            machine(action),
            yes(action),
        ) {
            (true, ..) => 0,
            (false, true, true) => 1,
            (false, true, false) => 2,
            (false, false, true) => 3,
            (false, false, false) => 4,
        }
    };
    let signing = |id: &str, wanted: &dyn Fn(&Action) -> bool| -> Vec<&String> {
        firsts(
            read.view
                .actions
                .iter()
                .filter(|action| [id].contains(&action.claim.as_str()) && wanted(action))
                .map(|action| &action.key),
        )
    };
    let related = |id: &str, test: &dyn Fn(&str) -> bool| -> bool {
        relations.iter().any(|(name, pairs)| {
            test(name.as_str()) && pairs.iter().any(|(of, _)| [id].contains(&of.as_str()))
        })
    };
    let within = |set: &str, id: &str| -> bool {
        match read.view.sets.get(set) {
            Some(members) => members.contains(id),
            None => false,
        }
    };
    let kind = |id: &str| -> [&'static str; 2] {
        match (
            shape(whole, id),
            related(id, &|name| ["fails"].contains(&name)),
            related(id, &|name| SLOTS.contains(&name)),
            related(id, &|name| arguments.contains(name)),
            related(id, &|name| {
                ["lift-ratio", "thrust-asked", "minutes-wanted", "budget"].contains(&name)
            }),
            related(id, &|name| !KIT.contains(&name)),
            within("goals", id),
        ) {
            (Some(Shape::Step), ..) => ["A step", "the step"],
            (Some(Shape::Not), ..) => ["A NOT", "the NOT"],
            (_, true, ..) => ["A failure of a goal", "the failure"],
            (_, false, true, ..) => ["A choice of a part", "the choice"],
            (_, false, false, true, ..) => ["A figure of a part", "the figure"],
            (_, false, false, false, true, ..) => ["A request of the client", "the request"],
            (_, false, false, false, false, true, _) => ["A figure of the drone", "the figure"],
            (_, false, false, false, false, false, true) => ["A goal", "the goal"],
            (_, false, false, false, false, false, false) => ["A rule", "the rule"],
        }
    };
    let sound = read.upheld();
    let lacking = |id: &str| -> Vec<String> {
        premises(whole, id)
            .into_iter()
            .filter(|premise| !held(premise))
            .collect()
    };
    let backing = |claim: &str| -> String {
        match signing(claim, &|action| {
            counted(action) && yes(action) && machine(action)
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
    let rivals = |not: &str, id: &str| -> Vec<String> {
        premises(whole, not)
            .into_iter()
            .filter(|other| ![id].contains(&other.as_str()))
            .map(|other| quoted(&other))
            .collect()
    };
    let affirmed = |id: &str| -> String {
        let [_, the] = kind(id);
        match (
            within("contradiction", id),
            within("contested", id),
            signing(id, &|action| counted(action) && yes(action)).len(),
        ) {
            (true, ..) => match nots(whole)
                .into_iter()
                .find(|not| sound.contains(not) && premises(whole, not).contains(&id.to_owned()))
            {
                Some(not) => match rivals(&not, id).as_slice() {
                    [only] => format!(
                        "A contradiction: this view accepts {the} and {only}, and a NOT that {} \
                         says that the two cannot both be true.",
                        backing(&not)
                    ),
                    more => format!(
                        "A contradiction: this view accepts {the} with {}, and a NOT that {} \
                         says that these cannot all be true.",
                        listed(more),
                        backing(&not)
                    ),
                },
                None => format!(
                    "A contradiction: this view accepts {the} and every other sentence of a NOT \
                     over it."
                ),
            },
            (false, true, _) => format!(
                "Contested: {} {the} and {} did not prove it, and this view trusts each of those \
                 keys.",
                backing(id),
                names(&signing(id, &|action| counted(action) && !yes(action)))
            ),
            (false, false, 0) => match supporting(id) {
                Some(step) => format!(
                    "Follows: this view accepts every premise of a step that {}, and the step \
                     concludes {the}.",
                    backing(&step)
                ),
                None => format!("Accepted: this view accepts {the}."),
            },
            (false, false, some) => format!(
                "Accepted: {} {the}, and this view trusts {}.",
                backing(id),
                agreeing(some, "that key", "those keys")
            ),
        }
    };
    let pending = |id: &str| -> String {
        let [_, the] = kind(id);
        let against = signing(id, &|action| counted(action) && !yes(action));
        let vouchers = signing(id, &|action| yes(action));
        match (
            nots(whole)
                .into_iter()
                .find(|not| held(not) && lacking(not) == [id.to_owned()]),
            against.as_slice(),
            concluding(whole, id)
                .into_iter()
                .filter(|step| born(step))
                .min_by_key(|step| !held(step)),
            vouchers.as_slice(),
        ) {
            (Some(not), ..) => match rivals(&not, id).as_slice() {
                [only] => format!(
                    "Refuted: this view accepts {only}, and a NOT that {} says that the two \
                     cannot both be true.",
                    backing(&not)
                ),
                more => format!(
                    "Refuted: this view accepts {}, and a NOT that {} says that these and {the} \
                     cannot all be true.",
                    listed(more),
                    backing(&not)
                ),
            },
            (None, [_, ..], ..) => format!(
                "Not proved: {} did not prove {the}, and no key that this view trusts proved it.",
                names(&against)
            ),
            (None, [], Some(step), _) => match (
                held(&step),
                signing(&step, &|action| counted(action) && !yes(action)).as_slice(),
            ) {
                (true, _) => format!(
                    "Not accepted: a step that {} concludes {the}, and this view does not accept \
                     {} of the step's {} premises.",
                    backing(&step),
                    lacking(&step).len(),
                    premises(whole, &step).len()
                ),
                (false, []) => format!(
                    "Not accepted: a step concludes {the}, and no key that this view trusts has \
                     proved the step."
                ),
                (false, some) => format!(
                    "Not accepted: a step concludes {the}, and {} did not prove the step.",
                    names(some)
                ),
            },
            (None, [], None, []) => format!("Not accepted: no key has signed {the}."),
            (None, [], None, some) => format!(
                "Not accepted: {} signed {the}, and this view does not trust {}.",
                names(some),
                agreeing(some.len(), "that key", "those keys")
            ),
        }
    };
    let meant = |id: &str| -> String {
        let [_, the] = kind(id);
        let total = premises(whole, id).len();
        let missing = lacking(id);
        let every = match total {
            1 => "its one premise".to_owned(),
            2 => "both premises".to_owned(),
            more => format!("all {more} premises"),
        };
        let refused = signing(id, &|action| counted(action) && !yes(action));
        match (
            born(id),
            aside(id),
            shape(whole, id),
            conclusion(whole, id),
            held(id),
        ) {
            (false, ..) => format!("At this position the log does not hold {the} yet."),
            (true, true, ..) => format!("Set aside: this view leaves {the} out."),
            (true, false, Some(Shape::Step), Some(to), true) => {
                match (missing.as_slice(), held(&to)) {
                    ([], true) => format!(
                        "{} the step, and this view accepts {every}, so it accepts the \
                         conclusion.",
                        upper(&backing(id))
                    ),
                    ([], false) => format!(
                        "{} the step, and this view accepts {every} and sets the conclusion \
                         aside.",
                        upper(&backing(id))
                    ),
                    (some, _) => format!(
                        "{} the step. The conclusion follows once this view accepts every \
                         premise: here it does not accept {} of the {total}.",
                        upper(&backing(id)),
                        some.len()
                    ),
                }
            }
            (true, false, Some(Shape::Not), _, true) => match missing.as_slice() {
                [] => format!(
                    "A contradiction: this view accepts {}, and the NOT that {} says that they \
                     cannot all be true.",
                    match total {
                        1 => "the one sentence".to_owned(),
                        2 => "both sentences".to_owned(),
                        more => format!("all {more} sentences"),
                    },
                    backing(id)
                ),
                [only] => format!(
                    "Refuted: this view accepts every other sentence of the NOT that {}, so {} \
                     cannot be true here.",
                    backing(id),
                    quoted(only)
                ),
                more => format!(
                    "No contradiction here: this view does not accept {} of the {total} \
                     sentences.",
                    more.len()
                ),
            },
            (true, false, Some(Shape::Step | Shape::Not), _, false) => match refused.as_slice() {
                [] => format!(
                    "Stated, not yet proved: no key that this view trusts has proved {the}."
                ),
                some => format!(
                    "Not proved: {} did not prove {the}, so this view does not accept it.",
                    names(some)
                ),
            },
            (true, false, _, _, true) => affirmed(id),
            (true, false, _, _, false) => pending(id),
        }
    };
    let sentence = |id: &str| -> Item {
        let states = read.states(id);
        item(
            "button",
            &joined(
                std::iter::once("sentence")
                    .chain(states.iter().copied())
                    .chain([focus.as_str()].contains(&id).then_some("focus")),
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
        .flat_map(|id| match (shape(whole, id), conclusion(whole, id)) {
            (Some(Shape::Step), Some(to)) => vec![
                (vec!["From"], premises(whole, id)),
                (vec!["it follows that"], vec![to]),
            ],
            (Some(Shape::Not), _) => {
                vec![(vec!["These cannot all be true:"], premises(whole, id))]
            }
            _ => std::iter::once((Vec::new(), vec![id.clone()]))
                .chain(
                    spans
                        .iter()
                        .map(|step| (vec!["which a step concludes from"], premises(whole, step))),
                )
                .collect::<Vec<(Vec<&'static str>, Vec<String>)>>(),
        })
        .flat_map(|(leads, ids)| {
            leads
                .into_iter()
                .map(|words| item("p", "lead").key(words).text(words))
                .chain(ids.iter().map(|id| sentence(id)))
                .collect::<Vec<Item>>()
        })
        .collect();
    let focused = whole.claims.contains_key(&focus);
    let who: Vec<Item> = chosen
        .iter()
        .copied()
        .map(|id| {
            let [a, _] = kind(id);
            let signs: Vec<String> = (0..SAID.len())
                .flat_map(|turn| {
                    match signing(id, &|action| said_by(action) == turn).as_slice() {
                        [] => Vec::new(),
                        keys => vec![format!("{} {}", SAID[turn], names(keys))],
                    }
                })
                .collect();
            item("p", "who").key("who").text(&match (
                focused,
                read.view.actions.last(),
                signs.as_slice(),
            ) {
                (false, Some(action), _) => match said_by(action) {
                    0 => format!("{a}, {} {}:", SAID[0], named(&action.key)),
                    turn => format!(
                        "{a} that {} wrote, {} {}:",
                        names(
                            &wrote(&action.claim)
                                .iter()
                                .map(|first| &first.key)
                                .collect::<Vec<&String>>()
                        ),
                        SAID[turn],
                        named(&action.key)
                    ),
                },
                (_, _, []) => format!("{a} in focus, outside the log at this position:"),
                (_, _, some) => format!("{a} in focus, {}:", some.join("; ")),
            })
        })
        .collect();
    let means: Vec<Item> = chosen
        .iter()
        .copied()
        .map(|id| {
            item(
                "p",
                match (
                    shape(whole, id) == Some(Shape::Not) && sound.contains(id),
                    within("contradiction", id),
                ) {
                    (false, false) => "means",
                    _ => "means contradiction",
                },
            )
            .key("means")
            .text(&meant(id))
        })
        .collect();
    let rests: Vec<Item> = chosen
        .iter()
        .copied()
        .filter(|id| [&focus].contains(id) && held(id.as_str()))
        .map(|_| {
            item("p", "rests").key("rests").text(&match fall.len() {
                0 => "Nothing else rests on it here.".to_owned(),
                lost => format!(
                    "If it were set aside, {} would stop being accepted here, and a notch marks \
                     each where it is drawn.",
                    many(lost, "other claim")
                ),
            })
        })
        .collect();
    let acts: Vec<Item> = subject
        .iter()
        .flat_map(|id| {
            let change = format!("aside {}", (context.label)(id));
            let toggle = match (aside(id), held(id)) {
                (true, _) => Some("Restore it here"),
                (false, true) => Some("Set it aside here, and see what stops"),
                (false, false) => None,
            }
            .map(|text| {
                item("button", "act")
                    .key("aside")
                    .text(text)
                    .title("A what-if of this view alone: the store and its file stay as they are.")
                    .to(&(context.to)(&change))
                    .probe(&change)
            });
            let routes: Vec<String> = match shape(whole, id) {
                Some(Shape::Statement) => concluding(whole, id)
                    .into_iter()
                    .filter(|step| born(step))
                    .chain(
                        nots(whole)
                            .into_iter()
                            .filter(|not| born(not) && premises(whole, not).contains(id)),
                    )
                    .collect(),
                Some(Shape::Step) => conclusion(whole, id).into_iter().collect(),
                Some(Shape::Not) | None => Vec::new(),
            };
            toggle
                .into_iter()
                .chain(routes.iter().map(|route| {
                    shown("button", route, "route").text(&format!(
                        "{} {}",
                        glyph(&read.states(route)),
                        said(route)
                    ))
                }))
                .collect::<Vec<Item>>()
        })
        .collect();
    let legend = item("div", "legend")
        .key("legend")
        .with(LEGEND.map(|[class, text, words]| {
            item("span", "entry").key(words).with([
                item("span", &format!("sample {class}"))
                    .key("sample")
                    .text(text),
                item("span", "words").key("words").text(words),
            ])
        }));
    Ok(staged(
        "craft",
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
        .chain([
            item("div", "card").key("card").with(card),
            item("div", "acts").key("acts").with(acts),
            legend,
            item("p", "hint").key("hint").text(
                "The dial is an hour of flight: an arc is a flight time, and the needle is the \
                 minutes that the client asks for. Each column is a figure as a bar against a \
                 limit as a line across. Press a mark or a sentence to read its reasons.",
            ),
        ]),
    ))
    },
};
