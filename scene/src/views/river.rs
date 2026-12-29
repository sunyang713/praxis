use crate::draw::{Item, item, real};
use crate::views::{Applies, Context, Surface};
use crate::world::Mark;
use praxis_log::{Claim, View};
use std::collections::{BTreeMap, BTreeSet};

pub const VIEW: Surface = Surface {
    name: "river",
    sheet: include_str!("river.css"),
    applies: |_| Applies::No,
    draw,
};

const SHORT: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

const LONG: [&str; 12] = [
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

const LEFT: f64 = 56.0;

const RIGHT: f64 = 88.0;

const MONTH: f64 = 30.0;

const SIDE: f64 = 12.0;

const INSIDE: f64 = 15.0;

const GAP: f64 = 14.0;

const SPOUT: f64 = 12.0;

const TOP: f64 = 26.0;

const HIGH: f64 = 280.0;

const BELOW: f64 = 18.0;

const LINE: f64 = 14.0;

const RATED: f64 = 1.5;

const BAR: f64 = 16.0;

const SHARES: f64 = GAP + 3.0 * (BAR + 2.0);

const INSET: f64 = 3.0;

const MARK: f64 = 12.0;

const LEGEND: &str = "Each box is one cell of the budget, as tall as its amount, and the months run \
                      from left to right. Cash is the river along the floor: each of its boxes is \
                      the cash at the end of a month, carried into the next. In each month, what \
                      the budget earns rises on the left, with a rounded top, and what it spends \
                      is stacked on the right, square, above the cash that is left, so that the \
                      two sides of a month meet at one height. A heavy edge is a figure that a \
                      source signed, a light edge a value that a formula derived from the cells \
                      under it, a dotted edge a cell not yet accepted, and a struck box a cell set \
                      aside. A contested figure has a thick amber dash and a half fill, and a \
                      value that rests on one has a thin dashed edge; another value of the same \
                      cell is drawn as an outline over the chosen one, and pressing it redraws \
                      the river on that figure. Red is a contradiction, and ⊥ marks where it \
                      lies. The floor is the check on the cash, the line over the rates the check \
                      on the rate, and the year, at the right, stacks the totals at the scale of \
                      an average month under the check that the year balances. The cell in focus \
                      rings each cell that its value rests on, draws a line from each, and lays \
                      them out under the river as lengths; a grey fill marks each cell that would \
                      stop being accepted if the focus were set aside.";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Measure {
    Cash,
    Earned,
    Spent,
    Rate,
    Total,
}

impl Measure {
    fn class(self) -> &'static str {
        match self {
            Self::Cash => "cash",
            Self::Earned => "earned",
            Self::Spent => "spent",
            Self::Rate => "rate",
            Self::Total => "total",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Key {
    measure: Measure,
    line: String,
    month: Option<i64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Place {
    Floor,
    Level,
    Lid,
    Loose,
}

struct Sheet<'a> {
    value: BTreeMap<&'a String, i64>,
    key: BTreeMap<&'a String, Key>,
    held: BTreeMap<Key, Vec<&'a String>>,
    months: Vec<i64>,
    earned: Vec<String>,
    spent: Vec<String>,
}

#[derive(Clone)]
struct Placed<'a> {
    id: &'a String,
    key: Key,
    rect: [f64; 4],
    chosen: bool,
}

type Defines<'a> = BTreeMap<&'a String, BTreeSet<(Measure, String)>>;

type Amount<'a> = (&'a String, &'a Key, i64);

fn money(value: i64) -> f64 {
    i32::try_from(value).map_or_else(
        |_| {
            if value < 0 {
                f64::from(i32::MIN)
            } else {
                f64::from(i32::MAX)
            }
        },
        f64::from,
    )
}

fn grouped(value: i64) -> String {
    let digits: Vec<char> = value.unsigned_abs().to_string().chars().collect();
    let body = digits
        .rchunks(3)
        .rev()
        .map(|chunk| chunk.iter().collect::<String>())
        .collect::<Vec<String>>()
        .join(",");
    if value < 0 { format!("-{body}") } else { body }
}

fn named(month: Option<i64>, names: &[&str; 12]) -> String {
    month.map_or_else(String::new, |month| {
        usize::try_from(month)
            .ok()
            .and_then(|number| number.checked_sub(1))
            .and_then(|index| names.get(index))
            .map_or_else(|| month.to_string(), |name| (*name).to_owned())
    })
}

fn joined(words: &[String]) -> String {
    words
        .split_last()
        .map_or_else(String::new, |(last, rest)| match rest.len() {
            0 => last.clone(),
            1 => format!("{} and {last}", rest.join("")),
            _ => format!("{}, and {last}", rest.join(", ")),
        })
}

fn capitalised(text: &str) -> String {
    text.get(..1).map_or_else(String::new, |first| {
        first.to_uppercase() + text.get(1..).unwrap_or_default()
    })
}

fn spoken(states: &[&str]) -> String {
    let has = |state: &str| states.contains(&state);
    [
        ("contradiction", "It is in a contradiction."),
        ("aside", "It is set aside."),
        ("contested", "It is contested."),
    ]
    .into_iter()
    .filter(|(state, _)| has(state))
    .map(|(_, words)| words)
    .chain(match (has("derived"), has("accepted")) {
        (true, _) => Some("It is derived."),
        (false, true) => Some("It is accepted."),
        (false, false) => None,
    })
    .collect::<Vec<&str>>()
    .join(" ")
}

fn told(states: &[&str], reading: &str) -> String {
    let lead = match (states.contains(&"unborn"), states.contains(&"open")) {
        (true, _) => "Not in the log at this position: ",
        (false, true) => "Not yet proved: ",
        (false, false) => "",
    };
    let state = spoken(states);
    match state.as_str() {
        "" => format!("{lead}{reading}"),
        _ => format!("{lead}{reading} {state}"),
    }
}

fn placing(kinds: &BTreeSet<Measure>) -> Option<Place> {
    let only = |measure: Measure| kinds.iter().all(|kind| *kind == measure);
    match (
        kinds.is_empty(),
        kinds.contains(&Measure::Total),
        only(Measure::Cash),
        only(Measure::Rate),
    ) {
        (true, ..) => None,
        (false, true, ..) => Some(Place::Lid),
        (false, false, true, _) => Some(Place::Floor),
        (false, false, false, true) => Some(Place::Level),
        (false, false, false, false) => Some(Place::Loose),
    }
}

fn outcome<'a>(end: &'a View, id: &'a String) -> &'a String {
    end.claims
        .get(id)
        .filter(|entry| !entry.premises.is_empty())
        .and_then(|entry| entry.conclusion.as_ref())
        .and_then(|conclusion| end.claims.get_key_value(conclusion))
        .map_or(id, |(found, _)| found)
}

fn tabled<'a>(context: &Context<'a>, number: &dyn Fn(&String) -> usize) -> Sheet<'a> {
    let found: Vec<(&'a String, Key, i64)> = context
        .end
        .view
        .claims
        .keys()
        .flat_map(|id| {
            let name = (context.label)(id);
            let whole = |word: &str| -> Vec<i64> {
                match context.parts.get(&format!("{word}-{name}")) {
                    Some(text) => match text.parse::<i64>() {
                        Ok(value) => vec![value],
                        Err(_) => Vec::new(),
                    },
                    None => Vec::new(),
                }
            };
            let lines: Vec<String> = match context.parts.get(&format!("line-{name}")) {
                Some(line) => vec![line.clone()],
                None => Vec::new(),
            };
            let cells = |keys: Vec<Key>| -> Vec<(&'a String, Key, i64)> {
                keys.into_iter()
                    .flat_map(|key| {
                        whole("amount")
                            .into_iter()
                            .map(move |value| (id, key.clone(), value))
                    })
                    .collect()
            };
            let dated = |measure: Measure, lines: &[String]| -> Vec<(&'a String, Key, i64)> {
                cells(
                    lines
                        .iter()
                        .flat_map(|line| {
                            whole("month").into_iter().map(move |month| Key {
                                measure,
                                line: line.clone(),
                                month: Some(month),
                            })
                        })
                        .collect(),
                )
            };
            let lineless = [String::new()];
            match context.parts.get(&format!("measure-{name}")) {
                Some(measure) => match measure.as_str() {
                    "earned" => dated(Measure::Earned, &lines),
                    "spent" => dated(Measure::Spent, &lines),
                    "cash" => dated(Measure::Cash, &lineless),
                    "rate" => dated(Measure::Rate, &lineless),
                    "total" => cells(
                        lines
                            .iter()
                            .map(|line| Key {
                                measure: Measure::Total,
                                line: line.clone(),
                                month: None,
                            })
                            .collect(),
                    ),
                    _ => Vec::new(),
                },
                None => Vec::new(),
            }
        })
        .collect();
    let keys: BTreeSet<Key> = found.iter().map(|(_, key, _)| key.clone()).collect();
    let held: BTreeMap<Key, Vec<&'a String>> = keys
        .into_iter()
        .map(|key| {
            let ids: Vec<&'a String> = found
                .iter()
                .filter(|(_, other, _)| *other == key)
                .map(|(id, _, _)| (number(id), *id))
                .collect::<BTreeSet<(usize, &'a String)>>()
                .into_iter()
                .map(|(_, id)| id)
                .collect();
            (key, ids)
        })
        .collect();
    let months: Vec<i64> = found
        .iter()
        .filter_map(|(_, key, _)| key.month.filter(|month| *month > 0))
        .collect::<BTreeSet<i64>>()
        .into_iter()
        .collect();
    let lines = |measure: Measure| -> Vec<String> {
        found
            .iter()
            .filter(|(_, key, _)| key.measure == measure)
            .map(|(id, key, _)| (number(id), key.line.clone()))
            .collect::<BTreeSet<(usize, String)>>()
            .into_iter()
            .fold(Vec::new(), |seen: Vec<String>, (_, line)| {
                if seen.contains(&line) {
                    seen
                } else {
                    seen.into_iter().chain([line]).collect()
                }
            })
    };
    Sheet {
        value: found.iter().map(|(id, _, value)| (*id, *value)).collect(),
        key: found.iter().map(|(id, key, _)| (*id, key.clone())).collect(),
        earned: lines(Measure::Earned),
        spent: lines(Measure::Spent),
        held,
        months,
    }
}

fn rested<'a>(
    end: &'a View,
    depths: &BTreeMap<String, usize>,
    sheet: &Sheet<'a>,
    number: &dyn Fn(&String) -> usize,
    sound: &BTreeSet<String>,
) -> BTreeMap<&'a String, BTreeSet<&'a String>> {
    sheet
        .key
        .keys()
        .map(|id| (depths.get(*id).copied().unwrap_or(0), number(id), *id))
        .collect::<BTreeSet<(usize, usize, &'a String)>>()
        .into_iter()
        .fold(
            BTreeMap::<&'a String, BTreeSet<&'a String>>::new(),
            |bases, (_, _, id)| {
                let basis: BTreeSet<&'a String> = match end
                    .conclusion
                    .iter()
                    .filter(|(step, concluded)| concluded == id && sound.contains(step))
                    .map(|(step, _)| step)
                    .min_by_key(|step| number(step))
                {
                    Some(step) => match end.claims.get(step) {
                        Some(entry) => entry
                            .premises
                            .iter()
                            .filter_map(|premise| bases.get(premise))
                            .flatten()
                            .copied()
                            .collect(),
                        None => BTreeSet::from([id]),
                    },
                    None => BTreeSet::from([id]),
                };
                bases.into_iter().chain([(id, basis)]).collect()
            },
        )
}

fn seeded<'a>(
    end: &'a View,
    sheet: &Sheet<'a>,
    bases: &BTreeMap<&'a String, BTreeSet<&'a String>>,
    focus: &str,
) -> BTreeSet<&'a String> {
    end.claims
        .get_key_value(focus)
        .map_or_else(BTreeSet::new, |(id, entry)| {
            let cells: Vec<&'a String> = if sheet.key.contains_key(id) {
                vec![id]
            } else {
                entry
                    .conclusion
                    .iter()
                    .chain(&entry.premises)
                    .filter_map(|other| sheet.key.get_key_value(other).map(|(found, _)| *found))
                    .collect()
            };
            cells
                .iter()
                .flat_map(|cell| {
                    bases
                        .get(*cell)
                        .into_iter()
                        .flatten()
                        .copied()
                        .chain([*cell])
                })
                .collect()
        })
}

