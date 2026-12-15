use super::part::visible;
use super::world::World;
use super::{badges, focus, line, tone};
use leptos::prelude::*;
use praxis_core::View;
use std::collections::{BTreeMap, BTreeSet};

const CLAIM: (i64, i64) = (160, 20);
const RULE: (i64, i64) = (36, 20);
const MARGIN: i64 = 240;
const TONES: [&str; 4] = ["accepted", "contested", "contradiction", "open"];

#[derive(Clone, Copy)]
enum Edge {
    Premise,
    Conclusion,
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
    let ((x1, y1), (x2, y2)) = match (
        to.1 - to.3 / 2.0 > from.1 + from.3 / 2.0,
        from.1 - from.3 / 2.0 > to.1 + to.3 / 2.0,
    ) {
        (true, _) => ((from.0, from.1 + from.3 / 2.0), (to.0, to.1 - to.3 / 2.0)),
        (false, true) => ((from.0, from.1 - from.3 / 2.0), (to.0, to.1 + to.3 / 2.0)),
        (false, false) => (rim(from, (to.0, to.1)), rim(to, (from.0, from.1))),
    };
    format!("M{x1:.0} {y1:.0} L{x2:.0} {y2:.0}")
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

fn shape(read: &View, id: &str) -> (&'static str, (i64, i64), &'static str) {
    match read.claims.get(id) {
        Some(entry) if !entry.premises.is_empty() && entry.conclusion.is_none() => {
            ("rule not", RULE, "⊥")
        }
        Some(entry) if !entry.premises.is_empty() => ("rule", RULE, "⇒"),
        _ => ("claim", CLAIM, ""),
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

pub fn plane(end: &View, then: &View, world: &World, classes: &dyn Fn(&str) -> String) -> AnyView {
    let xs = || world.at.values().map(|at| at.0);
    let ys = || world.at.values().map(|at| at.1);
    let (left, top) = (xs().min().unwrap_or(0), ys().min().unwrap_or(0));
    let (dx, dy) = (MARGIN - left, MARGIN - top);
    let (w, h) = (
        xs().max().unwrap_or(0) - left + 2 * MARGIN,
        ys().max().unwrap_or(0) - top + 2 * MARGIN,
    );
    let float = |value: i64| i32::try_from(value).map_or(0.0, f64::from);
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
    let places: Vec<(&String, (i64, i64))> = world.at.iter().map(|(id, at)| (id, *at)).collect();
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
    let spots: Vec<AnyView> = world
        .at
        .iter()
        .map(|(id, (x, y))| {
            let (kind, (sw, sh), glyph) = shape(end, id);
            let label = crate::label(end, id);
            let words = visible(&line(end, id));
            let title = format!("{label} {words}");
            let member = if within.contains_key(id) {
                " bundled"
            } else {
                ""
            };
            let inside = match glyph {
                "" => view! { <span class="said">{words}</span> }.into_any(),
                _ => glyph.into_any(),
            };
            view! {
                <a
                    class=format!("spot {kind} {}{}{member}", shown(id), classes(id))
                    style=format!(
                        "left:{}px;top:{}px;width:{sw}px;height:{sh}px",
                        x + dx - sw / 2,
                        y + dy - sh / 2,
                    )
                    href=focus::on(&label)
                    data-claim
                    data-key=id.clone()
                    data-sets=sets(&[id])
                    data-peek=title.clone()
                    aria-label=title
                >
                    {inside}
                </a>
            }
            .into_any()
        })
        .chain(bundled.iter().map(|bundle| {
            let glyphs: Vec<AnyView> = bundle
                .members
                .iter()
                .map(|id| {
                    let (_, _, glyph) = shape(end, id);
                    view! { <b class=shown(id)>{glyph}</b> }.into_any()
                })
                .collect();
            let tone = severest(
                &bundle
                    .members
                    .iter()
                    .map(|id| shown(id))
                    .collect::<Vec<_>>(),
            );
            let title = visible(
                &bundle
                    .members
                    .iter()
                    .map(|id| format!("{} {}", crate::label(end, id), line(end, id)))
                    .collect::<Vec<_>>()
                    .join("\n"),
            );
            let members = bundle
                .members
                .iter()
                .map(|id| id.as_str())
                .collect::<Vec<_>>()
                .join(" ");
            let (width, height) = (bundle.width, RULE.1);
            view! {
                <span
                    class=format!("spot rule bundle {tone}")
                    style=format!(
                        "left:{}px;top:{}px;width:{width}px;height:{height}px",
                        bundle.at.0 + dx - width / 2,
                        bundle.at.1 + dy - height / 2,
                    )
                    data-key=bundle.key.clone()
                    data-members=members
                    data-sets=sets(&bundle.members)
                    title=title
                >
                    {glyphs}
                </span>
            }
            .into_any()
        }))
        .collect();
    let boxes: BTreeMap<&str, (f64, f64, f64, f64)> = world
        .at
        .iter()
        .map(|(id, &(x, y))| {
            let (_, (sw, sh), _) = shape(end, id);
            (
                id.as_str(),
                (float(x + dx), float(y + dy), float(sw), float(sh)),
            )
        })
        .chain(bundled.iter().map(|bundle| {
            let (x, y) = (bundle.at.0 + dx, bundle.at.1 + dy);
            (
                bundle.key.as_str(),
                (float(x), float(y), float(bundle.width), float(RULE.1)),
            )
        }))
        .collect();
    let edges: Vec<(&String, &String, &'static str)> = end
        .claims
        .iter()
        .flat_map(|(rule, entry)| {
            entry
                .premises
                .iter()
                .map(move |premise| (premise, rule, Edge::Premise))
                .chain(
                    entry
                        .conclusion
                        .iter()
                        .map(move |conclusion| (rule, conclusion, Edge::Conclusion)),
                )
        })
        .map(|(a, b, edge)| {
            let tone = if born(a) && born(b) {
                shade(then, a, b, edge)
            } else {
                "unborn"
            };
            (a, b, tone)
        })
        .collect();
    let lines = edges.iter().filter_map(|&(a, b, tone)| {
        let d = straight(*boxes.get(a.as_str())?, *boxes.get(b.as_str())?);
        let bundle = [a, b].into_iter().find_map(|id| within.get(id));
        let member = if bundle.is_some() { " bundled" } else { "" };
        Some(
            view! {
                <path
                    class=format!("line {tone}{member}")
                    data-key=format!("{a}>{b}")
                    data-a=a.clone()
                    data-b=b.clone()
                    data-bundle=bundle.map(|key| (*key).to_owned())
                    d=d
                />
            }
            .into_any(),
        )
    });
    let ties = bundled.iter().flat_map(|bundle| {
        let members: BTreeSet<&String> = bundle.members.iter().copied().collect();
        let touching: Vec<(&String, &str)> = edges
            .iter()
            .filter_map(
                |&(a, b, tone)| match (members.contains(&a), members.contains(&b)) {
                    (true, false) => Some((b, tone)),
                    (false, true) => Some((a, tone)),
                    (true, true) | (false, false) => None,
                },
            )
            .collect();
        let sides: BTreeSet<&String> = touching.iter().map(|(side, _)| *side).collect();
        let key = bundle.key.as_str();
        sides
            .into_iter()
            .filter_map(|side| {
                let tones: Vec<&str> = touching
                    .iter()
                    .filter(|(other, _)| *other == side)
                    .map(|(_, tone)| *tone)
                    .collect();
                let tone = severest(&tones);
                let d = straight(*boxes.get(side.as_str())?, *boxes.get(key)?);
                Some(
                    view! {
                        <path
                            class=format!("line {tone} tie")
                            data-key=format!("{side}>{key}")
                            data-a=side.clone()
                            data-b=key.to_owned()
                            data-bundle=key.to_owned()
                            d=d
                        />
                    }
                    .into_any(),
                )
            })
            .collect::<Vec<_>>()
    });
    let paths: Vec<AnyView> = lines.chain(ties).collect();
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
    let class = format!("plane{}", world.dense());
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
