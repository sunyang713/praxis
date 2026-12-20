use crate::camera::Camera;
use crate::draw::{Item, item, real};
use crate::views::Context;
use crate::world::{Kind, glyph};
use praxis_log::{Exit, Type, provenance};
use std::collections::{BTreeMap, BTreeSet};

const WIDE: f64 = 260.0;

const HIGH: f64 = 44.0;

const ACROSS: f64 = 320.0;

const DOWN: f64 = 56.0;

pub const TEXT: f64 = 14.0;

const LEAST: f64 = 11.0;

const PAD: f64 = 40.0;

fn found<'a>(items: &'a [Item], test: &dyn Fn(&Item) -> bool) -> Option<&'a Item> {
    items.iter().find_map(|item| {
        if test(item) {
            Some(item)
        } else {
            found(&item.children, test)
        }
    })
}

pub fn opening(items: &[Item], room: (f64, f64)) -> Option<Camera> {
    let [_, _, width, height] = found(items, &|item| item.key == "plane")?.place?;
    let middle = |[x, y, wide, high]: [f64; 4]| [x + wide / 2.0, y + high / 2.0];
    let node = |word: &str| {
        found(items, &|item| {
            let classes: Vec<&str> = item.class.split_whitespace().collect();
            classes.contains(&"node") && classes.contains(&word)
        })
        .and_then(|item| item.place)
    };
    let aim = node("focus")
        .or_else(|| node("now"))
        .unwrap_or([0.0, 0.0, width, height]);
    let fit = ((room.0 - 2.0 * PAD) / width.max(1.0))
        .min((room.1 - 2.0 * PAD) / height.max(1.0));
    let legible = LEAST / TEXT;
    let (s, [x, y]) = if fit >= legible {
        (fit.min(1.0), middle([0.0, 0.0, width, height]))
    } else {
        (legible, middle(aim))
    };
    Some(Camera {
        x: x - room.0 / 2.0 / s,
        y: y - room.1 / 2.0 / s,
        s,
    })
}