fn chosen<'a>(
    sheet: &Sheet<'a>,
    bases: &BTreeMap<&'a String, BTreeSet<&'a String>>,
    seed: &BTreeSet<&'a String>,
    accepted: &BTreeSet<String>,
    number: &dyn Fn(&String) -> usize,
) -> BTreeMap<Key, &'a String> {
    let fits = |id: &'a String, inputs: &BTreeMap<Key, &'a String>| -> bool {
        bases.get(id).is_some_and(|basis| {
            basis.iter().all(|input| {
                sheet
                    .key
                    .get(*input)
                    .is_none_or(|of| inputs.get(of).is_none_or(|was| was == input))
            })
        })
    };
    let start: BTreeMap<Key, &'a String> = seed
        .iter()
        .filter_map(|id| Some((sheet.key.get(*id)?.clone(), *id)))
        .collect();
    sheet
        .held
        .iter()
        .map(|(key, ids)| (ids.first().map_or(usize::MAX, |id| number(id)), key, ids))
        .collect::<BTreeSet<(usize, &Key, &Vec<&'a String>)>>()
        .into_iter()
        .fold(
            (BTreeMap::<Key, &'a String>::new(), start),
            |(world, inputs), (_, key, ids)| {
                let pick = ids
                    .iter()
                    .copied()
                    .map(|id| {
                        (
                            inputs.get(key) != Some(&id),
                            !accepted.contains(id),
                            number(id),
                            id,
                        )
                    })
                    .collect::<BTreeSet<(bool, bool, usize, &'a String)>>()
                    .into_iter()
                    .map(|(_, _, _, id)| id)
                    .find(|id| fits(id, &inputs));
                match pick {
                    Some(id) => (
                        world.into_iter().chain([(key.clone(), id)]).collect(),
                        bases
                            .get(id)
                            .into_iter()
                            .flatten()
                            .filter_map(|input| Some((sheet.key.get(*input)?.clone(), *input)))
                            .chain(inputs)
                            .collect(),
                    ),
                    None => (world, inputs),
                }
            },
        )
        .0
}

fn rules<'a>(end: &'a View, sheet: &Sheet<'a>) -> Defines<'a> {
    end.claims
        .values()
        .filter_map(|entry| Some((entry, sheet.key.get(entry.conclusion.as_ref()?)?)))
        .flat_map(|(entry, key)| {
            entry
                .premises
                .iter()
                .filter(|premise| !sheet.key.contains_key(*premise))
                .map(move |premise| (premise, (key.measure, key.line.clone())))
        })
        .fold(Defines::new(), |defines, (rule, what)| {
            let more: BTreeSet<(Measure, String)> = defines
                .get(rule)
                .into_iter()
                .flatten()
                .cloned()
                .chain([what])
                .collect();
            defines
                .into_iter()
                .filter(|(other, _)| *other != rule)
                .chain([(rule, more)])
                .collect()
        })
}

fn ruling<'a>(
    defines: &Defines<'a>,
    number: &dyn Fn(&String) -> usize,
    measure: Measure,
    line: &str,
) -> Option<&'a String> {
    defines
        .iter()
        .filter(|(_, what)| {
            what.iter().any(|(defined, of)| {
                *defined == measure && (line.is_empty() || of.as_str() == line)
            })
        })
        .map(|(rule, _)| *rule)
        .min_by_key(|rule| number(rule))
}

