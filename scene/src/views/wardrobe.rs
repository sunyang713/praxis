use crate::draw::{Item, item, real};
use crate::views::{Applies, Context, Relations, Surface};
use crate::world::Mark;
use praxis_log::{Type, View};
use std::collections::{BTreeMap, BTreeSet};

pub const VIEW: Surface = Surface {
    name: "wardrobe",
    sheet: include_str!("wardrobe.css"),
    applies,
    draw,
};

const NAMES: [&str; 5] = ["date", "temp", "layer", "warmth", "formality"];

const VOCABULARY: [&str; 19] = [
    "date", "temp", "rain", "wind", "sun", "formal", "sport", "outdoor", "laundry", "layer",
    "warmth", "water", "formality", "colour", "clean", "wants", "top", "bottom", "shoes",
];

const SKIES: [&str; 3] = ["rain", "wind", "sun"];

const APPOINTMENTS: [&str; 3] = ["formal", "sport", "outdoor"];

const FACTS: [&str; 6] = ["layer", "warmth", "water", "formality", "colour", "clean"];

const TONES: [(&str, usize); 4] = [
    ("contradiction", 4),
    ("contested", 3),
    ("aside", 2),
    ("open", 1),
];

const LINES: [&str; 5] = ["live", "open", "aside", "contested", "contradiction"];

const SHORT: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];

const LONG: [&str; 7] = [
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

const COLUMN: f64 = 80.0;

const LEFT: f64 = 6.0;

const LABEL: f64 = 18.0;

const CURVE: [f64; 2] = [42.0, 116.0];

const FIGURES: f64 = 182.0;

const FIGURE: [f64; 2] = [44.0, 126.0];

const RULES: f64 = 320.0;

const TAB: f64 = 22.0;

const ROOM: f64 = 352.0;

const TAG: [f64; 2] = [70.0, 64.0];

const STAND: f64 = 382.0;

const HAMPER: [f64; 4] = [494.0, 86.0, 72.0, 122.0];

const HIGH: f64 = 568.0;

const LEGEND: &str = "The band at the top is the week's sky, read from the forecasts: a dot for \
                      each reading of the temperature on a line through the day, streaks for the \
                      rain, strokes for the wind, a disc as wide as the hours of sun, and a flag \
                      at the hour of each appointment. Under each day stands the wearer in the \
                      pieces that the store holds for that day, each drawn from its garment's \
                      facts: sleeves and knit lines for warmth, a collar for formality, a tall \
                      shoe that keeps water out. A solid outline is derived, a dashed one is \
                      written and not yet accepted, a dotted one is set aside, a dashed outline \
                      with a half fill is contested, and a heavy outline is in a contradiction, \
                      which the mark ⊥ names. A diamond marks a wish, and a piece that a wish \
                      chose. The tabs are the rules. Below, each garment hangs on the rail over \
                      its label: its warmth in bars, a drop that is solid when it keeps water \
                      out, its formality in ticks, a dot that is solid when it is clean, and its \
                      colour by name. On the day in focus a garment moves onto the wearer when \
                      worn, and into the basket when worn since the last laundry. With a piece in \
                      focus, a ring marks each statement that its step rests on, and a thread \
                      runs to it from each one in the sky or on a day.";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Slot {
    Top,
    Bottom,
    Shoes,
}

const SLOTS: [Slot; 3] = [Slot::Top, Slot::Bottom, Slot::Shoes];

impl Slot {
    fn piece(self) -> &'static str {
        match self {
            Self::Top => "top",
            Self::Bottom => "bottom",
            Self::Shoes => "shoes",
        }
    }

    fn layer(self) -> &'static str {
        match self {
            Self::Top => "torso",
            Self::Bottom => "legs",
            Self::Shoes => "feet",
        }
    }

    fn row(self) -> f64 {
        match self {
            Self::Top => 0.0,
            Self::Bottom => 1.0,
            Self::Shoes => 2.0,
        }
    }

    fn figure(self) -> [f64; 4] {
        match self {
            Self::Top => [6.0, 16.0, 32.0, 36.0],
            Self::Bottom => [8.0, 52.0, 28.0, 54.0],
            Self::Shoes => [4.0, 108.0, 36.0, 16.0],
        }
    }

    fn stand(self) -> [f64; 4] {
        match self {
            Self::Top => [STAND + 20.0, 24.0, 68.0, 58.0],
            Self::Bottom => [STAND + 24.0, 84.0, 60.0, 82.0],
            Self::Shoes => [STAND + 18.0, 168.0, 72.0, 28.0],
        }
    }
}

struct Dated {
    claim: String,
    day: u32,
    value: i32,
    hour: u32,
}

struct Worn {
    claim: String,
    day: u32,
    slot: Slot,
    garment: String,
}

struct Garment {
    name: String,
    slot: Slot,
    facts: BTreeMap<&'static str, (String, String)>,
}

