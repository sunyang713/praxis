//! How a relation is drawn: `part` as a forest with folds, one row per claim
//! (this module), or `dep` and `supersede` in layers (`layer`). A tree row's
//! glyph belongs to the view, which draws it after `before`.

use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Drawing {
    Tree,
    Layers,
}

/// A claim's row in the tree: the branch lines before it, and its fold.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub claim: String,
    pub before: String,
    pub fold: Fold,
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

#[derive(Clone, Copy)]
enum Branch {
    Root,
    Middle,
    Last,
}

/// Lays out the claims of `order`, the query's sequence (PD31), as a forest:
/// its roots and each claim's children in that order. `edges` runs from each
/// claim to the claims drawn below it; an edge with an end outside `order`
/// is not drawn. A folded claim hides its subtree.
pub fn rows(
    order: &[String],
    edges: &BTreeSet<(String, String)>,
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
    let lower: BTreeSet<&str> = below.values().flatten().copied().collect();
    order
        .iter()
        .map(String::as_str)
        .filter(|claim| !lower.contains(claim))
        .flat_map(|root| walk(root, "", Branch::Root, &below, folds))
        .collect()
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
    let node = Row {
        claim: claim.to_owned(),
        before: format!("{lead}{mark}"),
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
