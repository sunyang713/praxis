use super::part::{joined, link, said, visible};
use super::world::World;
use super::{CHANGES, Change, badges, encode, line, tone};
use leptos::prelude::*;
use praxis_core::{Action, Exit, Line, Type, View, Worse};
use std::collections::{BTreeMap, BTreeSet};

pub fn rim((cx, cy, w, h): (f64, f64, f64, f64), (tx, ty): (f64, f64)) -> (f64, f64) {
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

pub fn straight(from: (f64, f64, f64, f64), to: (f64, f64, f64, f64)) -> String {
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

const CLAIM: (i64, i64) = (160, 20);
const RULE: (i64, i64) = (36, 20);
const MARGIN: i64 = 240;
const NEAR: usize = 6;
const TONES: [&str; 4] = ["accepted", "contested", "contradiction", "open"];

const MARKS: [(&str, &str, &str, &str); 4] = [
    (
        "k card",
        "",
        "a claim",
        "A claim: a proposition and a task at once. One that is not accepted is work to do.",
    ),
    (
        "k rule",
        "⇒",
        "a claim with premises",
        "A claim with premises: its premises give its conclusion, and a machine proves that they do.",
    ),
    (
        "k rule not",
        "⊥",
        "a NOT",
        "A NOT: a claim with premises and no conclusion. Its premises are not all true.",
    ),
    (
        "k rule bundle",
        "⇒⇒⊥",
        "claims with premises among the same claims",
        "Claims with premises among the same claims, drawn as one mark. Point at the mark to see each one.",
    ),
];

const LINES: [(&str, &str); 5] = [
    ("line accepted", "accepted"),
    ("line contested", "contested"),
    ("line contradiction", "in a contradiction"),
    ("line", "not accepted"),
    ("line version", "a revision"),
];

fn key() -> AnyView {
    let marks: Vec<AnyView> = MARKS
        .into_iter()
        .map(|(class, glyph, words, title)| {
            view! { <span title=title><span class=class>{(!glyph.is_empty()).then_some(glyph)}</span>{words}</span> }.into_any()
        })
        .collect();
    let lines: Vec<AnyView> = LINES
        .into_iter()
        .map(|(class, words)| {
            view! {
                <span>
                    <svg viewBox="0 0 28 8">
                        <path class=class d="M1 4H27"/>
                    </svg>
                    {words}
                </span>
            }
            .into_any()
        })
        .collect();
    view! {
        <div class="key">
            <b>"Key"</b>
            {marks}
            {lines}
            <span class="how">"drag to move · pinch to zoom · double-click to frame"</span>
        </div>
    }
    .into_any()
}

pub fn markers(tones: &[&'static str]) -> Vec<AnyView> {
    tones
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
        .collect()
}

#[derive(Clone, Copy)]
pub enum Edge {
    Premise,
    Conclusion,
}

pub struct Moment<'a> {
    pub named_view: &'a str,
    pub keep: &'a str,
    pub mine: Option<&'a str>,
    pub world: &'a World,
    pub end: &'a View,
    pub then: &'a View,
    pub changes: &'a [(Change, Worse)],
    pub at: usize,
}

pub fn frontier(actions: &[Action]) -> BTreeSet<String> {
    let named: BTreeSet<&String> = actions.iter().flat_map(|action| &action.after).collect();
    actions
        .iter()
        .map(|action| &action.id)
        .filter(|id| !named.contains(id))
        .cloned()
        .collect()
}

pub fn frame(world: &World) -> ((i64, i64), (i64, i64)) {
    let xs = || world.at.values().map(|at| at.0);
    let ys = || world.at.values().map(|at| at.1);
    let (left, top) = (xs().min().unwrap_or(0), ys().min().unwrap_or(0));
    (
        (MARGIN - left, MARGIN - top),
        (
            xs().max().unwrap_or(0) - left + 2 * MARGIN,
            ys().max().unwrap_or(0) - top + 2 * MARGIN,
        ),
    )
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

pub fn shade(read: &View, from: &str, to: &str, edge: Edge) -> &'static str {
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

pub fn named(read: &View, action: &Action) -> BTreeSet<String> {
    match &action.r#type {
        Type::Claim { claim } | Type::Assign { claim, .. } | Type::Sign { claim, .. } => {
            BTreeSet::from([claim.clone()])
        }
        Type::Revise {
            revision: Line::Claim(claim),
            revises,
        } => revises.iter().chain([claim]).cloned().collect(),
        Type::Revise {
            revision: Line::Machine(_),
            ..
        } => BTreeSet::new(),
        Type::Withdraw { assigns } => read
            .actions
            .iter()
            .filter(|earlier| assigns.contains(&earlier.id))
            .flat_map(|earlier| named(read, earlier))
            .collect(),
    }
}

pub fn told(
    read: &View,
    action: &Action,
    claim: &dyn Fn(&str) -> AnyView,
) -> (&'static str, AnyView) {
    let machine = |id: &str| view! { "the machine "<code>{crate::abbrev(id)}</code> }.into_any();
    let all = |ids: &BTreeSet<String>, each: &dyn Fn(&str) -> AnyView| {
        joined(ids.iter().map(|id| each(id)).collect(), ", ")
    };
    match &action.r#type {
        Type::Claim { claim: id } => ("✎", view! { <code>"claim"</code>" "{claim(id)} }.into_any()),
        Type::Revise {
            revision: Line::Claim(id),
            revises,
        } => (
            "↻",
            view! { <code>"revise"</code>": "{claim(id)}" revises "{all(revises, claim)} }
                .into_any(),
        ),
        Type::Revise {
            revision: Line::Machine(id),
            revises,
        } => (
            "↻",
            view! { <code>"revise"</code>": "{machine(id)}" revises "{all(revises, &machine)} }
                .into_any(),
        ),
        Type::Assign {
            claim: id,
            machine: by,
        } => (
            "→",
            view! { <code>"assign"</code>" "{claim(id)}" to "{machine(by)} }.into_any(),
        ),
        Type::Withdraw { assigns } => (
            "⨯",
            view! {
                <code>"withdraw"</code>
                " "
                {all(
                    assigns,
                    &|assign| {
                        read.actions
                            .iter()
                            .find(|earlier| earlier.id == assign)
                            .and_then(|earlier| match &earlier.r#type {
                                Type::Assign { claim: id, machine: by } => {
                                    Some(
                                        view! { "the assignment of "{claim(id)}" to "{machine(by)} }
                                            .into_any(),
                                    )
                                }
                                Type::Claim { .. }
                                | Type::Revise { .. }
                                | Type::Withdraw { .. }
                                | Type::Sign { .. } => None,
                            })
                            .unwrap_or_else(|| {
                                view! { "the action "<code>{crate::abbrev(assign)}</code> }
                                    .into_any()
                            })
                    },
                )}
            }
            .into_any(),
        ),
        Type::Sign {
            claim: id,
            machine: by,
            exit: Exit::Proved,
        } => (
            "✓",
            view! { <code>"sign"</code>" "{claim(id)}": "{machine(by)}" proved it" }.into_any(),
        ),
        Type::Sign {
            claim: id,
            machine: by,
            exit: Exit::NotProved,
        } => (
            "✗",
            view! { <code>"sign"</code>" "{claim(id)}": "{machine(by)}" did not prove it" }
                .into_any(),
        ),
    }
}

