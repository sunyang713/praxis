//! The layered view of a relation (P36, PD33): its claims in levels, every
//! claim above the claims below it, laid out in terminal cells. The phases
//! are the published ones. Levels are longest paths from the roots, and a
//! long edge takes a dummy vertex at each level it skips (Sugiyama, Tagawa,
//! and Toda 1981). Barycenter sweeps order each level, kept while they remove
//! crossings (Gansner et al. 1993). Each vertex joins the block of its median
//! upper neighbor, and the blocks compact to the left (Brandes and Köpf 2001,
//! one of its four passes), so a chain runs straight. Each weakly connected
//! component lays out on its own, and the components pack into shelves. In
//! the gap under a level, each claim whose lines bend takes a track row of
//! its own unless the runs leave a column between them; a cell's glyph is the
//! union of the directions through it, and where lines that share no claim
//! cross, the vertical passes through.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

/// A claim's place in the layout.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Placed {
    pub claim: String,
    /// Its weakly connected component, named by its first claim's place in
    /// the order; its level in that component; and its slot, its index among
    /// the claims of that level, left to right.
    pub component: usize,
    pub level: usize,
    pub slot: usize,
    /// Its box: one row, `width` columns from column `x`.
    pub row: usize,
    pub x: usize,
    pub width: usize,
}

/// Every claim's place, top to bottom and left to right, and the lines that
/// join them, one string per row, blank under each box.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layers {
    pub placed: Vec<Placed>,
    pub lines: Vec<String>,
}

/// Where a motion goes.
#[derive(Clone, Copy, Debug)]
pub enum Toward {
    Up,
    Down,
    Left,
    Right,
}

/// A claim's box holds its glyph, a space, and its id.
pub fn width(claim: &str) -> usize {
    claim.chars().count() + 2
}

// The least that keeps two boxes, two runs, or two shelves apart: one blank
// column or row.
const GAP: usize = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Vertex {
    /// A claim, by its index in the order.
    Claim(usize),
    /// The `step`th level a long edge, by its index, passes.
    Dummy(usize, usize),
}

type Levels = BTreeMap<usize, Vec<Vertex>>;

// A mean of places, compared without division.
#[derive(Clone, Copy, Debug)]
struct Mean {
    sum: usize,
    count: usize,
}

impl Ord for Mean {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.sum * other.count).cmp(&(other.sum * self.count))
    }
}

