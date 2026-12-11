use super::world::World;
use super::{badge, badges, encode, escape, line, said, tone};
use praxis_core::{Term, View, query};
use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;

const WITH_CONCLUSION: &str = "(image (converse conclusion) *)";
const TRAIL: usize = 12;
const CARD: (i64, i64) = (212, 70);
const FOCUS: (i64, i64) = (320, 150);
const RULE: (i64, i64) = (132, 30);
const PAD: i64 = 18;
const PASSES: usize = 80;
const MARGIN: i64 = 700;
const TONES: [&str; 5] = ["accepted", "contested", "contradiction", "open", "version"];

pub enum Show {
    Standing,
    All,
}

pub struct Scene<'a> {
    pub named_view: &'a str,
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

use super::log::stroke;

fn premises(read: &View, id: &str) -> Vec<String> {
    read.claims.get(id).map_or_else(Vec::new, |entry| {
        read.order
            .iter()
            .filter(|premise| entry.premises.contains(*premise))
            .cloned()
            .collect()
    })
}

const DEPTH: usize = 8;

fn beneath(read: &View, id: &str) -> (Vec<String>, usize) {
    let entry = read.claims.get(id);
    let givers: Vec<String> = read
        .order
        .iter()
        .filter(|rule| {
            !read
                .sets
                .get("revised")
                .is_some_and(|revised| revised.contains(*rule))
                && read
                    .claims
                    .get(*rule)
                    .is_some_and(|rule| rule.conclusion.as_deref() == Some(id))
        })
        .cloned()
        .collect();
    match (
        entry.is_some_and(|entry| entry.premises.is_empty()),
        givers.len() <= super::FEW,
    ) {
        (false, _) => (premises(read, id), 0),
        (true, true) => (givers, 0),
        (true, false) => {
            let total = givers.len();
            let kept: Vec<String> = givers
                .into_iter()
                .filter(|rule| {
                    badges(read, rule)
                        .iter()
                        .any(|(set, ..)| ["accepted", "contested"].contains(set))
                })
                .collect();
            let folded = total - kept.len();
            (kept, folded)
        }
    }
}