pub struct Spot<'a> {
    pub end: &'a View,
    pub then: &'a View,
    pub at: (i64, i64),
    pub classes: &'a str,
    pub href: &'a str,
}

pub fn spot(id: &str, spot: &Spot<'_>) -> AnyView {
    let Spot {
        end,
        then,
        at: (x, y),
        classes,
        href,
    } = *spot;
    let (kind, (sw, sh), glyph) = shape(end, id);
    let words = visible(&line(end, id));
    let title = format!("{} {words}", crate::label(end, id));
    let shown = match glyph {
        "" => view! { <span class="said">{words}</span> }.into_any(),
        _ => glyph.into_any(),
    };
    let (tone, sets) = if then.claims.contains_key(id) {
        (
            stroke(then, id),
            badges(then, id)
                .iter()
                .map(|mark| mark.0)
                .collect::<Vec<_>>()
                .join(" "),
        )
    } else {
        ("unborn", String::new())
    };
    view! {
        <a
            class=format!("spot {kind} {tone}{classes}")
            style=format!(
                "left:{}px;top:{}px;width:{sw}px;height:{sh}px",
                x - sw / 2,
                y - sh / 2,
            )
            href=super::part::to(href.to_owned())
            data-key=id.to_owned()
            data-sets=sets
            data-peek=title.clone()
            aria-label=title
        >
            {shown}
        </a>
    }
    .into_any()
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

pub struct Bundle<'a> {
    pub key: String,
    pub members: Vec<&'a String>,
    pub at: (i64, i64),
    pub width: i64,
}