pub fn draw(context: &Context<'_>) -> Result<Item, String> {
    let (whole, read) = (context.whole, context.read);
    let columns = whole
        .order
        .iter()
        .filter(|id| whole.claims.contains_key(*id))
        .fold(
            BTreeMap::new(),
            |columns: BTreeMap<usize, Vec<&String>>, id| {
                let depth = context.depths.get(id).copied().unwrap_or(0);
                let column: Vec<&String> = columns
                    .get(&depth)
                    .cloned()
                    .unwrap_or_default()
                    .into_iter()
                    .chain([id])
                    .collect();
                columns
                    .into_iter()
                    .filter(|(other, _)| *other != depth)
                    .chain([(depth, column)])
                    .collect()
            },
        );
    let places: BTreeMap<&String, [f64; 4]> = columns
        .iter()
        .flat_map(|(depth, ids)| {
            ids.iter().enumerate().map(move |(row, id)| {
                (*id, [real(*depth) * ACROSS, real(row) * DOWN, WIDE, HIGH])
            })
        })
        .collect();
    let extent = [
        0.0,
        0.0,
        columns
            .keys()
            .next_back()
            .map_or(0.0, |depth| real(*depth) * ACROSS + WIDE),
        columns
            .values()
            .map(Vec::len)
            .max()
            .map_or(0.0, |rows| real(rows.saturating_sub(1)) * DOWN + HIGH),
    ];
    let now = read.view.actions.last().map(|action| match &action.r#type {
        Type::Claim { claim } | Type::Sign { claim, .. } => claim,
    });
    let focus = (context.id)(&context.state.focus);
    let held = provenance(&read.view, &read.accepted, &focus);
    let path: BTreeSet<&String> = held
        .rests
        .iter()
        .flat_map(|(from, to)| [from, to])
        .collect();
    let near: BTreeSet<&String> = whole
        .premise
        .iter()
        .chain(&whole.conclusion)
        .filter(|(from, to)| *from == focus || *to == focus)
        .flat_map(|(from, to)| [from, to])
        .collect();
    let supports = |rule: &String| {
        read.accepted.contains(rule)
            && whole
                .claims
                .get(rule)
                .is_some_and(|entry| entry.premises.is_subset(&read.accepted))
    };
    let wire = |from: &String, to: &String, rule: &String, kind: &str| -> Option<Item> {
        let (a, b) = (places.get(from)?, places.get(to)?);
        let classes = [
            Some("wire"),
            Some(kind),
            (!read.view.claims.contains_key(rule)).then_some("unborn"),
            supports(rule).then_some("live"),
            (path.contains(from) && path.contains(to)).then_some("path"),
        ];
        Some(
            item(
                "line",
                &classes.into_iter().flatten().collect::<Vec<_>>().join(" "),
            )
            .key(&format!("{from}>{to}"))
            .place([a[0] + WIDE, a[1] + HIGH / 2.0, b[0], b[1] + HIGH / 2.0]),
        )
    };
    let wires: Vec<Item> = whole
        .premise
        .iter()
        .filter_map(|(rule, premise)| wire(premise, rule, rule, "premise"))
        .chain(
            whole
                .conclusion
                .iter()
                .filter_map(|(rule, concluded)| wire(rule, concluded, rule, "conclusion")),
        )
        .collect();
    let signs = |id: &String| -> Vec<Item> {
        read.view
            .actions
            .iter()
            .filter_map(|action| match &action.r#type {
                Type::Sign {
                    claim,
                    machine,
                    exit,
                } if claim == id => {
                    let counts = read.view.machines.contains(machine)
                        && read.view.keys.contains(&action.key);
                    let (class, mark, verb) = match exit {
                        Exit::Proved => ("proved", "✓", "proved it"),
                        Exit::NotProved => ("not-proved", "✗", "did not prove it"),
                        Exit::Declined => ("declined", "–", "declined it"),
                    };
                    let (by, under) = (
                        (context.named)(Kind::Machine, machine),
                        (context.named)(Kind::Key, &action.key),
                    );
                    Some(
                        item(
                            "span",
                            &format!("sign {class}{}", if counts { "" } else { " foreign" }),
                        )
                        .text(&format!(
                            "{mark} {by} {machine:.8} · {under} {:.8}",
                            action.key
                        ))
                        .title(&format!(
                            "sign of exit {} by the machine {machine} under the key {}; {by} \
                             {verb}, signed by {under}{}",
                            exit.code(),
                            action.key,
                            if counts {
                                ""
                            } else {
                                "; it does not count in this view"
                            }
                        )),
                    )
                }
                Type::Sign { .. } | Type::Claim { .. } => None,
            })
            .collect()
    };
    let nodes = places.iter().map(|(id, at)| {
        let states = read.states(id);
        let kind = whole.claims.get(*id).map_or("statement", |entry| {
            match (entry.premises.is_empty(), &entry.conclusion) {
                (true, _) => "statement",
                (false, Some(_)) => "rule",
                (false, None) => "not",
            }
        });
        let classes = ["node", kind]
            .into_iter()
            .chain(states.iter().copied())
            .chain(
                [
                    (**id == focus).then_some("focus"),
                    (now == Some(*id)).then_some("now"),
                    path.contains(*id).then_some("path"),
                    near.contains(*id).then_some("near"),
                ]
                .into_iter()
                .flatten(),
            )
            .collect::<Vec<_>>()
            .join(" ");
        let label = (context.label)(id);
        let reading = (context.reading)(id);
        item("button", &classes)
            .key(id)
            .place(*at)
            .to(&(context.to)(&format!("focus {label}")))
            .title(&format!("{label} {reading}"))
            .with([
                item("span", "glyph").text(glyph(&states)),
                item("b", "name").text(&label),
                item("span", "said").text(&reading),
                item("span", "signs").with(signs(id)),
            ])
    });
    Ok(item(
        "div",
        if whole.claims.contains_key(&focus) {
            "stage focused"
        } else {
            "stage"
        },
    )
    .key("stage")
    .with([item("div", "plane").key("plane").place(extent).with(
        std::iter::once(item("svg", "wires").key("wires").place(extent).with(wires)).chain(nodes),
    )]))
}