struct Week {
    days: Vec<(u32, String, u32)>,
    temps: Vec<Dated>,
    skies: Vec<(&'static str, Dated)>,
    events: Vec<(&'static str, Dated)>,
    laundry: Vec<Dated>,
    wishes: Vec<Dated>,
    pieces: Vec<Worn>,
    garments: Vec<Garment>,
    rules: Vec<String>,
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

fn pairs(view: &View, name: &str) -> BTreeMap<String, String> {
    view.relations
        .get(name)
        .into_iter()
        .flatten()
        .map(|(claim, value)| (claim.clone(), value.clone()))
        .collect()
}

fn whole(value: &str) -> Option<u32> {
    value.trim().parse().ok()
}

fn degrees(value: &str) -> Option<i32> {
    let text = value.trim();
    text.parse().ok().or_else(|| {
        text.strip_prefix("(-")
            .and_then(|rest| rest.strip_suffix(')'))
            .and_then(|inner| inner.trim().parse::<i32>().ok())
            .map(|magnitude| -magnitude)
    })
}

fn rank(numbers: &BTreeMap<String, usize>, id: &str) -> usize {
    numbers.get(id).copied().unwrap_or(usize::MAX)
}

fn sorted<T>(numbers: &BTreeMap<String, usize>, items: Vec<(String, T)>) -> Vec<T> {
    items
        .into_iter()
        .map(|(claim, value)| ((rank(numbers, &claim), claim), value))
        .collect::<BTreeMap<(usize, String), T>>()
        .into_values()
        .collect()
}

fn ordered<'a>(
    numbers: &BTreeMap<String, usize>,
    ids: impl IntoIterator<Item = &'a String>,
) -> Vec<&'a String> {
    ids.into_iter()
        .map(|id| (rank(numbers, id), id))
        .collect::<BTreeSet<(usize, &String)>>()
        .into_iter()
        .map(|(_, id)| id)
        .collect()
}

fn timed(
    view: &View,
    numbers: &BTreeMap<String, usize>,
    name: &str,
    hourly: Option<&str>,
) -> Vec<Dated> {
    let (values, days) = (pairs(view, name), pairs(view, &format!("{name}-1")));
    let hours = hourly.map_or_else(BTreeMap::new, |second| pairs(view, second));
    sorted(
        numbers,
        values
            .into_iter()
            .filter_map(|(claim, value)| {
                Some((
                    claim.clone(),
                    Dated {
                        day: whole(days.get(&claim)?)?,
                        value: degrees(&value)?,
                        hour: hours.get(&claim).and_then(|hour| whole(hour)).unwrap_or(12),
                        claim,
                    },
                ))
            })
            .collect(),
    )
}

fn gather(view: &View, numbers: &BTreeMap<String, usize>) -> Week {
    let (dayed, dates) = (pairs(view, "date-1"), pairs(view, "date"));
    let days: Vec<(u32, String, u32)> = dayed
        .iter()
        .filter_map(|(claim, day)| Some((whole(day)?, (claim.clone(), whole(dates.get(claim)?)?))))
        .collect::<BTreeMap<u32, (String, u32)>>()
        .into_iter()
        .map(|(day, (claim, date))| (day, claim, date))
        .collect();
    let pieces = sorted(
        numbers,
        SLOTS
            .iter()
            .flat_map(|slot| {
                let (garments, when) = (
                    pairs(view, slot.piece()),
                    pairs(view, &format!("{}-1", slot.piece())),
                );
                let slot = *slot;
                garments.into_iter().filter_map(move |(claim, garment)| {
                    Some((
                        claim.clone(),
                        Worn {
                            day: whole(when.get(&claim)?)?,
                            slot,
                            garment,
                            claim,
                        },
                    ))
                })
            })
            .collect(),
    );
    let facts: Vec<(String, &'static str, String, String)> = FACTS
        .iter()
        .flat_map(|fact| {
            let (values, owners) = (pairs(view, fact), pairs(view, &format!("{fact}-1")));
            let fact = *fact;
            values.into_iter().filter_map(move |(claim, value)| {
                Some((owners.get(&claim)?.clone(), fact, claim, value))
            })
        })
        .collect();
    let (layers, owners) = (pairs(view, "layer"), pairs(view, "layer-1"));
    let garments = sorted(
        numbers,
        layers
            .iter()
            .filter_map(|(claim, layer)| {
                let name = owners.get(claim)?.clone();
                let slot = SLOTS
                    .iter()
                    .copied()
                    .find(|slot| slot.layer() == layer.as_str())?;
                Some((
                    claim.clone(),
                    Garment {
                        facts: facts
                            .iter()
                            .filter(|(owner, ..)| *owner == name)
                            .map(|(_, fact, claim, value)| (*fact, (claim.clone(), value.clone())))
                            .collect(),
                        name,
                        slot,
                    },
                ))
            })
            .collect(),
    );
    let worded: BTreeSet<&String> = VOCABULARY
        .iter()
        .flat_map(|name| {
            view.relations
                .get(*name)
                .into_iter()
                .flatten()
                .map(|(claim, _)| claim)
        })
        .collect();
    let rules: Vec<String> = sorted(
        numbers,
        view.relations
            .get("uses")
            .into_iter()
            .flatten()
            .map(|(claim, _)| claim)
            .filter(|claim| {
                !worded.contains(claim)
                    && view
                        .claims
                        .get(*claim)
                        .is_some_and(|entry| entry.premises.is_empty())
            })
            .collect::<BTreeSet<&String>>()
            .into_iter()
            .map(|claim| (claim.clone(), claim.clone()))
            .collect(),
    );
    let wanted = pairs(view, "wants-1");
    Week {
        temps: timed(view, numbers, "temp", Some("temp-2")),
        skies: SKIES
            .iter()
            .flat_map(|name| {
                let name = *name;
                timed(view, numbers, name, None)
                    .into_iter()
                    .map(move |reading| (name, reading))
            })
            .collect(),
        events: APPOINTMENTS
            .iter()
            .flat_map(|name| {
                let name = *name;
                timed(view, numbers, name, None)
                    .into_iter()
                    .map(move |at| (name, at))
            })
            .collect(),
        laundry: sorted(
            numbers,
            pairs(view, "laundry")
                .into_iter()
                .filter_map(|(claim, day)| {
                    Some((
                        claim.clone(),
                        Dated {
                            day: whole(&day)?,
                            value: 0,
                            hour: 21,
                            claim,
                        },
                    ))
                })
                .collect(),
        ),
        wishes: sorted(
            numbers,
            wanted
                .into_iter()
                .filter_map(|(claim, day)| {
                    Some((
                        claim.clone(),
                        Dated {
                            day: whole(&day)?,
                            value: 0,
                            hour: 12,
                            claim,
                        },
                    ))
                })
                .collect(),
        ),
        days,
        pieces,
        garments,
        rules,
    }
}

fn weekday(date: u32) -> usize {
    let (year, month, day) = (date / 10_000, date / 100 % 100, date % 100);
    let index = usize::try_from(month.saturating_sub(1)).unwrap_or(0);
    let shifted = if month < 3 {
        year.saturating_sub(1)
    } else {
        year
    };
    usize::try_from(
        (shifted + shifted / 4 - shifted / 100
            + shifted / 400
            + SHIFTS.get(index).copied().unwrap_or(0)
            + day)
            % 7,
    )
    .unwrap_or(0)
}

fn spoken(date: u32) -> String {
    let month = usize::try_from((date / 100 % 100).saturating_sub(1)).unwrap_or(0);
    format!(
        "{} {} {} {}",
        LONG.get(weekday(date)).copied().unwrap_or_default(),
        date % 100,
        MONTHS.get(month).copied().unwrap_or_default(),
        date / 10_000
    )
}

fn short(date: u32) -> String {
    format!(
        "{} {}",
        SHORT.get(weekday(date)).copied().unwrap_or_default(),
        date % 100
    )
}

fn called(garment: &str) -> String {
    garment.replace('-', " ")
}

fn counted(count: usize, one: &str, many: &str) -> String {
    format!("{count} {}", if count == 1 { one } else { many })
}

fn listed(words: &[String]) -> String {
    match words {
        [] => String::new(),
        [only] => only.clone(),
        [first, second] => format!("{first} and {second}"),
        [rest @ .., last] => format!("{}, and {last}", rest.join(", ")),
    }
}

fn centre(place: [f64; 4]) -> [f64; 2] {
    let [x, y, w, h] = place;
    [x + w / 2.0, y + h / 2.0]
}

fn unplaced(drawn: Item) -> Item {
    Item {
        place: None,
        ..drawn
    }
}

fn draw(context: &Context<'_>) -> Result<Item, String> {
    let end = &context.end.view;
    let read = context.read;
    let numbers = &context.whole.numbers;
    let week = gather(end, numbers);
    let present = |id: &String| read.view.claims.contains_key(id);
    let held = |id: &String| read.accepted.contains(id);
    let index: BTreeMap<u32, usize> = week
        .days
        .iter()
        .enumerate()
        .map(|(at, (day, ..))| (*day, at))
        .collect();
    let column = |day: u32| LEFT + real(index.get(&day).copied().unwrap_or(0)) * COLUMN;
    let across = |day: u32, hour: u32| {
        column(day) + 6.0 + (f64::from(hour.clamp(6, 22)) - 6.0) / 16.0 * (COLUMN - 12.0)
    };
    let wide = real(week.days.len().max(1)) * COLUMN;
    let span = LEFT * 2.0 + wide;
    let (coldest, warmest) = week
        .temps
        .iter()
        .fold((i32::MAX, i32::MIN), |(low, high), reading| {
            (low.min(reading.value), high.max(reading.value))
        });
    let (low, high) = if coldest > warmest {
        (0.0, 20.0)
    } else {
        (f64::from(coldest) - 1.0, f64::from(warmest) + 1.0)
    };
    let height =
        |value: i32| CURVE[0] + (high - f64::from(value)) / (high - low) * (CURVE[1] - CURVE[0]);
    let focus = (context.id)(&context.state.focus);
    let now: Option<String> = read.view.actions.last().map(|action| match &action.r#type {
        Type::Claim { claim } | Type::Sign { claim, .. } => claim.clone(),
    });
    let concluded = |id: &String| -> Option<String> {
        end.claims
            .get(id)
            .filter(|entry| !entry.premises.is_empty())
            .and_then(|entry| entry.conclusion.clone())
    };
    let picked: Option<String> = Some(focus.clone())
        .filter(|claim| end.claims.contains_key(claim))
        .or_else(|| now.clone().filter(|claim| end.claims.contains_key(claim)));
    let statement: Option<String> = picked
        .as_ref()
        .map(|claim| concluded(claim).unwrap_or_else(|| claim.clone()));
    let worn: BTreeMap<&String, &Worn> = week
        .pieces
        .iter()
        .map(|piece| (&piece.claim, piece))
        .collect();
    let subject: Option<&Worn> = statement.as_ref().and_then(|id| worn.get(id).copied());
    let supported = |step: &String| {
        read.accepted.contains(step)
            && end
                .claims
                .get(step)
                .is_some_and(|entry| entry.premises.is_subset(&read.accepted))
    };
    let step_of = |piece: &String| -> Option<String> {
        let steps: Vec<&String> = ordered(
            numbers,
            end.conclusion
                .iter()
                .filter(|(step, concluding)| concluding == piece && present(step))
                .map(|(step, _)| step),
        );
        picked
            .clone()
            .filter(|claim| concluded(claim).as_ref() == Some(piece) && present(claim))
            .or_else(|| {
                steps
                    .iter()
                    .find(|step| supported(step))
                    .or_else(|| steps.first())
                    .map(|step| (*step).clone())
            })
    };
    let not: Option<String> = picked.clone().filter(|claim| {
        end.claims
            .get(claim)
            .is_some_and(|entry| !entry.premises.is_empty() && entry.conclusion.is_none())
    });
    let reason: Option<String> = subject
        .and_then(|piece| step_of(&piece.claim))
        .or_else(|| not.clone());
    let premises: BTreeSet<String> = reason
        .as_ref()
        .and_then(|claim| end.claims.get(claim))
        .map(|entry| entry.premises.clone())
        .unwrap_or_default();
    let dayed: BTreeMap<&String, u32> = week
        .pieces
        .iter()
        .map(|piece| (&piece.claim, piece.day))
        .chain(week.temps.iter().map(|reading| (&reading.claim, reading.day)))
        .chain(week.skies.iter().map(|(_, reading)| (&reading.claim, reading.day)))
        .chain(week.events.iter().map(|(_, at)| (&at.claim, at.day)))
        .chain(week.wishes.iter().map(|at| (&at.claim, at.day)))
        .chain(week.days.iter().map(|(day, claim, _)| (claim, *day)))
        .collect();
    let day_of = |id: &String| -> Option<u32> {
        dayed
            .get(id)
            .copied()
            .or_else(|| concluded(id).and_then(|stated| dayed.get(&stated).copied()))
    };
    let first = week.days.first().map_or(1, |(day, ..)| *day);
    let today: u32 = subject
        .map(|piece| piece.day)
        .or_else(|| {
            not.as_ref().and_then(|_| {
                premises
                    .iter()
                    .filter_map(|id| dayed.get(id).copied())
                    .min()
            })
        })
        .or_else(|| picked.as_ref().and_then(&day_of))
        .or_else(|| now.as_ref().and_then(day_of))
        .unwrap_or(first);
    let date_of = |day: u32| {
        week.days
            .iter()
            .find(|(held_day, ..)| *held_day == day)
            .map_or(0, |(_, _, date)| *date)
    };
    let answer: BTreeSet<String> = if context.state.q.trim().is_empty() {
        BTreeSet::new()
    } else {
        (context.query)(&context.state.q)
            .unwrap_or_default()
            .into_iter()
            .collect()
    };
    let goals: BTreeSet<String> = read.view.sets.get("goals").cloned().unwrap_or_default();
    let current: Option<String> = now
        .as_ref()
        .map(|claim| concluded(claim).unwrap_or_else(|| claim.clone()));
    let flags = |id: &String| -> Vec<&'static str> {
        [
            premises.contains(id).then_some("premise"),
            (focus == *id).then_some("focus"),
            (statement.as_ref() == Some(id) || reason.as_ref() == Some(id)).then_some("subject"),
            (current.as_ref() == Some(id)).then_some("now"),
            answer.contains(id).then_some("hit"),
            goals.contains(id).then_some("goal"),
        ]
        .into_iter()
        .flatten()
        .collect()
    };
    let worded = |id: &String| -> String {
        let states = read.states(id);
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
    };
    let titled = |id: &String| format!("{} {}", (context.reading)(id), worded(id));
    let classed = |kind: &str, id: &String| -> String {
        std::iter::once(kind.to_owned())
            .chain(read.states(id).into_iter().map(str::to_owned))
            .chain(flags(id).into_iter().map(str::to_owned))
            .collect::<Vec<String>>()
            .join(" ")
    };
    let claimed = |tag: &'static str, kind: &str, id: &String, place: [f64; 4]| -> Item {
        item(tag, &classed(kind, id))
            .key(id)
            .title(&titled(id))
            .to(&(context.to)(&format!("focus {}", (context.label)(id))))
            .place(place)
    };
    let point =
        |reading: &Dated| -> [f64; 2] { [across(reading.day, reading.hour), height(reading.value)] };
    let readings: Vec<Item> = week
        .temps
        .iter()
        .map(|reading| {
            let [x, y] = point(reading);
            claimed("button", "reading", &reading.claim, [x - 5.0, y - 5.0, 10.0, 10.0])
        })
        .collect();
    let shown: Vec<&Dated> = week
        .temps
        .iter()
        .filter(|reading| present(&reading.claim))
        .collect();
    let moment = |reading: &Dated| {
        (
            index.get(&reading.day).copied().unwrap_or(0),
            reading.hour,
        )
    };
    let moments: Vec<(usize, u32)> = shown
        .iter()
        .map(|reading| moment(reading))
        .collect::<BTreeSet<(usize, u32)>>()
        .into_iter()
        .collect();
    let tone = |id: &String| -> usize {
        let states = read.states(id);
        TONES
            .iter()
            .find(|(state, _)| states.contains(state))
            .map_or(0, |(_, tone)| *tone)
    };
    let at_moment = |at: &(usize, u32)| -> Vec<&Dated> {
        shown
            .iter()
            .copied()
            .filter(|reading| moment(reading) == *at)
            .collect()
    };
    let segments: Vec<Item> = moments
        .windows(2)
        .flat_map(|pair| {
            let froms = pair.first().map_or_else(Vec::new, &at_moment);
            let tos = pair.get(1).map_or_else(Vec::new, &at_moment);
            froms
                .into_iter()
                .flat_map(|from| tos.iter().map(move |to| (from, *to)))
                .collect::<Vec<(&Dated, &Dated)>>()
        })
        .map(|(from, to)| {
            let ([x1, y1], [x2, y2]) = (point(from), point(to));
            let kind = LINES
                .get(tone(&from.claim).max(tone(&to.claim)))
                .copied()
                .unwrap_or("open");
            item("line", &format!("segment {kind}"))
                .key(&format!("segment {} {}", from.claim, to.claim))
                .place([x1, y1, x2, y2])
        })
        .collect();
    let sky_place = |kind: &str, reading: &Dated| -> [f64; 4] {
        let x = column(reading.day);
        let wide = 6.0 + 2.0 * f64::from(reading.value.clamp(0, 8));
        match kind {
            "rain" => [x + 8.0, 140.0, COLUMN - 16.0, 26.0],
            "wind" => [x + 4.0, 22.0, 36.0, 10.0],
            _ => [x + COLUMN - 4.0 - wide, 20.0, wide, wide],
        }
    };
    let skies: Vec<Item> = week
        .skies
        .iter()
        .map(|(kind, reading)| {
            let count = usize::try_from(reading.value.max(0)).unwrap_or(0);
            let marks: Vec<Item> = match *kind {
                "rain" => (0..count.div_ceil(2).min(8))
                    .map(|at| {
                        item("span", "drop").place([
                            3.0 + real(at) * 7.5,
                            real(at % 2) * 6.0,
                            2.0,
                            14.0,
                        ])
                    })
                    .collect(),
                "wind" => (0..(count / 10).min(5))
                    .map(|at| {
                        item("span", "gust").place([real(at) * 7.0, real(at % 2) * 4.0, 6.0, 2.0])
                    })
                    .collect(),
                _ => Vec::new(),
            };
            claimed("button", kind, &reading.claim, sky_place(kind, reading)).with(marks)
        })
        .collect();
    let late = |at: &Dated| u32::try_from(at.value).unwrap_or(12) >= 15;
    let event_place = |at: &Dated| -> [f64; 4] {
        let x = across(at.day, u32::try_from(at.value).unwrap_or(12));
        if late(at) {
            [x - 43.0, 122.0, 44.0, 14.0]
        } else {
            [x - 1.0, 122.0, 44.0, 14.0]
        }
    };
    let flagged: Vec<Item> = week
        .events
        .iter()
        .map(|(kind, at)| {
            let side = if late(at) { " late" } else { "" };
            claimed(
                "button",
                &format!("event {kind}{side}"),
                &at.claim,
                event_place(at),
            )
            .text(kind)
        })
        .collect();
    let date_place = |day: u32| -> [f64; 4] { [column(day), 0.0, COLUMN, LABEL] };
    let labels: Vec<Item> = week
        .days
        .iter()
        .map(|(day, claim, date)| {
            claimed("button", "date", claim, date_place(*day)).text(&short(*date))
        })
        .collect();
    let wish_place = |at: &Dated| -> [f64; 4] {
        [
            column(at.day) + COLUMN / 2.0 + 12.0,
            FIGURES - 2.0,
            10.0,
            10.0,
        ]
    };
    let wished: Vec<Item> = week
        .wishes
        .iter()
        .map(|at| claimed("button", "wish", &at.claim, wish_place(at)))
        .collect();
    let laundry_place = |at: &Dated| -> [f64; 4] {
        [
            column(at.day) + COLUMN,
            LABEL,
            8.0,
            FIGURES + FIGURE[1] - LABEL,
        ]
    };
    let laundered: Vec<Item> = week
        .laundry
        .iter()
        .map(|at| {
            claimed("button", "laundry", &at.claim, laundry_place(at))
                .with([item("span", "label").text("laundry")])
        })
        .collect();
    let on = |day: u32, slot: Slot| -> Vec<&Worn> {
        week.pieces
            .iter()
            .filter(|piece| piece.day == day && piece.slot == slot && present(&piece.claim))
            .collect()
    };
    let figure_origin =
        |day: u32| -> [f64; 2] { [column(day) + (COLUMN - FIGURE[0]) / 2.0, FIGURES] };
    let piece_place = |piece: &Worn| -> Option<[f64; 4]> {
        let standing = on(piece.day, piece.slot);
        let at = standing
            .iter()
            .position(|other| other.claim == piece.claim)?;
        let [x, y, w, h] = piece.slot.figure();
        let part = w / real(standing.len());
        Some([x + real(at) * part, y, part, h])
    };
    let garments: BTreeMap<&String, &Garment> = week
        .garments
        .iter()
        .map(|garment| (&garment.name, garment))
        .collect();
    let measure = |garment: &Garment, fact: &str| -> i32 {
        garment
            .facts
            .get(fact)
            .and_then(|(_, value)| degrees(value))
            .unwrap_or(0)
    };
    let cloth = |garment: &Garment| -> (String, Vec<Item>) {
        let warmth = measure(garment, "warmth").clamp(0, 4);
        let parts: &[&str] = match garment.slot {
            Slot::Top => &["body", "sleeve left", "sleeve right", "collar"],
            Slot::Bottom => &["waist", "leg left", "leg right"],
            Slot::Shoes => &["shoe left", "shoe right"],
        };
        let knits = (0..usize::try_from(warmth).unwrap_or(0))
            .filter(|_| garment.slot != Slot::Shoes)
            .map(|at| item("span", &format!("knit k{at}")));
        (
            format!(
                "{} w{warmth} r{} f{}",
                garment.slot.layer(),
                measure(garment, "water").clamp(0, 1),
                measure(garment, "formality").clamp(0, 3)
            ),
            parts
                .iter()
                .map(|part| item("span", part))
                .chain(knits)
                .collect(),
        )
    };
    let wishful: BTreeSet<&String> = week.wishes.iter().map(|at| &at.claim).collect();
    let chosen = |piece: &Worn| -> bool {
        step_of(&piece.claim)
            .and_then(|step| {
                end.claims.get(&step).map(|entry| {
                    entry
                        .premises
                        .iter()
                        .any(|premise| wishful.contains(premise))
                })
            })
            .unwrap_or(false)
    };
    let dressed = |piece: &Worn, place: [f64; 4]| -> Item {
        let (classes, parts) = garments.get(&piece.garment).map_or_else(
            || (piece.slot.layer().to_owned(), Vec::new()),
            |garment| cloth(garment),
        );
        let wished_for = chosen(piece);
        claimed(
            "button",
            &format!(
                "piece {classes}{}",
                if wished_for { " chosen" } else { "" }
            ),
            &piece.claim,
            place,
        )
        .with(
            parts
                .into_iter()
                .chain(wished_for.then(|| item("span", "pin"))),
        )
    };
    let cover =
        |piece: &Worn| -> Item { unplaced(claimed("button", "piece cover", &piece.claim, [0.0; 4])) };
    let figures: Vec<Item> = week
        .days
        .iter()
        .map(|(day, ..)| {
            let [x, y] = figure_origin(*day);
            let parts: Vec<Item> = SLOTS
                .iter()
                .flat_map(|slot| {
                    let standing = on(*day, *slot);
                    if standing.is_empty() {
                        vec![
                            item("span", &format!("empty {}", slot.layer()))
                                .key(&format!("empty {}", slot.piece()))
                                .place(slot.figure()),
                        ]
                    } else {
                        standing
                            .iter()
                            .filter_map(|piece| piece_place(piece).map(|place| dressed(piece, place)))
                            .collect()
                    }
                })
                .collect();
            item(
                "div",
                if *day == today {
                    "figure today"
                } else {
                    "figure"
                },
            )
            .key(&format!("figure {day}"))
            .place([x, y, FIGURE[0], FIGURE[1]])
            .with(
                std::iter::once(item("span", "head").key("head").place([15.0, 0.0, 14.0, 14.0]))
                    .chain(parts),
            )
        })
        .collect();
    let nots: Vec<Item> = ordered(
        numbers,
        end.claims
            .iter()
            .filter(|(_, entry)| !entry.premises.is_empty() && entry.conclusion.is_none())
            .map(|(id, _)| id),
    )
    .into_iter()
    .enumerate()
    .map(|(at, id)| {
        let premised: BTreeSet<String> = end
            .claims
            .get(id)
            .map(|entry| entry.premises.clone())
            .unwrap_or_default();
        let day = premised
            .iter()
            .filter_map(|premise| dayed.get(premise).copied())
            .min()
            .unwrap_or(first);
        let clash = read.accepted.contains(id) && premised.is_subset(&read.accepted);
        let said: Vec<String> = ordered(numbers, premised.iter())
            .into_iter()
            .map(|premise| (context.reading)(premise))
            .collect();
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
            "These {} statements cannot all be true{}: {}",
            said.len(),
            if clash {
                ", and all of them are accepted here, so they are in a contradiction"
            } else {
                ""
            },
            said.join(" ")
        ))
        .to(&(context.to)(&format!("focus {}", (context.label)(id))))
        .place([column(day) + 2.0 + real(at) * 14.0, FIGURES, 12.0, 14.0])
    })
    .collect();
    let tab = wide / real(week.rules.len().max(1));
    let rules: Vec<Item> = week
        .rules
        .iter()
        .enumerate()
        .map(|(at, id)| {
            let reading = (context.reading)(id);
            let short = reading.split(':').next().unwrap_or_default().trim().to_owned();
            claimed(
                "button",
                "rule",
                id,
                [LEFT + real(at) * tab, RULES, tab - 2.0, TAB],
            )
            .text(&short)
        })
        .collect();
    let slotted: BTreeMap<&String, usize> = SLOTS
        .iter()
        .flat_map(|slot| {
            let slot = *slot;
            week.garments
                .iter()
                .filter(move |garment| garment.slot == slot)
                .enumerate()
                .map(|(at, garment)| (&garment.name, at))
        })
        .collect();
    let tag_at = |garment: &Garment| -> [f64; 2] {
        [
            LEFT + real(slotted.get(&garment.name).copied().unwrap_or(0)) * (TAG[0] + 4.0),
            ROOM + garment.slot.row() * (TAG[1] + 4.0),
        ]
    };
    let fact = |garment: &Garment,
                name: &str,
                place: [f64; 4],
                marks: Vec<Item>,
                text: &str,
                extra: &str|
     -> Option<Item> {
        garment.facts.get(name).map(|(claim, _)| {
            claimed("button", &format!("fact {name}{extra}"), claim, place)
                .text(text)
                .with(marks)
        })
    };
    let tags: Vec<Item> = week
        .garments
        .iter()
        .map(|garment| {
            let [x, y] = tag_at(garment);
            let warmth = usize::try_from(measure(garment, "warmth").clamp(0, 4)).unwrap_or(0);
            let formal = usize::try_from(measure(garment, "formality").clamp(0, 3)).unwrap_or(0);
            let wet = if measure(garment, "water") > 0 {
                " keeps"
            } else {
                " lets"
            };
            let washed = if garment
                .facts
                .get("clean")
                .is_some_and(|(_, value)| value == "false")
            {
                " dirty"
            } else {
                " washed"
            };
            let colour = garment
                .facts
                .get("colour")
                .map_or_else(String::new, |(_, value)| value.clone());
            let row = [
                fact(
                    garment,
                    "layer",
                    [0.0, 38.0, TAG[0], 13.0],
                    Vec::new(),
                    &called(&garment.name),
                    "",
                ),
                fact(
                    garment,
                    "colour",
                    [0.0, 51.0, 30.0, 12.0],
                    Vec::new(),
                    &colour,
                    "",
                ),
                fact(
                    garment,
                    "warmth",
                    [32.0, 51.0, 12.0, 12.0],
                    (0..warmth)
                        .map(|at| item("span", "bar").place([real(at) * 3.0, 1.0, 2.0, 10.0]))
                        .collect(),
                    "",
                    "",
                ),
                fact(garment, "water", [47.0, 53.0, 7.0, 7.0], Vec::new(), "", wet),
                fact(
                    garment,
                    "formality",
                    [56.0, 51.0, 7.0, 12.0],
                    (0..formal)
                        .map(|at| item("span", "tick").place([0.0, 1.0 + real(at) * 4.0, 7.0, 2.0]))
                        .collect(),
                    "",
                    "",
                ),
                fact(garment, "clean", [64.0, 54.0, 6.0, 6.0], Vec::new(), "", washed),
            ];
            item("div", &format!("tag {}", garment.slot.layer()))
                .key(&format!("tag {}", garment.name))
                .place([x, y, TAG[0], TAG[1]])
                .with(row.into_iter().flatten())
        })
        .collect();
    let laundry_day: Option<u32> = week
        .laundry
        .iter()
        .find(|at| held(&at.claim))
        .map(|at| at.day);
    let washed_between = |earlier: u32, later: u32| {
        laundry_day.is_some_and(|evening| earlier <= evening && evening < later)
    };
    let dirty = |garment: &Garment| -> bool {
        garment.slot != Slot::Shoes
            && (week.pieces.iter().any(|piece| {
                piece.garment == garment.name
                    && held(&piece.claim)
                    && piece.day < today
                    && !washed_between(piece.day, today)
            }) || garment.facts.get("clean").is_some_and(|(claim, value)| {
                value == "false"
                    && held(claim)
                    && laundry_day.is_none_or(|evening| today <= evening)
            }))
    };
    let resting = |garment: &Garment| -> bool {
        garment.slot == Slot::Shoes
            && today.checked_sub(1).is_some_and(|yesterday| {
                week.pieces.iter().any(|piece| {
                    piece.garment == garment.name && piece.day == yesterday && held(&piece.claim)
                })
            })
    };
    let stand: BTreeMap<&String, (usize, usize)> = SLOTS
        .iter()
        .flat_map(|slot| {
            let standing = on(today, *slot);
            let count = standing.len();
            standing
                .into_iter()
                .enumerate()
                .map(move |(at, piece)| (&piece.garment, (at, count)))
        })
        .collect();
    let basket: Vec<&String> = week
        .garments
        .iter()
        .filter(|garment| !stand.contains_key(&garment.name) && dirty(garment))
        .map(|garment| &garment.name)
        .collect();
    let spoken_today = spoken(date_of(today));
    let tokens: Vec<Item> = week
        .garments
        .iter()
        .map(|garment| {
            let [x, y] = tag_at(garment);
            let home = [x + 12.0, y + 2.0, 46.0, 34.0];
            let (place, whereabouts, said) = match (
                stand.get(&garment.name),
                basket.iter().position(|name| **name == garment.name),
            ) {
                (Some((at, count)), _) => {
                    let [sx, sy, sw, sh] = garment.slot.stand();
                    let part = sw / real((*count).max(1));
                    (
                        [LEFT + sx + real(*at) * part, ROOM + sy, part, sh],
                        "worn",
                        "worn",
                    )
                }
                (None, Some(at)) => (
                    [
                        LEFT + HAMPER[0] + 4.0 + real(at % 2) * 34.0,
                        ROOM + HAMPER[1] + 16.0 + real(at / 2) * 20.0,
                        30.0,
                        18.0,
                    ],
                    "washing",
                    "in the laundry basket",
                ),
                (None, None) if resting(garment) => (home, "resting", "resting after a day's wear"),
                (None, None) => (home, "hanging", "on the rail"),
            };
            let (classes, parts) = cloth(garment);
            let covers = on(today, garment.slot)
                .into_iter()
                .filter(|piece| piece.garment == garment.name)
                .map(&cover);
            item("div", &format!("token {classes} {whereabouts}"))
                .key(&format!("garment {}", garment.name))
                .title(&format!(
                    "The {}, {said} on {spoken_today}",
                    called(&garment.name)
                ))
                .place(place)
                .with(parts.into_iter().chain(covers))
        })
        .collect();
    let statics = [
        item("span", "head big")
            .key("stand head")
            .place([LEFT + STAND + 44.0, ROOM + 2.0, 20.0, 20.0]),
        item("span", "hamper")
            .key("hamper")
            .place([LEFT + HAMPER[0], ROOM + HAMPER[1], HAMPER[2], HAMPER[3]])
            .text("laundry basket"),
        item("span", "stage")
            .key("stage")
            .place([LEFT + STAND, ROOM + 198.0, 184.0, 14.0])
            .text(&spoken_today),
    ];
    let anchor = |id: &String| -> Option<[f64; 2]> {
        week.temps
            .iter()
            .find(|reading| reading.claim == *id)
            .map(&point)
            .or_else(|| {
                week.skies
                    .iter()
                    .find(|(_, reading)| reading.claim == *id)
                    .map(|(kind, reading)| centre(sky_place(kind, reading)))
            })
            .or_else(|| {
                week.events
                    .iter()
                    .find(|(_, at)| at.claim == *id)
                    .map(|(_, at)| centre(event_place(at)))
            })
            .or_else(|| {
                week.wishes
                    .iter()
                    .find(|at| at.claim == *id)
                    .map(|at| centre(wish_place(at)))
            })
            .or_else(|| {
                week.laundry
                    .iter()
                    .find(|at| at.claim == *id)
                    .map(|at| centre(laundry_place(at)))
            })
            .or_else(|| {
                week.days
                    .iter()
                    .find(|(_, claim, _)| claim == id)
                    .map(|(day, ..)| centre(date_place(*day)))
            })
            .or_else(|| {
                worn.get(id).and_then(|piece| {
                    let [x, y] = figure_origin(piece.day);
                    piece_place(piece).map(|[px, py, pw, ph]| centre([x + px, y + py, pw, ph]))
                })
            })
    };
    let target: [f64; 2] = subject
        .and_then(|piece| anchor(&piece.claim))
        .unwrap_or_else(|| {
            let [x, y] = figure_origin(today);
            [x + FIGURE[0] / 2.0, y + FIGURE[1] / 2.0]
        });
    let live = reason.as_ref().is_some_and(&supported);
    let threads: Vec<Item> = ordered(numbers, premises.iter())
        .into_iter()
        .filter(|id| statement.as_ref() != Some(*id))
        .filter_map(|id| {
            let [x, y] = anchor(id)?;
            Some(
                item("line", if live { "thread live" } else { "thread" })
                    .key(&format!("thread {id}"))
                    .place([x, y, target[0], target[1]]),
            )
        })
        .collect();
    let forecasts: BTreeSet<&String> = week
        .temps
        .iter()
        .map(|reading| &reading.claim)
        .chain(week.skies.iter().map(|(_, reading)| &reading.claim))
        .collect();
    let calendar: BTreeSet<&String> = week
        .events
        .iter()
        .map(|(_, at)| &at.claim)
        .chain(week.days.iter().map(|(_, claim, _)| claim))
        .chain(week.laundry.iter().map(|at| &at.claim))
        .collect();
    let factual: BTreeSet<&String> = week
        .garments
        .iter()
        .flat_map(|garment| garment.facts.values().map(|(claim, _)| claim))
        .collect();
    let ruled: BTreeSet<&String> = week.rules.iter().collect();
    let pieced: BTreeSet<&String> = week.pieces.iter().map(|piece| &piece.claim).collect();
    let kinds = |ids: &BTreeSet<String>| -> String {
        let count = |within: &BTreeSet<&String>| ids.iter().filter(|id| within.contains(id)).count();
        let parts: Vec<String> = [
            (count(&ruled), "rule", "rules"),
            (
                count(&forecasts),
                "reading of the forecast",
                "readings of the forecast",
            ),
            (
                count(&calendar),
                "entry of the calendar",
                "entries of the calendar",
            ),
            (
                count(&factual),
                "fact of the wardrobe",
                "facts of the wardrobe",
            ),
            (count(&wishful), "wish", "wishes"),
            (count(&pieced), "piece of the week", "pieces of the week"),
        ]
        .into_iter()
        .filter(|(many, ..)| *many > 0)
        .map(|(many, one, more)| counted(many, one, more))
        .collect();
        listed(&parts)
    };
    let lost: String = if read.accepted.contains(&focus) {
        let marks = (context.probe)(&format!("aside {}", (context.label)(&focus)))?;
        let count = marks
            .iter()
            .filter(|(id, mark)| {
                **mark == Mark::Unaccepted && **id != focus && pieced.contains(*id)
            })
            .count();
        if count == 0 {
            String::new()
        } else {
            format!(
                " If it were set aside, {} would stop being accepted.",
                counted(count, "piece of the week", "pieces of the week")
            )
        }
    } else {
        String::new()
    };
    let caption: String = match (subject, reason.as_ref()) {
        (Some(piece), Some(step)) => {
            let how = if premises.iter().any(|premise| wishful.contains(premise)) {
                "Chosen"
            } else {
                "Forced"
            };
            let tail = match (read.accepted.contains(step), supported(step)) {
                (true, true) => "",
                (true, false) => ", but not all of them are accepted here",
                (false, _) => ", by a step that no trusted machine has proved here",
            };
            format!(
                "{}: the {} on the {}. {how} by {}{tail}.{lost}",
                spoken(date_of(piece.day)),
                called(&piece.garment),
                piece.slot.layer(),
                kinds(&premises)
            )
        }
        (Some(piece), None) => format!(
            "{}: the {} on the {} is written, and no step to it is in the log here.{lost}",
            spoken(date_of(piece.day)),
            called(&piece.garment),
            piece.slot.layer()
        ),
        (None, Some(denied)) => {
            let clash = read.accepted.contains(denied) && premises.is_subset(&read.accepted);
            format!(
                "{}: {} cannot all be true: {}. {}{lost}",
                spoken(date_of(today)),
                counted(premises.len(), "statement", "statements"),
                kinds(&premises),
                if clash {
                    "All of them are accepted here, so they are in a contradiction."
                } else {
                    "Not all of them are accepted here."
                }
            )
        }
        (None, None) => picked
            .as_ref()
            .filter(|id| {
                end.claims
                    .get(*id)
                    .is_some_and(|entry| entry.premises.is_empty())
            })
            .map_or_else(String::new, |id| format!("{}{lost}", titled(id))),
    };
    Ok(item("div", "wardrobe").with([
        item("div", "week")
            .key("week")
            .place([0.0, 0.0, span, HIGH])
            .with(
                labels
                    .into_iter()
                    .chain([item("svg", "lines")
                        .key("lines")
                        .place([0.0, 0.0, span, HIGH])
                        .with(segments)])
                    .chain(readings)
                    .chain(skies)
                    .chain(flagged)
                    .chain(laundered)
                    .chain(figures)
                    .chain(wished)
                    .chain(nots)
                    .chain(rules)
                    .chain(statics)
                    .chain(tags)
                    .chain(tokens)
                    .chain([item("svg", "threads")
                        .key("threads")
                        .place([0.0, 0.0, span, HIGH])
                        .with(threads)]),
            ),
        item("p", "caption").key("caption").text(&caption),
        item("p", "legend").key("legend").text(LEGEND),
    ]))
}
