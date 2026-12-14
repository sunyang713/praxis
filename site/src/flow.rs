use std::collections::{BTreeMap, BTreeSet};
use std::iter::once;

const CHAR: f64 = 7.6;
const ROW: f64 = 18.0;
const WRAP: usize = 30;
const PAD: f64 = 16.0;
const GAP: f64 = 24.0;
const RANK: f64 = 48.0;
const SWEEPS: usize = 8;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Way {
    Right,
    Down,
    Up,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Shape {
    Box,
    Round,
    Sub,
    Circle,
    Hex,
    Soft,
    Slant,
    Cylinder,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Line {
    Arrow,
    Plain,
    Dashed,
}

const SHAPES: [(&str, &str, Shape); 8] = [
    ("([", "])", Shape::Round),
    ("[[", "]]", Shape::Sub),
    ("((", "))", Shape::Circle),
    ("{{", "}}", Shape::Hex),
    ("[(", ")]", Shape::Cylinder),
    ("[/", "/]", Shape::Slant),
    ("[", "]", Shape::Box),
    ("(", ")", Shape::Soft),
];

#[derive(Clone)]
struct Node {
    id: String,
    lines: Vec<String>,
    shape: Shape,
    class: Option<String>,
    group: Option<usize>,
}

#[derive(Clone)]
struct Edge {
    from: String,
    to: String,
    lines: Vec<String>,
    line: Line,
}

#[derive(Clone)]
struct Group {
    title: Vec<String>,
    parent: Option<usize>,
}

#[derive(Clone, Default)]
struct Graph {
    nodes: Vec<Node>,
    edges: Vec<Edge>,
    groups: Vec<Group>,
    classes: BTreeMap<String, Vec<(String, String)>>,
    open: Vec<usize>,
}

struct Mention<'a> {
    id: &'a str,
    label: Option<(Shape, Vec<String>)>,
    class: Option<&'a str>,
}

struct Chain<'a> {
    graph: Graph,
    last: String,
    rest: &'a str,
}

struct Wide {
    segments: Vec<(usize, usize)>,
    ranks: Vec<usize>,
    mids: Vec<Vec<usize>>,
}

struct Placed {
    centres: Vec<(f64, f64)>,
    routes: Vec<Vec<(f64, f64)>>,
    size: (f64, f64),
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Key {
    Node(usize),
    Group(usize),
}

type Rect = (f64, f64, f64, f64);

struct Level {
    boxes: BTreeMap<Key, Rect>,
    routes: BTreeMap<usize, Vec<(f64, f64)>>,
    size: (f64, f64),
}

fn num(count: usize) -> f64 {
    u32::try_from(count).map_or(0.0, f64::from)
}

fn at<T: Copy + Default>(items: &[T], index: usize) -> T {
    items.get(index).copied().unwrap_or_default()
}

pub fn wrapped(text: &str) -> Vec<String> {
    text.trim()
        .trim_matches('"')
        .replace("<br/>", "\n")
        .replace("<br>", "\n")
        .lines()
        .flat_map(|line| {
            line.split_whitespace()
                .fold(Vec::<String>::new(), |lines, word| {
                    match lines.last().cloned() {
                        Some(last) if last.chars().count() + word.chars().count() < WRAP => lines
                            .iter()
                            .take(lines.len().saturating_sub(1))
                            .cloned()
                            .chain(once(format!("{last} {word}")))
                            .collect(),
                        _ => lines.into_iter().chain(once(word.to_owned())).collect(),
                    }
                })
        })
        .collect()
}

pub fn extent(lines: &[String]) -> (f64, f64) {
    (
        num(lines
            .iter()
            .map(|line| line.chars().count())
            .max()
            .unwrap_or(0))
            * CHAR,
        num(lines.len()) * ROW,
    )
}

pub fn words(lines: &[String], x: f64, y: f64, anchor: &str, style: &str) -> String {
    let top = y - (num(lines.len()) - 1.0) * ROW / 2.0 + 4.5;
    let spans: String = lines
        .iter()
        .enumerate()
        .map(|(row, line)| {
            format!(
                "<tspan x=\"{x:.1}\" y=\"{:.1}\">{}</tspan>",
                top + num(row) * ROW,
                crate::escaped(line)
            )
        })
        .collect();
    format!("<text text-anchor=\"{anchor}\" style=\"{style}\">{spans}</text>")
}

fn word(text: &str) -> (&str, &str) {
    text.split_at(
        text.find(|c: char| !(c.is_alphanumeric() || c == '_'))
            .unwrap_or(text.len()),
    )
}

fn mention(text: &str) -> Result<(Mention<'_>, &str), String> {
    let (id, rest) = word(text.trim_start());
    if id.is_empty() {
        return Err(format!("no node's name at: {text}"));
    }
    let (label, rest) = match SHAPES.iter().find(|(open, ..)| rest.starts_with(open)) {
        None => (None, rest),
        Some((open, close, shape)) => {
            let inner = rest.get(open.len()..).unwrap_or("");
            let (said, after) = match inner.strip_prefix('"') {
                Some(quoted) => quoted
                    .split_once('"')
                    .ok_or_else(|| format!("no closing quote at: {text}"))?,
                None => inner.split_at(
                    inner
                        .find(close)
                        .ok_or_else(|| format!("no {close} at: {text}"))?,
                ),
            };
            (
                Some((*shape, wrapped(said))),
                after
                    .strip_prefix(close)
                    .ok_or_else(|| format!("no {close} at: {text}"))?,
            )
        }
    };
    Ok(match rest.strip_prefix(":::") {
        Some(named) => {
            let (class, rest) = word(named);
            (
                Mention {
                    id,
                    label,
                    class: Some(class),
                },
                rest,
            )
        }
        None => (
            Mention {
                id,
                label,
                class: None,
            },
            rest,
        ),
    })
}

fn piped(line: Line, rest: &str) -> Result<(Line, Vec<String>, &str), String> {
    match rest.trim_start().strip_prefix('|') {
        Some(labelled) => labelled
            .split_once('|')
            .map(|(said, after)| (line, wrapped(said), after))
            .ok_or_else(|| format!("no closing | at: {rest}")),
        None => Ok((line, Vec::new(), rest)),
    }
}

fn between<'a>(
    line: Line,
    rest: &'a str,
    close: &str,
) -> Result<(Line, Vec<String>, &'a str), String> {
    rest.split_once(close)
        .map(|(said, after)| (line, wrapped(said), after))
        .ok_or_else(|| format!("no {close} at: {rest}"))
}

