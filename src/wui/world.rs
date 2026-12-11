use praxis_core::{Line, Type, View as Reconciliation};
use std::collections::BTreeMap;

const LENGTH: f64 = 250.0;
const REACH: f64 = 4.0 * LENGTH;
const FALL: f64 = 0.8;
const PULL: f64 = 0.12;
const GRAVITY: f64 = 0.012;
const HEAT: f64 = 420.0;
const STEPS: usize = 240;
const GOLDEN: f64 = 2.399_963_229_728_653;

#[derive(Clone, Copy)]
enum Tie {
    Down,
    Up,
    Version,
}

pub struct World {
    pub at: BTreeMap<String, (i64, i64)>,
}

impl World {
    pub fn dense(&self) -> &'static str {
        if self.at.len() > 60 { " dense" } else { "" }
    }
}

fn index(value: usize) -> f64 {
    u32::try_from(value).map_or(f64::MAX, f64::from)
}

fn step(points: &[(f64, f64)], ties: &[Vec<(usize, Tie)>], heat: f64) -> Vec<(f64, f64)> {
    points
        .iter()
        .enumerate()
        .map(|(at, &(x, y))| {
            let pushed = points
                .iter()
                .enumerate()
                .filter(|&(other, &(ox, oy))| {
                    other != at && (x - ox).powi(2) + (y - oy).powi(2) < REACH * REACH
                })
                .fold((0.0, 0.0), |(fx, fy), (_, &(ox, oy))| {
                    let (dx, dy) = (x - ox, y - oy);
                    let near = (dx * dx + dy * dy).max(1.0);
                    (
                        fx + dx * LENGTH * LENGTH / near,
                        fy + dy * LENGTH * LENGTH / near,
                    )
                });
            let pulled = ties.get(at).map_or((0.0, 0.0), |tied| {
                tied.iter().fold((0.0, 0.0), |(fx, fy), &(other, tie)| {
                    let (ox, oy) = points.get(other).copied().unwrap_or((x, y));
                    let (dx, dy) = (ox - x, oy - y);
                    let far = (dx * dx + dy * dy).sqrt() / LENGTH;
                    let (weight, fall) = match tie {
                        Tie::Down => (1.0, (oy - LENGTH * 0.8 - y) * FALL),
                        Tie::Up => (1.0, (oy + LENGTH * 0.8 - y) * FALL),
                        Tie::Version => (PULL, 0.0),
                    };
                    (fx + dx * far * weight, fy + dy * far * weight + fall)
                })
            });
            let (dx, dy) = (
                pushed.0 + pulled.0 - x * GRAVITY,
                pushed.1 + pulled.1 - y * GRAVITY,
            );
            let length = (dx * dx + dy * dy).sqrt().max(0.01);
            let moved = length.min(heat) / length;
            (x + dx * moved, y + dy * moved)
        })
        .collect()
}

fn tied(pairs: &[(usize, usize)], at: usize, from: Tie, to: Tie) -> Vec<(usize, Tie)> {
    pairs
        .iter()
        .filter_map(|&(source, target)| match (source == at, target == at) {
            (true, _) => Some((target, from)),
            (false, true) => Some((source, to)),
            (false, false) => None,
        })
        .collect()
}

pub fn world(read: &Reconciliation) -> World {
    let ids: Vec<&String> = read
        .order
        .iter()
        .filter(|id| read.claims.contains_key(*id))
        .collect();
    let number: BTreeMap<&str, usize> = ids
        .iter()
        .enumerate()
        .map(|(at, id)| (id.as_str(), at))
        .collect();
    let flows: Vec<(usize, usize)> = ids
        .iter()
        .enumerate()
        .flat_map(|(at, id)| {
            read.claims.get(*id).map_or_else(Vec::new, |entry| {
                entry
                    .premises
                    .iter()
                    .filter_map(|premise| number.get(premise.as_str()).map(|from| (*from, at)))
                    .chain(entry.conclusion.iter().filter_map(|conclusion| {
                        number.get(conclusion.as_str()).map(|to| (at, *to))
                    }))
                    .collect()
            })
        })
        .collect();
    let versions: Vec<(usize, usize)> = read
        .actions
        .iter()
        .flat_map(|action| match &action.r#type {
            Type::Revise {
                revision: Line::Claim(revision),
                revises,
            } => revises
                .iter()
                .filter_map(|revised| {
                    number
                        .get(revised.as_str())
                        .zip(number.get(revision.as_str()))
                        .map(|(from, to)| (*from, *to))
                })
                .collect(),
            Type::Revise { .. }
            | Type::Claim { .. }
            | Type::Assign { .. }
            | Type::Withdraw { .. }
            | Type::Sign { .. } => Vec::new(),
        })
        .collect();
    let ties: Vec<Vec<(usize, Tie)>> = (0..ids.len())
        .map(|at| {
            tied(&flows, at, Tie::Down, Tie::Up)
                .into_iter()
                .chain(tied(&versions, at, Tie::Version, Tie::Version))
                .collect()
        })
        .collect();
    let start: Vec<(f64, f64)> = (0..ids.len())
        .map(|at| {
            let angle = index(at) * GOLDEN;
            let radius = LENGTH * 0.7 * index(at).sqrt();
            (radius * angle.cos(), radius * angle.sin())
        })
        .collect();
    let settled = (0..STEPS).fold(start, |points, at| {
        step(
            &points,
            &ties,
            HEAT * (1.0 - index(at) / index(STEPS)) + 2.0,
        )
    });
    World {
        at: ids
            .iter()
            .zip(settled)
            .map(|(id, (x, y))| ((*id).clone(), (x.round() as i64, y.round() as i64)))
            .collect(),
    }
}
