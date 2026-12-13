use super::log::{Edge, markers, shade, stroke};
use super::part::{badge, joined, said, visible};
use super::world::World;
use super::{badges, encode, line};
use leptos::prelude::*;
use praxis_core::{Term, View, query};
use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;

const WITH_CONCLUSION: &str = "(image (converse conclusion) *)";
const TRAIL: usize = 12;
const CARD: (i64, i64) = (240, 100);
const FOCUS: (i64, i64) = (320, 140);
const RULE: (i64, i64) = (132, 20);
const RISE: i64 = 60;
const MARGIN: i64 = 700;
const TONES: [&str; 5] = ["accepted", "contested", "contradiction", "open", "version"];

pub enum Show {
    Standing,
    All,
}

#[derive(Clone, Copy)]
pub struct Scene<'a> {
    pub named_view: &'a str,
    pub keep: &'a str,
    pub trail: &'a [String],
    pub me: Option<&'a str>,
    pub show: &'a Show,
    pub marks: &'a BTreeMap<String, (&'static str, &'static str)>,
    pub world: &'a World,
}

enum Fold {
    Unaccepted,
    Nothing,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Shape {
    Card,
    Focus,
    Rule,
}

#[derive(Clone)]
struct Item {
    key: String,
    id: String,
    shape: Shape,
    caption: &'static str,
    href: String,
}

#[derive(Clone)]
struct Node {
    item: Item,
    cx: i64,
    cy: i64,
}

struct Around {
    term: String,
    shown: Vec<String>,
    folded: usize,
}

fn size(shape: Shape) -> (i64, i64) {
    match shape {
        Shape::Card => CARD,
        Shape::Focus => FOCUS,
        Shape::Rule => RULE,
    }
}

fn around(read: &View, term: String, show: &Show, fold: &Fold) -> Result<Around, Box<dyn Error>> {
    let members = query(read, &term.parse::<Term>()?)?;
    let few = members.len() <= super::FEW;
    let (shown, folded): (Vec<String>, Vec<String>) =
        members.into_iter().partition(|id| match (show, fold, few) {
            (Show::All, ..) | (_, Fold::Nothing, _) | (_, _, true) => true,
            (Show::Standing, Fold::Unaccepted, false) => badges(read, id)
                .iter()
                .any(|(set, ..)| ["accepted", "contested"].contains(set)),
        });
    Ok(Around {
        term,
        shown,
        folded: folded.len(),
    })
}

fn premises(read: &View, id: &str) -> Vec<String> {
    read.claims.get(id).map_or_else(Vec::new, |entry| {
        read.order
            .iter()
            .filter(|premise| entry.premises.contains(*premise))
            .cloned()
            .collect()
    })
}

fn kind(tone: &'static str) -> &'static str {
    TONES
        .iter()
        .find(|known| **known == tone)
        .copied()
        .unwrap_or("open")
}

fn bounds(node: &Node) -> (f64, f64, f64, f64) {
    let (w, h) = size(node.item.shape);
    let float = |value: i64| i32::try_from(value).map_or(0.0, f64::from);
    (float(node.cx), float(node.cy), float(w), float(h))
}

fn segment(a: &Node, b: &Node) -> String {
    super::log::straight(bounds(a), bounds(b))
}

fn drawn(
    read: &View,
    node: &Node,
    changed: &BTreeMap<String, (&'static str, &'static str)>,
    me: Option<&str>,
    folds: &[(usize, &'static str)],
    here: &str,
) -> AnyView {
    let (w, h) = size(node.item.shape);
    let place = format!(
        "left:{}px;top:{}px;width:{w}px;height:{h}px",
        node.cx - w / 2,
        node.cy - h / 2
    );
    let id = node.item.id.as_str();
    let mark = changed.get(id).copied();
    let marked = mark.map_or_else(String::new, |(class, _)| format!(" marked m-{class}"));
    let change = mark.map(|(_, words)| view! { <span class="change">{words}</span> });
    let key = node.item.key.clone();
    let href = node.item.href.clone();
    let label = crate::label(read, id);
    let marks = badges(read, id);
    let now = super::status(read, id, me);
    let text = said(read, id);
    match node.item.shape {
        Shape::Card => {
            let (tone, icon, words) = now;
            let every = marks
                .iter()
                .map(|(_, _, words)| *words)
                .collect::<Vec<_>>()
                .join(", ");
            let caption = (!node.item.caption.is_empty())
                .then(|| view! { <span class="caption">{node.item.caption}</span> });
            view! {
                <a
                    class=format!("node card {tone}{marked}")
                    style=place
                    href=super::part::to(href)
                    data-claim
                    data-key=key
                    title=visible(&format!("{} ({every})", line(read, id)))
                >
                    <span class="head">
                        <b class="px">{label}</b>
                        <span class=format!("state {tone}")><i>{icon}</i>{words}</span>
                        {caption}
                        {change}
                    </span>
                    <span class="text">{text}</span>
                </a>
            }
            .into_any()
        }
        Shape::Focus => {
            let chips: Vec<AnyView> = folds
                .iter()
                .map(|(folded, words)| {
                    view! {
                        <a
                            class="fold"
                            href=super::part::to(format!("{here}&all=1"))
                            title="Claims that are not accepted are hidden. Click to show them."
                        >
                            {format!("+{folded} {words} {label}")}
                        </a>
                    }
                    .into_any()
                })
                .collect();
            let shown = (!chips.is_empty()).then(|| view! { <span class="folds">{chips}</span> });
            view! {
                <div
                    class=format!("node focus {}{marked}", now.0)
                    style=place
                    data-focus
                    data-key=key
                >
                    <span class="head">
                        <b class="px">{label}</b>
                        {badge(now)}
                        {change}
                    </span>
                    <span class="text">{text}</span>
                    {shown}
                </div>
            }
            .into_any()
        }
        Shape::Rule => {
            let (glyph, not) = if read
                .claims
                .get(id)
                .is_some_and(|entry| entry.conclusion.is_some())
            {
                ("⇒", "")
            } else {
                ("⊥", " not")
            };
            view! {
                <a
                    class=format!("node rule{not} {}{marked}", stroke(read, id))
                    style=place
                    href=super::part::to(href)
                    data-claim
                    data-key=key
                    title=text
                >
                    <i>{marks.first().map(|mark| mark.1)}</i>
                    <b class="px">{label}</b>
                    <span class="glyph">{glyph}</span>
                </a>
            }
            .into_any()
        }
    }
}

pub fn timed(
    end: &View,
    read: &View,
    scene: Scene<'_>,
    name: &str,
    trust: AnyView,
) -> Result<(String, AnyView), Box<dyn Error>> {
    let Scene {
        named_view,
        keep,
        trail,
        me,
        show,
        marks: changed,
        world,
    } = scene;
    let id = crate::named(end, name)?;
    let entry = read
        .claims
        .get(&id)
        .ok_or_else(|| format!("{name} is not yet written at this point of the log"))?;
    let label = crate::label(end, &id);
    let back = encode(named_view);
    let hop = trail
        .iter()
        .chain([&label])
        .skip((trail.len() + 1).saturating_sub(TRAIL))
        .cloned()
        .collect::<Vec<_>>()
        .join(",");
    let href = |to: &str| {
        format!(
            "/claim/{}?view={back}{keep}&trail={}",
            encode(&crate::label(end, to)),
            encode(&hop)
        )
    };
    let here = format!(
        "/claim/{}?view={back}{keep}&trail={}",
        encode(&label),
        encode(&trail.join(","))
    );
    let named = format!("\"{label}\"");
    let gives_it = around(
        read,
        format!("(image (converse conclusion) {named})"),
        show,
        &Fold::Unaccepted,
    )?;
    let it_gives = around(
        read,
        format!("(intersect (image (converse premise) {named}) {WITH_CONCLUSION})"),
        show,
        &Fold::Unaccepted,
    )?;
    let nots = around(
        read,
        format!("(minus (image (converse premise) {named}) {WITH_CONCLUSION})"),
        show,
        &Fold::Unaccepted,
    )?;
    let own = around(
        read,
        format!("(image premise {named})"),
        show,
        &Fold::Nothing,
    )?;
    let concluded = around(
        read,
        format!("(image conclusion {named})"),
        show,
        &Fold::Nothing,
    )?;
    let earlier = around(
        read,
        format!("(image revises {named})"),
        show,
        &Fold::Nothing,
    )?;
    let later = around(
        read,
        format!("(image (converse revises) {named})"),
        show,
        &Fold::Nothing,
    )?;
    let item = |to: &str, caption: &'static str| Item {
        key: to.to_owned(),
        id: to.to_owned(),
        shape: match (
            to == id,
            read.claims
                .get(to)
                .is_some_and(|entry| !entry.premises.is_empty()),
        ) {
            (true, _) => Shape::Focus,
            (false, true) => Shape::Rule,
            (false, false) => Shape::Card,
        },
        caption,
        href: href(to),
    };
    let rules: Vec<&String> = gives_it
        .shown
        .iter()
        .chain(&it_gives.shown)
        .chain(&nots.shown)
        .chain(std::iter::once(&id).filter(|_| !entry.premises.is_empty()))
        .collect();
    let folds: Vec<(usize, &'static str)> = [
        (gives_it.folded, "conclude"),
        (it_gives.folded, "with the premise"),
        (nots.folded, "NOTs with the premise"),
    ]
    .into_iter()
    .filter(|(folded, _)| *folded > 0)
    .collect();
    let listed: Vec<Item> = std::iter::once(item(&id, ""))
        .chain(rules.iter().flat_map(|rule| {
            std::iter::once(item(rule, ""))
                .chain(premises(read, rule).iter().map(|premise| item(premise, "")))
                .chain(
                    read.claims
                        .get(*rule)
                        .and_then(|entry| entry.conclusion.as_deref())
                        .map(|conclusion| item(conclusion, "")),
                )
                .collect::<Vec<_>>()
        }))
        .chain(earlier.shown.iter().map(|version| item(version, "earlier")))
        .chain(later.shown.iter().map(|version| item(version, "later")))
        .collect();
    let visible_items: Vec<Item> = listed.into_iter().fold(Vec::new(), |kept, item| {
        if kept.iter().any(|other: &Item| other.key == item.key) {
            kept
        } else {
            kept.into_iter().chain([item]).collect()
        }
    });
    let home = world.at.get(&id).copied().unwrap_or((0, 0));
    let flows: Vec<(String, String)> = rules
        .iter()
        .flat_map(|rule| {
            premises(read, rule)
                .into_iter()
                .map(|premise| (premise, (*rule).clone()))
                .chain(
                    read.claims
                        .get(*rule)
                        .and_then(|entry| entry.conclusion.clone())
                        .map(|conclusion| ((*rule).clone(), conclusion)),
                )
                .collect::<Vec<_>>()
        })
        .collect();
    let versions: Vec<(String, String)> = earlier
        .shown
        .iter()
        .map(|version| (version.clone(), id.clone()))
        .chain(
            later
                .shown
                .iter()
                .map(|version| (id.clone(), version.clone())),
        )
        .collect();
    let steps: Vec<(&String, &String, i64)> = flows
        .iter()
        .map(|(a, b)| (a, b, 1))
        .chain(versions.iter().map(|(a, b)| (a, b, 0)))
        .collect();
    let rows: BTreeMap<String, i64> = std::iter::successors(
        Some(BTreeMap::from([(id.clone(), 0_i64)])),
        |rows: &BTreeMap<String, i64>| {
            let next: BTreeMap<String, i64> =
                steps.iter().fold(rows.clone(), |next, &(a, b, step)| {
                    match (next.get(a).copied(), next.get(b).copied()) {
                        (Some(at), None) => {
                            next.into_iter().chain([(b.clone(), at + step)]).collect()
                        }
                        (None, Some(at)) => {
                            next.into_iter().chain([(a.clone(), at - step)]).collect()
                        }
                        (Some(_), Some(_)) | (None, None) => next,
                    }
                });
            (next.len() != rows.len()).then_some(next)
        },
    )
    .last()
    .unwrap_or_default();
    let row = |key: &str| rows.get(key).copied().unwrap_or(0);
    let x = super::world::arrange(
        &visible_items
            .iter()
            .enumerate()
            .map(|(order, item)| {
                (
                    item.key.clone(),
                    super::world::Node {
                        layer: row(&item.key),
                        width: size(item.shape).0,
                        order,
                    },
                )
            })
            .collect(),
        &flows.iter().chain(&versions).cloned().collect::<Vec<_>>(),
    );
    let middle = x.get(&id).copied().unwrap_or(0);
    let tall: BTreeMap<i64, i64> = visible_items.iter().fold(BTreeMap::new(), |tall, item| {
        let at = row(&item.key);
        let held = tall.get(&at).copied().unwrap_or(0);
        tall.into_iter()
            .chain([(at, held.max(size(item.shape).1))])
            .collect()
    });
    let span = |at: i64| tall.get(&at).copied().unwrap_or(0);
    let gap = |at: i64| span(at) / 2 + RISE + span(at + 1) / 2;
    let down = |at: i64| -> i64 {
        match at.signum() {
            1 => (0..at).map(gap).sum(),
            -1 => -(at..0).map(gap).sum::<i64>(),
            _ => 0,
        }
    };
    let settled: Vec<Node> = visible_items
        .iter()
        .map(|item| Node {
            item: item.clone(),
            cx: home.0 + x.get(&item.key).copied().unwrap_or(0) - middle,
            cy: home.1 + down(row(&item.key)),
        })
        .collect();
    let shown: BTreeSet<&str> = settled.iter().map(|node| node.item.key.as_str()).collect();
    let stars: Vec<(&String, (i64, i64))> = world
        .at
        .iter()
        .filter(|(star, _)| !shown.contains(star.as_str()))
        .map(|(star, at)| (star, *at))
        .collect();
    let (low, high) = (
        (
            world.at.values().map(|at| at.0).min().unwrap_or(0),
            world.at.values().map(|at| at.1).min().unwrap_or(0),
        ),
        (
            world.at.values().map(|at| at.0).max().unwrap_or(0),
            world.at.values().map(|at| at.1).max().unwrap_or(0),
        ),
    );
    let shift = (MARGIN - low.0, MARGIN - low.1);
    let nodes: Vec<Node> = settled
        .into_iter()
        .map(|node| Node {
            cx: node.cx + shift.0,
            cy: node.cy + shift.1,
            ..node
        })
        .collect();
    let (w, h) = (high.0 - low.0 + 2 * MARGIN, high.1 - low.1 + 2 * MARGIN);
    let edges: BTreeMap<(String, String), &'static str> = rules
        .iter()
        .flat_map(|rule| {
            premises(read, rule)
                .into_iter()
                .map(|premise| {
                    let tone = shade(read, &premise, rule, Edge::Premise);
                    ((premise, (*rule).clone()), tone)
                })
                .chain(
                    read.claims
                        .get(*rule)
                        .and_then(|entry| entry.conclusion.clone())
                        .map(|conclusion| {
                            let tone = shade(read, rule, &conclusion, Edge::Conclusion);
                            (((*rule).clone(), conclusion), tone)
                        }),
                )
                .collect::<Vec<_>>()
        })
        .chain(
            earlier
                .shown
                .iter()
                .map(|version| ((version.clone(), id.clone()), "version")),
        )
        .chain(
            later
                .shown
                .iter()
                .map(|version| ((id.clone(), version.clone()), "version")),
        )
        .collect();
    let placed: BTreeMap<&str, &Node> = nodes
        .iter()
        .map(|node| (node.item.key.as_str(), node))
        .collect();
    let (open, firm): (Vec<_>, Vec<_>) = edges
        .iter()
        .filter_map(|((a, b), tone)| {
            let (from, to) = (placed.get(a.as_str())?, placed.get(b.as_str())?);
            let shown = kind(tone);
            Some((
                shown,
                view! {
                    <path
                        class=format!("line {shown}")
                        data-a=a.clone()
                        data-b=b.clone()
                        d=segment(from, to)
                        marker-end=format!("url(#m-{shown})")
                    />
                }
                .into_any(),
            ))
        })
        .partition(|(shown, _)| *shown == "open");
    let paths: Vec<AnyView> = open.into_iter().chain(firm).map(|(_, line)| line).collect();
    let dots: Vec<AnyView> = stars
        .iter()
        .filter(|(star, _)| read.claims.contains_key(star.as_str()))
        .map(|(star, (x, y))| {
            let title = visible(&format!("{} {}", crate::label(end, star), line(end, star)));
            view! {
                <a
                    class="dot"
                    style=format!("left:{}px;top:{}px", x + shift.0, y + shift.1)
                    href=super::part::to(href(star))
                    data-key=(*star).clone()
                    data-peek=title.clone()
                    aria-label=title
                ></a>
            }
            .into_any()
        })
        .collect();
    let cards: Vec<AnyView> = nodes
        .iter()
        .map(|node| drawn(read, node, changed, me, &folds, &here))
        .collect();
    let now = super::status(read, &id, me);
    let stated = if entry.premises.is_empty() {
        view! {
            <div class="statement">{visible(&String::from_utf8_lossy(&entry.statement))}</div>
        }
        .into_any()
    } else {
        let joined = match premises(read, &id)
            .iter()
            .map(|premise| crate::label(read, premise))
            .collect::<Vec<_>>()
            .as_slice()
        {
            [] => String::new(),
            [one] => one.clone(),
            [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
        };
        let one = entry.premises.len() == 1;
        let sentence = match (&entry.conclusion, one) {
            (Some(conclusion), true) => format!(
                "{joined} implies {}: {}",
                crate::label(read, conclusion),
                said(read, conclusion)
            ),
            (Some(conclusion), false) => format!(
                "{joined} imply {}: {}",
                crate::label(read, conclusion),
                said(read, conclusion)
            ),
            (None, true) => format!("{joined} is not true."),
            (None, false) => format!("{joined} cannot all be true."),
        };
        view! {
            <div class="statement shape" title=said(read, &id)>
                {sentence}
            </div>
        }
        .into_any()
    };
    let link = |to: &str| {
        view! {
            <a href=super::part::to(href(to)) data-key=to.to_owned()>
                {visible(&crate::label(end, to))}
            </a>
        }
        .into_any()
    };
    let within = |set: &str, claim: &str| {
        read.sets
            .get(set)
            .is_some_and(|members| members.contains(claim))
    };
    let signers = |pairs: &BTreeSet<(String, String)>| -> Vec<AnyView> {
        joined(
            pairs
                .iter()
                .filter(|(claim, _)| *claim == id)
                .map(|(_, machine)| view! { <code>{crate::abbrev(machine)}</code> }.into_any())
                .collect(),
            ", ",
        )
    };
    let givers: Vec<AnyView> = read
        .order
        .iter()
        .filter(|rule| {
            within("giving", rule)
                && read
                    .claims
                    .get(*rule)
                    .is_some_and(|entry| entry.conclusion.as_deref() == Some(id.as_str()))
        })
        .map(|rule| link(rule))
        .collect();
    let refuting: Vec<AnyView> = read
        .order
        .iter()
        .filter(|not| {
            within("refuting", not)
                && read
                    .claims
                    .get(*not)
                    .is_some_and(|entry| entry.premises.contains(&id))
        })
        .map(|not| {
            let others: Vec<AnyView> = premises(read, not)
                .iter()
                .filter(|premise| **premise != id)
                .map(|premise| link(premise))
                .collect();
            if others.is_empty() {
                view! {
                    "In a contradiction: the NOT "
                    {link(not)}
                    " is accepted, and so is this claim, its one premise."
                }
                .into_any()
            } else {
                view! {
                    "In a contradiction: the NOT "
                    {link(not)}
                    " is accepted, and so are this claim and "
                    {joined(others, ", ")}
                    ", its premises."
                }
                .into_any()
            }
        })
        .collect();
    let (proved, refused) = (signers(&read.accept), signers(&read.reject));
    let breaking = within("refuting", &id).then(|| {
        view! {
            "This NOT is accepted, and so is each of its premises, so "
            {joined(premises(read, &id).iter().map(|premise| link(premise)).collect(), ", ")}
            " are in a contradiction."
        }
        .into_any()
    });
    let waiting: Vec<AnyView> = crate::unaccepted(read, named_view, &id)
        .iter()
        .map(|line| {
            line.split('`')
                .enumerate()
                .map(|(at, part)| {
                    if at % 2 == 1 {
                        view! { <code>{visible(part)}</code> }.into_any()
                    } else {
                        visible(part).into_any()
                    }
                })
                .collect::<Vec<AnyView>>()
                .into_any()
        })
        .collect();
    let asks = (now.0 == "mine").then(|| {
        view! {
            {format!("Your machine is assigned to {label}: run ")}
            <code>"praxis work"</code>
            {format!(" in a terminal, and your machine asks you whether {label} is true.")}
        }
        .into_any()
    });
    let more = waiting.len().saturating_sub(6);
    let why: Vec<AnyView> = [
        (!proved.is_empty()).then(|| view! { "Proved by the machine "{proved}"." }.into_any()),
        (!refused.is_empty())
            .then(|| view! { "Not proved by the machine "{refused}"." }.into_any()),
        (!givers.is_empty()).then(|| {
            view! { "Derived from "{joined(givers, ", ")}", whose premises are all accepted." }
                .into_any()
        }),
        breaking,
        asks,
    ]
    .into_iter()
    .flatten()
    .chain(refuting)
    .chain(waiting.into_iter().take(6))
    .chain((more > 0).then(|| format!("and {more} more ways to derive {label}").into_any()))
    .map(|line| view! { <li>{line}</li> }.into_any())
    .collect();
    let assigned: BTreeSet<&String> = [&read.assignment, &read.accept, &read.reject]
        .into_iter()
        .flat_map(|pairs| {
            pairs
                .iter()
                .filter(|(on, _)| *on == id)
                .map(|(_, machine)| machine)
        })
        .collect();
    let machines: Vec<AnyView> = if assigned.is_empty() {
        vec![
            view! {
                <li class="none">
                    {format!("no machine of the named view is assigned to {label}")}
                </li>
            }
            .into_any(),
        ]
    } else {
        assigned
            .iter()
            .map(|machine| {
                let pair = (id.clone(), (*machine).clone());
                let (icon, words) = match (
                    read.accept.contains(&pair),
                    read.reject.contains(&pair),
                    read.lease.contains(&pair),
                ) {
                    (true, true, _) => (
                        "±",
                        format!("proved {label} under one key, not under another"),
                    ),
                    (true, false, _) => ("✓", format!("proved {label}")),
                    (false, true, _) => ("✗", format!("did not prove {label}")),
                    (false, false, true) => ("⧗", format!("is running on {label}")),
                    (false, false, false) => ("◌", format!("has not run on {label}")),
                };
                let q = encode(&format!("(image (converse assignment) \"{machine}\")"));
                let bytes = read
                    .bytes
                    .get(*machine)
                    .filter(|bytes| bytes.len() < 600)
                    .and_then(|bytes| std::str::from_utf8(bytes).ok())
                    .map(visible)
                    .unwrap_or_default();
                let mine = (me == Some(machine.as_str())).then_some(" your machine");
                view! {
                    <li>
                        <a href=super::part::to(format!("/?q={q}&view={back}{keep}")) title=bytes>
                            <code>{crate::abbrev(machine)}</code>
                            {mine}
                        </a>
                        " "
                        <span class="badge"><i>{icon}</i>{words}</span>
                    </li>
                }
                .into_any()
            })
            .collect()
    };
    let directions: Vec<(String, &Around)> = if entry.premises.is_empty() {
        vec![
            (format!("Claims that conclude {label}"), &gives_it),
            (format!("Claims with the premise {label}"), &it_gives),
        ]
    } else {
        vec![
            ("Its premises".to_owned(), &own),
            ("Its conclusion".to_owned(), &concluded),
        ]
    }
    .into_iter()
    .chain([
        (format!("NOTs with the premise {label}"), &nots),
        (format!("Claims that {label} revises"), &earlier),
        ("Its revisions".to_owned(), &later),
    ])
    .collect();
    let row = |to: &str| {
        let now = super::status(read, to, me);
        view! {
            <a
                class=format!("row {}", now.0)
                href=super::part::to(href(to))
                data-key=to.to_owned()
            >
                <span class="head">
                    <b class="px">{visible(&crate::label(end, to))}</b>
                    {badge(now)}
                </span>
                <span class="said">{said(read, to)}</span>
            </a>
        }
        .into_any()
    };
    let linked: Vec<AnyView> = directions
        .iter()
        .filter(|(_, around)| !around.shown.is_empty() || around.folded > 0)
        .map(|(title, around)| {
            let rows: Vec<AnyView> = around.shown.iter().map(|to| row(to)).collect();
            let folded = (around.folded > 0).then(|| {
                view! {
                    <p class="folded">{format!("and {} not accepted, hidden", around.folded)}</p>
                }
            });
            view! {
                <section class="links">
                    <h4>
                        <span>{title.clone()}</span>
                        <b>{around.shown.len()}</b>
                        <a
                            class="term"
                            href=super::part::to(
                                format!("/?q={}&view={back}{keep}", encode(&around.term)),
                            )
                            title=visible(&around.term)
                        >
                            "as a query"
                        </a>
                    </h4>
                    <div class="rows">{rows}</div>
                    {folded}
                </section>
            }
            .into_any()
        })
        .collect();
    let listed = if linked.is_empty() {
        vec![view! { <p class="none">{format!("No claim is linked to {label}.")}</p> }.into_any()]
    } else {
        linked
    };
    let toggle = match (show, directions.iter().any(|(_, around)| around.folded > 0)) {
        (Show::All, _) => Some(
            view! {
                <p>
                    <a class="toggle" href=super::part::to(here.clone())>
                        "Hide the claims that are not accepted"
                    </a>
                </p>
            }
            .into_any(),
        ),
        (Show::Standing, true) => Some(
            view! {
                <p>
                    <a class="toggle" href=super::part::to(format!("{here}&all=1"))>
                        "Show the claims that are not accepted"
                    </a>
                </p>
            }
            .into_any(),
        ),
        (Show::Standing, false) => None,
    };
    let crumbs: Vec<AnyView> = trail
        .iter()
        .enumerate()
        .map(|(at, crumb)| {
            view! {
                <a href=super::part::to(format!(
                    "/claim/{}?view={back}{keep}&trail={}",
                    encode(crumb),
                    encode(&trail.get(..at).unwrap_or_default().join(",")),
                ))>{visible(crumb)}</a>
                " › "
            }
            .into_any()
        })
        .collect();
    let (first, then) = if keep.is_empty() {
        (None, Some(trust))
    } else {
        (Some(trust), None)
    };
    let reader = super::source::sources(read).contains(&&id).then(|| {
        view! {
            <p>
                <a
                    class="toggle"
                    href=super::part::to(format!("/source/{}?view={back}{keep}", encode(&label)))
                >
                    {format!("Read {label} as a source, beside its propositions")}
                </a>
            </p>
        }
    });
    let total = end.actions.len();
    let at = read.actions.len();
    let earliest = end
        .actions
        .iter()
        .position(
            |action| matches!(&action.r#type, praxis_core::Type::Claim { claim } if *claim == id),
        )
        .map_or(1, |index| index + 1);
    let moment = (at != total).then(|| {
        view! {
            <p class="note untrusted">
                {format!("This page shows the store after its first {at} of {total} actions.")}
            </p>
        }
    });
    let plain = |to: &str| visible(&crate::label(end, to)).into_any();
    let acted: Vec<(usize, &praxis_core::Action)> = read
        .actions
        .iter()
        .enumerate()
        .filter(|(_, action)| super::log::named(end, action).contains(&id))
        .map(|(index, action)| (index + 1, action))
        .collect();
    let history: Vec<AnyView> = acted
        .iter()
        .map(|(number, action)| {
            let (icon, sentence) = super::log::told(end, action, &plain);
            let trusted = end.keys.contains(&action.key);
            let counts = match &action.r#type {
                praxis_core::Type::Claim { .. } => true,
                praxis_core::Type::Sign { machine, .. }
                | praxis_core::Type::Assign { machine, .. } => {
                    trusted && end.machines.contains(machine)
                }
                praxis_core::Type::Revise { .. } | praxis_core::Type::Withdraw { .. } => trusted,
            };
            let (class, aside) = if counts {
                ("", None)
            } else {
                (" foreign", Some(" · does not count in the named view"))
            };
            view! {
                <a
                    class=format!("act{class}")
                    href=super::part::to(
                        format!("/claim/{}?view={back}{keep}&at={number}", encode(&label)),
                    )
                    title=format!("the claim after action {number}")
                >
                    <span class="n">{*number}</span>
                    <i>{icon}</i>
                    <span class="said">{sentence}{aside}</span>
                </a>
            }
            .into_any()
        })
        .collect();
    let written = acted.first().map(|(number, action)| {
        view! {
            {format!("at action {number}, signed by the key ")}
            <code>{crate::abbrev(&action.key)}</code>
        }
    });
    Ok((
        format!("{label} {}", line(read, &id)),
        view! {
            <nav class="trail">
                <a href=super::part::to(format!("/?view={back}{keep}"))>"the store"</a>
                " › "
                {crumbs}
                <b>{label.clone()}</b>
            </nav>
            {
                let plane = format!("plane{}", world.dense());
                view! {
                    <praxis_islands::Canvas>
                        <div class=plane style=format!("width:{w}px;height:{h}px")>
                            {dots}
                            <svg class="lines" width=w height=h viewBox=format!("0 0 {w} {h}")>
                                <defs>{markers(&TONES)}</defs>
                                {paths}
                            </svg>
                            {cards}
                        </div>
                    </praxis_islands::Canvas>
                }
            }
            <div class="strip">
                <div class="scrub">
                    <button type="button" data-step="-1" title="the action before">
                        "◀"
                    </button>
                    <button type="button" class="play">
                        "▶ play"
                    </button>
                    <button type="button" data-step="1" title="the action after">
                        "▶"
                    </button>
                    <input
                        type="range"
                        min=earliest
                        max=total
                        value=at
                        aria-label="the number of actions shown"
                    />
                    <span class="at">{format!("{at} / {total}")}</span>
                </div>
            </div>
            <aside class=format!("inspector doc {}", now.0)>
                {moment}
                {first}
                <div class="title">
                    <b class="px">{label.clone()}</b>
                    {badge(now)}
                </div>
                {stated}
                {reader}
                <section class="because">
                    <h3>"Its state"</h3>
                    <p class="reads">{visible(&crate::state(read, &id))}</p>
                    <ul>{why}</ul>
                </section>
                <h3>"Linked claims"</h3>
                {listed}
                {toggle}
                <h3>"Machines"</h3>
                <ul class="machines">{machines}</ul>
                <details class="drawer">
                    <summary>"History"</summary>
                    <div class="acts">{history}</div>
                </details>
                <details class="drawer">
                    <summary>"Details"</summary>
                    <dl class="details">
                        <dt>"Number"</dt>
                        <dd>{label}</dd>
                        <dt>"Written"</dt>
                        <dd>{written}</dd>
                        <dt>"Id"</dt>
                        <dd><code>{id.clone()}</code></dd>
                    </dl>
                </details>
                {then}
            </aside>
        }
        .into_any(),
    ))
}
