use crate::draw::{Item, item, real};
use crate::views::{Applies, Context, Relations, Surface};
use crate::world::{Kind, Mark, glyph};
use praxis_log::{Exit, Type, View};
use std::collections::BTreeSet;
use std::f64::consts::{FRAC_PI_2, TAU};

pub const VIEW: Surface = Surface {
    name: "airframe",
    sheet: include_str!("airframe.css"),
    applies,
    draw,
};

const VOCABULARY: [&str; 6] = [
    "frame",
    "arms",
    "arm-length",
    "diameter",
    "full-thrust",
    "all-up-mass",
];

const SLOTS: [&str; 7] = [
    "frame",
    "motors",
    "propellers",
    "battery",
    "controller",
    "camera",
    "payload",
];

const CHIPS: [(&str, f64); 4] = [
    ("frame", -84.0),
    ("camera", -66.0),
    ("controller", 46.0),
    ("payload", 64.0),
];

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
        limit: "all-up-mass",
        factor: "lift-ratio",
        unit: "g",
    },
    Gauge {
        name: "current",
        figure: "peak-current",
        limit: "max-current",
        factor: "",
        unit: "A",
    },
    Gauge {
        name: "voltage",
        figure: "voltage",
        limit: "rated-voltage",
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

const WIDE: f64 = 560.0;

const HIGH: f64 = 440.0;

const CENTRE: [f64; 2] = [198.0, 212.0];

const REACH: f64 = 138.0;

const BEZEL: f64 = 154.0;

const RING: f64 = 6.0;

const LAP: f64 = 60.0;

const SEGMENTS: usize = 120;

const MM: f64 = 25.4;

const MOTOR: f64 = 12.0;

const PUSH: f64 = 6.0;

const CHIP: [f64; 2] = [70.0, 16.0];

const SHIFT: f64 = 8.0;

const INSET: f64 = 4.0;

const LEFT: f64 = 402.0;

const COLUMN: f64 = 38.0;

const GAP: f64 = 2.0;

const TOP: f64 = 74.0;

const FLOOR: f64 = 350.0;

const BARS: f64 = 24.0;

const TOKEN: [f64; 2] = [58.0, 14.0];

const LINE: f64 = 15.0;

const RULE: f64 = 16.0;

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

fn applies(relations: &Relations) -> Applies {
    match VOCABULARY.iter().all(|name| {
        relations
            .get(*name)
            .is_some_and(|members| !members.is_empty())
    }) {
        true => Applies::Yes,
        false => Applies::No,
    }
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
                    .filter_map(|choice| {
                        valued(relations, name, &choice).map(|part| Part { choice, name: part })
                    })
                    .collect(),
            )
        })
        .collect();
    let parts: BTreeSet<String> = slots
        .iter()
        .flat_map(|(_, held)| held.iter().map(|part| part.name.clone()))
        .collect();
    let mounts: Vec<Mount> = slot(&slots, "frame")
        .iter()
        .map(|part| Mount {
            choice: part.choice.clone(),
            arms: about(relations, whole, "arms", &part.name).map_or(0, |held| count(held.value)),
            length: about(relations, whole, "arm-length", &part.name).map_or(0.0, |held| held.value),
            reach: about(relations, whole, "largest-propeller", &part.name),
        })
        .collect();
    let rotors: Vec<Rotor> = slot(&slots, "propellers")
        .iter()
        .map(|part| Rotor {
            choice: part.choice.clone(),
            diameter: about(relations, whole, "diameter", &part.name).map_or(0.0, |held| held.value),
        })
        .collect();
    let pushes: Vec<String> = stating(relations, whole, "thrust")
        .into_iter()
        .filter(|id| {
            let of = |name: &str| valued(relations, name, id);
            slot(&slots, "motors")
                .iter()
                .any(|part| of("thrust-1").is_some_and(|motor| motor == part.name))
                && slot(&slots, "propellers")
                    .iter()
                    .any(|part| of("thrust-2").is_some_and(|propeller| propeller == part.name))
        })
        .collect();
    let packs: Vec<Pack> = slot(&slots, "battery")
        .iter()
        .map(|part| Pack {
            choice: part.choice.clone(),
            length: about(relations, whole, "pack-length", &part.name).map_or(0.0, |held| held.value),
            width: about(relations, whole, "pack-width", &part.name).map_or(0.0, |held| held.value),
            charge: about(relations, whole, "energy", &part.name),
        })
        .collect();
    let span = mounts.iter().map(|mount| mount.length).fold(0.0, f64::max)
        + rotors
            .iter()
            .map(|rotor| rotor.diameter * MM / 2.0)
            .fold(0.0, f64::max);
    Drone {
        scale: if span > 0.0 { REACH / span } else { 1.0 },
        slots,
        parts,
        mounts,
        rotors,
        pushes,
        packs,
    }
}