pub fn bundles<'a>(end: &'a View, placed: &[(&'a String, (i64, i64))]) -> Vec<Bundle<'a>> {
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

impl Bundle<'_> {
    pub fn spot(&self, end: &View, then: &View, (x, y): (i64, i64)) -> AnyView {
        let shown = |id: &str| {
            if then.claims.contains_key(id) {
                stroke(then, id)
            } else {
                "unborn"
            }
        };
        let glyphs: Vec<AnyView> = self
            .members
            .iter()
            .map(|id| {
                let (_, _, glyph) = shape(end, id);
                view! { <b class=shown(id)>{glyph}</b> }.into_any()
            })
            .collect();
        let tone = severest(&self.members.iter().map(|id| shown(id)).collect::<Vec<_>>());
        let sets = self
            .members
            .iter()
            .filter(|id| then.claims.contains_key(id.as_str()))
            .flat_map(|id| badges(then, id))
            .map(|mark| mark.0)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>()
            .join(" ");
        let title = visible(
            &self
                .members
                .iter()
                .map(|id| format!("{} {}", crate::label(end, id), line(end, id)))
                .collect::<Vec<_>>()
                .join("\n"),
        );
        let members = self
            .members
            .iter()
            .map(|id| id.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        let (width, height) = (self.width, RULE.1);
        view! {
            <span
                class=format!("spot rule bundle {tone}")
                style=format!(
                    "left:{}px;top:{}px;width:{width}px;height:{height}px",
                    x - width / 2,
                    y - height / 2,
                )
                data-key=self.key.clone()
                data-members=members
                data-sets=sets
                title=title
            >
                {glyphs}
            </span>
        }
        .into_any()
    }
}

pub fn page(moment: &Moment<'_>) -> (String, AnyView) {
    let Moment {
        named_view,
        keep,
        mine,
        world,
        end,
        then,
        changes,
        at,
    } = *moment;
    let total = end.actions.len();
    let ((dx, dy), (w, h)) = frame(world);
    let float = |value: i64| i32::try_from(value).map_or(0.0, f64::from);
    let action = at.checked_sub(1).and_then(|index| end.actions.get(index));
    let back = encode(named_view);
    let linked = |id: &str| {
        let label = crate::label(end, id);
        link(
            format!("/claim/{}?view={back}{keep}", encode(&label)),
            &label,
        )
    };
    let now = action.map_or_else(BTreeSet::new, |action| named(end, action));
    let marked: BTreeMap<&String, &str> = changes
        .iter()
        .filter_map(|(change, worse)| {
            CHANGES
                .iter()
                .find(|(known, ..)| known == change)
                .map(|(_, class, ..)| (&worse.claim, *class))
        })
        .collect();
    let born = |id: &str| then.claims.contains_key(id);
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
            let current = if now.contains(id) { " now" } else { "" };
            let mark = marked
                .get(id)
                .map_or_else(String::new, |class| format!(" m-{class}"));
            let member = if within.contains_key(id) {
                " bundled"
            } else {
                ""
            };
            let href = format!(
                "/claim/{}?view={back}{keep}",
                encode(&crate::label(end, id))
            );
            spot(
                id,
                &Spot {
                    end,
                    then,
                    at: (x + dx, y + dy),
                    classes: &format!("{current}{mark}{member}"),
                    href: &href,
                },
            )
        })
        .chain(
            bundled
                .iter()
                .map(|bundle| bundle.spot(end, then, (bundle.at.0 + dx, bundle.at.1 + dy))),
        )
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
    let detail = action.map_or_else(
        || view! { <p class="note">"The store has no action yet."</p> }.into_any(),
        |action| {
            let (icon, sentence) = told(end, action, &linked);
            let word = match &action.r#type {
                Type::Sign {
                    exit: Exit::Proved, ..
                } => "sign proved",
                Type::Sign {
                    exit: Exit::NotProved,
                    ..
                } => "sign rejected",
                other => other.word(),
            };
            let statement = match &action.r#type {
                Type::Claim { claim } => Some(view! { <p class="shape">{said(end, claim)}</p> }),
                Type::Revise { .. }
                | Type::Assign { .. }
                | Type::Withdraw { .. }
                | Type::Sign { .. } => None,
            };
            let key = crate::abbrev(&action.key);
            let yours = (mine == Some(action.key.as_str())).then_some(" · your key");
            let (machine, what) = match &action.r#type {
                Type::Sign { machine, .. } => {
                    (Some(machine), Some(view! { <code>"sign"</code> }.into_any()))
                }
                Type::Assign { machine, .. } => (Some(machine), Some("assignment".into_any())),
                Type::Revise { .. } => (None, Some("revision".into_any())),
                Type::Withdraw { .. } => (None, Some("withdrawal".into_any())),
                Type::Claim { .. } => (None, None),
            };
            let shown = visible(named_view);
            let untrusted = match (
                what,
                end.keys.contains(&action.key),
                machine.is_none_or(|machine| end.machines.contains(machine)),
            ) {
                (None, ..) | (Some(_), true, true) => None,
                (Some(what), false, _) => Some(
                    view! {
                        <p class="note untrusted">
                            "This "
                            {what}
                            {format!(
                                " does not count in the named view {shown}, whose keys do not include ",
                            )}
                            <code>{key.clone()}</code>
                            "."
                        </p>
                    }
                    .into_any(),
                ),
                (Some(what), true, false) => Some(
                    view! {
                        <p class="note untrusted">
                            "This "
                            {what}
                            {format!(
                                " does not count in the named view {shown}, whose machines do not include ",
                            )}
                            <code>
                                {machine.map_or_else(String::new, |machine| crate::abbrev(machine))}
                            </code>
                            "."
                        </p>
                    }
                    .into_any(),
                ),
            };
            view! {
                <h3>{format!("Action {at} of {total}")}</h3>
                <p class=format!("told {word}")>
                    <i>{icon}</i>
                    <span>{sentence}</span>
                </p>
                {statement}
                <p class="by">"signed by the key "<code>{key}</code>{yours}</p>
                {untrusted}
            }
            .into_any()
        },
    );
    let changed: Vec<AnyView> = if changes.is_empty() {
        vec![
            view! {
                <p class="note">
                    "No claim became accepted or stopped being accepted at this action, and no contradiction began or ended."
                </p>
            }
            .into_any(),
        ]
    } else {
        CHANGES
            .iter()
            .filter_map(|(change, class, icon, words)| {
                let these: Vec<AnyView> = changes
                    .iter()
                    .filter(|(other, _)| other == change)
                    .map(|(_, worse)| linked(&worse.claim))
                    .collect();
                (!these.is_empty()).then(|| {
                    view! {
                        <h4 class=*class>
                            <i>{*icon}</i>
                            {format!("{} {words}", these.len())}
                        </h4>
                        <p class="claims">{joined(these, " ")}</p>
                    }
                    .into_any()
                })
            })
            .collect()
    };
    let plain = |id: &str| visible(&crate::label(end, id)).into_any();
    let rows: Vec<AnyView> = end
        .actions
        .iter()
        .enumerate()
        .skip(at.saturating_sub(NEAR + 1))
        .take(2 * NEAR + 1)
        .map(|(index, action)| {
            let number = index + 1;
            let (icon, sentence) = told(end, action, &plain);
            let current = if number == at { " current" } else { "" };
            view! {
                <a
                    class=format!("act{current}")
                    href=super::part::to(format!("/log?view={back}&at={number}{keep}"))
                >
                    <span class="n">{number}</span>
                    <i>{icon}</i>
                    <span class="said">{sentence}</span>
                </a>
            }
            .into_any()
        })
        .collect();
    (
        format!("the graph after {at} of {total} actions"),
        view! {
            <nav class="trail">
                <a href=super::part::to(format!("/?view={back}{keep}"))>"the store"</a>
                " › "
                <b>"the graph"</b>
            </nav>
            {
                let plane = format!("plane{}", world.dense());
                view! {
                    <praxis_islands::Canvas>
                        <div class=plane style=format!("width:{w}px;height:{h}px")>
                            <svg class="lines" width=w height=h viewBox=format!("0 0 {w} {h}")>
                                <defs>{markers(&TONES)}</defs>
                                {paths}
                            </svg>
                            {spots}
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
                        min="1"
                        max=total
                        value=at
                        aria-label="the number of actions shown"
                    />
                    <span class="at">{format!("{at} / {total}")}</span>
                </div>
            </div>
            <aside class="inspector">
                {detail}
                <h3>"What it changed"</h3>
                {changed}
                <h3>"The actions before and after it"</h3>
                <div class="acts">{rows}</div>
                {key()}
            </aside>
        }
        .into_any(),
    )
}
