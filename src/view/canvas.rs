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
const GAP_X: i64 = 30;
const GAP_Y: i64 = 78;
const BAND: i64 = 120;
const STACK: i64 = 18;
const MARGIN: i64 = 100;
const TONES: [&str; 5] = ["accepted", "contested", "contradiction", "open", "version"];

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

#[derive(Clone, Copy, PartialEq, Eq)]
enum Flow {
    Down,
    Across,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    Top,
    Bottom,
    Left,
    Right,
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
    x: i64,
    y: i64,
}

struct Edge {
    a: String,
    b: String,
    flow: Flow,
    tone: &'static str,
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

fn count(n: usize) -> i64 {
    i64::try_from(n).unwrap_or(i64::MAX)
}

fn width(items: &[Item]) -> i64 {
    items.iter().map(|item| size(item.shape).0).sum::<i64>()
        + GAP_X * count(items.len().saturating_sub(1))
}

fn tall(items: &[Item]) -> i64 {
    items
        .iter()
        .map(|item| size(item.shape).1 + STACK)
        .sum::<i64>()
}

fn row(items: &[Item], y: i64, middle: i64) -> Vec<Node> {
    let left = middle - width(items) / 2;
    items
        .iter()
        .enumerate()
        .map(|(at, item)| Node {
            item: item.clone(),
            x: left + width(items.get(..at).unwrap_or_default()) + if at == 0 { 0 } else { GAP_X },
            y,
        })
        .collect()
}

fn stack(items: &[Item], x: i64, middle: i64) -> Vec<Node> {
    let top = middle - tall(items) / 2;
    items
        .iter()
        .enumerate()
        .map(|(at, item)| Node {
            item: item.clone(),
            x,
            y: top + tall(items.get(..at).unwrap_or_default()),
        })
        .collect()
}

fn ordered(feeds: &[(String, usize)]) -> Vec<String> {
    let unique: Vec<&String> =
        feeds
            .iter()
            .map(|(claim, _)| claim)
            .fold(Vec::new(), |seen, claim| {
                if seen.contains(&claim) {
                    seen
                } else {
                    seen.into_iter().chain([claim]).collect()
                }
            });
    unique
        .iter()
        .enumerate()
        .map(|(first, claim)| {
            let at: Vec<usize> = feeds
                .iter()
                .filter(|(other, _)| other == *claim)
                .map(|(_, at)| *at)
                .collect();
            (
                (at.iter().sum::<usize>() * 1000 / at.len().max(1), first),
                (*claim).clone(),
            )
        })
        .collect::<BTreeMap<_, _>>()
        .into_values()
        .collect()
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

fn point(node: &Node, side: Side) -> (i64, i64) {
    let (w, h) = size(node.item.shape);
    match side {
        Side::Top => (node.x + w / 2, node.y),
        Side::Bottom => (node.x + w / 2, node.y + h),
        Side::Left => (node.x, node.y + h / 2),
        Side::Right => (node.x + w, node.y + h / 2),
    }
}

fn spread(node: &Node, side: Side, rank: usize, of: usize) -> (i64, i64) {
    let (w, h) = size(node.item.shape);
    let along = |length: i64| length * count(rank + 1) / count(of + 1);
    match side {
        Side::Top => (node.x + along(w), node.y),
        Side::Bottom => (node.x + along(w), node.y + h),
        Side::Left => (node.x, node.y + along(h)),
        Side::Right => (node.x + w, node.y + along(h)),
    }
}

fn fraction(node: &Node, (x, y): (i64, i64)) -> String {
    let (w, h) = size(node.item.shape);
    format!("{} {}", (x - node.x) * 1000 / w, (y - node.y) * 1000 / h)
}

fn path(flow: Flow, (x1, y1): (i64, i64), (x2, y2): (i64, i64)) -> String {
    match flow {
        Flow::Down => {
            let m = (y1 + y2) / 2;
            format!("M{x1} {y1} C{x1} {m} {x2} {m} {x2} {y2}")
        }
        Flow::Across => {
            let m = (x1 + x2) / 2;
            format!("M{x1} {y1} C{m} {y1} {m} {y2} {x2} {y2}")
        }
    }
}

fn kind(tone: &'static str) -> &'static str {
    TONES
        .iter()
        .find(|known| **known == tone)
        .copied()
        .unwrap_or("open")
}

fn drawn(
    read: &Reconciliation,
    node: &Node,
    changed: &BTreeMap<String, (&'static str, &'static str)>,
) -> String {
    let (w, h) = size(node.item.shape);
    let place = format!(
        "left:{}px;top:{}px;width:{w}px;height:{h}px",
        node.x, node.y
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
                r#"<a class="node card {tone}{marked}" style="{place}" href="{href}" data-claim data-key="{key}" data-id="{id}" title="{title}"><span class="head"><b class="px">{label}</b>{state}{icons}{caption}{change}</span><span class="text">{text}</span></a>"#
            )
        }
        Shape::Focus => {
            let tone = tone(&marks);
            let shown: String = marks.iter().map(badge).collect();
            let text = said(read, id);
            format!(
                r#"<div class="node focus {tone}{marked}" style="{place}" data-focus data-key="{key}" data-id="{id}"><span class="head"><b class="px">{label}</b>{shown}{change}</span><span class="text">{text}</span></div>"#
            )
        }
        Shape::Rule => {
            let tone = stroke(read, id);
            let icon = marks.first().map_or("", |mark| mark.1);
            let glyph = if read
                .claims
                .get(id)
                .is_some_and(|entry| entry.conclusion.is_some())
            {
                "⇒"
            } else {
                "⊥"
            };
            let text = said(read, id);
            format!(
                r#"<a class="node rule {tone}{marked}" style="{place}" href="{href}" data-claim data-key="{key}" data-id="{id}" title="{text}"><i>{icon}</i><b class="px">{label}</b><span class="glyph">{glyph}</span></a>"#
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
    let item = |key: &str, to: &str, shape: Shape, caption: &str| Item {
        key: format!("{key}-{to}"),
        id: to.to_owned(),
        shape,
        caption: caption.to_owned(),
        href: href(to),
    };
    let more = |key: &str, folded: usize| {
        (folded > 0).then(|| Item {
            key: key.to_owned(),
            id: String::new(),
            shape: Shape::More,
            caption: format!("{folded} not accepted"),
            href: format!("{here}&all=1"),
        })
    };
    let middle = gives_it.shown.len() / 2;
    let above: Vec<(String, usize)> = gives_it
        .shown
        .iter()
        .enumerate()
        .flat_map(|(at, rule)| premises(read, rule).into_iter().map(move |p| (p, at)))
        .chain(own.shown.iter().map(|premise| (premise.clone(), middle)))
        .collect();
    let beside: Vec<(String, usize)> = it_gives
        .shown
        .iter()
        .enumerate()
        .flat_map(|(at, rule)| {
            premises(read, rule)
                .into_iter()
                .filter(|premise| *premise != id)
                .map(move |premise| (premise, at))
        })
        .collect();
    let below: Vec<(String, usize)> = it_gives
        .shown
        .iter()
        .enumerate()
        .filter_map(|(at, rule)| {
            read.claims
                .get(rule)
                .and_then(|entry| entry.conclusion.clone())
                .map(|conclusion| (conclusion, at))
        })
        .chain(
            concluded
                .shown
                .iter()
                .map(|conclusion| (conclusion.clone(), it_gives.shown.len() / 2)),
        )
        .collect();
    let refuted: Vec<(String, usize)> = nots
        .shown
        .iter()
        .enumerate()
        .flat_map(|(at, not)| {
            premises(read, not)
                .into_iter()
                .filter(|premise| *premise != id)
                .map(move |premise| (premise, at))
        })
        .collect();
    let rows: [Vec<Item>; 6] = [
        ordered(&above)
            .iter()
            .map(|premise| item("p", premise, Shape::Card, ""))
            .collect(),
        gives_it
            .shown
            .iter()
            .map(|rule| item("r", rule, Shape::Rule, ""))
            .chain(more("more-above", gives_it.folded))
            .collect(),
        vec![Item {
            key: "focus".to_owned(),
            id: id.clone(),
            shape: Shape::Focus,
            caption: String::new(),
            href: String::new(),
        }],
        ordered(&beside)
            .iter()
            .map(|premise| item("o", premise, Shape::Card, ""))
            .collect(),
        it_gives
            .shown
            .iter()
            .map(|rule| item("s", rule, Shape::Rule, ""))
            .chain(more("more-below", it_gives.folded))
            .collect(),
        ordered(&below)
            .iter()
            .map(|conclusion| item("c", conclusion, Shape::Card, ""))
            .collect(),
    ];
    let ys: Vec<i64> = rows
        .iter()
        .fold((Vec::new(), MARGIN), |(ys, y), items| {
            let h = items
                .iter()
                .map(|item| size(item.shape).1)
                .max()
                .unwrap_or(0);
            (
                ys.into_iter().chain([y]).collect::<Vec<_>>(),
                if h == 0 { y } else { y + h + GAP_Y },
            )
        })
        .0;
    let versions: Vec<Item> = earlier
        .shown
        .iter()
        .map(|version| item("e", version, Shape::Card, "earlier"))
        .chain(
            later
                .shown
                .iter()
                .map(|version| item("l", version, Shape::Card, "later")),
        )
        .collect();
    let focus_y = ys.get(2).copied().unwrap_or(MARGIN) + FOCUS.1 / 2;
    let rules: Vec<Item> = nots
        .shown
        .iter()
        .map(|not| item("n", not, Shape::Rule, ""))
        .chain(more("more-nots", nots.folded))
        .collect();
    let others: Vec<Item> = ordered(&refuted)
        .iter()
        .map(|premise| item("x", premise, Shape::Card, ""))
        .collect();
    let reach = |side: &[&[Item]]| {
        let half = side.iter().map(|items| tall(items)).max().unwrap_or(0) / 2;
        rows.iter()
            .zip(&ys)
            .filter(|(items, y)| {
                let h = items
                    .iter()
                    .map(|item| size(item.shape).1)
                    .max()
                    .unwrap_or(0);
                **y < focus_y + half && **y + h > focus_y - half
            })
            .map(|(items, _)| width(items))
            .max()
            .unwrap_or(0)
            / 2
    };
    let right = reach(&[&rules, &others]) + BAND;
    let loose: Vec<Node> = rows
        .iter()
        .zip(&ys)
        .flat_map(|(items, y)| row(items, *y, 0))
        .chain(stack(&rules, right, focus_y))
        .chain(stack(&others, right + RULE.0 + BAND, focus_y))
        .chain(stack(
            &versions,
            -reach(&[&versions]) - BAND - CARD.0,
            focus_y,
        ))
        .collect();
    let lift = (
        MARGIN - loose.iter().map(|node| node.x).min().unwrap_or(MARGIN),
        MARGIN - loose.iter().map(|node| node.y).min().unwrap_or(MARGIN),
    );
    let nodes: Vec<Node> = loose
        .into_iter()
        .map(|node| Node {
            x: node.x + lift.0,
            y: node.y + lift.1,
            ..node
        })
        .collect();
    let plane = (
        nodes
            .iter()
            .map(|node| node.x + size(node.item.shape).0)
            .max()
            .unwrap_or(0)
            + MARGIN,
        nodes
            .iter()
            .map(|node| node.y + size(node.item.shape).1)
            .max()
            .unwrap_or(0)
            + MARGIN,
    );
    let edge = |a: String, b: &str, flow: Flow, tone: &'static str| Edge {
        a,
        b: b.to_owned(),
        flow,
        tone,
    };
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
    let against = |not: &str, premise: &str| match stroke(read, not) {
        "contradiction" => "contradiction",
        _ => held(premise),
    };
    let edges: Vec<Edge> = gives_it
        .shown
        .iter()
        .flat_map(|rule| {
            premises(read, rule)
                .into_iter()
                .map(|premise| {
                    edge(
                        format!("p-{premise}"),
                        &format!("r-{rule}"),
                        Flow::Down,
                        held(&premise),
                    )
                })
                .chain([edge(format!("r-{rule}"), "focus", Flow::Down, fires(rule))])
                .collect::<Vec<_>>()
        })
        .chain(
            own.shown
                .iter()
                .map(|premise| edge(format!("p-{premise}"), "focus", Flow::Down, held(premise))),
        )
        .chain([edge("more-above".to_owned(), "focus", Flow::Down, "open")])
        .chain(it_gives.shown.iter().flat_map(|rule| {
            [edge(
                "focus".to_owned(),
                &format!("s-{rule}"),
                Flow::Down,
                held(&id),
            )]
            .into_iter()
            .chain(
                premises(read, rule)
                    .into_iter()
                    .filter(|premise| *premise != id)
                    .map(|premise| {
                        edge(
                            format!("o-{premise}"),
                            &format!("s-{rule}"),
                            Flow::Down,
                            held(&premise),
                        )
                    }),
            )
            .chain(
                read.claims
                    .get(rule)
                    .and_then(|entry| entry.conclusion.clone())
                    .map(|conclusion| {
                        edge(
                            format!("s-{rule}"),
                            &format!("c-{conclusion}"),
                            Flow::Down,
                            fires(rule),
                        )
                    }),
            )
            .collect::<Vec<_>>()
        }))
        .chain(concluded.shown.iter().map(|conclusion| {
            edge(
                "focus".to_owned(),
                &format!("c-{conclusion}"),
                Flow::Down,
                fires(&id),
            )
        }))
        .chain([edge("focus".to_owned(), "more-below", Flow::Down, "open")])
        .chain(nots.shown.iter().flat_map(|not| {
            [edge(
                "focus".to_owned(),
                &format!("n-{not}"),
                Flow::Across,
                against(not, &id),
            )]
            .into_iter()
            .chain(
                premises(read, not)
                    .into_iter()
                    .filter(|premise| *premise != id)
                    .map(|premise| {
                        edge(
                            format!("n-{not}"),
                            &format!("x-{premise}"),
                            Flow::Across,
                            against(not, &premise),
                        )
                    }),
            )
            .collect::<Vec<_>>()
        }))
        .chain([edge("focus".to_owned(), "more-nots", Flow::Across, "open")])
        .chain(
            earlier
                .shown
                .iter()
                .map(|version| edge(format!("e-{version}"), "focus", Flow::Across, "version")),
        )
        .chain(later.shown.iter().map(|version| {
            edge(
                "focus".to_owned(),
                &format!("l-{version}"),
                Flow::Across,
                "version",
            )
        }))
        .collect();
    let placed: BTreeMap<&str, &Node> = nodes
        .iter()
        .map(|node| (node.item.key.as_str(), node))
        .collect();
    let joined: Vec<(&Edge, &Node, &Node)> = edges
        .iter()
        .filter_map(|edge| {
            Some((
                edge,
                *placed.get(edge.a.as_str())?,
                *placed.get(edge.b.as_str())?,
            ))
        })
        .collect();
    let touches: Vec<Option<(Side, i64)>> = joined
        .iter()
        .map(|(edge, a, b)| {
            let toward = |from: &Node, to: &Node| {
                if to.x > from.x {
                    Side::Right
                } else {
                    Side::Left
                }
            };
            match (edge.flow, edge.a == "focus", edge.b == "focus") {
                (Flow::Down, false, true) => Some((Side::Top, point(a, Side::Top).0)),
                (Flow::Down, true, false) => Some((Side::Bottom, point(b, Side::Top).0)),
                (Flow::Across, true, false) => Some((toward(a, b), b.y)),
                (Flow::Across, false, true) => Some((toward(b, a), a.y)),
                (Flow::Down | Flow::Across, _, _) => None,
            }
        })
        .collect();
    let lines: Vec<(&'static str, String)> = joined
        .iter()
        .zip(&touches)
        .enumerate()
        .map(|(at, ((edge, a, b), touch))| {
            let (from, to) = match edge.flow {
                Flow::Down => (point(a, Side::Bottom), point(b, Side::Top)),
                Flow::Across if b.x > a.x => (point(a, Side::Right), point(b, Side::Left)),
                Flow::Across => (point(a, Side::Left), point(b, Side::Right)),
            };
            let (from, to) = touch.map_or((from, to), |(side, by)| {
                let same: Vec<(i64, usize)> = touches
                    .iter()
                    .enumerate()
                    .filter_map(|(other, touched)| {
                        touched
                            .filter(|(other_side, _)| *other_side == side)
                            .map(|(_, other_by)| (other_by, other))
                    })
                    .collect();
                let rank = same.iter().filter(|key| **key < (by, at)).count();
                if edge.a == "focus" {
                    (spread(a, side, rank, same.len()), to)
                } else {
                    (from, spread(b, side, rank, same.len()))
                }
            });
            let shown = kind(edge.tone);
            let flow = match edge.flow {
                Flow::Down => "down",
                Flow::Across => "across",
            };
            let start = fraction(a, from);
            let end = fraction(b, to);
            let a = &edge.a;
            let b = &edge.b;
            let d = path(edge.flow, from, to);
            (
                shown,
                format!(
                    r#"<path class="line {shown}" data-a="{a}" data-b="{b}" data-af="{start}" data-bf="{end}" data-flow="{flow}" d="{d}" marker-end="url(#m-{shown})"/>"#
                ),
            )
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
    let cards: String = nodes
        .iter()
        .map(|node| drawn(read, node, changed))
        .collect();
    let (w, h) = plane;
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
        vec![
            ("Above it: what gives it", &gives_it),
            ("Below it: what it gives", &it_gives),
        ]
    } else {
        vec![
            ("Above it: its premises", &own),
            ("Below it: its conclusion", &concluded),
        ]
    }
    .into_iter()
    .chain([
        ("Right of it: the NOTs that name it", &nots),
        ("Left of it: its earlier versions", &earlier),
        ("Left of it: its later versions", &later),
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
    let home = encode(tag);
    let tone = tone(&marks);
    Ok((
        format!("{label} {}", line(read, &id)),
        format!(
            r#"<nav class="trail"><a href="/?tag={home}{keep}">the store</a> › {crumbs}<b>{label}</b></nav><div class="canvas"><div class="plane" style="width:{w}px;height:{h}px"><svg class="lines" width="{w}" height="{h}" viewBox="0 0 {w} {h}"><defs>{markers}</defs>{paths}</svg>{cards}</div></div><aside class="inspector {tone}">{panel}<h3>The claim</h3><div class="head"><b class="px">{label}</b>{shown}</div>{stated}<p class="reading">{reading}</p><ul class="why">{why}</ul><h3>Machines</h3><ul class="machines">{machines}</ul><h3>Around it</h3><dl class="around">{listed}</dl>{toggle}<p class="id">{id}</p></aside>"#
        ),
    ))
}
