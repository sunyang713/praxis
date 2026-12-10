use super::world::World;
use super::{CHANGES, Change, badges, encode, escape, line, said, tone};
use praxis_core::{Action, Exit, Line, Reconciliation, Type, Worse};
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

const CLAIM: (i64, i64) = (84, 26);
const RULE: (i64, i64) = (72, 20);
const MARGIN: i64 = 700;
const NEAR: usize = 6;
const TONES: [&str; 4] = ["accepted", "contested", "contradiction", "open"];

pub const KEY: &str = r#"<div class="key"><b>Key</b><span title="A claim: a proposition and a task at once. One that is not accepted is work to do."><span class="k card"></span>a claim</span><span title="A claim with premises: its premises give its conclusion, and a machine proves that they do."><span class="k rule">⇒</span>a claim with premises</span><span title="A NOT: a claim with premises and no conclusion. Its premises are not all true."><span class="k rule not">⊥</span>a NOT</span><span><svg viewBox="0 0 28 8"><path class="line accepted" d="M1 4H27"/></svg>accepted</span><span><svg viewBox="0 0 28 8"><path class="line contested" d="M1 4H27"/></svg>contested</span><span><svg viewBox="0 0 28 8"><path class="line contradiction" d="M1 4H27"/></svg>in a contradiction</span><span><svg viewBox="0 0 28 8"><path class="line" d="M1 4H27"/></svg>not accepted</span><span><svg viewBox="0 0 28 8"><path class="line version" d="M1 4H27"/></svg>a revision</span><span class="how">drag to move · pinch to zoom · double-click to frame</span></div>"#;

#[derive(Clone, Copy)]
pub enum Edge {
    Premise,
    Conclusion,
}

pub struct Moment<'a> {
    pub tag: &'a str,
    pub keep: &'a str,
    pub mine: Option<&'a str>,
    pub world: &'a World,
    pub end: &'a Reconciliation,
    pub then: &'a Reconciliation,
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

pub fn stroke(read: &Reconciliation, id: &str) -> &'static str {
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

fn held(read: &Reconciliation, id: &str) -> &'static str {
    let marks = badges(read, id);
    let within = |set: &str| marks.iter().any(|mark| mark.0 == set);
    match (within("contested"), within("accepted")) {
        (true, _) => "contested",
        (false, true) => "accepted",
        (false, false) => "open",
    }
}

pub fn shade(read: &Reconciliation, from: &str, to: &str, edge: Edge) -> &'static str {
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

fn shape(read: &Reconciliation, id: &str) -> (&'static str, (i64, i64), &'static str) {
    match read.claims.get(id) {
        Some(entry) if !entry.premises.is_empty() && entry.conclusion.is_none() => {
            ("rule not", RULE, "⊥")
        }
        Some(entry) if !entry.premises.is_empty() => ("rule", RULE, "⇒"),
        _ => ("claim", CLAIM, ""),
    }
}

pub fn named(read: &Reconciliation, action: &Action) -> BTreeSet<String> {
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
    read: &Reconciliation,
    action: &Action,
    claim: &dyn Fn(&str) -> String,
) -> (&'static str, String) {
    let machine = |id: &str| format!("the machine <code>{}</code>", crate::abbrev(id));
    let all = |ids: &BTreeSet<String>, each: &dyn Fn(&str) -> String| {
        ids.iter().map(|id| each(id)).collect::<Vec<_>>().join(", ")
    };
    match &action.r#type {
        Type::Claim { claim: id } => ("✎", format!("claim {}", claim(id))),
        Type::Revise {
            revision: Line::Claim(id),
            revises,
        } => (
            "↻",
            format!("revise: {} revises {}", claim(id), all(revises, claim)),
        ),
        Type::Revise {
            revision: Line::Machine(id),
            revises,
        } => (
            "↻",
            format!("revise: {} revises {}", machine(id), all(revises, &machine)),
        ),
        Type::Assign {
            claim: id,
            machine: by,
        } => ("→", format!("assign {} to {}", claim(id), machine(by))),
        Type::Withdraw { assigns } => (
            "⨯",
            format!(
                "withdraw {}",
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
            format!("sign {}: {} proved it", claim(id), machine(by)),
        ),
        Type::Sign {
            claim: id,
            machine: by,
            exit: Exit::NotProved,
        } => (
            "✗",
            format!("sign {}: {} did not prove it", claim(id), machine(by)),
        ),
    }
}

pub struct Spot<'a> {
    pub end: &'a Reconciliation,
    pub then: &'a Reconciliation,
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
        r#"<a class="spot {kind} {tone}{classes}" style="left:{}px;top:{}px;width:{sw}px;height:{sh}px" href="{href}" data-key="{id}" data-sets="{sets}" title="{title}">{label}{glyph}</a>"#,
        x - sw / 2,
        y - sh / 2
    )
}

