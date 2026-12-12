use super::world::World;
use super::{CHANGES, Change, badges, encode, escape, line, said, tone};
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

const CLAIM: (i64, i64) = (160, 30);
const RULE: (i64, i64) = (36, 20);
const MARGIN: i64 = 240;
const NEAR: usize = 6;
const TONES: [&str; 4] = ["accepted", "contested", "contradiction", "open"];

pub const KEY: &str = r#"<div class="key"><b>Key</b><span title="A claim: a proposition and a task at once. One that is not accepted is work to do."><span class="k card"></span>a claim</span><span title="A claim with premises: its premises give its conclusion, and a machine proves that they do."><span class="k rule">⇒</span>a claim with premises</span><span title="A NOT: a claim with premises and no conclusion. Its premises are not all true."><span class="k rule not">⊥</span>a NOT</span><span title="Claims with premises among the same claims, drawn as one mark. Point at the mark to see each one."><span class="k rule bundle">⇒⇒⊥</span>claims with premises among the same claims</span><span><svg viewBox="0 0 28 8"><path class="line accepted" d="M1 4H27"/></svg>accepted</span><span><svg viewBox="0 0 28 8"><path class="line contested" d="M1 4H27"/></svg>contested</span><span><svg viewBox="0 0 28 8"><path class="line contradiction" d="M1 4H27"/></svg>in a contradiction</span><span><svg viewBox="0 0 28 8"><path class="line" d="M1 4H27"/></svg>not accepted</span><span><svg viewBox="0 0 28 8"><path class="line version" d="M1 4H27"/></svg>a revision</span><span class="how">drag to move · pinch to zoom · double-click to frame</span></div>"#;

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
    claim: &dyn Fn(&str) -> String,
) -> (&'static str, String) {
    let machine = |id: &str| format!("the machine <code>{}</code>", crate::abbrev(id));
    let all = |ids: &BTreeSet<String>, each: &dyn Fn(&str) -> String| {
        ids.iter().map(|id| each(id)).collect::<Vec<_>>().join(", ")
    };
    match &action.r#type {
        Type::Claim { claim: id } => ("✎", format!("<code>claim</code> {}", claim(id))),
        Type::Revise {
            revision: Line::Claim(id),
            revises,
        } => (
            "↻",
            format!(
                "<code>revise</code>: {} revises {}",
                claim(id),
                all(revises, claim)
            ),
        ),
        Type::Revise {
            revision: Line::Machine(id),
            revises,
        } => (
            "↻",
            format!(
                "<code>revise</code>: {} revises {}",
                machine(id),
                all(revises, &machine)
            ),
        ),
        Type::Assign {
            claim: id,
            machine: by,
        } => (
            "→",
            format!("<code>assign</code> {} to {}", claim(id), machine(by)),
        ),
        Type::Withdraw { assigns } => (
            "⨯",
            format!(
                "<code>withdraw</code> {}",
                all(assigns, &|assign| {
                    read.actions
                        .iter()
                        .find(|earlier| earlier.id == assign)
                        .and_then(|earlier| match &earlier.r#type {
                            Type::Assign {
                                claim: id,
                                machine: by,
                            } => Some(format!(
                                "the assignment of {} to {}",
                                claim(id),
                                machine(by)
                            )),
                            Type::Claim { .. }
                            | Type::Revise { .. }
                            | Type::Withdraw { .. }
                            | Type::Sign { .. } => None,
                        })
                        .unwrap_or_else(|| {
                            format!("the action <code>{}</code>", crate::abbrev(assign))
                        })
                })
            ),
        ),
        Type::Sign {
            claim: id,
            machine: by,
            exit: Exit::Proved,
        } => (
            "✓",
            format!("<code>sign</code> {}: {} proved it", claim(id), machine(by)),
        ),
        Type::Sign {
            claim: id,
            machine: by,
            exit: Exit::NotProved,
        } => (
            "✗",
            format!(
                "<code>sign</code> {}: {} did not prove it",
                claim(id),
                machine(by)
            ),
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

pub fn spot(id: &str, spot: &Spot<'_>) -> String {
    let Spot {
        end,
        then,
        at: (x, y),
        classes,
        href,
    } = *spot;
    let (kind, (sw, sh), glyph) = shape(end, id);
    let label = crate::label(end, id);
    let title = escape(&format!("{label} {}", line(end, id)));
    let shown = match glyph {
        "" => format!(r#"<span class="said">{}</span>"#, escape(&line(end, id))),
        _ => glyph.to_owned(),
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
    format!(
        r#"<a class="spot {kind} {tone}{classes}" style="left:{}px;top:{}px;width:{sw}px;height:{sh}px" href="{href}" data-key="{id}" data-sets="{sets}" data-peek="{title}" aria-label="{title}">{shown}</a>"#,
        x - sw / 2,
        y - sh / 2
    )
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
    pub fn spot(&self, end: &View, then: &View, (x, y): (i64, i64)) -> String {
        let shown = |id: &str| {
            if then.claims.contains_key(id) {
                stroke(then, id)
            } else {
                "unborn"
            }
        };
        let glyphs: String = self
            .members
            .iter()
            .map(|id| {
                let (_, _, glyph) = shape(end, id);
                format!(r#"<b class="{}">{glyph}</b>"#, shown(id))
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
        let title = escape(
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
        let (key, width, height) = (&self.key, self.width, RULE.1);
        format!(
            r#"<span class="spot rule bundle {tone}" style="left:{}px;top:{}px;width:{width}px;height:{height}px" data-key="{key}" data-members="{members}" data-sets="{sets}" title="{title}">{glyphs}</span>"#,
            x - width / 2,
            y - height / 2
        )
    }
}

pub fn page(moment: &Moment<'_>) -> (String, String) {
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
    let link = |id: &str| {
        let label = crate::label(end, id);
        format!(
            r#"<a href="/claim/{}?view={}{keep}">{}</a>"#,
            encode(&label),
            encode(named_view),
            escape(&label)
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
    let spots: String = world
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
                "/claim/{}?view={}{keep}",
                encode(&crate::label(end, id)),
                encode(named_view)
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
    let edges: Vec<(&String, &String, &str)> = end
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
        let (member, bundle) = [a, b]
            .into_iter()
            .find_map(|id| within.get(id))
            .map_or((String::new(), String::new()), |key| {
                (" bundled".to_owned(), format!(r#" data-bundle="{key}""#))
            });
        Some(format!(
            r#"<path class="line {tone}{member}" data-key="{a}>{b}" data-a="{a}" data-b="{b}"{bundle} d="{d}"/>"#
        ))
    });
    let ties = bundled.iter().flat_map(|bundle| {
        let members: BTreeSet<&String> = bundle.members.iter().copied().collect();
        let touching: Vec<(&String, &str)> = edges
            .iter()
            .filter_map(|&(a, b, tone)| match (members.contains(&a), members.contains(&b)) {
                (true, false) => Some((b, tone)),
                (false, true) => Some((a, tone)),
                (true, true) | (false, false) => None,
            })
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
                Some(format!(
                    r#"<path class="line {tone} tie" data-key="{side}>{key}" data-a="{side}" data-b="{key}" data-bundle="{key}" d="{d}"/>"#
                ))
            })
            .collect::<Vec<_>>()
    });
    let paths: String = lines.chain(ties).collect();
    let markers: String = TONES
        .iter()
        .map(|shown| {
            format!(
                r#"<marker id="m-{shown}" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="6" markerHeight="6" markerUnits="userSpaceOnUse" orient="auto-start-reverse"><path class="tip {shown}" d="M0 1L9 5L0 9z"/></marker>"#
            )
        })
        .collect();
    let detail = action.map_or_else(
        || r#"<p class="note">The store has no action yet.</p>"#.to_owned(),
        |action| {
            let (icon, sentence) = told(end, action, &link);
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
                Type::Claim { claim } => format!(r#"<p class="shape">{}</p>"#, said(end, claim)),
                Type::Revise { .. } | Type::Assign { .. } | Type::Withdraw { .. } | Type::Sign { .. } => {
                    String::new()
                }
            };
            let key = crate::abbrev(&action.key);
            let yours = if mine == Some(action.key.as_str()) {
                " · your key"
            } else {
                ""
            };
            let (machine, what) = match &action.r#type {
                Type::Sign { machine, .. } => (Some(machine), Some("<code>sign</code>")),
                Type::Assign { machine, .. } => (Some(machine), Some("assignment")),
                Type::Revise { .. } => (None, Some("revision")),
                Type::Withdraw { .. } => (None, Some("withdrawal")),
                Type::Claim { .. } => (None, None),
            };
            let shown = escape(named_view);
            let untrusted = match (
                what,
                end.keys.contains(&action.key),
                machine.is_none_or(|machine| end.machines.contains(machine)),
            ) {
                (None, ..) | (Some(_), true, true) => String::new(),
                (Some(what), false, _) => format!(
                    r#"<p class="note untrusted">This {what} does not count in the named view {shown}, whose keys do not include <code>{key}</code>.</p>"#
                ),
                (Some(what), true, false) => format!(
                    r#"<p class="note untrusted">This {what} does not count in the named view {shown}, whose machines do not include <code>{}</code>.</p>"#,
                    machine.map_or_else(String::new, |machine| crate::abbrev(machine))
                ),
            };
            format!(
                r#"<h3>Action {at} of {total}</h3><p class="told {word}"><i>{icon}</i><span>{sentence}</span></p>{statement}<p class="by">signed by the key <code>{key}</code>{yours}</p>{untrusted}"#
            )
        },
    );
    let changed: String = if changes.is_empty() {
        r#"<p class="note">No claim became accepted or stopped being accepted at this action, and no contradiction began or ended.</p>"#.to_owned()
    } else {
        CHANGES
            .iter()
            .map(|(change, class, icon, words)| {
                let these: Vec<String> = changes
                    .iter()
                    .filter(|(other, _)| other == change)
                    .map(|(_, worse)| link(&worse.claim))
                    .collect();
                if these.is_empty() {
                    String::new()
                } else {
                    format!(
                        r#"<h4 class="{class}"><i>{icon}</i>{} {words}</h4><p class="claims">{}</p>"#,
                        these.len(),
                        these.join(" ")
                    )
                }
            })
            .collect()
    };
    let plain = |id: &str| escape(&crate::label(end, id));
    let rows: String = end
        .actions
        .iter()
        .enumerate()
        .skip(at.saturating_sub(NEAR + 1))
        .take(2 * NEAR + 1)
        .map(|(index, action)| {
            let number = index + 1;
            let (icon, sentence) = told(end, action, &plain);
            let current = if number == at { " current" } else { "" };
            format!(
                r#"<a class="act{current}" href="/log?view={}&at={number}{keep}"><span class="n">{number}</span><i>{icon}</i><span class="said">{sentence}</span></a>"#,
                encode(named_view)
            )
        })
        .collect();
    let back = encode(named_view);
    (
        format!("the graph after {at} of {total} actions"),
        format!(
            r#"<nav class="trail"><a href="/?view={back}{keep}">the store</a> › <b>the graph</b></nav><div class="canvas"><div class="plane{}" style="width:{w}px;height:{h}px"><svg class="lines" width="{w}" height="{h}" viewBox="0 0 {w} {h}"><defs>{markers}</defs>{paths}</svg>{spots}</div></div><div class="strip"><div class="scrub"><button type="button" data-step="-1" title="the action before">◀</button><button type="button" class="play">▶ play</button><button type="button" data-step="1" title="the action after">▶</button><input type="range" min="1" max="{total}" value="{at}" aria-label="the number of actions shown"><span class="at">{at} / {total}</span></div></div><aside class="inspector">{detail}<h3>What it changed</h3>{changed}<h3>The actions before and after it</h3><div class="acts">{rows}</div>{KEY}</aside>"#,
            world.dense()
        ),
    )
}