fn link(text: &str) -> Result<(Line, Vec<String>, &str), String> {
    let text = text.trim_start();
    [
        ("-->", Line::Arrow),
        ("---", Line::Plain),
        ("-.->", Line::Dashed),
    ]
    .iter()
    .find_map(|(mark, line)| text.strip_prefix(mark).map(|rest| piped(*line, rest)))
    .or_else(|| {
        text.strip_prefix("-.")
            .map(|rest| between(Line::Dashed, rest, ".->"))
    })
    .or_else(|| {
        text.strip_prefix("--").map(|rest| {
            if rest.contains("-->") {
                between(Line::Arrow, rest, "-->")
            } else {
                between(Line::Plain, rest, "---")
            }
        })
    })
    .unwrap_or_else(|| Err(format!("no link at: {text}")))
}

fn noted(graph: Graph, found: &Mention) -> Graph {
    let inside = graph.open.last().copied();
    let fresh = graph
        .nodes
        .iter()
        .all(|node| node.id != found.id)
        .then(|| Node {
            id: found.id.to_owned(),
            lines: vec![found.id.to_owned()],
            shape: Shape::Box,
            class: None,
            group: inside,
        });
    let nodes = graph
        .nodes
        .iter()
        .cloned()
        .chain(fresh)
        .map(|node| {
            if node.id == found.id {
                Node {
                    lines: found
                        .label
                        .as_ref()
                        .map_or_else(|| node.lines.clone(), |(_, lines)| lines.clone()),
                    shape: found.label.as_ref().map_or(node.shape, |(shape, _)| *shape),
                    class: found
                        .class
                        .map(str::to_owned)
                        .or_else(|| node.class.clone()),
                    group: node.group.or(inside),
                    id: node.id,
                }
            } else {
                node
            }
        })
        .collect();
    Graph { nodes, ..graph }
}

fn chained(graph: Graph, text: &str) -> Result<Graph, String> {
    let (first, rest) = mention(text)?;
    let start = Chain {
        graph: noted(graph, &first),
        last: first.id.to_owned(),
        rest,
    };
    std::iter::successors(
        Some(Ok(start)),
        |state: &Result<Chain, String>| match state {
            Ok(chain) if !chain.rest.trim().is_empty() => {
                Some(link(chain.rest).and_then(|(line, lines, rest)| {
                    let (next, rest) = mention(rest)?;
                    let graph = noted(chain.graph.clone(), &next);
                    let edge = Edge {
                        from: chain.last.clone(),
                        to: next.id.to_owned(),
                        lines,
                        line,
                    };
                    Ok(Chain {
                        graph: Graph {
                            edges: graph.edges.iter().cloned().chain(once(edge)).collect(),
                            ..graph
                        },
                        last: next.id.to_owned(),
                        rest,
                    })
                }))
            }
            _ => None,
        },
    )
    .last()
    .unwrap_or_else(|| Err(format!("nothing at: {text}")))
    .map(|chain| chain.graph)
}