pub fn page(moment: &Moment<'_>) -> (String, String) {
    let Moment {
        tag,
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
            r#"<a href="/claim/{}?tag={}{keep}">{}</a>"#,
            encode(&label),
            encode(tag),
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
    let spots: String = world
        .at
        .iter()
        .map(|(id, (x, y))| {
            let current = if now.contains(id) { " now" } else { "" };
            let mark = marked
                .get(id)
                .map_or_else(String::new, |class| format!(" m-{class}"));
            let href = format!(
                "/claim/{}?tag={}{keep}",
                encode(&crate::label(end, id)),
                encode(tag)
            );
            spot(
                id,
                &Spot {
                    end,
                    then,
                    at: (x + dx, y + dy),
                    classes: &format!("{current}{mark}"),
                    href: &href,
                },
            )
        })
        .collect();
    let placed = |id: &str| {
        world.at.get(id).map(|&(x, y)| {
            let (_, (sw, sh), _) = shape(end, id);
            (float(x + dx), float(y + dy), float(sw), float(sh))
        })
    };
    let paths: String = end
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
        .filter_map(|(a, b, edge)| {
            let (from, to) = (placed(a)?, placed(b)?);
            let (x1, y1) = rim(from, (to.0, to.1));
            let (x2, y2) = rim(to, (from.0, from.1));
            let (mx, my) = (
                (x1 + x2) / 2.0 - (y2 - y1) * 0.15,
                (y1 + y2) / 2.0 + (x2 - x1) * 0.15,
            );
            let tone = if born(a) && born(b) {
                shade(then, a, b, edge)
            } else {
                "unborn"
            };
            Some(format!(
                r#"<path class="line {tone}" data-key="{a}>{b}" data-a="{a}" data-b="{b}" d="M{x1:.0} {y1:.0} Q{mx:.0} {my:.0} {x2:.0} {y2:.0}"/>"#
            ))
        })
        .collect();
    let markers: String = TONES
        .iter()
        .map(|shown| {
            format!(
                r#"<marker id="m-{shown}" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="9" markerHeight="9" markerUnits="userSpaceOnUse" orient="auto-start-reverse"><path class="tip {shown}" d="M0 1L9 5L0 9z"/></marker>"#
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
                Type::Sign { machine, .. } => (Some(machine), Some("sign")),
                Type::Assign { machine, .. } => (Some(machine), Some("assignment")),
                Type::Revise { .. } => (None, Some("revision")),
                Type::Withdraw { .. } => (None, Some("withdrawal")),
                Type::Claim { .. } => (None, None),
            };
            let tagged = escape(tag);
            let untrusted = match (
                what,
                end.keys.contains(&action.key),
                machine.is_none_or(|machine| end.machines.contains(machine)),
            ) {
                (None, ..) | (Some(_), true, true) => String::new(),
                (Some(what), false, _) => format!(
                    r#"<p class="note untrusted">This {what} counts in no reading of the tag {tagged}, which does not trust the key <code>{key}</code>.</p>"#
                ),
                (Some(what), true, false) => format!(
                    r#"<p class="note untrusted">This {what} counts in no reading of the tag {tagged}, which does not trust the machine <code>{}</code>.</p>"#,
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
                r#"<a class="act{current}" href="/log?tag={}&at={number}{keep}"><span class="n">{number}</span><i>{icon}</i><span class="said">{sentence}</span></a>"#,
                encode(tag)
            )
        })
        .collect();
    let back = encode(tag);
    (
        format!("the graph after {at} of {total} actions"),
        format!(
            r#"<nav class="trail"><a href="/?tag={back}{keep}">the store</a> › <b>the graph</b></nav><div class="canvas"><div class="plane" style="width:{w}px;height:{h}px"><svg class="lines" width="{w}" height="{h}" viewBox="0 0 {w} {h}"><defs>{markers}</defs>{paths}</svg>{spots}</div></div><div class="strip"><div class="scrub"><button type="button" data-step="-1" title="the action before">◀</button><button type="button" class="play">▶ play</button><button type="button" data-step="1" title="the action after">▶</button><input type="range" min="1" max="{total}" value="{at}" aria-label="the actions read"><span class="at">{at} / {total}</span></div></div><aside class="inspector"><h3>The log</h3><p class="note">The log is the store's actions, and no action in it changes. A key signs each action, and a reading is a function of the log and of the machines and keys that the tag trusts. The map reads the store after its first {at} actions, and after the last it is the whole graph as the tag reads it now. Click a count to light its claims on the map. Zoomed out, the map draws a claim's lines when the pointer rests on it, and every line as the view comes in close.</p>{detail}<h3>What it changed</h3>{changed}<h3>Around it</h3><div class="acts">{rows}</div>{KEY}</aside>"#
        ),
    )
}