impl PartialOrd for Mean {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for Mean {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Mean {}

// The directions a cell's lines leave it by.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
struct Dirs {
    up: bool,
    down: bool,
    left: bool,
    right: bool,
}

// One claim's line through a cell: the claim it leaves (`net`), the claim it
// enters if it is that claim's drop (`into`), and its directions.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Entry {
    net: Vertex,
    into: Option<Vertex>,
    dirs: Dirs,
}

// Kahn's algorithm: `items` with each after every item `before` puts ahead
// of it, the earliest in `items` first; on a cycle, the earliest left.
fn kahn<T: Copy + Ord>(items: &[T], before: &BTreeSet<(T, T)>) -> Vec<T> {
    let ahead: BTreeMap<T, Vec<T>> = before
        .iter()
        .map(|(_, after)| *after)
        .collect::<BTreeSet<T>>()
        .into_iter()
        .map(|after| {
            (
                after,
                before
                    .iter()
                    .filter(|(_, b)| *b == after)
                    .map(|(a, _)| *a)
                    .collect(),
            )
        })
        .collect();
    items
        .iter()
        .fold((Vec::new(), items.to_vec()), |(taken, left), _| {
            let waiting: BTreeSet<T> = left.iter().copied().collect();
            let next = left
                .iter()
                .position(|item| {
                    ahead
                        .get(item)
                        .is_none_or(|ahead| ahead.iter().all(|a| !waiting.contains(a)))
                })
                .unwrap_or(0);
            let (picked, rest): (Vec<_>, Vec<_>) = left
                .into_iter()
                .enumerate()
                .partition(|(index, _)| *index == next);
            (
                taken
                    .into_iter()
                    .chain(picked.into_iter().map(|(_, item)| item))
                    .collect(),
                rest.into_iter().map(|(_, item)| item).collect(),
            )
        })
        .0
}

// Each vertex's level and its place in it.
fn positions(levels: &Levels) -> BTreeMap<Vertex, (usize, usize)> {
    levels
        .iter()
        .flat_map(|(level, vertices)| {
            vertices
                .iter()
                .enumerate()
                .map(move |(place, v)| (*v, (*level, place)))
        })
        .collect()
}

// Level `at` ordered by each vertex's mean neighbor place, its component
// first and its present place breaking ties; a vertex with no neighbor takes
// its present place as its mean.
fn reorder(
    levels: Levels,
    at: usize,
    neighbors: &dyn Fn(Vertex) -> Vec<Vertex>,
    group: &dyn Fn(Vertex) -> usize,
) -> Levels {
    let place = positions(&levels);
    let ordered: Vec<Vertex> = levels.get(&at).map_or_else(Vec::new, |level| {
        level
            .iter()
            .enumerate()
            .map(|(here, v)| {
                let near: Vec<usize> = neighbors(*v)
                    .iter()
                    .filter_map(|n| place.get(n).map(|(_, p)| *p))
                    .collect();
                let mean = if near.is_empty() {
                    Mean {
                        sum: here,
                        count: 1,
                    }
                } else {
                    Mean {
                        sum: near.iter().sum(),
                        count: near.len(),
                    }
                };
                ((group(*v), mean, here), *v)
            })
            .collect::<BTreeMap<_, _>>()
            .into_values()
            .collect()
    });
    levels
        .into_iter()
        .map(|(level, vertices)| {
            if level == at {
                (level, ordered.clone())
            } else {
                (level, vertices)
            }
        })
        .collect()
}

// The pairs of segments from one level to the next whose ends lie in
// opposite orders.
fn crossings(levels: &Levels, segments: &[(Vertex, Vertex)]) -> usize {
    let place = positions(levels);
    let at = |v: &Vertex| place.get(v).copied().unwrap_or((0, 0));
    segments
        .iter()
        .enumerate()
        .map(|(index, (a, b))| {
            segments
                .iter()
                .skip(index + 1)
                .filter(|(c, d)| {
                    let ((la, pa), (lc, pc)) = (at(a), at(c));
                    let (pb, pd) = (at(b).1, at(d).1);
                    la == lc && pa != pc && pb != pd && (pa < pc) != (pb < pd)
                })
                .count()
        })
        .sum()
}

/// Lays out the claims of `order`, the query's sequence, with `edges` from
/// each claim to the claims drawn below it; an edge with an end outside
/// `order` is not drawn, and a cycle's last edge is drawn turned around.
pub fn layout(order: &[String], edges: &BTreeSet<(String, String)>) -> Layers {
    let index: BTreeMap<&str, usize> = order
        .iter()
        .enumerate()
        .map(|(i, claim)| (claim.as_str(), i))
        .collect();
    let pairs: BTreeSet<(usize, usize)> = edges
        .iter()
        .filter_map(|(upper, lower)| {
            index
                .get(upper.as_str())
                .zip(index.get(lower.as_str()))
                .map(|(a, b)| (*a, *b))
        })
        .filter(|(a, b)| a != b)
        .collect();
    let claims: Vec<usize> = (0..order.len()).collect();
    let topo = kahn(&claims, &pairs);
    let at = |map: &BTreeMap<usize, usize>, key: usize| map.get(&key).copied().unwrap_or(0);
    let rank: BTreeMap<usize, usize> = topo.iter().enumerate().map(|(r, c)| (*c, r)).collect();
    let forward: Vec<(usize, usize)> = pairs
        .iter()
        .map(|&(a, b)| {
            if at(&rank, a) < at(&rank, b) {
                (a, b)
            } else {
                (b, a)
            }
        })
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let level: BTreeMap<usize, usize> =
        topo.iter()
            .fold(BTreeMap::new(), |level: BTreeMap<usize, usize>, &claim| {
                let deepest = forward
                    .iter()
                    .filter(|(_, lower)| *lower == claim)
                    .map(|(upper, _)| at(&level, *upper) + 1)
                    .max()
                    .unwrap_or(0);
                level.into_iter().chain([(claim, deepest)]).collect()
            });
    // Each claim's component: the least index a path of edges reaches, by
    // as many rounds as there are claims.
    let component: BTreeMap<usize, usize> = claims.iter().fold(
        claims.iter().map(|c| (*c, *c)).collect(),
        |labels: BTreeMap<usize, usize>, _| {
            forward.iter().fold(labels, |labels, &(a, b)| {
                let least = at(&labels, a).min(at(&labels, b));
                labels
                    .into_iter()
                    .map(|(c, label)| (c, if c == a || c == b { least } else { label }))
                    .collect()
            })
        },
    );

    // The segments: each edge, as a chain through a dummy per level skipped.
    let source = |v: Vertex| match v {
        Vertex::Claim(c) => c,
        Vertex::Dummy(edge, _) => forward.get(edge).map_or(0, |(a, _)| *a),
    };
    let segments: Vec<(Vertex, Vertex)> = forward
        .iter()
        .enumerate()
        .flat_map(|(edge, &(a, b))| {
            let chain: Vec<Vertex> = std::iter::once(Vertex::Claim(a))
                .chain(
                    (1..at(&level, b).saturating_sub(at(&level, a)))
                        .map(|step| Vertex::Dummy(edge, step)),
                )
                .chain([Vertex::Claim(b)])
                .collect();
            chain
                .iter()
                .copied()
                .zip(chain.iter().copied().skip(1))
                .collect::<Vec<_>>()
        })
        .collect();
    let level_of = |v: Vertex| match v {
        Vertex::Claim(c) => at(&level, c),
        Vertex::Dummy(_, step) => at(&level, source(v)) + step,
    };
    let group = |v: Vertex| at(&component, source(v));
    let upper = |v: Vertex| -> Vec<Vertex> {
        segments
            .iter()
            .filter(|(_, b)| *b == v)
            .map(|(a, _)| *a)
            .collect()
    };
    let lower = |v: Vertex| -> Vec<Vertex> {
        segments
            .iter()
            .filter(|(a, _)| *a == v)
            .map(|(_, b)| *b)
            .collect()
    };
    let vertices: Vec<Vertex> = claims
        .iter()
        .map(|c| Vertex::Claim(*c))
        .chain(
            segments
                .iter()
                .map(|(_, b)| *b)
                .filter(|b| matches!(b, Vertex::Dummy(..))),
        )
        .collect();
    let deepest = vertices.iter().map(|v| level_of(*v)).max().unwrap_or(0);

    // Ordering: each level by component and the order's places, then
    // sweeps down and up while they remove crossings.
    let keyed: BTreeMap<(usize, usize, Vertex), Vertex> = vertices
        .iter()
        .map(|v| ((level_of(*v), group(*v), *v), *v))
        .collect();
    let initial: Levels = (0..=deepest)
        .map(|l| {
            (
                l,
                keyed
                    .iter()
                    .filter(|((at, _, _), _)| *at == l)
                    .map(|(_, v)| *v)
                    .collect(),
            )
        })
        .collect();
    let down =
        |levels: Levels| (1..=deepest).fold(levels, |levels, l| reorder(levels, l, &upper, &group));
    let up = |levels: Levels| {
        (0..deepest)
            .rev()
            .fold(levels, |levels, l| reorder(levels, l, &lower, &group))
    };
    let start = down(initial);
    let first = (crossings(&start, &segments), start);
    let (_, best) = std::iter::successors(Some(first.clone()), |(count, levels)| {
        let next = down(up(levels.clone()));
        let fewer = crossings(&next, &segments);
        (fewer < *count).then_some((fewer, next))
    })
    .fold(first, |_, latest| latest);
    let place = positions(&best);
    let slot_of = |v: &Vertex| place.get(v).map_or(0, |(_, p)| *p);

    // Placement: blocks along median upper neighbors, compacted leftward.
    let wide = |v: Vertex| match v {
        Vertex::Claim(c) => order.get(c).map_or(0, |claim| width(claim)),
        Vertex::Dummy(..) => 1,
    };
    let root: BTreeMap<Vertex, Vertex> = best.values().fold(
        BTreeMap::new(),
        |root: BTreeMap<Vertex, Vertex>, vertices| {
            vertices
                .iter()
                .fold((root, None::<usize>), |(root, last), v| {
                    let ups: Vec<Vertex> = upper(*v)
                        .into_iter()
                        .map(|u| (slot_of(&u), u))
                        .collect::<BTreeMap<_, _>>()
                        .into_values()
                        .collect();
                    let median = ups
                        .iter()
                        .nth(ups.len().saturating_sub(1) / 2)
                        .copied()
                        .filter(|m| last.is_none_or(|last| slot_of(m) > last));
                    let joined = median.map_or(*v, |m| root.get(&m).copied().unwrap_or(m));
                    (
                        root.into_iter().chain([(*v, joined)]).collect(),
                        median.map_or(last, |m| Some(slot_of(&m))),
                    )
                })
                .0
        },
    );
    let block = |v: Vertex| root.get(&v).copied().unwrap_or(v);
    let constraints: Vec<(Vertex, Vertex, usize)> = best
        .values()
        .flat_map(|vertices| {
            vertices
                .iter()
                .zip(vertices.iter().skip(1))
                .filter(|(a, b)| group(**a) == group(**b))
                .map(|(a, b)| {
                    (
                        block(*a),
                        block(*b),
                        wide(*a) - wide(*a) / 2 + wide(*b) / 2 + GAP,
                    )
                })
                .collect::<Vec<_>>()
        })
        .collect();
    let blocks: Vec<Vertex> = best
        .values()
        .flatten()
        .filter(|v| block(**v) == **v)
        .copied()
        .collect();
    let center: BTreeMap<Vertex, usize> = kahn(
        &blocks,
        &constraints
            .iter()
            .map(|(a, b, _)| (*a, *b))
            .filter(|(a, b)| a != b)
            .collect(),
    )
    .into_iter()
    .fold(BTreeMap::new(), |center: BTreeMap<Vertex, usize>, b| {
        let floor = vertices
            .iter()
            .filter(|v| block(**v) == b)
            .map(|v| wide(*v) / 2)
            .max()
            .unwrap_or(0);
        let pushed = constraints
            .iter()
            .filter(|(_, to, _)| *to == b)
            .filter_map(|(from, _, gap)| center.get(from).map(|c| c + gap))
            .max()
            .unwrap_or(0);
        center.into_iter().chain([(b, floor.max(pushed))]).collect()
    });
    let mid = |v: Vertex| center.get(&block(v)).copied().unwrap_or(0);
    let left = |v: Vertex| mid(v) - wide(v) / 2;

    // Tracks: in each gap, each vertex whose lines bend gets a row, shared
    // by runs that leave a blank column between them.
    let groups: BTreeSet<usize> = vertices.iter().map(|v| group(*v)).collect();
    let track: BTreeMap<Vertex, usize> = groups
        .iter()
        .flat_map(|g| (0..deepest).map(move |l| (*g, l)))
        .flat_map(|(g, l)| {
            let runs: BTreeMap<(usize, usize, Vertex), ()> = best
                .get(&l)
                .into_iter()
                .flatten()
                .filter(|v| group(**v) == g)
                .filter_map(|v| {
                    let bent: Vec<usize> = lower(*v)
                        .into_iter()
                        .map(mid)
                        .filter(|c| *c != mid(*v))
                        .collect();
                    let lo = bent.iter().copied().chain([mid(*v)]).min();
                    let hi = bent.iter().copied().chain([mid(*v)]).max();
                    lo.zip(hi)
                        .filter(|_| !bent.is_empty())
                        .map(|(lo, hi)| ((lo, hi, *v), ()))
                })
                .collect();
            runs.into_keys()
                .fold(
                    (Vec::<usize>::new(), Vec::new()),
                    |(ends, assigned), (lo, hi, v)| {
                        let free = ends.iter().position(|end| end + GAP < lo);
                        let row = free.unwrap_or(ends.len());
                        (
                            (0..ends.len().max(row + 1))
                                .map(|t| {
                                    if t == row {
                                        hi
                                    } else {
                                        ends.get(t).copied().unwrap_or(0)
                                    }
                                })
                                .collect(),
                            assigned.into_iter().chain([(v, row)]).collect(),
                        )
                    },
                )
                .1
        })
        .collect();
    // A gap's height: its tracks, and at least one row.
    let gap = |g: usize, l: usize| {
        track
            .iter()
            .filter(|(v, _)| group(**v) == g && level_of(**v) == l)
            .map(|(_, t)| t + 1)
            .max()
            .unwrap_or(1)
    };
    let row_in = |g: usize, l: usize| l + (0..l).map(|above| gap(g, above)).sum::<usize>();

    // Shelves: the components in order, each shelf as wide as a square of
    // their area on screen, where a cell is about twice as tall as wide
    // (P35, tmmpr's cone).
    let extent: Vec<(usize, usize, usize)> = groups
        .iter()
        .map(|g| {
            let members = || vertices.iter().filter(|v| group(**v) == *g);
            let deepest = members().map(|v| level_of(*v)).max().unwrap_or(0);
            (
                *g,
                members().map(|v| left(*v) + wide(*v)).max().unwrap_or(0),
                row_in(*g, deepest) + 1,
            )
        })
        .collect();
    let area: usize = extent.iter().map(|(_, w, h)| w * h * 2).sum();
    let shelf = extent
        .iter()
        .map(|(_, w, _)| *w)
        .max()
        .unwrap_or(0)
        .max(area.isqrt() + usize::from(area.isqrt() * area.isqrt() < area));
    let (offset, _, _, _): (BTreeMap<usize, (usize, usize)>, usize, usize, usize) =
        extent.iter().fold(
            (BTreeMap::new(), 0, 0, 0),
            |(offset, x, y, tall), (g, w, h)| {
                let (x, y, tall) = if x > 0 && x + w > shelf {
                    (0, y + tall + GAP, 0)
                } else {
                    (x, y, tall)
                };
                (
                    offset.into_iter().chain([(*g, (x, y))]).collect(),
                    x + w + GAP,
                    y,
                    tall.max(*h),
                )
            },
        );
    let dx = |g: usize| offset.get(&g).map_or(0, |(x, _)| *x);
    let dy = |g: usize| offset.get(&g).map_or(0, |(_, y)| *y);
    let row_of = |v: Vertex| dy(group(v)) + row_in(group(v), level_of(v));
    let col = |v: Vertex| dx(group(v)) + mid(v);

    // The boxes, top to bottom and left to right.
    let placed: Vec<Placed> = claims
        .iter()
        .map(|c| Vertex::Claim(*c))
        .map(|v| ((row_of(v), dx(group(v)) + left(v)), v))
        .collect::<BTreeMap<_, _>>()
        .into_iter()
        .filter_map(|((row, x), v)| match v {
            Vertex::Claim(c) => order.get(c).map(|claim| Placed {
                claim: claim.clone(),
                component: group(v),
                level: level_of(v),
                slot: claims
                    .iter()
                    .map(|other| Vertex::Claim(*other))
                    .filter(|other| {
                        group(*other) == group(v)
                            && level_of(*other) == level_of(v)
                            && left(*other) < left(v)
                    })
                    .count(),
                row,
                x,
                width: wide(v),
            }),
            Vertex::Dummy(..) => None,
        })
        .collect();

    // The lines: each vertex's stub, run, and drops in the gap under it, and
    // each dummy's vertical in its level's row.
    let vertical = Dirs {
        up: true,
        down: true,
        left: false,
        right: false,
    };
    let entries: BTreeSet<((usize, usize), Entry)> = vertices
        .iter()
        .flat_map(|s| {
            let (s, here, base) = (*s, col(*s), row_of(*s) + 1);
            let last = base + gap(group(s), level_of(s)) - 1;
            let targets: Vec<(Vertex, usize)> = lower(s).into_iter().map(|t| (t, col(t))).collect();
            let turn = base + track.get(&s).copied().unwrap_or(0);
            let lo = targets
                .iter()
                .map(|(_, c)| *c)
                .chain([here])
                .min()
                .unwrap_or(here);
            let hi = targets
                .iter()
                .map(|(_, c)| *c)
                .chain([here])
                .max()
                .unwrap_or(here);
            let flat = |c: usize| Dirs {
                left: c > lo,
                right: c < hi,
                ..Dirs::default()
            };
            let at = |row: usize, c: usize, into: Option<Vertex>, dirs: Dirs| {
                ((row, c), Entry { net: s, into, dirs })
            };
            let stub = (base..turn).map(move |row| at(row, here, None, vertical));
            let run = (lo..=hi).map(move |c| {
                at(
                    turn,
                    c,
                    None,
                    Dirs {
                        up: c == here,
                        ..flat(c)
                    },
                )
            });
            let drops = targets.iter().flat_map(move |(t, c)| {
                [at(
                    turn,
                    *c,
                    Some(*t),
                    Dirs {
                        up: *c == here,
                        down: true,
                        ..flat(*c)
                    },
                )]
                .into_iter()
                .chain((turn + 1..=last).map(move |row| at(row, *c, Some(*t), vertical)))
            });
            let dummy = matches!(s, Vertex::Dummy(..)).then(|| at(row_of(s), here, None, vertical));
            (if targets.is_empty() {
                Vec::new()
            } else {
                stub.chain(run).chain(drops).collect()
            })
            .into_iter()
            .chain(dummy)
            .collect::<Vec<_>>()
        })
        .collect();
    let cells: BTreeMap<(usize, usize), char> = entries
        .iter()
        .copied()
        .collect::<Vec<_>>()
        .chunk_by(|a, b| a.0 == b.0)
        .filter_map(|cell| {
            let here: Vec<Entry> = cell.iter().map(|(_, e)| *e).collect();
            let union = here.iter().fold(Dirs::default(), |all, e| Dirs {
                up: all.up || e.dirs.up,
                down: all.down || e.dirs.down,
                left: all.left || e.dirs.left,
                right: all.right || e.dirs.right,
            });
            // The lines join where they share a claim; else they cross.
            let keys =
                |e: &Entry| -> BTreeSet<Vertex> { std::iter::once(e.net).chain(e.into).collect() };
            let reached = here.iter().fold(
                here.first().map(keys).unwrap_or_default(),
                |reach: BTreeSet<Vertex>, _| {
                    here.iter()
                        .filter(|e| !keys(e).is_disjoint(&reach))
                        .flat_map(keys)
                        .chain(reach.iter().copied())
                        .collect()
                },
            );
            let joined = here.iter().all(|e| !keys(e).is_disjoint(&reached));
            let through = here.iter().any(|e| e.dirs.up && e.dirs.down);
            let glyph = match (
                joined || !through,
                union.up,
                union.down,
                union.left,
                union.right,
            ) {
                (false, _, _, _, _) => '│',
                (true, false, false, false, false) => ' ',
                (true, true | false, true | false, false, false) => '│',
                (true, false, false, true | false, true | false) => '─',
                (true, false, true, false, true) => '╭',
                (true, false, true, true, false) => '╮',
                (true, true, false, false, true) => '╰',
                (true, true, false, true, false) => '╯',
                (true, true, true, false, true) => '├',
                (true, true, true, true, false) => '┤',
                (true, false, true, true, true) => '┬',
                (true, true, false, true, true) => '┴',
                (true, true, true, true, true) => '┼',
            };
            cell.first().map(|(at, _)| (*at, glyph))
        })
        .collect();
    let height = extent.iter().map(|(g, _, h)| dy(*g) + h).max().unwrap_or(0);
    let breadth = extent.iter().map(|(g, w, _)| dx(*g) + w).max().unwrap_or(0);
    Layers {
        placed,
        lines: (0..height)
            .map(|row| {
                (0..breadth)
                    .map(|c| cells.get(&(row, c)).copied().unwrap_or(' '))
                    .collect::<String>()
                    .trim_end()
                    .to_owned()
            })
            .collect(),
    }
}

/// The claim a motion from `from` reaches: down or up, the claim nearest it
/// a level away in its component, else the nearest below or above; left or
/// right, the next slot in its level, else the nearest to that side.
pub fn step(layers: &Layers, from: &str, toward: Toward) -> Option<String> {
    layers
        .placed
        .iter()
        .find(|p| p.claim == from)
        .and_then(|here| {
            let mid = |p: &Placed| p.x + p.width / 2;
            let near = |p: &&Placed| (p.row.abs_diff(here.row), mid(p).abs_diff(mid(here)), p.x);
            let kin = |p: &&Placed| p.component == here.component;
            let (along, beyond): (Box<dyn Fn(&&Placed) -> bool>, Box<dyn Fn(&&Placed) -> bool>) =
                match toward {
                    Toward::Down => (
                        Box::new(|p| kin(p) && p.level == here.level + 1),
                        Box::new(|p| p.row > here.row),
                    ),
                    Toward::Up => (
                        Box::new(|p| kin(p) && p.level + 1 == here.level),
                        Box::new(|p| p.row < here.row),
                    ),
                    Toward::Left => (
                        Box::new(|p| kin(p) && p.level == here.level && p.slot + 1 == here.slot),
                        Box::new(|p| mid(p) < mid(here)),
                    ),
                    Toward::Right => (
                        Box::new(|p| kin(p) && p.level == here.level && p.slot == here.slot + 1),
                        Box::new(|p| mid(p) > mid(here)),
                    ),
                };
            layers
                .placed
                .iter()
                .filter(|p| along(p))
                .min_by_key(near)
                .or_else(|| layers.placed.iter().filter(|p| beyond(p)).min_by_key(near))
                .map(|p| p.claim.clone())
        })
}
