//! The layouts: `part` as a forest with folds; `dep` and `supersede` in
//! lanes, a merge where lanes that waited for one claim meet, a fork where
//! a claim has more than one below it.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use praxis_tui::draw::{self, Drawing, Fold, Row};
use std::collections::BTreeSet;

fn claims(ids: &[&str]) -> Vec<String> {
    ids.iter().map(|id| (*id).to_owned()).collect()
}

fn edges(pairs: &[(&str, &str)]) -> BTreeSet<(String, String)> {
    pairs
        .iter()
        .map(|(a, b)| ((*a).to_owned(), (*b).to_owned()))
        .collect()
}

// Each row as text: a node's glyph is `*`, then its claim.
fn text(rows: &[Row]) -> Vec<String> {
    rows.iter()
        .map(|row| match row {
            Row::Node {
                claim,
                before,
                after,
                fold,
            } => format!(
                "{before}*{after} {claim}{}",
                match fold {
                    Fold::Leaf => String::new(),
                    Fold::Open => " open".to_owned(),
                    Fold::Folded(hidden) => format!(" +{hidden}"),
                }
            ),
            Row::Link { lines } => lines.clone(),
        })
        .collect()
}

#[test]
fn a_forest_draws_each_root_then_its_parts_and_folds_hide_a_subtree() {
    let order = claims(&["a", "b", "c", "d", "e"]);
    let below = edges(&[("a", "b"), ("a", "c"), ("c", "d")]);
    let lay = |folds: &[&str]| {
        text(&draw::rows(
            &order,
            &below,
            Drawing::Tree,
            &folds.iter().map(|id| (*id).to_owned()).collect(),
        ))
    };
    assert_eq!(
        lay(&[]),
        ["* a open", "├─ * b", "└─ * c open", "   └─ * d", "* e"]
    );
    assert_eq!(lay(&["c"]), ["* a open", "├─ * b", "└─ * c +1", "* e"]);
    assert_eq!(lay(&["a"]), ["* a +3", "* e"]);
    // A claim outside the set is not drawn, and its part becomes a root.
    assert_eq!(
        text(&draw::rows(
            &claims(&["b", "c", "d"]),
            &below,
            Drawing::Tree,
            &BTreeSet::new()
        )),
        ["* b", "* c open", "└─ * d"]
    );
}

#[test]
fn lanes_fork_where_a_claim_has_two_below_and_merge_where_they_meet() {
    // a depends on b and c; both depend on d.
    let rows = draw::rows(
        &claims(&["a", "b", "c", "d"]),
        &edges(&[("a", "b"), ("a", "c"), ("b", "d"), ("c", "d")]),
        Drawing::Lanes,
        &BTreeSet::new(),
    );
    assert_eq!(text(&rows), ["* a", "├─╮", "* │ b", "│ * c", "├─╯", "* d"]);
}

#[test]
fn a_version_chain_draws_newest_first_in_one_lane() {
    // v2 replaces v1, v3 replaces v2; x is on its own and older than v3.
    let rows = draw::rows(
        &claims(&["v1", "v2", "x", "v3"]),
        &edges(&[("v2", "v1"), ("v3", "v2")]),
        Drawing::Lanes,
        &BTreeSet::new(),
    );
    assert_eq!(text(&rows), ["* x", "* v3", "* v2", "* v1"]);
}

#[test]
fn a_lane_passing_a_claim_stays_drawn_beside_it() {
    // a depends on c; b, between them, is on its own.
    let rows = draw::rows(
        &claims(&["a", "b", "c"]),
        &edges(&[("a", "c")]),
        Drawing::Lanes,
        &BTreeSet::new(),
    );
    assert_eq!(text(&rows), ["* a", "│ * b", "* c"]);
}