fn stated(graph: Graph, line: &str) -> Result<Graph, String> {
    let text = line.trim();
    let (first, rest) = text.split_once(char::is_whitespace).unwrap_or((text, ""));
    match first {
        "" | "accTitle:" | "accDescr:" => Ok(graph),
        _ if text.starts_with("%%") => Ok(graph),
        "classDef" => {
            let (name, props) = rest
                .trim()
                .split_once(char::is_whitespace)
                .ok_or_else(|| format!("no properties at: {text}"))?;
            let pairs = props
                .split(',')
                .map(|pair| {
                    pair.split_once(':')
                        .filter(|_| {
                            pair.chars()
                                .all(|c| c.is_alphanumeric() || " #:.-%".contains(c))
                        })
                        .map(|(name, value)| (name.trim().to_owned(), value.trim().to_owned()))
                        .ok_or_else(|| format!("not a property: {pair}"))
                })
                .collect::<Result<Vec<_>, _>>()?;
            Ok(Graph {
                classes: graph
                    .classes
                    .iter()
                    .map(|(name, pairs)| (name.clone(), pairs.clone()))
                    .chain(once((name.to_owned(), pairs)))
                    .collect(),
                ..graph
            })
        }
        "subgraph" => {
            let (_, bracket) = word(rest.trim());
            let group = Group {
                title: wrapped(
                    bracket
                        .strip_prefix('[')
                        .and_then(|inner| inner.strip_suffix(']'))
                        .unwrap_or(rest),
                ),
                parent: graph.open.last().copied(),
            };
            Ok(Graph {
                open: graph
                    .open
                    .iter()
                    .copied()
                    .chain(once(graph.groups.len()))
                    .collect(),
                groups: graph.groups.iter().cloned().chain(once(group)).collect(),
                ..graph
            })
        }
        "end" => Ok(Graph {
            open: graph
                .open
                .iter()
                .take(graph.open.len().saturating_sub(1))
                .copied()
                .collect(),
            ..graph
        }),
        _ => chained(graph, text),
    }
}

fn turns(depth: usize, sweep: usize) -> Vec<(usize, usize)> {
    if sweep.is_multiple_of(2) {
        (1..depth).map(|rank| (rank, rank - 1)).collect()
    } else {
        (0..depth.saturating_sub(1))
            .rev()
            .map(|rank| (rank, rank + 1))
            .collect()
    }
}

