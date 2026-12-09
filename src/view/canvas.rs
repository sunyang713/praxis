use super::world::World;
use super::{badge, badges, encode, escape, line, said, tone};
use praxis_core::{Reconciliation, Term, query};
use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;

const WITH_CONCLUSION: &str = "(image (converse conclusion) *)";
const TRAIL: usize = 12;
const CARD: (i64, i64) = (212, 70);
const FOCUS: (i64, i64) = (320, 124);
const RULE: (i64, i64) = (132, 30);
const MORE: (i64, i64) = (164, 30);
const PAD: i64 = 18;
const PASSES: usize = 80;
const MARGIN: i64 = 700;
const TONES: [&str; 5] = ["accepted", "contested", "contradiction", "open", "version"];
const MORES: [(&str, i64, i64); 3] = [
    ("more-above", 0, -190),
    ("more-below", 0, 190),
    ("more-nots", 360, 0),
];

pub enum Show {
    Standing,
    All,
}

pub struct Scene<'a> {
    pub tag: &'a str,
    pub keep: &'a str,
    pub trail: &'a [String],
    pub me: Option<&'a str>,
    pub show: &'a Show,
    pub marks: &'a BTreeMap<String, (&'static str, &'static str)>,
    pub panel: &'a str,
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
    More,
}

#[derive(Clone)]
struct Item {
    key: String,
    id: String,
    shape: Shape,
    caption: String,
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
        Shape::More => MORE,
    }
}

fn around(
    read: &Reconciliation,
    term: String,
    show: &Show,
    fold: &Fold,
) -> Result<Around, Box<dyn Error>> {
    let members = query(read, &term.parse::<Term>()?)?;
    let (shown, folded): (Vec<String>, Vec<String>) =
        members.into_iter().partition(|id| match (show, fold) {
            (Show::All, _) | (_, Fold::Nothing) => true,
            (Show::Standing, Fold::Unaccepted) => badges(read, id)
                .iter()
                .any(|(set, ..)| ["accepted", "contested"].contains(set)),
        });
    Ok(Around {
        term,
        shown,
        folded: folded.len(),
    })
}

fn stroke(read: &Reconciliation, id: &str) -> &'static str {
    let accepted = read.sets.get("accepted");
    match read.claims.get(id) {
        Some(entry)
            if !entry.premises.is_empty()
                && entry.conclusion.is_none()
                && accepted.is_some_and(|set| {
                    set.contains(id) && entry.premises.iter().all(|premise| set.contains(premise))
                }) =>
        {
            "contradiction"
        }
        _ => tone(&badges(read, id)),
    }
}

