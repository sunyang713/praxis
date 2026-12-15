use super::part::visible;
use super::world::World;
use super::{badges, focus, line, tone};
use leptos::prelude::*;
use praxis_core::View;
use std::collections::{BTreeMap, BTreeSet};

const RULE: (i64, i64) = (36, 20);
const MARGIN: i64 = 240;
const TONES: [&str; 5] = [
    "accepted",
    "contested",
    "contradiction",
    "not-proved",
    "open",
];

#[derive(Clone, Copy)]
enum Edge {
    Premise,
    Conclusion,
}

pub enum How {
    Link(String),
    Onto(String),
    Held(String),
}

pub struct Node {
    pub key: String,
    pub at: (i64, i64),
    pub size: (i64, i64),
    pub class: String,
    pub sets: String,
    pub said: String,
    pub how: How,
    pub inside: AnyView,
}

pub struct Line {
    pub a: String,
    pub b: String,
    pub class: String,
    pub bundle: Option<String>,
    pub via: Vec<(i64, i64)>,
}

struct Bundle<'a> {
    key: String,
    members: Vec<&'a String>,
    at: (i64, i64),
    width: i64,
}

fn rim((cx, cy, w, h): (f64, f64, f64, f64), (tx, ty): (f64, f64)) -> (f64, f64) {
    let (dx, dy) = (tx - cx, ty - cy);
    let across = |half: f64, delta: f64| {
        if delta == 0.0 {
            f64::INFINITY
        } else {
            half / delta.abs()
        }
    };
    let t = across(w / 2.0, dx).min(across(h / 2.0, dy)).min(1.0);
    (cx + dx * t, cy + dy * t)
}

fn straight(from: (f64, f64, f64, f64), to: (f64, f64, f64, f64)) -> String {
    let ((x1, y1), (x2, y2)) = (rim(from, (to.0, to.1)), rim(to, (from.0, from.1)));
    format!("M{x1:.0} {y1:.0} L{x2:.0} {y2:.0}")
}

fn through(
    from: (f64, f64, f64, f64),
    to: (f64, f64, f64, f64),
    via: &[(f64, f64)],
) -> String {
    match (via.first(), via.last()) {
        (Some(&first), Some(&last)) => {
            let (start, end) = (rim(from, first), rim(to, last));
            let padded: Vec<(f64, f64)> = [start, start]
                .into_iter()
                .chain(via.iter().copied())
                .chain([end, end])
                .collect();
            let curves: String = padded
                .windows(4)
                .filter_map(|four| match four {
                    [(ax, ay), (bx, by), (cx, cy), (dx, dy)] => Some(format!(
                        " C{:.0} {:.0} {:.0} {:.0} {cx:.0} {cy:.0}",
                        bx + (cx - ax) / 6.0,
                        by + (cy - ay) / 6.0,
                        cx - (dx - bx) / 6.0,
                        cy - (dy - by) / 6.0,
                    )),
                    _ => None,
                })
                .collect();
            format!("M{:.0} {:.0}{curves}", start.0, start.1)
        }
        _ => straight(from, to),
    }
}

pub fn stroke(read: &View, id: &str) -> &'static str {
    if read
        .sets
        .get("refuting")
        .is_some_and(|set| set.contains(id))
    {
        "contradiction"
    } else {
        tone(&badges(read, id))
    }
}

fn held(read: &View, id: &str) -> &'static str {
    let marks = badges(read, id);
    let within = |set: &str| marks.iter().any(|mark| mark.0 == set);
    match (within("contested"), within("accepted")) {
        (true, _) => "contested",
        (false, true) => "accepted",
        (false, false) => "open",
    }
}

fn shade(read: &View, from: &str, to: &str, edge: Edge) -> &'static str {
    let within = |set: &str, id: &str| {
        read.sets
            .get(set)
            .is_some_and(|members| members.contains(id))
    };
    match (edge, within("refuting", to), within("giving", from)) {
        (Edge::Premise, true, _) => "contradiction",
        (Edge::Premise, false, _) => held(read, from),
        (Edge::Conclusion, _, true) => "accepted",
        (Edge::Conclusion, _, false) => match held(read, from) {
            "contested" => "contested",
            _ => "open",
        },
    }
}