fn station(mount: &Mount, index: usize, scale: f64) -> [f64; 2] {
    let angle = (real(index) + 0.5) * TAU / real(mount.arms.max(1)) - FRAC_PI_2;
    [
        CENTRE[0] + mount.length * scale * angle.cos(),
        CENTRE[1] + mount.length * scale * angle.sin(),
    ]
}

fn polar(radius: f64, minutes: f64) -> [f64; 2] {
    let angle = (minutes / LAP).clamp(0.0, 1.0) * TAU - FRAC_PI_2;
    [
        CENTRE[0] + radius * angle.cos(),
        CENTRE[1] + radius * angle.sin(),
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

fn worded(states: &[&str]) -> String {
    let has = |state: &str| states.contains(&state);
    [
        (has("unborn"), "Not yet in the log at this position."),
        (has("contradiction"), "In a contradiction here."),
        (has("aside"), "Set aside here."),
        (has("contested"), "Contested here."),
        (has("derived"), "Follows here from accepted claims."),
        (
            has("accepted") && !has("derived"),
            "Accepted here on a trusted proof.",
        ),
        (has("open") && !has("aside"), "Not accepted here."),
    ]
    .into_iter()
    .filter_map(|(holds, words)| holds.then_some(words))
    .collect::<Vec<&str>>()
    .join(" ")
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

fn spots(items: &[Item], whole: &View, origin: [f64; 2]) -> Vec<(String, [f64; 2])> {
    items
        .iter()
        .flat_map(|held| {
            let [x, y, wide, high] = held.place.unwrap_or_default();
            let at = [origin[0] + x, origin[1] + y];
            let own = match (whole.claims.contains_key(&held.key), held.tag) {
                (false, _) => None,
                (true, "svg") => held
                    .children
                    .last()
                    .and_then(|line| line.place)
                    .map(|[_, _, x2, y2]| (held.key.clone(), [at[0] + x2, at[1] + y2])),
                (true, _) => Some((held.key.clone(), [at[0] + wide / 2.0, at[1] + high / 2.0])),
            };
            let inner = match held.tag {
                "svg" => Vec::new(),
                _ => spots(&held.children, whole, at),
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

fn agreeing(count: usize) -> &'static str {
    match count {
        1 => "is",
        _ => "are",
    }
}

const LEGEND: &str = "The drone is drawn from above to scale from the parts that the designers \
                      chose: each arm as long as its frame states, each propeller as wide as it \
                      is, and each pack as long and as wide as its datasheet says. A dashed \
                      circle at each motor is the largest propeller that the frame takes, a ring \
                      round each motor is the thrust of that motor with that propeller, and the \
                      box inside a pack is its energy. The dial round the drone is an hour of \
                      flight: each arc is a flight time that follows from the parts, and the \
                      needle is the time that the client asks for. Each column draws the figures \
                      that follow as bars and the limits as lines across, at one scale, inside a \
                      frame that is the rule or the goal that joins them; the squares under the \
                      drone are the handbook's other rules. A solid outline is accepted on a \
                      trusted proof, a thick left side follows from accepted claims, a faint \
                      dashed outline is not accepted, a dotted outline is set aside, an amber \
                      dashed outline half tinted is contested, and red is a contradiction, with \
                      a red line through the parts that cannot all be true. The claim in focus \
                      is ringed in blue, the claims that its step joins are ringed in black, and \
                      with an accepted claim in focus a notch marks each part that would stop \
                      being accepted if it were set aside.";

fn draw(context: &Context<'_>) -> Result<Item, String> {
    let (whole, read) = (context.whole, context.read);
    let relations = &context.end.view.relations;
    let plane = drone(relations, whole);
    let scale = plane.scale;
    let whole_box = [0.0, 0.0, WIDE, HIGH];
    let focus = (context.id)(&context.state.focus);
    let current: Option<String> = read.view.actions.last().map(|action| match &action.r#type {
        Type::Claim { claim } | Type::Sign { claim, .. } => claim.clone(),
    });
    let subject: Option<String> = match whole.claims.contains_key(&focus) {
        true => Some(focus.clone()),
        false => current.clone(),
    };
    let held = |id: &str| read.accepted.contains(id);
    let born = |id: &str| read.view.claims.contains_key(id);
    let aside = |id: &str| read.view.aside.contains(id);
    let quoted = |id: &str| format!("“{}”", (context.reading)(id));
    let quotes = |ids: &[String]| {
        listed(
            &ids.iter()
                .map(|id| quoted(id))
                .collect::<Vec<String>>(),
        )
    };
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
    let titled = |id: &str| format!("{} {}", said(id), worded(&read.states(id)));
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
    let classed = |id: &str, kind: &'static str| -> String {
        let flags = [
            (premised.contains(id), "premise"),
            (subject.as_deref() == Some(id), "subject"),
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
    let bezels: Vec<Item> = bound(relations, whole, TIME[0], TIME[1])
        .iter()
        .enumerate()
        .map(|(index, id)| {
            shown("button", id, "bezel").place(disc(CENTRE, 2.0 * (BEZEL - real(index) * INSET)))
        })
        .collect();
    let minutes = item("svg", "minutes")
        .key("minutes")
        .place(whole_box)
        .with((0..12).map(|index| {
            let at = real(index) * LAP / 12.0;
            let ([x1, y1], [x2, y2]) = (polar(BEZEL - RING, at), polar(BEZEL, at));
            item("line", "minute")
                .key(&format!("minute {index}"))
                .place([x1, y1, x2, y2])
        }));
    let times = facts(relations, whole, TIME[0]);
    let wanted = facts(relations, whole, TIME[1]);
    let hovers = facts(relations, whole, TIME[2]);
    let outer = |index: usize| BEZEL + RING + real(index) * RING;
    let arcs: Vec<Item> = times
        .iter()
        .enumerate()
        .map(|(index, held)| {
            shown("svg", &held.id, "arc").place(whole_box).with(
                arc(outer(index), held.value)
                    .into_iter()
                    .enumerate()
                    .map(|(piece, ends)| {
                        item("line", "sweep")
                            .key(&format!("sweep {piece}"))
                            .place(ends)
                    }),
            )
        })
        .collect();
    let needles: Vec<Item> = wanted
        .iter()
        .map(|held| {
            let ([x1, y1], [x2, y2]) = (
                polar(BEZEL - 2.0 * RING, held.value),
                polar(outer(times.len()), held.value),
            );
            shown("svg", &held.id, "needle")
                .place(whole_box)
                .with([item("line", "pointer")
                    .key("pointer")
                    .place([x1, y1, x2, y2])])
        })
        .collect();
    let token = |held: &Fact, text: &str, [x, y]: [f64; 2]| -> Item {
        shown("button", &held.id, "label").text(text).place([
            x - TOKEN[0] / 2.0,
            y - TOKEN[1] / 2.0,
            TOKEN[0],
            TOKEN[1],
        ])
    };
    let labels = item("div", "labels").key("labels").place(whole_box).with(
        times
            .iter()
            .enumerate()
            .map(|(index, held)| {
                token(
                    held,
                    &format!("{} min", held.text),
                    polar(outer(index) + 2.0 * RING + TOKEN[1], held.value),
                )
            })
            .chain(wanted.iter().map(|held| {
                token(
                    held,
                    &format!("{} min asked", held.text),
                    polar(BEZEL - 3.0 * RING - TOKEN[1], held.value),
                )
            }))
            .chain(hovers.iter().enumerate().map(|(index, held)| {
                token(
                    held,
                    &format!("{} W hover", held.text),
                    [
                        TOKEN[0] / 2.0 + INSET,
                        TOKEN[1] / 2.0 + INSET + real(index) * LINE,
                    ],
                )
            })),
    );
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
                        .place([CENTRE[0], CENTRE[1], x, y])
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
            let reach = mount.reach.iter().map(|held| {
                shown("button", &held.id, "reach").place(disc(centre, held.value * MM * scale))
            });
            let rotors = plane.rotors.iter().map(|rotor| {
                shown("button", &rotor.choice, "rotor")
                    .place(disc(centre, rotor.diameter * MM * scale))
            });
            let pushes = plane.pushes.iter().enumerate().map(|(ring, id)| {
                shown("button", id, "push")
                    .place(disc(centre, MOTOR + 2.0 * PUSH * (real(ring) + 1.0)))
            });
            let motors = slot(&plane.slots, "motors")
                .iter()
                .enumerate()
                .map(|(offset, part)| {
                    shown("button", &part.choice, "motor").place(disc(
                        [
                            centre[0] + real(offset) * INSET,
                            centre[1] + real(offset) * INSET,
                        ],
                        MOTOR,
                    ))
                });
            item("div", "station")
                .key(&format!("station {at} {index}"))
                .place(whole_box)
                .with(reach.chain(rotors).chain(pushes).chain(motors))
        })
        .collect();
    let packs: Vec<Item> = plane
        .packs
        .iter()
        .enumerate()
        .flat_map(|(index, pack)| {
            let shift = (real(index) - real(plane.packs.len().saturating_sub(1)) / 2.0) * SHIFT;
            let least = 2.0 * INSET + 2.0;
            let [wide, high] = [
                (pack.width * scale).max(least),
                (pack.length * scale).max(least),
            ];
            let [x, y] = [
                CENTRE[0] - wide / 2.0 + shift,
                CENTRE[1] - high / 2.0 + shift,
            ];
            std::iter::once(shown("button", &pack.choice, "pack").place([x, y, wide, high]))
                .chain(pack.charge.iter().map(|held| {
                    shown("button", &held.id, "charge").place([
                        x + INSET,
                        y + INSET,
                        wide - 2.0 * INSET,
                        high - 2.0 * INSET,
                    ])
                }))
                .collect::<Vec<Item>>()
        })
        .collect();
    let chips: Vec<Item> = CHIPS
        .iter()
        .flat_map(|(name, lift)| {
            slot(&plane.slots, name)
                .iter()
                .enumerate()
                .map(|(index, part)| {
                    shown("button", &part.choice, "chip").text(name).place([
                        CENTRE[0] - CHIP[0] / 2.0 + real(index) * (CHIP[0] + INSET),
                        CENTRE[1] + lift - CHIP[1] / 2.0,
                        CHIP[0],
                        CHIP[1],
                    ])
                })
                .collect::<Vec<Item>>()
        })
        .collect();
    let gauges: Vec<Item> = GAUGES
        .iter()
        .enumerate()
        .map(|(index, gauge)| {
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
            let width = (BARS / real(figures.len().max(1)) - 2.0).max(2.0);
            let cases: Vec<Item> = bound(relations, whole, gauge.figure, gauge.limit)
                .iter()
                .enumerate()
                .map(|(ring, id)| {
                    let out = real(ring) * 2.0;
                    shown("button", id, "case").place([
                        -out,
                        TOP - 4.0 - out,
                        COLUMN + 2.0 * out,
                        FLOOR - TOP + 8.0 + 2.0 * out,
                    ])
                })
                .collect();
            let bars = figures.iter().enumerate().map(|(at, held)| {
                shown("button", &held.id, "figure").place([
                    2.0 + real(at) * (width + 2.0),
                    FLOOR - held.value * per,
                    width,
                    held.value * per,
                ])
            });
            let ticks = limits.iter().map(|held| {
                shown("button", &held.id, "limit").place([
                    0.0,
                    FLOOR - held.value * per - 1.5,
                    COLUMN,
                    3.0,
                ])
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
                        .place([0.0, real(at) * LINE, COLUMN, TOKEN[1]])
                });
            item("div", "gauge")
                .key(gauge.name)
                .place([LEFT + real(index) * (COLUMN + GAP), 0.0, COLUMN, HIGH])
                .with(
                    cases
                        .into_iter()
                        .chain([
                            item("span", "heading")
                                .key("heading")
                                .text(gauge.name)
                                .place([0.0, TOP - 34.0, COLUMN, 13.0]),
                            item("span", "unit")
                                .key("unit")
                                .text(gauge.unit)
                                .place([0.0, TOP - 21.0, COLUMN, 13.0]),
                        ])
                        .chain(bars)
                        .chain(ticks)
                        .chain([item("div", "values")
                            .key("values")
                            .place([0.0, FLOOR + 8.0, COLUMN, HIGH - FLOOR - 8.0])
                            .with(values)]),
                )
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
    let rules: Vec<Item> = whole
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
            shown("button", id, "rule").text("§").place([
                INSET + real(index) * (RULE + INSET),
                HIGH - RULE - INSET,
                RULE,
                RULE,
            ])
        })
        .collect();
    let drawn: Vec<Item> = bezels
        .into_iter()
        .chain([minutes])
        .chain(arcs)
        .chain(needles)
        .chain(frames)
        .chain(stations)
        .chain(packs)
        .chain(chips)
        .chain(gauges)
        .chain(rules)
        .collect();
    let located = spots(&drawn, whole, [0.0, 0.0]);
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
    let field = item("div", "field")
        .key("field")
        .place(whole_box)
        .with(drawn.into_iter().chain(faults).chain([labels]));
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
    let signs = |id: &str, what: &str| -> Vec<String> {
        read.view
            .actions
            .iter()
            .filter_map(|action| match &action.r#type {
                Type::Sign {
                    claim,
                    machine,
                    exit,
                } if claim.as_str() == id => Some(format!(
                    "{} {} {what}, signed by {}{}",
                    (context.named)(Kind::Machine, machine),
                    if *exit == Exit::Proved {
                        "proved"
                    } else {
                        "did not prove"
                    },
                    (context.named)(Kind::Key, &action.key),
                    if read.view.machines.contains(machine) && read.view.keys.contains(&action.key) {
                        ""
                    } else {
                        ", which this view does not count"
                    }
                )),
                _ => None,
            })
            .collect()
    };
    let sentence = |parts: Vec<String>| match parts.is_empty() {
        true => None,
        false => Some(format!("{}.", upper(&listed(&parts)))),
    };
    let clashes = |id: &str| -> Vec<String> {
        nots(whole)
            .into_iter()
            .filter(|not| {
                born(not)
                    && premises(whole, not)
                        .iter()
                        .any(|premise| premise.as_str() == id)
            })
            .map(|not| {
                let others: Vec<String> = premises(whole, &not)
                    .into_iter()
                    .filter(|other| other.as_str() != id)
                    .collect();
                let live = held(&not)
                    && premises(whole, &not)
                        .iter()
                        .all(|premise| held(premise));
                match (live, held(&not)) {
                    (true, _) => format!(
                        "It cannot be true together with {}, and all of them are accepted \
                         here, so they are in a contradiction: {}.",
                        quotes(&others),
                        listed(&signs(&not, "that they cannot all be true"))
                    ),
                    (false, true) => format!(
                        "It cannot be true together with {}, which are not all accepted here.",
                        quotes(&others)
                    ),
                    (false, false) => format!(
                        "A claim that it cannot be true together with {} waits for a trusted \
                         proof.",
                        quotes(&others)
                    ),
                }
            })
            .collect()
    };
    let stated = |id: &str| -> String {
        let steps: Vec<String> = concluding(whole, id)
            .into_iter()
            .filter(|step| born(step))
            .collect();
        let support = supporting(id);
        let others: Vec<String> = steps
            .iter()
            .filter(|step| Some(*step) != support.as_ref())
            .map(|step| {
                let all = premises(whole, step);
                let missing: Vec<String> = all
                    .iter()
                    .filter(|premise| !held(premise))
                    .cloned()
                    .collect();
                let refused = signs(step, &format!("that it follows from {}", quotes(&all)));
                match (held(step), missing.is_empty(), refused.is_empty()) {
                    (true, false, _) => format!(
                        "A proved step would conclude it from {}, and {} of them {} not \
                         accepted here: {}.",
                        many(all.len(), "claim"),
                        missing.len(),
                        agreeing(missing.len()),
                        quotes(&missing)
                    ),
                    (true, true, _) => format!(
                        "A proved step concludes it from {} that are all accepted here.",
                        many(all.len(), "claim")
                    ),
                    (false, _, false) => format!("{}.", upper(&listed(&refused))),
                    (false, _, true) => format!(
                        "No trusted machine has proved that it follows from {}.",
                        quotes(&all)
                    ),
                }
            })
            .collect();
        let proved = sentence(signs(id, "it"));
        let derived = support.as_ref().map(|step| {
            format!(
                "It follows from the {} below: {}.",
                many(premises(whole, step).len(), "claim"),
                listed(&signs(step, "the step that joins them"))
            )
        });
        let unproved = (born(id) && !held(id) && steps.is_empty() && signs(id, "it").is_empty())
            .then(|| "No machine has proved it here, and no step concludes it.".to_owned());
        let rests = (focus == id && held(id)).then(|| match fall.len() {
            0 => "Nothing else rests on it here.".to_owned(),
            lost => format!(
                "Setting it aside would stop {} being accepted, and a notch marks each where it \
                 is drawn.",
                many(lost, "other claim")
            ),
        });
        std::iter::once(worded(&read.states(id)))
            .chain(proved)
            .chain(derived)
            .chain(others)
            .chain(clashes(id))
            .chain(unproved)
            .chain(rests)
            .collect::<Vec<String>>()
            .join(" ")
    };
    let stepped = |id: &str| -> String {
        let all = premises(whole, id);
        let missing: Vec<String> = all
            .iter()
            .filter(|premise| !held(premise))
            .cloned()
            .collect();
        let carried = match (held(id), missing.is_empty()) {
            (true, true) => format!(
                "Its {} are all accepted here, so it carries {}.",
                many(all.len(), "claim"),
                conclusion(whole, id).map_or_else(String::new, |to| quoted(&to))
            ),
            (_, false) => format!(
                "{} of its {} {} not accepted here: {}.",
                missing.len(),
                many(all.len(), "claim"),
                agreeing(missing.len()),
                quotes(&missing)
            ),
            (false, true) => {
                "Its claims are all accepted here, and no trusted machine has proved the step."
                    .to_owned()
            }
        };
        std::iter::once(worded(&read.states(id)))
            .chain(sentence(signs(id, "the step")))
            .chain([carried])
            .collect::<Vec<String>>()
            .join(" ")
    };
    let opposed = |id: &str| -> String {
        let all = premises(whole, id);
        let missing = all.iter().filter(|premise| !held(premise)).count();
        let state = match (held(id), missing) {
            (true, 0) => "All of them are accepted here, so they are in a contradiction: set one \
                          aside, or stop trusting what proves one, to end it."
                .to_owned(),
            (true, lost) => format!(
                "{lost} of them {} not accepted here, so they are in no contradiction.",
                agreeing(lost)
            ),
            (false, _) => {
                "No trusted machine has proved here that they cannot all be true.".to_owned()
            }
        };
        std::iter::once(worded(&read.states(id)))
            .chain(sentence(signs(id, "that they cannot all be true")))
            .chain([state])
            .collect::<Vec<String>>()
            .join(" ")
    };
    let heading = subject.as_ref().map_or_else(
        || "Press a part of the drone, a figure, or a limit to see why it stands here.".to_owned(),
        |id| format!("{} {}", glyph(&read.states(id)), said(id)),
    );
    let verdict = subject.as_ref().map_or_else(String::new, |id| match shape(whole, id) {
        Some(Shape::Statement) => stated(id),
        Some(Shape::Step) => stepped(id),
        Some(Shape::Not) => opposed(id),
        None => String::new(),
    });
    let given: Vec<Item> = span
        .iter()
        .flat_map(|step| premises(whole, step))
        .map(|premise| {
            shown("button", &premise, "given").text(&format!(
                "{} {}",
                glyph(&read.states(&premise)),
                (context.reading)(&premise)
            ))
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
    Ok(item("div", "craft").with([
        field,
        item("div", "card").key("card").with(card),
        item("p", "title").key("title").text(&heading),
        item("p", "verdict").key("verdict").text(&verdict),
        item("div", "premises").key("premises").with(given),
        item("div", "acts").key("acts").with(acts),
        item("p", "legend").key("legend").text(LEGEND),
    ]))
}