fn premises(read: &Reconciliation, id: &str) -> Vec<String> {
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

fn spaced(nodes: Vec<Node>, focus: &str) -> Vec<Node> {
    (0..PASSES).fold(nodes, |nodes, _| {
        nodes
            .iter()
            .enumerate()
            .map(|(at, node)| {
                let (w, h) = size(node.item.shape);
                let (dx, dy) = nodes
                    .iter()
                    .enumerate()
                    .filter(|(other, _)| *other != at && node.item.key != focus)
                    .fold((0, 0), |(dx, dy), (other, near)| {
                        let (nw, nh) = size(near.item.shape);
                        let over_x = (w + nw) / 2 + PAD - (node.cx - near.cx).abs();
                        let over_y = (h + nh) / 2 + PAD - (node.cy - near.cy).abs();
                        let share = if near.item.key == focus { 1 } else { 2 };
                        let away = |gap: i64| match gap.signum() {
                            0 if at < other => -1,
                            0 => 1,
                            sign => sign,
                        };
                        match (over_x > 0 && over_y > 0, over_x < over_y) {
                            (false, _) => (dx, dy),
                            (true, true) => {
                                (dx + away(node.cx - near.cx) * (over_x / share + 1), dy)
                            }
                            (true, false) => {
                                (dx, dy + away(node.cy - near.cy) * (over_y / share + 1))
                            }
                        }
                    });
                Node {
                    cx: node.cx + dx,
                    cy: node.cy + dy,
                    ..node.clone()
                }
            })
            .collect()
    })
}

fn bounds(node: &Node) -> (f64, f64, f64, f64) {
    let (w, h) = size(node.item.shape);
    let float = |value: i64| i32::try_from(value).map_or(0.0, f64::from);
    (float(node.cx), float(node.cy), float(w), float(h))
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

fn curve(a: &Node, b: &Node) -> String {
    let (ab, bb) = (bounds(a), bounds(b));
    let (x1, y1) = rim(ab, (bb.0, bb.1));
    let (x2, y2) = rim(bb, (ab.0, ab.1));
    let (dx, dy) = (x2 - x1, y2 - y1);
    let (mx, my) = ((x1 + x2) / 2.0 - dy * 0.15, (y1 + y2) / 2.0 + dx * 0.15);
    format!("M{x1:.0} {y1:.0} Q{mx:.0} {my:.0} {x2:.0} {y2:.0}")
}

fn drawn(
    read: &Reconciliation,
    node: &Node,
    changed: &BTreeMap<String, (&'static str, &'static str)>,
) -> String {
    let (w, h) = size(node.item.shape);
    let place = format!(
        "left:{}px;top:{}px;width:{w}px;height:{h}px",
        node.cx - w / 2,
        node.cy - h / 2
    );
    let id = node.item.id.as_str();
    let (marked, change) = changed.get(id).map_or_else(
        || (String::new(), String::new()),
        |(class, words)| {
            (
                format!(" marked m-{class}"),
                format!(r#"<span class="change">{words}</span>"#),
            )
        },
    );
    let key = &node.item.key;
    let href = &node.item.href;
    let label = crate::label(read, id);
    let marks = badges(read, id);
    let title = escape(&line(read, id));
    match node.item.shape {
        Shape::Card => {
            let tone = tone(&marks);
            let state: String = marks
                .first()
                .map(|(set, icon, words)| {
                    format!(r#"<span class="state {set}"><i>{icon}</i>{words}</span>"#)
                })
                .unwrap_or_default();
            let icons: String = marks
                .iter()
                .skip(1)
                .map(|(set, icon, words)| {
                    format!(r#"<i class="more-state {set}" title="{words}">{icon}</i>"#)
                })
                .collect();
            let caption = if node.item.caption.is_empty() {
                String::new()
            } else {
                format!(r#"<span class="caption">{}</span>"#, node.item.caption)
            };
            let text = said(read, id);
            format!(
                r#"<a class="node card {tone}{marked}" style="{place}" href="{href}" data-claim data-key="{key}" title="{title}"><span class="head"><b class="px">{label}</b>{state}{icons}{caption}{change}</span><span class="text">{text}</span></a>"#
            )
        }
        Shape::Focus => {
            let tone = tone(&marks);
            let shown: String = marks.iter().map(badge).collect();
            let text = said(read, id);
            format!(
                r#"<div class="node focus {tone}{marked}" style="{place}" data-focus data-key="{key}"><span class="head"><b class="px">{label}</b>{shown}{change}</span><span class="text">{text}</span></div>"#
            )
        }
        Shape::Rule => {
            let tone = stroke(read, id);
            let icon = marks.first().map_or("", |mark| mark.1);
            let (glyph, not) = if read
                .claims
                .get(id)
                .is_some_and(|entry| entry.conclusion.is_some())
            {
                ("⇒", "")
            } else {
                ("⊥", " not")
            };
            let text = said(read, id);
            format!(
                r#"<a class="node rule{not} {tone}{marked}" style="{place}" href="{href}" data-claim data-key="{key}" title="{text}"><i>{icon}</i><b class="px">{label}</b><span class="glyph">{glyph}</span></a>"#
            )
        }
        Shape::More => {
            let caption = &node.item.caption;
            format!(
                r#"<a class="node more" style="{place}" href="{href}" data-key="{key}">{caption}</a>"#
            )
        }
    }
}

pub fn claim(
    read: &Reconciliation,
    scene: &Scene<'_>,
    name: &str,
) -> Result<(String, String), Box<dyn Error>> {
    let Scene {
        tag,
        keep,
        trail,
        me,
        show,
        marks: changed,
        panel,
        world,
    } = *scene;
    let id = crate::named(read, name)?;
    let entry = read
        .claims
        .get(&id)
        .ok_or_else(|| format!("no claim {name}"))?;
    let label = crate::label(read, &id);
    let hop = trail
        .iter()
        .chain([&label])
        .skip((trail.len() + 1).saturating_sub(TRAIL))
        .cloned()
        .collect::<Vec<_>>()
        .join(",");
    let href = |to: &str| {
        format!(
            "/claim/{}?tag={}{keep}&trail={}",
            encode(&crate::label(read, to)),
            encode(tag),
            encode(&hop)
        )
    };
    let here = format!(
        "/claim/{}?tag={}{keep}&trail={}",
        encode(&label),
        encode(tag),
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
    let item = |to: &str, caption: &str| Item {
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
        caption: caption.to_owned(),
        href: href(to),
    };
    let rules: Vec<&String> = gives_it
        .shown
        .iter()
        .chain(&it_gives.shown)
        .chain(&nots.shown)
        .chain(std::iter::once(&id).filter(|_| !entry.premises.is_empty()))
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
        .chain(
            [
                ("more-above", gives_it.folded),
                ("more-below", it_gives.folded),
                ("more-nots", nots.folded),
            ]
            .into_iter()
            .filter(|(_, folded)| *folded > 0)
            .map(|(key, folded)| Item {
                key: key.to_owned(),
                id: String::new(),
                shape: Shape::More,
                caption: format!("{folded} not accepted"),
                href: format!("{here}&all=1"),
            }),
        )
        .collect();
    let visible: Vec<Item> = listed.into_iter().fold(Vec::new(), |kept, item| {
        if kept.iter().any(|other: &Item| other.key == item.key) {
            kept
        } else {
            kept.into_iter().chain([item]).collect()
        }
    });
    let home = world.at.get(&id).copied().unwrap_or((0, 0));
    let loose: Vec<Node> = visible
        .iter()
        .map(|item| {
            let (cx, cy) = MORES.iter().find(|(key, ..)| *key == item.key).map_or_else(
                || {
                    world.at.get(&item.id).map_or(home, |&(x, y)| {
                        let lens = 900.0;
                        let float = |value: i64| i32::try_from(value).map_or(0.0, f64::from);
                        let (dx, dy) = (float(x - home.0), float(y - home.1));
                        let pulled = lens / ((dx * dx + dy * dy).sqrt() + lens);
                        (
                            home.0 + (dx * pulled).round() as i64,
                            home.1 + (dy * pulled).round() as i64,
                        )
                    })
                },
                |(_, dx, dy)| (home.0 + dx, home.1 + dy),
            );
            Node {
                item: item.clone(),
                cx,
                cy,
            }
        })
        .collect();
    let settled = spaced(loose, &id);
    let shown: BTreeSet<&str> = settled.iter().map(|node| node.item.key.as_str()).collect();
    let stars: Vec<(&String, (i64, i64))> = world
        .at
        .iter()
        .filter(|(star, _)| !shown.contains(star.as_str()))
        .map(|(star, at)| (star, *at))
        .collect();
    let low = (
        settled
            .iter()
            .map(|node| node.cx - size(node.item.shape).0 / 2)
            .chain(stars.iter().map(|(_, at)| at.0))
            .min()
            .unwrap_or(0),
        settled
            .iter()
            .map(|node| node.cy - size(node.item.shape).1 / 2)
            .chain(stars.iter().map(|(_, at)| at.1))
            .min()
            .unwrap_or(0),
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
    let (w, h) = (
        nodes
            .iter()
            .map(|node| node.cx + size(node.item.shape).0 / 2)
            .chain(stars.iter().map(|(_, at)| at.0 + shift.0))
            .max()
            .unwrap_or(0)
            + MARGIN,
        nodes
            .iter()
            .map(|node| node.cy + size(node.item.shape).1 / 2)
            .chain(stars.iter().map(|(_, at)| at.1 + shift.1))
            .max()
            .unwrap_or(0)
            + MARGIN,
    );
    let held = |premise: &str| {
        let marks = badges(read, premise);
        let within = |set: &str| marks.iter().any(|mark| mark.0 == set);
        match (within("contested"), within("accepted")) {
            (true, _) => "contested",
            (false, true) => "accepted",
            (false, false) => "open",
        }
    };
    let fires = |rule: &str| match (
        read.sets.get("accepted").zip(read.claims.get(rule)),
        held(rule),
    ) {
        (Some((set, entry)), _)
            if set.contains(rule) && entry.premises.iter().all(|premise| set.contains(premise)) =>
        {
            "accepted"
        }
        (_, "contested") => "contested",
        _ => "open",
    };
    let edges: BTreeMap<(String, String), &'static str> = rules
        .iter()
        .flat_map(|rule| {
            let refutes = read
                .claims
                .get(*rule)
                .is_some_and(|entry| entry.conclusion.is_none());
            premises(read, rule)
                .into_iter()
                .map(|premise| {
                    let shade = if refutes && stroke(read, rule) == "contradiction" {
                        "contradiction"
                    } else {
                        held(&premise)
                    };
                    ((premise, (*rule).clone()), shade)
                })
                .chain(
                    read.claims
                        .get(*rule)
                        .and_then(|entry| entry.conclusion.clone())
                        .map(|conclusion| (((*rule).clone(), conclusion), fires(rule))),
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
        .chain(
            MORES
                .iter()
                .map(|(key, ..)| ((id.clone(), (*key).to_owned()), "open")),
        )
        .collect();
    let placed: BTreeMap<&str, &Node> = nodes
        .iter()
        .map(|node| (node.item.key.as_str(), node))
        .collect();
    let lines: Vec<(&'static str, String)> = edges
        .iter()
        .filter_map(|((a, b), tone)| {
            let (from, to) = (placed.get(a.as_str())?, placed.get(b.as_str())?);
            let shown = kind(tone);
            let d = curve(from, to);
            Some((
                shown,
                format!(
                    r#"<path class="line {shown}" data-a="{a}" data-b="{b}" d="{d}" marker-end="url(#m-{shown})"/>"#
                ),
            ))
        })
        .collect();
    let paths: String = lines
        .iter()
        .filter(|(shown, _)| *shown == "open")
        .chain(lines.iter().filter(|(shown, _)| *shown != "open"))
        .map(|(_, line)| line.as_str())
        .collect();
    let markers: String = TONES
        .iter()
        .map(|shown| {
            format!(
                r#"<marker id="m-{shown}" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="9" markerHeight="9" markerUnits="userSpaceOnUse" orient="auto-start-reverse"><path class="tip {shown}" d="M0 1L9 5L0 9z"/></marker>"#
            )
        })
        .collect();
    let dots: String = stars
        .iter()
        .map(|(star, (x, y))| {
            let tone = kind(stroke(read, star));
            let (x, y) = (x + shift.0, y + shift.1);
            let r = if read
                .claims
                .get(*star)
                .is_some_and(|entry| entry.premises.is_empty())
            {
                4
            } else {
                2
            };
            let link = href(star);
            let title = escape(&format!("{} {}", crate::label(read, star), line(read, star)));
            format!(
                r#"<a href="{link}"><circle class="dot {tone}" cx="{x}" cy="{y}" r="{r}"><title>{title}</title></circle></a>"#
            )
        })
        .collect();
    let cards: String = nodes
        .iter()
        .map(|node| drawn(read, node, changed))
        .collect();
    let marks = badges(read, &id);
    let shown: String = marks.iter().map(badge).collect();
    let stated = if entry.premises.is_empty() {
        format!(
            r#"<div class="statement">{}</div>"#,
            escape(&String::from_utf8_lossy(&entry.statement))
        )
    } else {
        format!(r#"<p class="shape">{}</p>"#, said(read, &id))
    };
    let reading = escape(&crate::reading(read, &id));
    let why: String = crate::unaccepted(read, tag, &id)
        .iter()
        .map(|line| format!("<li>{}</li>", escape(line)))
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
    let machines: String = if assigned.is_empty() {
        r#"<li class="none">no machine that the tag trusts is assigned to it</li>"#.to_owned()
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
                    (true, true, _) => ("±", "proved it under one key, not under another"),
                    (true, false, _) => ("✓", "proved it"),
                    (false, true, _) => ("✗", "did not prove it"),
                    (false, false, true) => ("⧗", "is running on it"),
                    (false, false, false) => ("◌", "has not run on it"),
                };
                let q = encode(&format!("(image (converse assignment) \"{machine}\")"));
                let tag = encode(tag);
                let bytes = read
                    .bytes
                    .get(*machine)
                    .filter(|bytes| bytes.len() < 600)
                    .and_then(|bytes| std::str::from_utf8(bytes).ok())
                    .map(escape)
                    .unwrap_or_default();
                let abbrev = crate::abbrev(machine);
                let mine = if me == Some(machine.as_str()) {
                    " your machine"
                } else {
                    ""
                };
                format!(
                    r#"<li><a href="/?q={q}&tag={tag}{keep}" title="{bytes}"><code>{abbrev}</code>{mine}</a> <span class="badge"><i>{icon}</i>{words}</span></li>"#
                )
            })
            .collect()
    };
    let directions: Vec<(&str, &Around)> = if entry.premises.is_empty() {
        vec![("What gives it", &gives_it), ("What it gives", &it_gives)]
    } else {
        vec![("Its premises", &own), ("Its conclusion", &concluded)]
    }
    .into_iter()
    .chain([
        ("The NOTs that name it", &nots),
        ("Its earlier versions", &earlier),
        ("Its later versions", &later),
    ])
    .collect();
    let listed: String = directions
        .iter()
        .map(|(title, around)| {
            let q = encode(&around.term);
            let tag = encode(tag);
            let term = escape(&around.term);
            let shown = crate::plural(around.shown.len(), "claim");
            let folded = if around.folded == 0 {
                String::new()
            } else {
                format!(", {} not accepted and folded", around.folded)
            };
            format!(
                r#"<dt>{title}</dt><dd>{shown} shown{folded} <a class="term" href="/?q={q}&tag={tag}{keep}" title="list these claims">{term}</a></dd>"#
            )
        })
        .collect();
    let toggle = match (show, directions.iter().any(|(_, around)| around.folded > 0)) {
        (Show::All, _) => format!(
            r#"<p><a class="toggle" href="{here}">Fold the claims that are not accepted</a></p>"#
        ),
        (Show::Standing, true) => format!(
            r#"<p><a class="toggle" href="{here}&all=1">Show the claims that are not accepted</a></p>"#
        ),
        (Show::Standing, false) => String::new(),
    };
    let crumbs: String = trail
        .iter()
        .enumerate()
        .map(|(at, crumb)| {
            format!(
                r#"<a href="/claim/{}?tag={}{keep}&trail={}">{}</a> › "#,
                encode(crumb),
                encode(tag),
                encode(&trail.get(..at).unwrap_or_default().join(",")),
                escape(crumb)
            )
        })
        .collect();
    let back = encode(tag);
    let tone = tone(&marks);
    Ok((
        format!("{label} {}", line(read, &id)),
        format!(
            r#"<nav class="trail"><a href="/?tag={back}{keep}">the store</a> › {crumbs}<b>{label}</b></nav><div class="canvas"><div class="plane" style="width:{w}px;height:{h}px"><svg class="world" width="{w}" height="{h}" viewBox="0 0 {w} {h}">{dots}</svg><svg class="lines" width="{w}" height="{h}" viewBox="0 0 {w} {h}"><defs>{markers}</defs>{paths}</svg>{cards}</div></div><aside class="inspector {tone}">{panel}<h3>The claim</h3><div class="head"><b class="px">{label}</b>{shown}</div>{stated}<p class="reading">{reading}</p><ul class="why">{why}</ul><h3>Machines</h3><ul class="machines">{machines}</ul><h3>Around it</h3><dl class="around">{listed}</dl>{toggle}<p class="id">{id}</p></aside>"#
        ),
    ))
}
