use praxis_core::View;
use std::collections::{BTreeMap, BTreeSet};

const ROW: i64 = 110;
const GAP: f64 = 28.0;
const CLAIM: i64 = 150;
const RULE: i64 = 44;
const SWEEPS: usize = 16;
const SHELF: usize = 12;
const WRAP: i64 = 6000;
const SUBROW: i64 = 72;

pub struct World {
    pub at: BTreeMap<String, (i64, i64)>,
}

impl World {
    pub fn dense(&self) -> &'static str {
        if self.at.len() > 60 { " dense" } else { "" }
    }
}

pub struct Node {
    pub layer: i64,
    pub width: i64,
    pub order: usize,
}

fn float(value: i64) -> f64 {
    i32::try_from(value).map_or(0.0, f64::from)
}

fn mean(values: &[f64]) -> Option<f64> {
    u32::try_from(values.len())
        .ok()
        .filter(|count| *count > 0)
        .map(|count| values.iter().sum::<f64>() / f64::from(count))
}

fn grouped<K: Ord + Copy, V: Ord + Copy>(
    pairs: impl Iterator<Item = (K, V)>,
) -> BTreeMap<K, Vec<V>> {
    let sorted: Vec<(K, V)> = pairs.collect::<BTreeSet<_>>().into_iter().collect();
    sorted
        .chunk_by(|x, y| x.0 == y.0)
        .filter_map(|run| {
            run.first()
                .map(|first| (first.0, run.iter().map(|pair| pair.1).collect()))
        })
        .collect()
}

fn packed(layer: &[(&str, f64)], nodes: &BTreeMap<String, Node>) -> Vec<(String, f64)> {
    let width = |key: &str| nodes.get(key).map_or(0.0, |node| float(node.width));
    let placed: Vec<(String, f64)> = layer.iter().fold(Vec::new(), |placed, &(key, wanted)| {
        let least = placed.last().map_or(f64::MIN, |(last, x): &(String, f64)| {
            x + (width(last) + width(key)) / 2.0 + GAP
        });
        placed
            .into_iter()
            .chain([(key.to_owned(), wanted.max(least))])
            .collect()
    });
    let shift = mean(&layer.iter().map(|(_, x)| *x).collect::<Vec<_>>()).unwrap_or(0.0)
        - mean(&placed.iter().map(|(_, x)| *x).collect::<Vec<_>>()).unwrap_or(0.0);
    placed
        .into_iter()
        .map(|(key, x)| (key, x + shift))
        .collect()
}

pub fn arrange(
    nodes: &BTreeMap<String, Node>,
    edges: &[(String, String)],
) -> BTreeMap<String, i64> {
    let near = grouped(
        edges
            .iter()
            .filter(|(a, b)| nodes.contains_key(a) && nodes.contains_key(b))
            .flat_map(|(a, b)| [(a.as_str(), b.as_str()), (b.as_str(), a.as_str())]),
    );
    let layers = grouped(nodes.iter().map(|(key, node)| (node.layer, key.as_str())));
    let order = |key: &str| nodes.get(key).map_or(0, |node| node.order);
    let lay = |wanted: &BTreeMap<String, f64>| -> BTreeMap<String, f64> {
        layers
            .values()
            .flat_map(|members| {
                let sorted: Vec<(&str, f64)> = members
                    .iter()
                    .map(|key| {
                        let x = wanted.get(*key).copied().unwrap_or(0.0);
                        ((x.round() as i64, order(key)), (*key, x))
                    })
                    .collect::<BTreeMap<_, _>>()
                    .into_values()
                    .collect();
                packed(&sorted, nodes)
            })
            .collect()
    };
    let start = lay(&nodes
        .iter()
        .map(|(key, node)| {
            (
                key.clone(),
                u32::try_from(node.order).map_or(0.0, f64::from) * 200.0,
            )
        })
        .collect());
    let settled = (0..SWEEPS).fold(start, |x, _| {
        let wanted: BTreeMap<String, f64> = x
            .iter()
            .map(|(key, at)| {
                let pulled = near.get(key.as_str()).and_then(|others| {
                    mean(
                        &others
                            .iter()
                            .filter_map(|other| x.get(*other).copied())
                            .collect::<Vec<_>>(),
                    )
                });
                (
                    key.clone(),
                    pulled.map_or(*at, |pulled| (pulled + at) / 2.0),
                )
            })
            .collect();
        lay(&wanted)
    });
    settled
        .into_iter()
        .map(|(key, x)| (key, x.round() as i64))
        .collect()
}