fn placed(sizes: &[(f64, f64)], edges: &[(usize, usize, f64)]) -> Placed {
    let count = sizes.len();
    let (dag, _) = edges.iter().fold(
        (
            Vec::<(usize, usize)>::new(),
            BTreeSet::<(usize, usize)>::new(),
        ),
        |(dag, reach), &(from, to, _)| {
            let (a, b) = if reach.contains(&(to, from)) {
                (to, from)
            } else {
                (from, to)
            };
            let before: Vec<usize> = once(a)
                .chain(reach.iter().filter(|(_, y)| *y == a).map(|(x, _)| *x))
                .collect();
            let after: Vec<usize> = once(b)
                .chain(reach.iter().filter(|(x, _)| *x == b).map(|(_, y)| *y))
                .collect();
            let more: Vec<(usize, usize)> = before
                .iter()
                .flat_map(|p| after.iter().map(|q| (*p, *q)))
                .filter(|_| a != b)
                .collect();
            (
                dag.into_iter().chain(once((a, b))).collect(),
                reach.into_iter().chain(more).collect(),
            )
        },
    );
    let longest: Vec<usize> = (0..count).fold(vec![0; count], |ranks, _| {
        (0..count)
            .map(|item| {
                dag.iter()
                    .filter(|(a, b)| *b == item && a != b)
                    .map(|(a, _)| at(&ranks, *a) + 1)
                    .max()
                    .unwrap_or(0)
            })
            .collect()
    });
    let ranks: Vec<usize> = (0..count)
        .map(|item| {
            let fed = dag.iter().any(|(a, b)| *b == item && a != b);
            let least = dag
                .iter()
                .filter(|(a, b)| *a == item && a != b)
                .map(|(_, b)| at(&longest, *b))
                .min();
            match (fed, least) {
                (false, Some(least)) => least.saturating_sub(1),
                _ => at(&longest, item),
            }
        })
        .collect();
    let wide = dag.iter().fold(
        Wide {
            segments: Vec::new(),
            ranks: ranks.clone(),
            mids: Vec::new(),
        },
        |wide, &(a, b)| {
            let low = at(&ranks, a);
            let mids: Vec<usize> = (0..at(&ranks, b).saturating_sub(low).saturating_sub(1))
                .map(|step| wide.ranks.len() + step)
                .collect();
            let stops: Vec<usize> = once(a).chain(mids.iter().copied()).chain(once(b)).collect();
            Wide {
                segments: wide
                    .segments
                    .iter()
                    .copied()
                    .chain(stops.windows(2).filter_map(|pair| match pair {
                        [p, q] if p != q => Some((*p, *q)),
                        _ => None,
                    }))
                    .collect(),
                ranks: wide
                    .ranks
                    .iter()
                    .copied()
                    .chain((0..mids.len()).map(|step| low + 1 + step))
                    .collect(),
                mids: wide.mids.iter().cloned().chain(once(mids)).collect(),
            }
        },
    );
    let all = wide.ranks.len();
    let depth = wide.ranks.iter().max().map_or(0, |deepest| deepest + 1);
    let beside = |item: usize| -> Vec<usize> {
        wide.segments
            .iter()
            .filter_map(|(p, q)| match (*p == item, *q == item) {
                (true, _) => Some(*q),
                (false, true) => Some(*p),
                (false, false) => None,
            })
            .collect()
    };
    let layers: Vec<Vec<usize>> = (0..depth)
        .map(|rank| {
            (0..all)
                .filter(|item| at(&wide.ranks, *item) == rank)
                .collect()
        })
        .collect();
    let ordered = (0..SWEEPS).fold(layers, |layers, sweep| {
        turns(depth, sweep)
            .iter()
            .fold(layers, |layers, &(rank, fixed)| {
                let against = layers.get(fixed).cloned().unwrap_or_default();
                let sorted: Vec<usize> = layers
                    .get(rank)
                    .map(|layer| {
                        layer
                            .iter()
                            .enumerate()
                            .map(|(place, item)| {
                                let found: Vec<usize> = beside(*item)
                                    .iter()
                                    .filter_map(|other| against.iter().position(|f| f == other))
                                    .collect();
                                let weight = if found.is_empty() {
                                    place * 1000
                                } else {
                                    found.iter().sum::<usize>() * 1000 / found.len()
                                };
                                (weight, place, *item)
                            })
                            .collect::<BTreeSet<_>>()
                            .into_iter()
                            .map(|(_, _, item)| item)
                            .collect()
                    })
                    .unwrap_or_default();
                layers
                    .iter()
                    .enumerate()
                    .map(|(index, layer)| {
                        if index == rank {
                            sorted.clone()
                        } else {
                            layer.clone()
                        }
                    })
                    .collect()
            })
    });
    let girth = |item: usize| sizes.get(item).map_or(0.0, |size| size.1);
    let packed =
        |layer: &[usize], wanted: &[f64]| -> Vec<f64> {
            let apart: Vec<f64> = layer
                .windows(2)
                .map(|pair| match pair {
                    [p, q] => f64::midpoint(girth(*p), girth(*q)) + GAP,
                    _ => 0.0,
                })
                .collect();
            let forth: Vec<f64> =
                wanted
                    .iter()
                    .enumerate()
                    .fold(Vec::new(), |done: Vec<f64>, (index, want)| {
                        let least = done.last().map_or(f64::NEG_INFINITY, |before| {
                            before + at(&apart, index.saturating_sub(1))
                        });
                        done.iter().copied().chain(once(want.max(least))).collect()
                    });
            let back: Vec<f64> = wanted.iter().enumerate().rev().fold(
                Vec::new(),
                |done: Vec<f64>, (index, want)| {
                    let most = done
                        .last()
                        .map_or(f64::INFINITY, |after| after - at(&apart, index));
                    done.iter().copied().chain(once(want.min(most))).collect()
                },
            );
            forth
                .iter()
                .zip(back.iter().rev())
                .map(|(f, b)| f64::midpoint(*f, *b))
                .collect()
        };
    let set = |cross: &[f64], layer: &[usize], wanted: &[f64]| -> Vec<f64> {
        let spread = packed(layer, wanted);
        (0..all)
            .map(|item| {
                layer
                    .iter()
                    .position(|other| *other == item)
                    .map_or_else(|| at(cross, item), |index| at(&spread, index))
            })
            .collect()
    };
    let start = ordered.iter().fold(vec![0.0; all], |cross, layer| {
        set(&cross, layer, &vec![0.0; layer.len()])
    });
    let cross = (0..SWEEPS).fold(start, |cross, sweep| {
        turns(depth, sweep)
            .iter()
            .fold(cross, |cross, &(rank, fixed)| {
                let layer = ordered.get(rank).cloned().unwrap_or_default();
                let against = ordered.get(fixed).cloned().unwrap_or_default();
                let wanted: Vec<f64> = layer
                    .iter()
                    .map(|item| {
                        let found: Vec<f64> = beside(*item)
                            .iter()
                            .filter(|other| against.contains(other))
                            .map(|other| at(&cross, *other))
                            .collect();
                        if found.is_empty() {
                            at(&cross, *item)
                        } else {
                            found.iter().sum::<f64>() / num(found.len())
                        }
                    })
                    .collect();
                set(&cross, &layer, &wanted)
            })
    });
    let thick: Vec<f64> = (0..depth)
        .map(|rank| {
            (0..count)
                .filter(|item| at(&ranks, *item) == rank)
                .map(|item| at(sizes, item).0)
                .fold(0.0, f64::max)
        })
        .collect();
    let room: Vec<f64> = (0..depth)
        .map(|rank| {
            RANK + dag
                .iter()
                .zip(edges)
                .filter(|((a, _), _)| at(&ranks, *a) == rank)
                .map(|(_, (_, _, label))| *label + label.min(36.0))
                .fold(0.0, f64::max)
        })
        .collect();
    let main = |item: usize| {
        let rank = at(&wide.ranks, item);
        (0..rank)
            .map(|above| at(&thick, above) + at(&room, above))
            .sum::<f64>()
            + at(&thick, rank) / 2.0
    };
    let low = (0..all)
        .map(|item| at(&cross, item) - girth(item) / 2.0)
        .fold(f64::INFINITY, f64::min);
    let high = (0..all)
        .map(|item| at(&cross, item) + girth(item) / 2.0)
        .fold(f64::NEG_INFINITY, f64::max);
    Placed {
        centres: (0..count)
            .map(|item| (main(item), at(&cross, item) - low))
            .collect(),
        routes: wide
            .mids
            .iter()
            .zip(dag.iter().zip(edges))
            .map(|(mids, ((a, _), (from, ..)))| {
                let points: Vec<(f64, f64)> = mids
                    .iter()
                    .flat_map(|mid| {
                        let half = at(&thick, at(&wide.ranks, *mid)) / 2.0;
                        let across = at(&cross, *mid) - low;
                        [(main(*mid) - half, across), (main(*mid) + half, across)]
                    })
                    .collect();
                if a == from {
                    points
                } else {
                    points.into_iter().rev().collect()
                }
            })
            .collect(),
        size: if count == 0 {
            (0.0, 0.0)
        } else {
            (
                thick.iter().sum::<f64>() + room.iter().take(depth.saturating_sub(1)).sum::<f64>(),
                high - low,
            )
        },
    }
}

