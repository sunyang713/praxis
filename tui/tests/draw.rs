//! The layouts: `part` as a forest with folds; `dep` and `supersede` in
//! layers, every claim above the claims below it, a fork and a merge joined
//! by tees, components packed apart, and motion along the levels.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use praxis_tui::draw::{self, Fold, Row};
use praxis_tui::layer::{self, Layers, Toward};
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
        .map(|row| {
            format!(
                "{}* {}{}",
                row.before,
                row.claim,
                match row.fold {
                    Fold::Leaf => String::new(),
                    Fold::Open => " open".to_owned(),
                    Fold::Folded(hidden) => format!(" +{hidden}"),
                }
            )
        })
        .collect()
}

// Each box as (claim, level, slot, row, x).
fn boxes(layers: &Layers) -> Vec<(&str, usize, usize, usize, usize)> {
    layers
        .placed
        .iter()
        .map(|p| (p.claim.as_str(), p.level, p.slot, p.row, p.x))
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
            &BTreeSet::new()
        )),
        ["* b", "* c open", "└─ * d"]
    );
}

#[test]
fn a_chain_runs_straight_down_one_column() {
    let layers = layer::layout(&claims(&["a", "b", "c"]), &edges(&[("a", "b"), ("b", "c")]));
    assert_eq!(
        boxes(&layers),
        [("a", 0, 0, 0, 0), ("b", 1, 0, 2, 0), ("c", 2, 0, 4, 0)]
    );
    assert_eq!(layers.lines, ["", " │", "", " │", ""]);
}

#[test]
fn a_fork_and_a_merge_join_with_tees() {
    // a has b and c below it; both have d.
    let layers = layer::layout(
        &claims(&["a", "b", "c", "d"]),
        &edges(&[("a", "b"), ("a", "c"), ("b", "d"), ("c", "d")]),
    );
    assert_eq!(
        boxes(&layers),
        [
            ("a", 0, 0, 0, 0),
            ("b", 1, 0, 2, 0),
            ("c", 1, 1, 2, 4),
            ("d", 2, 0, 4, 0)
        ]
    );
    assert_eq!(layers.lines, ["", " ├───╮", "", " ├───╯", ""]);
}

#[test]
fn a_claim_sits_under_its_median_upper_neighbor_and_a_long_edge_keeps_its_column() {
    // a has d two levels down, through a dummy; b has c, and c has d.
    let layers = layer::layout(
        &claims(&["a", "b", "c", "d"]),
        &edges(&[("a", "d"), ("b", "c"), ("c", "d")]),
    );
    assert_eq!(
        boxes(&layers),
        [
            ("a", 0, 0, 0, 0),
            ("b", 0, 1, 0, 4),
            ("c", 1, 0, 2, 4),
            ("d", 2, 0, 4, 0)
        ]
    );
    assert_eq!(layers.lines, ["", " │   │", " │", " ├───╯", ""]);
}

#[test]
fn lines_that_share_a_claim_join_where_they_meet() {
    // a and the wider bbbbbbb both have c and d below them: every line ends
    // in c or d, so where they meet they join.
    let layers = layer::layout(
        &claims(&["a", "bbbbbbb", "c", "d"]),
        &edges(&[("a", "c"), ("a", "d"), ("bbbbbbb", "c"), ("bbbbbbb", "d")]),
    );
    assert_eq!(layers.lines, ["", " ├───╮  │", " ├───┼──╯", ""]);
}

#[test]
fn where_lines_that_share_no_claim_cross_the_vertical_passes_through() {
    // The harness store's largest dep component (P31's dry run, read by
    // `drive-query`): px-7's line to px-6 crosses px-16's to px-3.
    let layers = layer::layout(
        &claims(&[
            "px-2", "px-3", "px-4", "px-6", "px-7", "px-8", "px-9", "px-12", "px-13", "px-14",
            "px-16",
        ]),
        &edges(&[
            ("px-3", "px-2"),
            ("px-4", "px-2"),
            ("px-4", "px-3"),
            ("px-6", "px-13"),
            ("px-6", "px-2"),
            ("px-6", "px-3"),
            ("px-6", "px-8"),
            ("px-7", "px-6"),
            ("px-9", "px-7"),
            ("px-12", "px-2"),
            ("px-12", "px-6"),
            ("px-16", "px-14"),
            ("px-16", "px-3"),
        ]),
    );
    assert!(
        layers.lines.iter().any(|line| line.contains("─│─")),
        "{:#?}",
        layers.lines
    );
}

#[test]
fn components_lay_out_apart_and_pack_into_shelves() {
    // Two chains and a claim on its own; none of their boxes overlap.
    let layers = layer::layout(
        &claims(&["a", "b", "c", "d", "e"]),
        &edges(&[("a", "b"), ("c", "d")]),
    );
    let placed = &layers.placed;
    assert_eq!(placed.len(), 5);
    assert!(placed.iter().enumerate().all(|(i, p)| {
        placed
            .iter()
            .skip(i + 1)
            .all(|q| p.row != q.row || p.x + p.width + 1 <= q.x || q.x + q.width + 1 <= p.x)
    }));
    assert_eq!(
        placed
            .iter()
            .map(|p| p.component)
            .collect::<BTreeSet<_>>()
            .len(),
        3
    );
}

#[test]
fn motion_follows_the_levels_then_the_nearest_claim() {
    let layers = layer::layout(
        &claims(&["a", "b", "c", "d", "e"]),
        &edges(&[("a", "b"), ("a", "c"), ("b", "d"), ("c", "d")]),
    );
    let go = |from: &str, toward: Toward| layer::step(&layers, from, toward);
    assert_eq!(go("a", Toward::Down).as_deref(), Some("b"));
    assert_eq!(go("b", Toward::Right).as_deref(), Some("c"));
    assert_eq!(go("c", Toward::Left).as_deref(), Some("b"));
    assert_eq!(go("c", Toward::Down).as_deref(), Some("d"));
    assert_eq!(go("d", Toward::Up).as_deref(), Some("b"));
    // With no slot or level that way, the nearest claim on that side: right
    // of a, c a level down; below d, e, on its own on the next shelf.
    assert_eq!(go("a", Toward::Right).as_deref(), Some("c"));
    assert_eq!(go("d", Toward::Down).as_deref(), Some("e"));
    assert_eq!(go("e", Toward::Down), None);
}