fn checking<'a>(end: &'a View, sheet: &Sheet<'a>, defines: &Defines<'a>) -> Vec<(&'a String, Place)> {
    end.order
        .iter()
        .filter(|id| {
            end.claims
                .get(*id)
                .is_some_and(|entry| entry.premises.is_empty())
                && !sheet.key.contains_key(*id)
                && !defines.contains_key(*id)
        })
        .filter_map(|id| {
            let kinds: BTreeSet<Measure> = end
                .claims
                .values()
                .filter(|entry| {
                    entry.conclusion.as_ref() == Some(id)
                        || (entry.conclusion.is_none() && entry.premises.contains(id))
                })
                .flat_map(|entry| {
                    entry
                        .premises
                        .iter()
                        .filter_map(|premise| sheet.key.get(premise).map(|key| key.measure))
                })
                .collect();
            placing(&kinds).map(|place| (id, place))
        })
        .collect()
}

fn spaced<T>(wanted: Vec<(f64, T)>) -> Vec<(f64, T)> {
    wanted
        .into_iter()
        .fold(Vec::new(), |kept: Vec<(f64, T)>, (wish, rest)| {
            let room = kept.last().map_or(wish, |(above, _)| wish.min(above - LINE));
            kept.into_iter().chain([(room, rest)]).collect()
        })
}