fn severest(tones: &[&str]) -> &'static str {
    match (
        tones.iter().all(|tone| *tone == "unborn"),
        ["contradiction", "contested", "accepted"]
            .into_iter()
            .find(|shown| tones.contains(shown)),
    ) {
        (true, _) => "unborn",
        (false, Some(shown)) => shown,
        (false, None) => "open",
    }
}

fn bundles<'a>(end: &'a View, placed: &[(&'a String, (i64, i64))]) -> Vec<Bundle<'a>> {
    let joints: Vec<_> = placed
        .iter()
        .filter_map(|&(id, at)| {
            end.claims
                .get(id)
                .filter(|entry| !entry.premises.is_empty())
                .map(|entry| {
                    let joint: BTreeSet<&String> =
                        entry.premises.iter().chain(&entry.conclusion).collect();
                    (joint, id, at)
                })
        })
        .collect();
    let distinct: BTreeSet<_> = joints.iter().map(|(joint, ..)| joint).collect();
    distinct
        .into_iter()
        .map(|joint| {
            let members: Vec<_> = joints.iter().filter(|(other, ..)| other == joint).collect();
            (joint, members)
        })
        .filter(|(_, members)| members.len() > 1)
        .map(|(joint, members)| {
            let count = i64::try_from(members.len()).unwrap_or(1);
            let x: i64 = members.iter().map(|(_, _, at)| at.0).sum();
            let y: i64 = members.iter().map(|(_, _, at)| at.1).sum();
            Bundle {
                key: format!(
                    "bundle-{}",
                    joint
                        .iter()
                        .map(|id| crate::label(end, id))
                        .collect::<Vec<_>>()
                        .join("+")
                ),
                members: members
                    .iter()
                    .map(|(_, id, _)| (end.numbers.get(*id).copied().unwrap_or(0), *id))
                    .collect::<BTreeMap<_, _>>()
                    .into_values()
                    .collect(),
                at: (x / count, y / count),
                width: 16 + 14 * count,
            }
        })
        .collect()
}

pub fn plane(dense: &'static str, nodes: Vec<Node>, lines: &[Line]) -> AnyView {
    let xs = || nodes.iter().map(|node| node.at.0);
    let ys = || nodes.iter().map(|node| node.at.1);
    let (left, top) = (xs().min().unwrap_or(0), ys().min().unwrap_or(0));
    let (dx, dy) = (MARGIN - left, MARGIN - top);
    let (w, h) = (
        xs().max().unwrap_or(0) - left + 2 * MARGIN,
        ys().max().unwrap_or(0) - top + 2 * MARGIN,
    );
    let float = |value: i64| i32::try_from(value).map_or(0.0, f64::from);
    let boxes: BTreeMap<&str, (f64, f64, f64, f64)> = nodes
        .iter()
        .map(|node| {
            (
                node.key.as_str(),
                (
                    float(node.at.0 + dx),
                    float(node.at.1 + dy),
                    float(node.size.0),
                    float(node.size.1),
                ),
            )
        })
        .collect();
    let paths: Vec<AnyView> = lines
        .iter()
        .filter_map(|line| {
            let d = through(
                *boxes.get(line.a.as_str())?,
                *boxes.get(line.b.as_str())?,
                &line
                    .via
                    .iter()
                    .map(|&(x, y)| (float(x + dx), float(y + dy)))
                    .collect::<Vec<_>>(),
            );
            Some(
                view! {
                    <path
                        class=format!("line {}", line.class)
                        data-key=format!("{}>{}", line.a, line.b)
                        data-a=line.a.clone()
                        data-b=line.b.clone()
                        data-bundle=line.bundle.clone()
                        d=d
                    />
                }
                .into_any(),
            )
        })
        .collect();
    let markers: Vec<AnyView> = TONES
        .iter()
        .map(|shown| {
            view! {
                <marker
                    id=format!("m-{shown}")
                    viewBox="0 0 10 10"
                    refX="9"
                    refY="5"
                    markerWidth="6"
                    markerHeight="6"
                    markerUnits="userSpaceOnUse"
                    orient="auto-start-reverse"
                >
                    <path class=format!("tip {shown}") d="M0 1L9 5L0 9z"/>
                </marker>
            }
            .into_any()
        })
        .collect();
    let spots: Vec<AnyView> = nodes
        .into_iter()
        .map(|node| {
            let style = format!(
                "left:{}px;top:{}px;width:{}px;height:{}px",
                node.at.0 + dx - node.size.0 / 2,
                node.at.1 + dy - node.size.1 / 2,
                node.size.0,
                node.size.1,
            );
            let class = format!("spot {}", node.class);
            match node.how {
                How::Link(href) => view! {
                    <a
                        style=style
                        href=href
                        data-claim
                        data-key=node.key
                        data-sets=node.sets
                        data-peek=node.said.clone()
                        aria-label=node.said
                        class=class
                    >
                        {node.inside}
                    </a>
                }
                .into_any(),
                How::Onto(label) => view! {
                    <div
                        style=style
                        data-onto=label
                        data-key=node.key
                        data-sets=node.sets
                        data-peek=node.said
                        class=class
                    >
                        {node.inside}
                    </div>
                }
                .into_any(),
                How::Held(members) => view! {
                    <span
                        style=style
                        data-key=node.key
                        data-members=members
                        data-sets=node.sets
                        title=node.said
                        class=class
                    >
                        {node.inside}
                    </span>
                }
                .into_any(),
            }
        })
        .collect();
    let class = format!("plane{dense}");
    view! {
        <praxis_islands::Canvas>
            <div class=class style=format!("width:{w}px;height:{h}px")>
                <svg class="lines" width=w height=h viewBox=format!("0 0 {w} {h}")>
                    <defs>{markers}</defs>
                    {paths}
                </svg>
                {spots}
            </div>
        </praxis_islands::Canvas>
    }
    .into_any()
}

pub fn claims(
    end: &View,
    then: &View,
    world: &World,
    classes: &dyn Fn(&str) -> String,
    card: &dyn Fn(&str) -> AnyView,
    rules: super::theme::Rules,
) -> AnyView {
    let born = |id: &str| then.claims.contains_key(id);
    let shown = |id: &str| if born(id) { stroke(then, id) } else { "unborn" };
    let sets = |ids: &[&String]| {
        ids.iter()
            .filter(|id| born(id))
            .flat_map(|id| badges(then, id))
            .map(|mark| mark.0)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>()
            .join(" ")
    };
    let glyph = |id: &str| match end.claims.get(id) {
        Some(entry) if entry.premises.is_empty() => None,
        Some(entry) if entry.conclusion.is_none() => Some(("rule not", "⊥")),
        Some(_) | None => Some(("rule", "⇒")),
    };
    let places: Vec<(&String, (i64, i64))> = world
        .at
        .iter()
        .filter(|(id, _)| match rules {
            super::theme::Rules::Marks => true,
            super::theme::Rules::Lines => end
                .sets
                .get("tickets")
                .is_some_and(|tickets| tickets.contains(*id)),
        })
        .map(|(id, at)| (id, *at))
        .collect();
    let bundled = bundles(end, &places);
    let within: BTreeMap<&String, &str> = bundled
        .iter()
        .flat_map(|bundle| {
            bundle
                .members
                .iter()
                .map(move |id| (*id, bundle.key.as_str()))
        })
        .collect();
    let nodes: Vec<Node> = places
        .iter()
        .map(|&(id, ref at)| {
            let label = crate::label(end, id);
            let said = format!("{label} {}", visible(&line(end, id)));
            let member = if within.contains_key(id) {
                " bundled"
            } else {
                ""
            };
            let class = |kind: &str| format!("{kind} {}{}{member}", shown(id), classes(id));
            match glyph(id) {
                None => Node {
                    key: id.clone(),
                    at: *at,
                    size: super::world::CLAIM,
                    class: class("claim"),
                    sets: sets(&[id]),
                    said,
                    how: How::Onto(label),
                    inside: card(id),
                },
                Some((kind, mark)) => Node {
                    key: id.clone(),
                    at: *at,
                    size: RULE,
                    class: class(kind),
                    sets: sets(&[id]),
                    said,
                    how: How::Link(focus::on(&label)),
                    inside: mark.into_any(),
                },
            }
        })
        .chain(bundled.iter().map(|bundle| {
            let glyphs: Vec<AnyView> = bundle
                .members
                .iter()
                .filter_map(|id| glyph(id).map(|(_, mark)| (id, mark)))
                .map(|(id, mark)| view! { <b class=shown(id)>{mark}</b> }.into_any())
                .collect();
            Node {
                key: bundle.key.clone(),
                at: bundle.at,
                size: (bundle.width, RULE.1),
                class: format!(
                    "rule bundle {}",
                    severest(
                        &bundle
                            .members
                            .iter()
                            .map(|id| shown(id))
                            .collect::<Vec<_>>()
                    ),
                ),
                sets: sets(&bundle.members),
                said: visible(
                    &bundle
                        .members
                        .iter()
                        .map(|id| format!("{} {}", crate::label(end, id), line(end, id)))
                        .collect::<Vec<_>>()
                        .join("\n"),
                ),
                how: How::Held(
                    bundle
                        .members
                        .iter()
                        .map(|id| id.as_str())
                        .collect::<Vec<_>>()
                        .join(" "),
                ),
                inside: glyphs.into_any(),
            }
        }))
        .collect();
    let leg = |a: &String, b: &String| -> Vec<(i64, i64)> {
        world
            .via
            .get(&(a.clone(), b.clone()))
            .cloned()
            .unwrap_or_default()
    };
    type Joined<'a> = (&'a String, &'a String, Edge, Option<&'a String>);
    type Routed<'a> = (&'a String, &'a String, &'static str, Vec<(i64, i64)>);
    let edges: Vec<Routed> = end
        .claims
        .iter()
        .flat_map(|(rule, entry)| -> Vec<Joined> {
            match rules {
                super::theme::Rules::Marks => entry
                    .premises
                    .iter()
                    .map(|premise| (premise, rule, Edge::Premise, None))
                    .chain(
                        entry
                            .conclusion
                            .iter()
                            .map(|conclusion| (rule, conclusion, Edge::Conclusion, None)),
                    )
                    .collect(),
                super::theme::Rules::Lines => entry
                    .conclusion
                    .iter()
                    .filter(|_| {
                        end.sets
                            .get("current")
                            .is_some_and(|current| current.contains(rule))
                    })
                    .flat_map(|conclusion| {
                        entry
                            .premises
                            .iter()
                            .map(move |premise| (premise, conclusion, Edge::Premise, Some(rule)))
                    })
                    .collect(),
            }
        })
        .map(|(a, b, edge, middle)| {
            let tone = match (born(a) && born(b), rules) {
                (false, _) => "unborn",
                (true, super::theme::Rules::Marks) => shade(then, a, b, edge),
                (true, super::theme::Rules::Lines) => shown(a),
            };
            let route = middle.map_or_else(
                || leg(a, b),
                |rule| {
                    leg(a, rule)
                        .into_iter()
                        .chain(world.at.get(rule).copied())
                        .chain(leg(rule, b))
                        .collect()
                },
            );
            (a, b, tone, route)
        })
        .collect();
    let lines: Vec<Line> = edges
        .iter()
        .map(|(a, b, tone, route)| {
            let bundle = [*a, *b].into_iter().find_map(|id| within.get(id));
            Line {
                a: (*a).clone(),
                b: (*b).clone(),
                class: format!("{tone}{}", if bundle.is_some() { " bundled" } else { "" }),
                bundle: bundle.map(|key| (*key).to_owned()),
                via: route.clone(),
            }
        })
        .chain(bundled.iter().flat_map(|bundle| {
            let members: BTreeSet<&String> = bundle.members.iter().copied().collect();
            let touching: Vec<(&String, &str)> = edges
                .iter()
                .filter_map(
                    |&(a, b, tone, _)| match (members.contains(&a), members.contains(&b)) {
                        (true, false) => Some((b, tone)),
                        (false, true) => Some((a, tone)),
                        (true, true) | (false, false) => None,
                    },
                )
                .collect();
            let sides: BTreeSet<&String> = touching.iter().map(|(side, _)| *side).collect();
            sides
                .into_iter()
                .map(|side| {
                    let tones: Vec<&str> = touching
                        .iter()
                        .filter(|(other, _)| *other == side)
                        .map(|(_, tone)| *tone)
                        .collect();
                    Line {
                        a: side.clone(),
                        b: bundle.key.clone(),
                        class: format!("{} tie", severest(&tones)),
                        bundle: Some(bundle.key.clone()),
                        via: Vec::new(),
                    }
                })
                .collect::<Vec<_>>()
        }))
        .collect();
    plane(world.dense(), nodes, &lines)
}
