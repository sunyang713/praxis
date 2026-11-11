//! A set of claims and a relation over them, laid out as rows of text: as a
//! forest with folds (`part`), or in lanes, the way `git log --graph` draws a
//! history (`dep`, `supersede`). A row is a claim (a node) or the lines that
//! join one lane to another (a link). The node's own glyph belongs to the
//! view, which draws it between `before` and `after`.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Drawing {
    Tree,
    Lanes,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Row {
    Node {
        claim: String,
        before: String,
        after: String,
        fold: Fold,
    },
    Link {
        lines: String,
    },
}

/// A tree node's children: none, drawn below it, or hidden (with how many
/// claims the fold hides).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fold {
    Leaf,
    Open,
    Folded(usize),
}

type Below<'a> = BTreeMap<&'a str, Vec<&'a str>>;

// A lane holds the claim it waits for: the next one drawn in it.
type Lanes<'a> = Vec<Option<&'a str>>;

#[derive(Clone, Copy)]
enum Branch {
    Root,
    Middle,
    Last,
}

#[derive(Clone, Copy)]
enum Join {
    /// Lanes that waited for the same claim meet in its lane.
    Merge,
    /// A claim's lane splits toward the claims below it.
    Fork,
}

/// Lays out the claims of `order`, the query's sequence (PD31): a tree's
/// roots and each claim's children follow it, and lanes, which keep every
/// claim above the claims below it, follow it where they may. `edges` runs
/// from each claim to the claims drawn below it; an edge with an end outside
/// `order` is not drawn. A folded claim hides its subtree.
pub fn rows(
    order: &[String],
    edges: &BTreeSet<(String, String)>,
    drawing: Drawing,
    folds: &BTreeSet<String>,
) -> Vec<Row> {
    let rank: BTreeMap<&str, usize> = order
        .iter()
        .enumerate()
        .map(|(index, claim)| (claim.as_str(), index))
        .collect();
    // One step down from each claim, in `order`'s order: the edges from `x`
    // are the pairs sorted from `(x, "")` while their first is `x`.
    let below: Below<'_> = order
        .iter()
        .map(|upper| {
            let lowers: BTreeMap<usize, &str> = edges
                .range((upper.clone(), String::new())..)
                .take_while(|(from, _)| from == upper)
                .filter_map(|(_, lower)| {
                    rank.get(lower.as_str())
                        .map(|index| (*index, lower.as_str()))
                })
                .collect();
            (upper.as_str(), lowers.into_values().collect())
        })
        .collect();
    match drawing {
        Drawing::Tree => {
            let lower: BTreeSet<&str> = below.values().flatten().copied().collect();
            order
                .iter()
                .map(String::as_str)
                .filter(|claim| !lower.contains(claim))
                .flat_map(|root| walk(root, "", Branch::Root, &below, folds))
                .collect()
        }
        Drawing::Lanes => {
            // Reverse postorder of a depth-first walk: every claim above the
            // claims below it, and each chain kept together. The walk starts
            // from `order`'s last claim, so that reversed, its first comes
            // first.
            let (_, post) = order
                .iter()
                .rev()
                .fold((BTreeSet::new(), Vec::new()), |walked, claim| {
                    visit(claim, &below, walked)
                });
            let (_, rows) = post.iter().rev().fold(
                (Lanes::new(), Vec::new()),
                |(lanes, rows): (Lanes<'_>, Vec<Row>), claim| {
                    let waiting: Vec<usize> = lanes
                        .iter()
                        .enumerate()
                        .filter(|(_, lane)| **lane == Some(*claim))
                        .map(|(index, _)| index)
                        .collect();
                    let col = waiting.first().copied().unwrap_or_else(|| {
                        lanes
                            .iter()
                            .position(Option::is_none)
                            .unwrap_or(lanes.len())
                    });
                    let widened: Lanes<'_> = (0..lanes.len().max(col + 1))
                        .map(|index| lanes.get(index).copied().flatten())
                        .collect();
                    let merging: Vec<usize> = waiting.iter().skip(1).copied().collect();
                    let merge = (!merging.is_empty()).then(|| Row::Link {
                        lines: link(&widened, col, &merging, Join::Merge),
                    });
                    let merged: Lanes<'_> = widened
                        .iter()
                        .enumerate()
                        .map(|(index, lane)| lane.filter(|_| !merging.contains(&index)))
                        .collect();
                    let node = Row::Node {
                        claim: (*claim).to_owned(),
                        before: cells(merged.iter().take(col)),
                        after: format!(" {}", cells(merged.iter().skip(col + 1)))
                            .trim_end()
                            .to_owned(),
                        fold: Fold::Leaf,
                    };
                    let under = children(&below, claim);
                    // The first claim below takes this lane; each other one
                    // takes the first free lane to its right, or a new lane.
                    let first: Lanes<'_> = merged
                        .iter()
                        .enumerate()
                        .map(|(index, lane)| {
                            if index == col {
                                under.first().copied()
                            } else {
                                *lane
                            }
                        })
                        .collect();
                    let (placed, forks) = under.iter().skip(1).fold(
                        (first, Vec::new()),
                        |(lanes, forks): (Lanes<'_>, Vec<usize>), child| {
                            let free = lanes
                                .iter()
                                .enumerate()
                                .skip(col + 1)
                                .find(|(_, lane)| lane.is_none())
                                .map_or(lanes.len(), |(index, _)| index);
                            (
                                (0..lanes.len().max(free + 1))
                                    .map(|index| {
                                        if index == free {
                                            Some(*child)
                                        } else {
                                            lanes.get(index).copied().flatten()
                                        }
                                    })
                                    .collect(),
                                forks.into_iter().chain([free]).collect(),
                            )
                        },
                    );
                    let fork = (!forks.is_empty()).then(|| Row::Link {
                        lines: link(&placed, col, &forks, Join::Fork),
                    });
                    // Lanes past the last one in use close.
                    let width = placed
                        .iter()
                        .rposition(Option::is_some)
                        .map_or(0, |last| last + 1);
                    (
                        placed.into_iter().take(width).collect(),
                        rows.into_iter()
                            .chain(merge)
                            .chain([node])
                            .chain(fork)
                            .collect(),
                    )
                },
            );
            rows
        }
    }
}