fn draw(context: &Context<'_>) -> Result<Item, String> {
    let (end, read) = (&context.end.view, context.read);
    let number = |id: &String| -> usize {
        context
            .whole
            .numbers
            .get(id)
            .copied()
            .unwrap_or(usize::MAX)
    };
    let sheet = &tabled(context, &number);
    let sound = read.upheld();
    let bases = &rested(end, context.depths, sheet, &number, &context.end.upheld());
    let grounds = &rested(end, context.depths, sheet, &number, &sound);
    let focus = (context.id)(&context.state.focus);
    let world = &chosen(
        sheet,
        bases,
        &seeded(end, sheet, bases, &focus),
        &context.end.accepted,
        &number,
    );
    let contested: BTreeSet<String> = read
        .view
        .sets
        .get("contested")
        .cloned()
        .unwrap_or_default();
    let defines = rules(end, sheet);
    let checks = checking(end, sheet, &defines);
    let nots: Vec<(&String, &Claim)> = end
        .claims
        .iter()
        .filter(|(_, entry)| !entry.premises.is_empty() && entry.conclusion.is_none())
        .collect();
    let now: Option<&String> = read.view.actions.last().and_then(|action| {
        end.claims.get_key_value(&action.claim).map(|(id, _)| id)
    });
    let picked: Option<&String> = end
        .claims
        .get_key_value(&focus)
        .map(|(id, _)| id)
        .or(now);
    let subject: Option<&String> = picked.map(|id| outcome(end, id));
    let current: Option<&String> = now.map(|id| outcome(end, id));
    let present = |id: &String| read.view.claims.contains_key(id);
    let live = |id: &String| sound.contains(id);
    let worldly: BTreeSet<&String> = world.values().copied().collect();
    let step: Option<&String> = subject.and_then(|claim| {
        picked
            .filter(|id| *id != claim && present(id))
            .or_else(|| {
                end.conclusion
                    .iter()
                    .filter(|(step, concluded)| concluded == claim && present(step))
                    .map(|(step, _)| step)
                    .min_by_key(|step| {
                        let fits = end.claims.get(*step).is_some_and(|entry| {
                            entry
                                .premises
                                .iter()
                                .filter(|premise| sheet.key.contains_key(*premise))
                                .all(|premise| worldly.contains(premise))
                        });
                        (!fits, !live(step), number(step))
                    })
            })
    });
    let lit: BTreeSet<&String> = step
        .or_else(|| {
            subject.filter(|claim| {
                end.claims
                    .get(*claim)
                    .is_some_and(|entry| !entry.premises.is_empty())
            })
        })
        .and_then(|id| end.claims.get(id))
        .map_or_else(BTreeSet::new, |entry| entry.premises.iter().collect());
    let live_step = step.is_some_and(&live);
    let fall: BTreeSet<String> = if read.accepted.contains(&focus) {
        (context.probe)(&format!("aside {}", (context.label)(&focus)))?
            .iter()
            .filter(|(id, mark)| **mark == Mark::Unaccepted && **id != focus)
            .map(|(id, _)| id.clone())
            .collect()
    } else {
        BTreeSet::new()
    };
    let months = &sheet.months;
    let count = months.len();
    let share = real(count.max(1));
    let index = |month: i64| months.iter().position(|other| *other == month);
    let column = |at: usize| LEFT + real(at) * MONTH;
    let opening = months.first().map_or(0, |first| first - 1);
    let closing = months.last().copied().unwrap_or(opening);
    let before = |at: usize| {
        at.checked_sub(1)
            .and_then(|back| months.get(back))
            .copied()
            .unwrap_or(opening)
    };
    let cash_at = |month: i64| Key {
        measure: Measure::Cash,
        line: String::new(),
        month: Some(month),
    };
    let earned_at = |line: &String, month: i64| Key {
        measure: Measure::Earned,
        line: line.clone(),
        month: Some(month),
    };
    let spent_at = |line: &String, month: i64| Key {
        measure: Measure::Spent,
        line: line.clone(),
        month: Some(month),
    };
    let total_of = |line: &String| Key {
        measure: Measure::Total,
        line: line.clone(),
        month: None,
    };
    let rate_at = |month: i64| Key {
        measure: Measure::Rate,
        line: String::new(),
        month: Some(month),
    };
    let worth = |key: &Key| -> i64 {
        world
            .get(key)
            .and_then(|id| sheet.value.get(*id))
            .copied()
            .unwrap_or(0)
    };
    let most = |key: &Key| -> i64 {
        sheet
            .held
            .get(key)
            .into_iter()
            .flatten()
            .filter_map(|id| sheet.value.get(*id))
            .copied()
            .max()
            .unwrap_or(0)
            .max(0)
    };
    let tops: Vec<f64> = months
        .iter()
        .enumerate()
        .flat_map(|(at, month)| {
            [
                most(&cash_at(before(at)))
                    + sheet
                        .earned
                        .iter()
                        .map(|line| most(&earned_at(line, *month)))
                        .sum::<i64>(),
                most(&cash_at(*month))
                    + sheet
                        .spent
                        .iter()
                        .map(|line| most(&spent_at(line, *month)))
                        .sum::<i64>(),
            ]
        })
        .map(money)
        .collect();
    let yearly = [
        most(&cash_at(opening))
            + sheet
                .earned
                .iter()
                .map(|line| most(&total_of(line)))
                .sum::<i64>(),
        most(&cash_at(closing))
            + sheet
                .spent
                .iter()
                .map(|line| most(&total_of(line)))
                .sum::<i64>(),
    ];
    let highest = tops
        .iter()
        .copied()
        .chain(yearly.iter().map(|top| money(*top) / share))
        .fold(1.0_f64, f64::max);
    let scale = HIGH / highest;
    let annual = scale / share;
    let lowest = sheet
        .key
        .iter()
        .filter(|(_, key)| key.measure == Measure::Cash)
        .filter_map(|(id, _)| sheet.value.get(*id))
        .copied()
        .min()
        .unwrap_or(0)
        .min(0);
    let zero = TOP + HIGH;
    let floor = zero - money(lowest) * scale + BELOW;
    let rated: Vec<i64> = sheet
        .key
        .iter()
        .filter(|(_, key)| key.measure == Measure::Rate)
        .filter_map(|(id, _)| sheet.value.get(*id))
        .copied()
        .collect();
    let rates = floor + 8.0 + money(rated.iter().copied().max().unwrap_or(0).max(0)) * RATED;
    let high = if rated.is_empty() { floor } else { rates + 8.0 };
    let year = column(count) + GAP;
    let wide = year + MONTH + RIGHT;
    let boxed = |x: f64, width: f64, base: i64, value: i64, scale: f64| -> [f64; 4] {
        let (low, top) = (base.min(base + value), base.max(base + value));
        [
            x,
            zero - money(top) * scale,
            width,
            (money(top - low) * scale).max(1.0),
        ]
    };
    let spot = |key: &Key| -> Option<(f64, f64, i64)> {
        let month = key.month?;
        match key.measure {
            Measure::Earned => index(month).map(|at| {
                let under: i64 = sheet
                    .earned
                    .iter()
                    .take_while(|line| **line != key.line)
                    .map(|line| worth(&earned_at(line, month)))
                    .sum();
                (
                    column(at) + 2.0,
                    SIDE,
                    worth(&cash_at(before(at))) + under,
                )
            }),
            Measure::Spent => index(month).map(|at| {
                let under: i64 = sheet
                    .spent
                    .iter()
                    .take_while(|line| **line != key.line)
                    .map(|line| worth(&spent_at(line, month)))
                    .sum();
                (column(at) + INSIDE, SIDE, worth(&cash_at(month)) + under)
            }),
            Measure::Cash => index(month)
                .map(|at| {
                    (
                        column(at) + INSIDE,
                        if at + 1 < count {
                            MONTH + 2.0 + SIDE - INSIDE
                        } else {
                            MONTH + GAP / 2.0 - INSIDE
                        },
                        0,
                    )
                })
                .or_else(|| (month == opening).then_some((LEFT - SPOUT, SPOUT + 2.0 + SIDE, 0))),
            Measure::Rate => index(month).map(|at| (column(at) + 10.0, 10.0, 0)),
            Measure::Total => None,
        }
    };
    let placed: Vec<Placed<'_>> = sheet
        .held
        .iter()
        .filter_map(|(key, ids)| spot(key).map(|(x, width, base)| (key, ids, x, width, base)))
        .flat_map(|(key, ids, x, width, base)| {
            ids.iter().map(move |id| {
                let chosen = world.get(key) == Some(id);
                let value = sheet.value.get(*id).copied().unwrap_or(0);
                let (left, across) = if chosen {
                    (x, width)
                } else {
                    (x + INSET, (width - 2.0 * INSET).max(4.0))
                };
                let rect = match key.measure {
                    Measure::Rate => {
                        let tall = (money(value.max(0)) * RATED).max(1.0);
                        [left, rates - tall, across, tall]
                    }
                    Measure::Cash | Measure::Earned | Measure::Spent | Measure::Total => {
                        boxed(left, across, base, value, scale)
                    }
                };
                Placed {
                    id,
                    key: key.clone(),
                    rect,
                    chosen,
                }
            })
        })
        .collect();
    let stacks: [(Vec<Key>, f64); 2] = [
        (
            std::iter::once(cash_at(opening))
                .chain(sheet.earned.iter().map(total_of))
                .collect(),
            2.0,
        ),
        (
            std::iter::once(cash_at(closing))
                .chain(sheet.spent.iter().map(total_of))
                .collect(),
            INSIDE,
        ),
    ];
    let annuals: Vec<Placed<'_>> = stacks
        .iter()
        .flat_map(|(keys, x)| {
            keys.iter()
                .fold(Vec::<(Key, i64)>::new(), |bases, key| {
                    let base = bases.last().map_or(0, |(below, at)| at + worth(below));
                    bases.into_iter().chain([(key.clone(), base)]).collect()
                })
                .into_iter()
                .flat_map(|(key, base)| {
                    sheet
                        .held
                        .get(&key)
                        .into_iter()
                        .flatten()
                        .map(|id| {
                            let chosen = world.get(&key) == Some(id);
                            let value = sheet.value.get(*id).copied().unwrap_or(0);
                            let (left, across) = if chosen {
                                (*x, SIDE)
                            } else {
                                (*x + INSET, SIDE - 2.0 * INSET)
                            };
                            Placed {
                                id,
                                key: key.clone(),
                                rect: boxed(left, across, base, value, annual),
                                chosen,
                            }
                        })
                        .collect::<Vec<Placed<'_>>>()
                })
                .collect::<Vec<Placed<'_>>>()
        })
        .collect();
    let everywhere: Vec<Placed<'_>> = placed
        .iter()
        .cloned()
        .chain(annuals.iter().map(|placed| {
            let [x, y, width, tall] = placed.rect;
            Placed {
                rect: [x + year, y, width, tall],
                ..placed.clone()
            }
        }))
        .collect();
    let found = |id: &String| -> Option<[f64; 4]> {
        everywhere
            .iter()
            .find(|placed| placed.id == id && placed.chosen)
            .or_else(|| everywhere.iter().find(|placed| placed.id == id))
            .map(|placed| placed.rect)
    };
    let centred = |key: &Key, list: &[Placed<'_>]| -> Option<f64> {
        list.iter()
            .find(|placed| placed.chosen && placed.key == *key)
            .map(|placed| placed.rect[1] + placed.rect[3] / 2.0)
    };
    let focusing = |id: &String| (context.to)(&format!("focus {}", (context.label)(id)));
    let flagged = |id: &String| -> Vec<&'static str> {
        [
            lit.contains(id).then_some("premise"),
            (focus == *id).then_some("focus"),
            (current == Some(id)).then_some("now"),
            fall.contains(id).then_some("fall"),
        ]
        .into_iter()
        .flatten()
        .collect()
    };
    let sourced = |id: &String| -> Vec<String> {
        read.view
            .actions
            .iter()
            .filter(|action| action.claim == *id && read.view.keys.contains(&action.key))
            .map(|action| {
                format!(
                    "{} by {}",
                    praxis_log::exit(action.exit, || "proved", || "not proved"),
                    (context.named)(&action.key)
                )
            })
            .collect()
    };
    let titled = |id: &String| -> String {
        let said = sourced(id);
        let by = if said.is_empty() {
            String::new()
        } else {
            format!(" {}.", capitalised(&said.join("; ")))
        };
        format!("{}{by}", told(&read.states(id), &(context.reading)(id)))
    };
    let celled = |placed: &Placed<'_>| -> Item {
        let id = placed.id;
        let states = read.states(id);
        let forked = placed.chosen
            && states.contains(&"derived")
            && !states.contains(&"contested")
            && match grounds.get(id) {
                Some(basis) => basis.iter().any(|input| contested.contains(*input)),
                None => false,
            };
        let classes = [
            "cell",
            placed.key.measure.class(),
            if placed.chosen { "chosen" } else { "other" },
        ]
        .into_iter()
        .chain(states)
        .chain(forked.then_some("forked"))
        .chain((subject == Some(id)).then_some("subject"))
        .chain(flagged(id))
        .collect::<Vec<&str>>()
        .join(" ");
        item("button", &classes)
            .key(id)
            .title(&titled(id))
            .to(&focusing(id))
            .place(placed.rect)
    };
    let labelled = |side: &str, rect: [f64; 4], text: &str, rule: Option<&String>| -> Item {
        match rule {
            None => {
                item("span", &format!("label {side}"))
                    .key(&format!("{side} {text}"))
                    .text(text)
                    .place(rect)
            }
            Some(rule) => {
                let classes = ["label", side]
                    .into_iter()
                    .chain(read.states(rule))
                    .chain(flagged(rule))
                    .collect::<Vec<&str>>()
                    .join(" ");
                item("button", &classes)
                    .key(rule)
                    .text(&format!("{text} ƒ"))
                    .title(&format!(
                        "The formula of {text}: {}",
                        told(&read.states(rule), &(context.reading)(rule))
                    ))
                    .to(&focusing(rule))
                    .place(rect)
            }
        }
    };
    let first = months.first().copied().unwrap_or(1);
    let leftward: Vec<(f64, (String, Option<&String>))> = centred(&cash_at(opening), &placed)
        .map(|y| {
            (
                y,
                (
                    "cash".to_owned(),
                    ruling(&defines, &number, Measure::Cash, ""),
                ),
            )
        })
        .into_iter()
        .chain(sheet.earned.iter().filter_map(|line| {
            centred(&earned_at(line, first), &placed).map(|y| {
                (
                    y,
                    (
                        line.clone(),
                        ruling(&defines, &number, Measure::Earned, line),
                    ),
                )
            })
        }))
        .collect();
    let rightward: Vec<(f64, (String, Option<&String>))> = sheet
        .spent
        .iter()
        .filter_map(|line| {
            centred(&total_of(line), &annuals)
                .or_else(|| centred(&spent_at(line, closing), &placed))
                .map(|y| {
                    (
                        y,
                        (
                            line.clone(),
                            ruling(&defines, &number, Measure::Spent, line),
                        ),
                    )
                })
        })
        .collect();
    let labels: Vec<Item> = spaced(leftward)
        .into_iter()
        .map(|(y, (text, rule))| {
            labelled("left", [0.0, y - LINE / 2.0, LEFT - 6.0, LINE], &text, rule)
        })
        .chain(spaced(rightward).into_iter().map(|(y, (text, rule))| {
            labelled(
                "right",
                [year + MONTH + 6.0, y - LINE / 2.0, RIGHT - 6.0, LINE],
                &text,
                rule,
            )
        }))
        .chain((!rated.is_empty()).then(|| {
            labelled(
                "left",
                [0.0, rates - LINE, LEFT - 6.0, LINE],
                "rate",
                ruling(&defines, &number, Measure::Rate, ""),
            )
        }))
        .chain([labelled(
            "year",
            [year - 8.0, 6.0, MONTH + 16.0, 16.0],
            "year",
            ruling(&defines, &number, Measure::Total, ""),
        )])
        .collect();
    let headed: Vec<Item> = months
        .iter()
        .enumerate()
        .map(|(at, month)| {
            item("span", "month")
                .key(&format!("month {month}"))
                .text(&named(Some(*month), &SHORT))
                .place([column(at), 6.0, MONTH, 16.0])
        })
        .collect();
    let level = rates
        - money(
            months
                .iter()
                .map(|month| worth(&rate_at(*month)))
                .max()
                .unwrap_or(0)
                .max(0),
        ) * RATED
        - 4.0;
    let lid = zero
        - money(
            (worth(&cash_at(opening))
                + sheet
                    .earned
                    .iter()
                    .map(|line| worth(&total_of(line)))
                    .sum::<i64>())
            .max(
                worth(&cash_at(closing))
                    + sheet
                        .spent
                        .iter()
                        .map(|line| worth(&total_of(line)))
                        .sum::<i64>(),
            ),
        ) * annual;
    let checked: Vec<Item> = checks
        .iter()
        .enumerate()
        .map(|(order, (id, place))| {
            let shift = real(
                checks
                    .iter()
                    .take(order)
                    .filter(|(_, other)| other == place)
                    .count(),
            ) * 6.0;
            let (kind, rect) = match place {
                Place::Floor => (
                    "floor",
                    [
                        LEFT - SPOUT,
                        zero - 5.0 + shift,
                        year - GAP / 2.0 - (LEFT - SPOUT),
                        10.0,
                    ],
                ),
                Place::Level => (
                    "level",
                    [column(0), level - 5.0 - shift, column(count) - column(0), 10.0],
                ),
                Place::Lid => ("lid", [year, lid - 9.0 - shift, MONTH, 10.0]),
                Place::Loose => (
                    "loose",
                    [year + MONTH + 6.0, TOP + shift, RIGHT - 10.0, 10.0],
                ),
            };
            let classes = ["check", kind]
                .into_iter()
                .chain(read.states(id))
                .chain(flagged(id))
                .collect::<Vec<&str>>()
                .join(" ");
            item("button", &classes)
                .key(id)
                .title(&format!(
                    "The check: {}",
                    told(&read.states(id), &(context.reading)(id))
                ))
                .to(&focusing(id))
                .place(rect)
        })
        .collect();
    let breaches: Vec<Item> = nots
        .iter()
        .filter_map(|(not, entry)| {
            let [x, _, width, _] = entry.premises.iter().find_map(|premise| {
                placed
                    .iter()
                    .find(|placed| placed.id == premise)
                    .map(|placed| placed.rect)
            })?;
            let broken = sound.contains(*not);
            let classes = std::iter::once("breach")
                .chain(read.states(not))
                .chain(broken.then_some("broken"))
                .chain(flagged(not))
                .collect::<Vec<&str>>()
                .join(" ");
            let readings: Vec<String> = entry
                .premises
                .iter()
                .map(|premise| (context.reading)(premise))
                .collect();
            Some(
                item("button", &classes)
                    .key(not)
                    .text("⊥")
                    .title(&format!(
                        "{}: {}",
                        if read.accepted.contains(*not) {
                            "These cannot all hold together"
                        } else {
                            "Not yet proved that these cannot all hold together"
                        },
                        joined(&readings)
                    ))
                    .to(&focusing(not))
                    .place([x + width / 2.0 - MARK / 2.0, floor - BELOW + 4.0, MARK, MARK]),
            )
        })
        .collect();
    let rays: Vec<Item> = subject
        .and_then(|claim| found(claim).map(|rect| (claim, rect)))
        .map_or_else(Vec::new, |(claim, [tx, ty, tw, th])| {
            lit.iter()
                .filter_map(|premise| {
                    let [x, y, width, tall] = found(premise)?;
                    Some(
                        item("line", if live_step { "ray live" } else { "ray" })
                            .key(&format!("{premise}>{claim}"))
                            .place([
                                x + width / 2.0,
                                y + tall / 2.0,
                                tx + tw / 2.0,
                                ty + th / 2.0,
                            ]),
                    )
                })
                .collect()
        });
    let phrase = |id: &String| -> String {
        let value = sheet
            .value
            .get(id)
            .copied()
            .map_or_else(String::new, grouped);
        sheet.key.get(id).map_or_else(
            || (context.reading)(id),
            |key| {
                let when = named(key.month, &LONG);
                match key.measure {
                    Measure::Earned => format!("{value} from {} in {when}", key.line),
                    Measure::Spent => format!("{value} on {} in {when}", key.line),
                    Measure::Cash if key.month == Some(opening) => format!(
                        "{value} in cash at the start of {}",
                        named(months.first().copied(), &LONG)
                    ),
                    Measure::Cash => format!("{value} in cash at the end of {when}"),
                    Measure::Rate => format!("a rate of {value} in {when}"),
                    Measure::Total => format!("{value} for the year's {}", key.line),
                }
            },
        )
    };
    let stepped = |step: &String| -> String {
        let provers: Vec<String> = read
            .view
            .actions
            .iter()
            .filter(|action| {
                action.claim == *step
                    && praxis_log::exit(action.exit, || true, || false)
                    && read.view.keys.contains(&action.key)
            })
            .map(|action| format!("{} proved", (context.named)(&action.key)))
            .collect();
        format!(", a step that {}", joined(&provers))
    };
    let waits = |step: &String| -> &'static str {
        if read.accepted.contains(step) {
            "the premises of the step are not all accepted here"
        } else {
            "the step is not yet proved here"
        }
    };
    let caption: String = match subject {
        None => String::new(),
        Some(claim) => {
        let states = read.states(claim);
        let said = told(&states, &(context.reading)(claim));
        let ordered: Vec<&String> = lit
            .iter()
            .filter_map(|premise| {
                sheet
                    .key
                    .get(*premise)
                    .map(|key| ((key.measure, key.month, key.line.clone()), *premise))
            })
            .collect::<BTreeMap<(Measure, Option<i64>, String), &String>>()
            .into_values()
            .collect();
        let lost = match fall.iter().filter(|id| sheet.key.contains_key(*id)).count() {
            0 => String::new(),
            1 => " If it were set aside, one other cell would stop being accepted.".to_owned(),
            many => format!(" If it were set aside, {many} other cells would stop being accepted."),
        };
        let against = |broken: bool| -> Vec<String> {
            nots.iter()
                .filter(|(not, entry)| {
                    entry.premises.contains(claim)
                        && if broken {
                            sound.contains(*not)
                        } else {
                            read.accepted.contains(*not)
                        }
                })
                .flat_map(|(_, entry)| {
                    entry
                        .premises
                        .iter()
                        .filter(|premise| *premise != claim)
                        .map(|premise| (context.reading)(premise))
                })
                .collect()
        };
        let clashes = against(true);
        let clash = if clashes.is_empty() {
            String::new()
        } else {
            format!(" It cannot hold together with: {}.", joined(&clashes))
        };
        let rests: Vec<String> = match grounds.get(claim) {
            Some(basis) => basis
                .iter()
                .filter(|input| **input != claim && contested.contains(**input))
                .map(|input| (context.reading)(input))
                .collect(),
            None => Vec::new(),
        };
        let rest = if rests.is_empty() {
            String::new()
        } else {
            format!(" It rests on a contested figure: {}", joined(&rests))
        };
        let not = end
            .claims
            .get(claim)
            .is_some_and(|entry| !entry.premises.is_empty() && entry.conclusion.is_none());
        match (states.contains(&"unborn"), not, sheet.key.get(claim), step) {
            (false, true, ..) => {
                let state = spoken(&states);
                let head = if read.accepted.contains(claim) {
                    "These cannot all hold together"
                } else {
                    "Not yet proved that these cannot all hold together"
                };
                let readings = joined(
                    &lit.iter()
                        .map(|premise| (context.reading)(premise))
                        .collect::<Vec<String>>(),
                );
                match state.as_str() {
                    "" => format!("{head}: {readings}."),
                    _ => format!("{head}: {readings}. {state}"),
                }
            }
            (false, false, None, _) => match (
                defines.contains_key(claim),
                checks.iter().any(|(id, _)| *id == claim),
            ) {
                (true, _) => format!("The formula: {said}{lost}"),
                (false, true) => {
                    let failing = against(false);
                    let cells = lit
                        .iter()
                        .filter(|premise| sheet.key.contains_key(**premise))
                        .count();
                    match (failing.is_empty(), step) {
                        (false, _) => format!(
                            "The check: {said} It fails: it cannot hold together with {}.{lost}",
                            joined(&failing)
                        ),
                        (true, Some(step)) => match live(step) {
                            true => format!(
                                "The check: {said} It follows from {cells} cells{}.{lost}",
                                stepped(step)
                            ),
                            false => format!(
                                "The check: {said} A step concludes it from {cells} cells, and \
                                 {}.{lost}",
                                waits(step)
                            ),
                        },
                        (true, None) => format!("The check: {said}{lost}"),
                    }
                }
                (false, false) => said,
            },
            (false, false, Some(key), Some(step)) => {
                let (minus, plus): (Vec<&String>, Vec<&String>) =
                    ordered.iter().copied().partition(|id| {
                        key.measure == Measure::Cash
                            && sheet
                                .key
                                .get(*id)
                                .is_some_and(|of| of.measure == Measure::Spent)
                    });
                let words = |ids: &[&String]| -> String {
                    joined(&ids.iter().map(|id| phrase(id)).collect::<Vec<String>>())
                };
                let formula = match key.measure {
                    Measure::Cash => "cash".to_owned(),
                    Measure::Total => "the year's totals".to_owned(),
                    Measure::Earned | Measure::Spent | Measure::Rate => key.line.clone(),
                };
                let basis = if minus.is_empty() {
                    words(&plus)
                } else {
                    format!("{}, less {}", words(&plus), words(&minus))
                };
                let made = if live(step) {
                    format!(
                        "{} {basis}, by the formula of {formula}{}.",
                        if minus.is_empty() { "It rests on" } else { "It is" },
                        stepped(step)
                    )
                } else {
                    format!(
                        "A step takes it from {basis}, by the formula of {formula}, and {}.",
                        waits(step)
                    )
                };
                format!("{said} {made}{rest}{clash}{lost}")
            }
            (false, false, Some(_), None) => {
                let signed = sourced(claim);
                let by = if signed.is_empty() {
                    " No source has signed it.".to_owned()
                } else {
                    format!(" {}.", capitalised(&signed.join("; ")))
                };
                format!("{said}{by}{clash}{lost}")
            }
            (true, ..) => said,
        }
        }
    };
    let strip: Option<Item> = subject.zip(step).and_then(|(claim, step)| {
        let key = sheet.key.get(claim)?;
        let value = sheet.value.get(claim).copied()?;
        let entry = end.claims.get(step)?;
        let amounts: Vec<Amount<'_>> = entry
            .premises
            .iter()
            .filter_map(|premise| {
                let of = sheet.key.get(premise)?;
                let worth = sheet.value.get(premise).copied()?;
                (of.measure != Measure::Rate).then_some((premise, of, worth))
            })
            .collect();
        let (minus, plus): (Vec<Amount<'_>>, Vec<Amount<'_>>) = amounts
            .into_iter()
            .partition(|(_, of, _)| key.measure == Measure::Cash && of.measure == Measure::Spent);
        let added: i64 = plus.iter().map(|(_, _, worth)| worth).sum();
        let low = value.min(0);
        let span = money(added.max(value).max(0) - low).max(1.0);
        let breadth = (wide - LEFT - RIGHT).max(MONTH);
        let along = |at: i64| LEFT + money(at - low) * breadth / span;
        let shared = |id: &String, of: &Key, from: i64, worth: i64, row: f64, extra: &str| -> Item {
            let classes = ["cell", "share", of.measure.class(), extra]
                .into_iter()
                .filter(|class| !class.is_empty())
                .chain(read.states(id))
                .collect::<Vec<&str>>()
                .join(" ");
            let name = match of.measure {
                Measure::Cash => "cash".to_owned(),
                Measure::Rate => "rate".to_owned(),
                Measure::Earned | Measure::Spent | Measure::Total => of.line.clone(),
            };
            item("button", &classes)
                .key(id)
                .text(&format!("{name} {}", grouped(worth)))
                .title(&titled(id))
                .to(&focusing(id))
                .place([
                    along(from),
                    row * (BAR + 2.0),
                    (money(worth) * breadth / span).max(2.0),
                    BAR,
                ])
        };
        let ins: Vec<Item> = plus
            .iter()
            .fold(
                (0_i64, Vec::new()),
                |(at, bars): (i64, Vec<Item>), (id, of, worth)| {
                    (
                        at + worth,
                        bars.into_iter()
                            .chain([shared(id, of, at, *worth, 0.0, "")])
                            .collect(),
                    )
                },
            )
            .1;
        let outs: Vec<Item> = minus
            .iter()
            .fold(
                (added, Vec::new()),
                |(at, bars): (i64, Vec<Item>), (id, of, worth)| {
                    (
                        at - worth,
                        bars.into_iter()
                            .chain([shared(id, of, at - worth, *worth, 1.0, "")])
                            .collect(),
                    )
                },
            )
            .1;
        let words = if key.measure == Measure::Cash {
            ["in", "out", "left"]
        } else {
            ["from", "", "is"]
        };
        let tags: Vec<Item> = words
            .iter()
            .enumerate()
            .filter(|(_, word)| !word.is_empty())
            .map(|(row, word)| {
                item("span", "tag")
                    .key(&format!("tag {row}"))
                    .text(word)
                    .place([0.0, real(row) * (BAR + 2.0), LEFT - 8.0, BAR])
            })
            .collect();
        (!ins.is_empty() || !outs.is_empty()).then(|| {
            item("div", "shares")
                .key("shares")
                .place([0.0, 0.0, wide, 3.0 * (BAR + 2.0)])
                .with(
                    tags.into_iter()
                        .chain(ins)
                        .chain(outs)
                        .chain([shared(claim, key, low, value.abs(), 2.0, "result")]),
                )
        })
    });
    let field = item("div", "field")
        .key("field")
        .place([0.0, 0.0, wide, high + SHARES])
        .with(
            headed
                .into_iter()
                .chain([item("span", "zero").key("zero").place([
                    LEFT - SPOUT,
                    zero,
                    year - GAP / 2.0 - (LEFT - SPOUT),
                    1.0,
                ])])
                .chain(labels)
                .chain(placed.iter().map(&celled))
                .chain(checked)
                .chain(breaches)
                .chain([item("div", "year")
                    .key("year")
                    .place([year, 0.0, MONTH, high])
                    .with(annuals.iter().map(&celled))])
                .chain([item("svg", "rays")
                    .key("rays")
                    .place([0.0, 0.0, wide, high])
                    .with(rays)])
                .chain(match strip {
                    Some(shares) => vec![shares.place([0.0, high + GAP, wide, SHARES - GAP])],
                    None => Vec::new(),
                }),
        );
    Ok(crate::draw::staged("river", field, [
        item("p", "caption").key("caption").text(&caption),
        item("p", "legend").key("legend").text(LEGEND),
    ]))
}