type Edge<'a> = (&'a str, &'a str);

type Placed = Vec<(String, (i64, i64))>;

fn finish<'a>(
    at: &'a str,
    out: &BTreeMap<&'a str, Vec<&'a str>>,
    (seen, order): (BTreeSet<&'a str>, Vec<&'a str>),
) -> (BTreeSet<&'a str>, Vec<&'a str>) {
    let next: Vec<&str> = out.get(at).cloned().unwrap_or_default();
    let (seen, order) = next.iter().fold(
        (seen.into_iter().chain([at]).collect(), order),
        |(seen, order): (BTreeSet<&str>, Vec<&str>), to| {
            if seen.contains(to) {
                (seen, order)
            } else {
                finish(to, out, (seen, order))
            }
        },
    );
    (seen, order.into_iter().chain([at]).collect())
}

pub fn world(read: &View) -> World {
    let ids: Vec<&str> = read
        .order
        .iter()
        .filter(|id| read.claims.contains_key(*id))
        .map(String::as_str)
        .collect();
    let edges: Vec<Edge> = ids
        .iter()
        .flat_map(|id| {
            read.claims.get(*id).map_or_else(Vec::new, |entry| {
                entry
                    .premises
                    .iter()
                    .filter(|premise| read.claims.contains_key(*premise))
                    .map(|premise| (premise.as_str(), *id))
                    .chain(
                        entry
                            .conclusion
                            .iter()
                            .filter(|conclusion| read.claims.contains_key(*conclusion))
                            .map(|conclusion| (*id, conclusion.as_str())),
                    )
                    .collect()
            })
        })
        .collect();
    let out = grouped(edges.iter().copied());
    let into = grouped(edges.iter().map(|(a, b)| (*b, *a)));
    let finished = ids
        .iter()
        .fold((BTreeSet::new(), Vec::new()), |(seen, order), id| {
            if seen.contains(id) {
                (seen, order)
            } else {
                finish(id, &out, (seen, order))
            }
        })
        .1;
    let component: BTreeMap<&str, usize> =
        finished
            .iter()
            .rev()
            .enumerate()
            .fold(BTreeMap::new(), |component, (number, root)| {
                if component.contains_key(root) {
                    component
                } else {
                    let members: BTreeSet<&str> = std::iter::successors(
                        Some((BTreeSet::from([*root]), vec![*root])),
                        |(members, frontier): &(BTreeSet<&str>, Vec<&str>)| {
                            let next: BTreeSet<&str> = frontier
                                .iter()
                                .flat_map(|at| into.get(at).cloned().unwrap_or_default())
                                .filter(|from| {
                                    !members.contains(from) && !component.contains_key(from)
                                })
                                .collect();
                            (!next.is_empty()).then(|| {
                                (
                                    members
                                        .iter()
                                        .copied()
                                        .chain(next.iter().copied())
                                        .collect(),
                                    next.into_iter().collect(),
                                )
                            })
                        },
                    )
                    .last()
                    .map(|(members, _)| members)
                    .unwrap_or_default();
                    component
                        .into_iter()
                        .chain(members.into_iter().map(|member| (member, number)))
                        .collect()
                }
            });
    let members = grouped(component.iter().map(|(id, part)| (*part, *id)));
    let rule = |id: &str| {
        read.claims
            .get(id)
            .is_some_and(|entry| !entry.premises.is_empty())
    };
    let band = |part: usize| members.get(&part).is_some_and(|inside| inside.len() > 1);
    let height = |part: usize| if band(part) { 2 } else { 1 };
    let links: Vec<(usize, usize)> = edges
        .iter()
        .filter_map(|(a, b)| {
            let (from, to) = (component.get(a)?, component.get(b)?);
            (from != to).then_some((*from, *to))
        })
        .collect();
    let before = grouped(links.iter().map(|(from, to)| (*to, *from)));
    let after = grouped(links.iter().copied());
    let parts: Vec<usize> = members.keys().copied().collect();
    let deepest = std::iter::successors(
        Some(
            parts
                .iter()
                .map(|part| (*part, 0_i64))
                .collect::<BTreeMap<usize, i64>>(),
        ),
        |level| {
            let next: BTreeMap<usize, i64> = parts
                .iter()
                .map(|part| {
                    let reached = before.get(part).map_or(0, |feeding| {
                        feeding
                            .iter()
                            .map(|from| level.get(from).copied().unwrap_or(0) + height(*from))
                            .max()
                            .unwrap_or(0)
                    });
                    (*part, reached)
                })
                .collect();
            (next != *level).then_some(next)
        },
    )
    .take(parts.len() + 1)
    .last()
    .unwrap_or_default();
    let level = |part: usize| -> i64 {
        let at = deepest.get(&part).copied().unwrap_or(0);
        match (before.contains_key(&part), after.get(&part)) {
            (false, Some(feeds)) => feeds
                .iter()
                .filter_map(|to| deepest.get(to))
                .min()
                .map_or(at, |first| first - height(part)),
            (true, _) | (false, None) => at,
        }
    };
    let layer = |id: &str| -> i64 {
        component
            .get(id)
            .map_or(0, |part| level(*part) + i64::from(band(*part) && rule(id)))
    };
    let touched: BTreeSet<&str> = edges.iter().flat_map(|(a, b)| [*a, *b]).collect();
    let bottom = ids.iter().map(|id| layer(id)).max().unwrap_or(0);
    let loose: Vec<&str> = ids
        .iter()
        .filter(|id| !touched.contains(*id))
        .copied()
        .collect();
    let nodes: BTreeMap<String, Node> = ids
        .iter()
        .enumerate()
        .map(|(order, id)| {
            let shelf = loose
                .iter()
                .position(|other| other == id)
                .map(|at| bottom + 2 + i64::try_from(at / SHELF).unwrap_or(0));
            let width = if rule(id) { RULE } else { CLAIM };
            (
                (*id).to_owned(),
                Node {
                    layer: shelf.unwrap_or_else(|| layer(id)),
                    width,
                    order,
                },
            )
        })
        .collect();
    let x = arrange(
        &nodes,
        &edges
            .iter()
            .map(|(a, b)| ((*a).to_owned(), (*b).to_owned()))
            .collect::<Vec<_>>(),
    );
    let rows = grouped(
        nodes
            .iter()
            .map(|(id, node)| (node.layer, (x.get(id).copied().unwrap_or(0), id.as_str()))),
    );
    World {
        at: rows
            .values()
            .fold(
                (Vec::new(), 0_i64),
                |(placed, top): (Placed, i64), row| {
                    let left = row.first().map_or(0, |(x, _)| *x);
                    let chunks = grouped(row.iter().map(|(x, id)| ((x - left) / WRAP, (*x, *id))));
                    let below = top
                        + i64::try_from(chunks.len()).unwrap_or(1).saturating_sub(1) * SUBROW
                        + ROW;
                    (
                        placed
                            .into_iter()
                            .chain(chunks.into_iter().flat_map(|(chunk, members)| {
                                members.into_iter().map(move |(x, id)| {
                                    (id.to_owned(), (x - chunk * WRAP, top + chunk * SUBROW))
                                })
                            }))
                            .collect(),
                        below,
                    )
                },
            )
            .0
            .into_iter()
            .collect(),
    }
}