fn size(node: &Node) -> (f64, f64) {
    let (wide, high) = extent(&node.lines);
    match node.shape {
        Shape::Box | Shape::Soft => (wide + 28.0, high + 16.0),
        Shape::Round => (wide + 36.0, high + 16.0),
        Shape::Sub => (wide + 44.0, high + 16.0),
        Shape::Slant => (wide + 48.0, high + 16.0),
        Shape::Hex => (wide + 52.0, high + 16.0),
        Shape::Cylinder => (wide + 28.0, high + 30.0),
        Shape::Circle => (wide.max(high) + 24.0, wide.max(high) + 24.0),
    }
}

fn home(graph: &Graph, key: Key) -> Option<usize> {
    match key {
        Key::Node(node) => graph.nodes.get(node).and_then(|node| node.group),
        Key::Group(group) => graph.groups.get(group).and_then(|group| group.parent),
    }
}

fn level(way: Way, graph: &Graph, inside: Option<usize>, done: &BTreeMap<usize, Level>) -> Level {
    let keys: Vec<Key> = (0..graph.nodes.len())
        .map(Key::Node)
        .chain((0..graph.groups.len()).map(Key::Group))
        .filter(|key| home(graph, *key) == inside)
        .collect();
    let dims: Vec<(f64, f64)> = keys
        .iter()
        .map(|key| match key {
            Key::Node(node) => graph.nodes.get(*node).map_or((0.0, 0.0), size),
            Key::Group(group) => {
                let inner = done.get(group).map_or((0.0, 0.0), |level| level.size);
                let title = graph
                    .groups
                    .get(*group)
                    .map_or((0.0, 0.0), |group| extent(&group.title));
                (
                    inner.0.max(title.0) + 2.0 * PAD,
                    inner.1 + title.1 + 2.0 * PAD,
                )
            }
        })
        .collect();
    let turned = |(wide, high): (f64, f64)| match way {
        Way::Right => (wide, high),
        Way::Down | Way::Up => (high, wide),
    };
    let held = |id: &str| -> Option<usize> {
        let node = graph.nodes.iter().position(|node| node.id == id)?;
        let key = std::iter::successors(Some(Key::Node(node)), |key| {
            home(graph, *key).map(Key::Group)
        })
        .find(|key| home(graph, *key) == inside)?;
        keys.iter().position(|other| *other == key)
    };
    let between: Vec<(usize, (usize, usize, f64))> = graph
        .edges
        .iter()
        .enumerate()
        .filter_map(|(index, edge)| {
            let (from, to) = (held(&edge.from)?, held(&edge.to)?);
            let label = if edge.lines.is_empty() {
                0.0
            } else {
                turned(extent(&edge.lines)).0 + 12.0
            };
            (from != to).then_some((index, (from, to, label)))
        })
        .collect();
    let set = placed(
        &dims.iter().copied().map(turned).collect::<Vec<_>>(),
        &between.iter().map(|(_, edge)| *edge).collect::<Vec<_>>(),
    );
    let spot = |(main, cross): (f64, f64)| match way {
        Way::Right => (main, cross),
        Way::Down => (cross, main),
        Way::Up => (cross, set.size.0 - main),
    };
    Level {
        boxes: keys
            .iter()
            .zip(dims.iter().zip(&set.centres))
            .map(|(key, ((wide, high), centre))| {
                let (x, y) = spot(*centre);
                (*key, (x - wide / 2.0, y - high / 2.0, *wide, *high))
            })
            .collect(),
        routes: between
            .iter()
            .zip(&set.routes)
            .map(|((index, _), points)| (*index, points.iter().copied().map(spot).collect()))
            .collect(),
        size: turned(set.size),
    }
}

fn styles(graph: &Graph, node: &Node) -> (String, String) {
    let pairs = node
        .class
        .as_ref()
        .and_then(|class| graph.classes.get(class))
        .cloned()
        .unwrap_or_default();
    (
        pairs
            .iter()
            .filter(|(name, _)| name != "color")
            .map(|(name, value)| format!("{name}:{value};"))
            .collect(),
        pairs
            .iter()
            .find(|(name, _)| name == "color")
            .map(|(_, value)| value.as_str())
            .or_else(|| {
                pairs
                    .iter()
                    .any(|(name, _)| name == "fill")
                    .then_some("#1A1C20")
            })
            .map(|value| format!("fill:{value};"))
            .unwrap_or_default(),
    )
}