fn rests(
    read: &View,
    id: &str,
    above: &BTreeSet<String>,
    href: &dyn Fn(&str) -> String,
    me: Option<&str>,
) -> String {
    let (below, folded) = beneath(read, id);
    let path: BTreeSet<String> = above.iter().cloned().chain([id.to_owned()]).collect();
    let items: String = below
        .iter()
        .map(|to| {
            let (set, icon, words) = super::status(read, to, me);
            let label = escape(&crate::label(read, to));
            let rule = read
                .claims
                .get(to)
                .is_some_and(|entry| !entry.premises.is_empty());
            let (class, text) = if rule {
                let count = premises(read, to).len();
                (
                    "twig given",
                    format!("gives it from {}", crate::plural(count, "premise")),
                )
            } else {
                ("twig", said(read, to))
            };
            let head = format!(
                r#"<a class="{class} {set}" href="{}" data-key="{to}"><span class="badge {set}"><i>{icon}</i>{words}</span><b class="px">{label}</b>{}<span class="said">{text}</span></a>"#,
                href(to),
                super::pending(read, to)
            );
            let clashes: String = read
                .order
                .iter()
                .filter(|not| {
                    !path.contains(*not)
                        && read
                            .sets
                            .get("refuting")
                            .is_some_and(|refuting| refuting.contains(*not))
                        && read
                            .claims
                            .get(*not)
                            .is_some_and(|entry| entry.premises.contains(to))
                })
                .map(|not| {
                    let others: String = premises(read, not)
                        .iter()
                        .filter(|premise| *premise != to)
                        .map(|premise| {
                            format!(
                                r#"<a class="twig" href="{}" data-key="{premise}"><b class="px">{}</b><span class="said">{}</span></a>"#,
                                href(premise),
                                escape(&crate::label(read, premise)),
                                said(read, premise)
                            )
                        })
                        .collect::<Vec<_>>()
                        .join(" ");
                    format!(
                        r#"<li class="clash"><a href="{}" data-key="{not}"><span class="badge contradiction"><i>⊥</i>{}</span></a> cannot all be true with {others}</li>"#,
                        href(not),
                        escape(&crate::label(read, not))
                    )
                })
                .collect();
            let inner = if path.contains(to) || path.len() >= DEPTH {
                String::new()
            } else {
                rests(read, to, &path, href, me)
            };
            let open = if path.len() < 4 || !clashes.is_empty() {
                " open"
            } else {
                ""
            };
            let clashed = if clashes.is_empty() {
                String::new()
            } else {
                format!(r#"<ul class="clashes">{clashes}</ul>"#)
            };
            if inner.is_empty() {
                format!("<li>{head}{clashed}</li>")
            } else {
                format!(r#"<li><details{open}><summary>{head}</summary>{clashed}<ul>{inner}</ul></details></li>"#)
            }
        })
        .collect();
    let more = if folded == 0 {
        String::new()
    } else {
        format!(r#"<li class="folded">and {folded} more that are not accepted</li>"#)
    };
    format!("{items}{more}")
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

use super::log::rim;

fn curve(a: &Node, b: &Node) -> String {
    let (ab, bb) = (bounds(a), bounds(b));
    let (x1, y1) = rim(ab, (bb.0, bb.1));
    let (x2, y2) = rim(bb, (ab.0, ab.1));
    let (dx, dy) = (x2 - x1, y2 - y1);
    let (mx, my) = ((x1 + x2) / 2.0 - dy * 0.15, (y1 + y2) / 2.0 + dx * 0.15);
    format!("M{x1:.0} {y1:.0} Q{mx:.0} {my:.0} {x2:.0} {y2:.0}")
}

fn drawn(
    read: &View,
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
            let folds = &node.item.caption;
            format!(
                r#"<div class="node focus {tone}{marked}" style="{place}" data-focus data-key="{key}"><span class="head"><b class="px">{label}</b>{shown}{change}</span><span class="text">{text}</span>{folds}</div>"#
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
    }
}

pub fn timed(
    end: &View,
    read: &View,
    scene: &Scene<'_>,
    name: &str,
) -> Result<(String, String), Box<dyn Error>> {
    let Scene {
        named_view,
        keep,
        trail,
        me,
        show,
        marks: changed,
        panel,
        world,
    } = *scene;
    let id = crate::named(end, name)?;
    let entry = read
        .claims
        .get(&id)
        .ok_or_else(|| format!("{name} is not yet written at this point of the log"))?;
    let label = crate::label(end, &id);
    let hop = trail
        .iter()
        .chain([&label])
        .skip((trail.len() + 1).saturating_sub(TRAIL))
        .cloned()
        .collect::<Vec<_>>()
        .join(",");
    let href = |to: &str| {
        format!(
            "/claim/{}?view={}{keep}&trail={}",
            encode(&crate::label(end, to)),
            encode(named_view),
            encode(&hop)
        )
    };
    let here = format!(
        "/claim/{}?view={}{keep}&trail={}",
        encode(&label),
        encode(named_view),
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
    let chips: String = [
        (gives_it.folded, "give it"),
        (it_gives.folded, "it gives"),
        (nots.folded, "NOTs with it"),
    ]
    .iter()
    .filter(|(folded, _)| *folded > 0)
    .map(|(folded, words)| {
        format!(
            r#"<a class="fold" href="{here}&all=1" title="Claims that are not accepted, folded. Click to show them.">+{folded} {words}</a>"#
        )
    })
    .collect();
    let folds = if chips.is_empty() {
        String::new()
    } else {
        format!(r#"<span class="folds">{chips}</span>"#)
    };
    let listed: Vec<Item> = std::iter::once(item(&id, &folds))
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
            let (cx, cy) = world.at.get(&item.id).map_or(home, |&(x, y)| {
                let lens = 900.0;
                let float = |value: i64| i32::try_from(value).map_or(0.0, f64::from);
                let (dx, dy) = (float(x - home.0), float(y - home.1));
                let pulled = lens / ((dx * dx + dy * dy).sqrt() + lens);
                (
                    home.0 + (dx * pulled).round() as i64,
                    home.1 + (dy * pulled).round() as i64,
                )
            });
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
    use super::log::{Edge, shade};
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
    let bundled = super::log::bundles(end, &stars);
    let within: BTreeSet<&String> = bundled
        .iter()
        .flat_map(|bundle| bundle.members.iter().copied())
        .collect();
    let dots: String =
        stars
            .iter()
            .map(|(star, (x, y))| {
                super::log::spot(
                    star,
                    &super::log::Spot {
                        end,
                        then: read,
                        at: (x + shift.0, y + shift.1),
                        classes: if within.contains(star) {
                            " bundled"
                        } else {
                            ""
                        },
                        href: &href(star),
                    },
                )
            })
            .chain(bundled.iter().map(|bundle| {
                bundle.spot(end, read, (bundle.at.0 + shift.0, bundle.at.1 + shift.1))
            }))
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
                "{joined} gives {}: {}",
                escape(&crate::label(read, conclusion)),
                said(read, conclusion)
            ),
            (Some(conclusion), false) => format!(
                "{joined} give {}: {}",
                escape(&crate::label(read, conclusion)),
                said(read, conclusion)
            ),
            (None, true) => format!("{joined} is not true."),
            (None, false) => format!("{joined} cannot all be true."),
        };
        format!(
            r#"<div class="statement shape" title="{}">{sentence}</div>"#,
            said(read, &id)
        )
    };
    let reading = escape(&crate::reads(read, &id));
    let link = |to: &str| {
        format!(
            r#"<a href="{}" data-key="{to}">{}</a>"#,
            href(to),
            escape(&crate::label(end, to))
        )
    };
    let within = |set: &str, claim: &str| {
        read.sets
            .get(set)
            .is_some_and(|members| members.contains(claim))
    };
    let signers = |pairs: &BTreeSet<(String, String)>| {
        pairs
            .iter()
            .filter(|(claim, _)| *claim == id)
            .map(|(_, machine)| format!("<code>{}</code>", crate::abbrev(machine)))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let givers: Vec<String> = read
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
    let refuting: Vec<String> = read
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
            let others: Vec<String> = premises(read, not)
                .iter()
                .filter(|premise| **premise != id)
                .map(|premise| link(premise))
                .collect();
            if others.is_empty() {
                format!(
                    "In a contradiction: the NOT {} is accepted, and so is this claim, its one premise.",
                    link(not)
                )
            } else {
                format!(
                    "In a contradiction: the NOT {} is accepted, and so are this claim and {}, its premises.",
                    link(not),
                    others.join(", ")
                )
            }
        })
        .collect();
    let (proved, refused) = (signers(&read.accept), signers(&read.reject));
    let breaking = within("refuting", &id).then(|| {
        format!(
            "This NOT is accepted, and so is every premise of it, so {} are in a contradiction.",
            premises(read, &id)
                .iter()
                .map(|premise| link(premise))
                .collect::<Vec<_>>()
                .join(", ")
        )
    });
    let waiting: Vec<String> = crate::unaccepted(read, named_view, &id)
        .iter()
        .map(|line| escape(line))
        .collect();
    let asks = (super::status(read, &id, me).0 == "mine").then(|| {
        "Your machine asks you whether it is true at your next <code>praxis work</code> in a terminal.".to_owned()
    });
    let more = waiting.len().saturating_sub(6);
    let why: String = [
        (!proved.is_empty()).then(|| format!("Proved by the machine {proved}.")),
        (!refused.is_empty()).then(|| format!("Not proved by the machine {refused}.")),
        (!givers.is_empty()).then(|| {
            format!(
                "Follows from {}, whose premises are all accepted.",
                givers.join(", ")
            )
        }),
        breaking,
        asks,
    ]
    .into_iter()
    .flatten()
    .chain(refuting)
    .chain(waiting.into_iter().take(6))
    .chain((more > 0).then(|| format!("and {more} more ways it would follow")))
    .map(|line| format!("<li>{line}</li>"))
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
        r#"<li class="none">no machine of the named view is assigned to it</li>"#.to_owned()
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
                let named_view = encode(named_view);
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
                    r#"<li><a href="/?q={q}&view={named_view}{keep}" title="{bytes}"><code>{abbrev}</code>{mine}</a> <span class="badge"><i>{icon}</i>{words}</span></li>"#
                )
            })
            .collect()
    };
    let tree = rests(read, &id, &BTreeSet::new(), &href, me);
    let rested = if tree.is_empty() {
        String::new()
    } else {
        format!(
            r#"<section class="rests"><h3>{}</h3><ul class="tree">{tree}</ul></section>"#,
            match (entry.premises.is_empty(), &entry.conclusion) {
                (true, _) => "What it rests on",
                (false, Some(_)) => "Its premises",
                (false, None) => "What it names",
            }
        )
    };
    let unfolded = if tree.is_empty() { " open" } else { "" };
    let dense = world.dense();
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
    let row = |to: &str| {
        let marks = badges(read, to);
        let tone = super::tone(&marks);
        let shown: String = marks.iter().map(badge).collect();
        format!(
            r#"<a class="row {tone}" href="{}" data-key="{to}"><span class="head"><b class="px">{}</b>{shown}</span><span class="said">{}</span></a>"#,
            href(to),
            escape(&crate::label(end, to)),
            said(read, to)
        )
    };
    let linked: String = directions
        .iter()
        .filter(|(_, around)| !around.shown.is_empty() || around.folded > 0)
        .map(|(title, around)| {
            let q = encode(&around.term);
            let named_view = encode(named_view);
            let term = escape(&around.term);
            let count = around.shown.len();
            let rows: String = around.shown.iter().map(|to| row(to)).collect();
            let folded = if around.folded == 0 {
                String::new()
            } else {
                format!(
                    r#"<p class="folded">and {} not accepted, folded</p>"#,
                    around.folded
                )
            };
            format!(
                r#"<section class="links"><h4><span>{title}</span><b>{count}</b><a class="term" href="/?q={q}&view={named_view}{keep}" title="{term}">as a query</a></h4><div class="rows">{rows}</div>{folded}</section>"#
            )
        })
        .collect();
    let listed = if linked.is_empty() {
        r#"<p class="none">No claim joins it yet.</p>"#.to_owned()
    } else {
        linked
    };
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
                r#"<a href="/claim/{}?view={}{keep}&trail={}">{}</a> › "#,
                encode(crumb),
                encode(named_view),
                encode(&trail.get(..at).unwrap_or_default().join(",")),
                escape(crumb)
            )
        })
        .collect();
    let back = encode(named_view);
    let tone = tone(&marks);
    let trust = format!(
        r#"<details class="trustbox"{}><summary>Trust: the machines and the keys of the named view {}{}</summary>{panel}</details>"#,
        if keep.is_empty() { "" } else { " open" },
        escape(named_view),
        if keep.is_empty() { "" } else { ", changed" }
    );
    let (first, then) = if keep.is_empty() {
        (String::new(), trust)
    } else {
        (trust, String::new())
    };
    use super::log::KEY;
    let reader = if super::source::sources(read).contains(&&id) {
        format!(
            r#"<p><a class="toggle" href="/source/{}?view={}{keep}">Read it as a source, beside its propositions</a></p>"#,
            encode(&label),
            encode(named_view)
        )
    } else {
        String::new()
    };
    let total = end.actions.len();
    let at = read.actions.len();
    let earliest = end
        .actions
        .iter()
        .position(
            |action| matches!(&action.r#type, praxis_core::Type::Claim { claim } if *claim == id),
        )
        .map_or(1, |index| index + 1);
    let moment = if at == total {
        String::new()
    } else {
        format!(
            r#"<p class="note untrusted">The page reads the store after its first {at} of {total} actions, so the claim's neighbourhood is as it stood then.</p>"#
        )
    };
    let plain = |to: &str| escape(&crate::label(end, to));
    let acted: Vec<(usize, &praxis_core::Action)> = read
        .actions
        .iter()
        .enumerate()
        .filter(|(_, action)| super::log::named(end, action).contains(&id))
        .map(|(index, action)| (index + 1, action))
        .collect();
    let history: String = acted
        .iter()
        .map(|(number, action)| {
            let (icon, sentence) = super::log::told(end, action, &plain);
            let trusted = end.keys.contains(&action.key);
            let counts = match &action.r#type {
                praxis_core::Type::Claim { .. } => true,
                praxis_core::Type::Sign { machine, .. } | praxis_core::Type::Assign { machine, .. } => {
                    trusted && end.machines.contains(machine)
                }
                praxis_core::Type::Revise { .. } | praxis_core::Type::Withdraw { .. } => trusted,
            };
            let (class, aside) = if counts {
                ("", "")
            } else {
                (" foreign", " · does not count in the named view")
            };
            format!(
                r#"<a class="act{class}" href="/claim/{}?view={}{keep}&at={number}" title="the claim as it stood after action {number}"><span class="n">{number}</span><i>{icon}</i><span class="said">{sentence}{aside}</span></a>"#,
                encode(&label),
                encode(named_view)
            )
        })
        .collect();
    let written = acted.first().map_or_else(String::new, |(number, action)| {
        format!(
            "at action {number}, under the key <code>{}</code>",
            crate::abbrev(&action.key)
        )
    });
    Ok((
        format!("{label} {}", line(read, &id)),
        format!(
            r#"<nav class="trail"><a href="/?view={back}{keep}">the store</a> › {crumbs}<b>{label}</b></nav><div class="canvas"><div class="plane{dense}" style="width:{w}px;height:{h}px">{dots}<svg class="lines" width="{w}" height="{h}" viewBox="0 0 {w} {h}"><defs>{markers}</defs>{paths}</svg>{cards}</div></div><div class="strip"><div class="scrub"><button type="button" data-step="-1" title="the action before">◀</button><button type="button" class="play">▶ play</button><button type="button" data-step="1" title="the action after">▶</button><input type="range" min="{earliest}" max="{total}" value="{at}" aria-label="the actions read"><span class="at">{at} / {total}</span></div></div><aside class="inspector doc {tone}">{moment}{first}<div class="title"><b class="px">{label}</b>{shown}</div>{stated}{reader}<section class="because"><h3>Why it reads so</h3><p class="reading">{reading}</p><ul>{why}</ul></section>{rested}<details class="drawer"{unfolded}><summary>Linked claims</summary>{listed}{toggle}</details><h3>Machines</h3><ul class="machines">{machines}</ul><h3>History</h3><div class="acts">{history}</div><details class="drawer"><summary>Details</summary><dl class="details"><dt>Number</dt><dd>{label}</dd><dt>Written</dt><dd>{written}</dd><dt>Id</dt><dd><code>{id}</code></dd></dl></details>{then}{KEY}</aside>"#
        ),
    ))
}