fn children<'a, 'b>(below: &'b Below<'a>, claim: &str) -> &'b [&'a str] {
    below.get(claim).map_or(&[], Vec::as_slice)
}

fn hidden(below: &Below<'_>, claim: &str) -> usize {
    children(below, claim)
        .iter()
        .map(|child| 1 + hidden(below, child))
        .sum()
}

fn walk(
    claim: &str,
    lead: &str,
    branch: Branch,
    below: &Below<'_>,
    folds: &BTreeSet<String>,
) -> Vec<Row> {
    let (mark, carry) = match branch {
        Branch::Root => ("", ""),
        Branch::Middle => ("├─ ", "│  "),
        Branch::Last => ("└─ ", "   "),
    };
    let under = children(below, claim);
    let fold = match (under.is_empty(), folds.contains(claim)) {
        (true, _) => Fold::Leaf,
        (false, true) => Fold::Folded(hidden(below, claim)),
        (false, false) => Fold::Open,
    };
    let node = Row::Node {
        claim: claim.to_owned(),
        before: format!("{lead}{mark}"),
        after: String::new(),
        fold,
    };
    let lead = format!("{lead}{carry}");
    let shown: &[&str] = match fold {
        Fold::Open => under,
        Fold::Leaf | Fold::Folded(_) => &[],
    };
    std::iter::once(node)
        .chain(shown.iter().enumerate().flat_map(|(index, child)| {
            let branch = if index + 1 == shown.len() {
                Branch::Last
            } else {
                Branch::Middle
            };
            walk(child, &lead, branch, below, folds)
        }))
        .collect()
}

type Walked<'a> = (BTreeSet<&'a str>, Vec<&'a str>);

fn visit<'a>(claim: &'a str, below: &Below<'a>, (seen, post): Walked<'a>) -> Walked<'a> {
    if seen.contains(claim) {
        (seen, post)
    } else {
        let (seen, post) = children(below, claim).iter().rev().fold(
            (seen.into_iter().chain([claim]).collect(), post),
            |walked, child| visit(child, below, walked),
        );
        (seen, post.into_iter().chain([claim]).collect())
    }
}

fn cells<'a>(lanes: impl Iterator<Item = &'a Option<&'a str>>) -> String {
    lanes.map(|lane| lane.map_or("  ", |_| "│ ")).collect()
}

// The link row that joins lane `col` to each lane of `targets`, all to its
// right.
fn link(lanes: &Lanes<'_>, col: usize, targets: &[usize], join: Join) -> String {
    let far = targets.iter().copied().max().unwrap_or(col);
    let (tee, corner) = match join {
        Join::Merge => ("┴─", "╯ "),
        Join::Fork => ("┬─", "╮ "),
    };
    lanes
        .iter()
        .enumerate()
        .map(|(index, lane)| match (index.cmp(&col), index.cmp(&far)) {
            (Ordering::Less, _) | (_, Ordering::Greater) => lane.map_or("  ", |_| "│ "),
            (Ordering::Equal, _) => "├─",
            (Ordering::Greater, Ordering::Less) => {
                match (targets.contains(&index), lane.is_some()) {
                    (true, _) => tee,
                    (false, true) => "┼─",
                    (false, false) => "──",
                }
            }
            (Ordering::Greater, Ordering::Equal) => corner,
        })
        .collect::<String>()
        .trim_end()
        .to_owned()
}