fn shaped(node: &Node, (x, y, wide, high): Rect, style: &str) -> String {
    let (mid, low, right) = (y + high / 2.0, y + high, x + wide);
    match node.shape {
        Shape::Round => format!(
            "<rect x=\"{x:.1}\" y=\"{y:.1}\" width=\"{wide:.1}\" height=\"{high:.1}\" rx=\"{:.1}\" style=\"{style}\"/>",
            high / 2.0
        ),
        Shape::Sub => format!(
            "<rect x=\"{x:.1}\" y=\"{y:.1}\" width=\"{wide:.1}\" height=\"{high:.1}\" style=\"{style}\"/>\
             <path d=\"M{:.1} {y:.1}V{low:.1}M{:.1} {y:.1}V{low:.1}\" style=\"{style}\"/>",
            x + 8.0,
            right - 8.0
        ),
        Shape::Circle => format!(
            "<circle cx=\"{:.1}\" cy=\"{mid:.1}\" r=\"{:.1}\" style=\"{style}\"/>",
            x + wide / 2.0,
            wide / 2.0
        ),
        Shape::Hex => format!(
            "<polygon points=\"{:.1},{y:.1} {:.1},{y:.1} {right:.1},{mid:.1} {:.1},{low:.1} {:.1},{low:.1} {x:.1},{mid:.1}\" style=\"{style}\"/>",
            x + 14.0,
            right - 14.0,
            right - 14.0,
            x + 14.0
        ),
        Shape::Slant => format!(
            "<polygon points=\"{:.1},{y:.1} {right:.1},{y:.1} {:.1},{low:.1} {x:.1},{low:.1}\" style=\"{style}\"/>",
            x + 12.0,
            right - 12.0
        ),
        Shape::Cylinder => format!(
            "<path d=\"M{x:.1} {top:.1}A{half:.1} 6 0 0 1 {right:.1} {top:.1}V{bottom:.1}A{half:.1} 6 0 0 1 {x:.1} {bottom:.1}Z\" style=\"{style}\"/>\
             <path d=\"M{x:.1} {top:.1}A{half:.1} 6 0 0 0 {right:.1} {top:.1}\" style=\"{style}\"/>",
            top = y + 6.0,
            bottom = low - 6.0,
            half = wide / 2.0
        ),
        Shape::Box => format!(
            "<rect x=\"{x:.1}\" y=\"{y:.1}\" width=\"{wide:.1}\" height=\"{high:.1}\" rx=\"3\" style=\"{style}\"/>"
        ),
        Shape::Soft => format!(
            "<rect x=\"{x:.1}\" y=\"{y:.1}\" width=\"{wide:.1}\" height=\"{high:.1}\" rx=\"8\" style=\"{style}\"/>"
        ),
    }
}

pub fn drawn(text: &str) -> Result<String, String> {
    let lines: Vec<&str> = text
        .lines()
        .filter(|line| !line.trim().is_empty())
        .collect();
    let (head, body) = lines.split_first().ok_or("an empty diagram")?;
    let way = match head.split_whitespace().collect::<Vec<_>>().as_slice() {
        ["flowchart" | "graph", "LR"] => Ok(Way::Right),
        ["flowchart" | "graph", "TB" | "TD"] => Ok(Way::Down),
        ["flowchart" | "graph", "BT"] => Ok(Way::Up),
        _ => Err(format!("not a flowchart's first line: {head}")),
    }?;
    let graph = &body
        .iter()
        .try_fold(Graph::default(), |graph, line| stated(graph, line))?;
    let inner: BTreeMap<usize, Level> =
        (0..graph.groups.len())
            .rev()
            .fold(BTreeMap::new(), |done, group| {
                let made = level(way, graph, Some(group), &done);
                done.into_iter().chain(once((group, made))).collect()
            });
    let root = level(way, graph, None, &inner);
    let within = |inside: Option<usize>| inside.map_or(Some(&root), |group| inner.get(&group));
    let title = |group: usize| {
        graph
            .groups
            .get(group)
            .map_or(0.0, |group| extent(&group.title).1)
    };
    let origins: BTreeMap<usize, (f64, f64)> =
        (0..graph.groups.len()).fold(BTreeMap::new(), |origins, group| {
            let parent = home(graph, Key::Group(group));
            let from = parent
                .and_then(|parent| origins.get(&parent).copied())
                .unwrap_or((PAD, PAD));
            let frame = within(parent)
                .and_then(|level| level.boxes.get(&Key::Group(group)))
                .copied()
                .unwrap_or_default();
            origins
                .into_iter()
                .chain(once((
                    group,
                    (
                        from.0 + frame.0 + PAD,
                        from.1 + frame.1 + PAD + title(group),
                    ),
                )))
                .collect()
        });
    let origin = |inside: Option<usize>| {
        inside
            .and_then(|group| origins.get(&group).copied())
            .unwrap_or((PAD, PAD))
    };
    let frame = |key: Key| -> Rect {
        let (left, top) = origin(home(graph, key));
        let (x, y, wide, high) = within(home(graph, key))
            .and_then(|level| level.boxes.get(&key))
            .copied()
            .unwrap_or_default();
        (left + x, top + y, wide, high)
    };
    let groups: String = graph
        .groups
        .iter()
        .enumerate()
        .map(|(index, group)| {
            let (x, y, wide, high) = frame(Key::Group(index));
            format!(
                "<g class=\"group\"><rect x=\"{x:.1}\" y=\"{y:.1}\" width=\"{wide:.1}\" height=\"{high:.1}\" rx=\"3\"/>{}</g>",
                words(
                    &group.title,
                    x + PAD,
                    y + PAD + extent(&group.title).1 / 2.0 - 4.0,
                    "start",
                    ""
                )
            )
        })
        .collect();
    let (links, labels): (Vec<String>, Vec<String>) = graph
        .edges
        .iter()
        .enumerate()
        .filter_map(|(index, edge)| {
            let node = |id: &str| graph.nodes.iter().position(|node| node.id == id);
            let (a, b) = (
                frame(Key::Node(node(&edge.from)?)),
                frame(Key::Node(node(&edge.to)?)),
            );
            let (inside, mids) = once(None)
                .chain((0..graph.groups.len()).map(Some))
                .find_map(|inside| {
                    within(inside)
                        .and_then(|level| level.routes.get(&index))
                        .map(|mids| (inside, mids))
                })?;
            let (left, top) = origin(inside);
            let (start, end) = match way {
                Way::Right if a.0 + a.2 / 2.0 <= b.0 + b.2 / 2.0 => {
                    ((a.0 + a.2, a.1 + a.3 / 2.0), (b.0, b.1 + b.3 / 2.0))
                }
                Way::Right => ((a.0, a.1 + a.3 / 2.0), (b.0 + b.2, b.1 + b.3 / 2.0)),
                Way::Down | Way::Up if a.1 + a.3 / 2.0 <= b.1 + b.3 / 2.0 => {
                    ((a.0 + a.2 / 2.0, a.1 + a.3), (b.0 + b.2 / 2.0, b.1))
                }
                Way::Down | Way::Up => ((a.0 + a.2 / 2.0, a.1), (b.0 + b.2 / 2.0, b.1 + b.3)),
            };
            let labelled = |other: &&Edge| !other.lines.is_empty();
            let opposed = graph
                .edges
                .iter()
                .filter(labelled)
                .any(|other| other.from == edge.to && other.to == edge.from);
            let lean = match (opposed, way) {
                (false, _) => (0.0, 0.0),
                (true, Way::Right) => (0.0, 11.0 * (end.0 - start.0).signum()),
                (true, Way::Down | Way::Up) => (8.0 * (end.1 - start.1).signum(), 0.0),
            };
            let broad = graph
                .edges
                .iter()
                .filter(|other| other.from == edge.to && other.to == edge.from)
                .chain(once(edge))
                .map(|other| extent(&other.lines).0)
                .fold(0.0, f64::max);
            let leaving = graph
                .edges
                .iter()
                .filter(labelled)
                .filter(|other| other.from == edge.from)
                .count();
            let arriving = graph
                .edges
                .iter()
                .filter(labelled)
                .filter(|other| other.to == edge.to)
                .count();
            let side = leaving.cmp(&arriving);
            let (first, last) = match side {
                std::cmp::Ordering::Greater => (0.0, 1.0),
                std::cmp::Ordering::Less => (1.0, 0.0),
                std::cmp::Ordering::Equal => (1.0, 1.0),
            };
            let anchor = |other: &Edge| {
                let out = graph
                    .edges
                    .iter()
                    .filter(labelled)
                    .filter(|third| third.from == other.from)
                    .count();
                let into = graph
                    .edges
                    .iter()
                    .filter(labelled)
                    .filter(|third| third.to == other.to)
                    .count();
                match out > into {
                    true => other.to.clone(),
                    false => other.from.clone(),
                }
            };
            let centre = |id: &str| {
                node(id).map_or(0.0, |found| {
                    let (x, _, wide, _) = frame(Key::Node(found));
                    x + wide / 2.0
                })
            };
            let lies = |other: &Edge, id: &str| {
                let far = match other.from == id {
                    true => &other.to,
                    false => &other.from,
                };
                (centre(far) - centre(id)).signum()
            };
            let rise = |id: &str, tall: f64| {
                let same = |other: &&Edge| (lies(other, id) - lies(edge, id)).abs() < 0.5;
                let stubs = graph
                    .edges
                    .iter()
                    .filter(labelled)
                    .filter(same)
                    .any(|other| anchor(other) == id);
                let bare = graph
                    .edges
                    .iter()
                    .filter(same)
                    .any(|other| other.lines.is_empty() && (other.from == id || other.to == id));
                match (way, stubs && bare, edge.lines.is_empty()) {
                    (Way::Right, true, true) => -tall / 4.0,
                    (Way::Right, true, false) if anchor(edge) == id => tall / 4.0,
                    _ => 0.0,
                }
            };
            let (start, end) = (
                (
                    start.0 + first * lean.0,
                    start.1 + first * lean.1 + rise(&edge.from, a.3),
                ),
                (
                    end.0 + last * lean.0,
                    end.1 + last * lean.1 + rise(&edge.to, b.3),
                ),
            );
            let reach = (broad + 28.0) * (end.0 - start.0).signum();
            let (lead, tail) = match (way, edge.lines.is_empty(), side) {
                (Way::Right, false, std::cmp::Ordering::Greater) => (
                    None,
                    Some(((end.0 - reach, end.1), (end.0 - reach / 2.0, end.1))),
                ),
                (Way::Right, false, _) => (
                    Some(((start.0 + reach, start.1), (start.0 + reach / 2.0, start.1))),
                    None,
                ),
                _ => (None, None),
            };
            let stub = lead.or(tail);
            let points: Vec<(f64, f64)> = once(start)
                .chain(lead.map(|(turn, _)| turn))
                .chain(mids.iter().map(|(x, y)| (left + x, top + y)))
                .chain(tail.map(|(turn, _)| turn))
                .chain(once(end))
                .collect();
            let curves: String = points
                .windows(2)
                .map(|pair| match (pair, way) {
                    ([p, q], Way::Right) => format!(
                        "C{mid:.1} {:.1} {mid:.1} {:.1} {:.1} {:.1}",
                        p.1,
                        q.1,
                        q.0,
                        q.1,
                        mid = f64::midpoint(p.0, q.0)
                    ),
                    ([p, q], Way::Down | Way::Up) => format!(
                        "C{:.1} {mid:.1} {:.1} {mid:.1} {:.1} {:.1}",
                        p.0,
                        q.0,
                        q.0,
                        q.1,
                        mid = f64::midpoint(p.1, q.1)
                    ),
                    _ => String::new(),
                })
                .collect();
            let before = points
                .get(points.len().saturating_sub(2))
                .copied()
                .unwrap_or(start);
            let head = match (edge.line, way) {
                (Line::Plain, _) => String::new(),
                (_, Way::Right) => {
                    let back = end.0 - (end.0 - before.0).signum() * 8.0;
                    format!(
                        "<polygon points=\"{:.1},{:.1} {back:.1},{:.1} {back:.1},{:.1}\"/>",
                        end.0,
                        end.1,
                        end.1 - 4.0,
                        end.1 + 4.0
                    )
                }
                (_, Way::Down | Way::Up) => {
                    let back = end.1 - (end.1 - before.1).signum() * 8.0;
                    format!(
                        "<polygon points=\"{:.1},{:.1} {:.1},{back:.1} {:.1},{back:.1}\"/>",
                        end.0,
                        end.1,
                        end.0 - 4.0,
                        end.0 + 4.0
                    )
                }
            };
            let dashed = match edge.line {
                Line::Dashed => " class=\"dashed\"",
                Line::Arrow | Line::Plain => "",
            };
            let next = points.get(1).copied().unwrap_or(end);
            let along: f64 = match side {
                std::cmp::Ordering::Greater => 0.72,
                std::cmp::Ordering::Less => 0.28,
                std::cmp::Ordering::Equal => 0.4,
            };
            let (first, last) = ((1.0 - along).powi(3), along.powi(3));
            let (near, far) = (
                first + 3.0 * (1.0 - along).powi(2) * along,
                last + 3.0 * (1.0 - along) * along.powi(2),
            );
            let (x, y) = match way {
                Way::Right => (
                    first * start.0
                        + (1.0 - first - last) * f64::midpoint(start.0, next.0)
                        + last * next.0,
                    near * start.1 + far * next.1,
                ),
                Way::Down | Way::Up => (
                    near * start.0 + far * next.0,
                    first * start.1
                        + (1.0 - first - last) * f64::midpoint(start.1, next.1)
                        + last * next.1,
                ),
            };
            let (wide, high) = extent(&edge.lines);
            let x = x + (wide / 2.0 - 3.0) * lean.0.signum() * lean.0.abs().min(1.0);
            let (x, y) = stub.map_or((x, y), |(_, middle)| middle);
            let label = if edge.lines.is_empty() {
                String::new()
            } else {
                format!(
                    "<g class=\"label\"><rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\"/>{}</g>",
                    x - wide / 2.0 - 4.0,
                    y - high / 2.0 - 2.0,
                    wide + 8.0,
                    high + 4.0,
                    words(&edge.lines, x, y, "middle", "")
                )
            };
            Some((
                format!(
                    "<g class=\"link\"><path{dashed} d=\"M{:.1} {:.1}{curves}\"/>{head}</g>",
                    start.0, start.1
                ),
                label,
            ))
        })
        .unzip();
    let nodes: String = graph
        .nodes
        .iter()
        .enumerate()
        .map(|(index, node)| {
            let (x, y, wide, high) = frame(Key::Node(index));
            let (shape, ink) = styles(graph, node);
            format!(
                "<g class=\"node\">{}{}</g>",
                shaped(node, (x, y, wide, high), &shape),
                words(&node.lines, x + wide / 2.0, y + high / 2.0, "middle", &ink)
            )
        })
        .collect();
    let (wide, high) = (root.size.0 + 2.0 * PAD, root.size.1 + 2.0 * PAD);
    Ok(format!(
        "<figure class=\"diagram\"><svg class=\"flow\" role=\"img\" viewBox=\"0 0 {wide:.1} {high:.1}\" width=\"{wide:.1}\" height=\"{high:.1}\">{groups}{}{nodes}{}</svg></figure>\n",
        links.concat(),
        labels.concat()
    ))
}
