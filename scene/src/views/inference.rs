use super::panel::status;
use crate::draw::{Item, item, real};
use crate::state::State;
use crate::world::Read;
use praxis_log::{Claim, View};
use std::collections::BTreeSet;

pub(crate) struct Inference<'a> {
    pub(crate) state: &'a State,
    pub(crate) read: &'a Read,
    pub(crate) whole: &'a View,
    pub(crate) to: &'a dyn Fn(&str) -> String,
    pub(crate) id: &'a dyn Fn(&str) -> String,
    pub(crate) label: &'a dyn Fn(&str) -> String,
    pub(crate) reading: &'a dyn Fn(&str) -> String,
    pub(crate) named: &'a dyn Fn(&str) -> String,
}

const MARGIN: f64 = 24.0;

const GAP: f64 = 16.0;

const COLUMN: f64 = 360.0;

const ROW: f64 = 40.0;

const BAR: f64 = 24.0;

const SIGN: f64 = 40.0;

const RIVAL: f64 = 280.0;

const LEVER: f64 = 176.0;

const THROW: f64 = 108.0;

impl From<Inference<'_>> for Item {
    fn from(figure: Inference<'_>) -> Self {
        let (read, whole) = (figure.read, figure.whole);
        let goals: BTreeSet<&String> = match read.view.sets.get("goals") {
            Some(goals) => goals.iter().collect(),
            None => BTreeSet::new(),
        };
        let step: Vec<(&String, &String, &BTreeSet<String>)> = whole
            .order
            .iter()
            .flat_map(|id| match whole.claims.get(id) {
                Some(Claim {
                    conclusion: Some(concluded),
                    premises,
                    ..
                }) => {
                    if goals.contains(&concluded) {
                        vec![(id, concluded, premises)]
                    } else {
                        Vec::new()
                    }
                }
                Some(Claim {
                    conclusion: None, ..
                })
                | None => Vec::new(),
            })
            .take(1)
            .collect();
        let concluded: BTreeSet<&String> =
            step.iter().map(|&(_, concluded, _)| concluded).collect();
        let premises: Vec<&String> = whole
            .order
            .iter()
            .filter(|id| step.iter().any(|&(_, _, held)| held.contains(*id)))
            .collect();
        let nots: Vec<(&String, &BTreeSet<String>)> = whole
            .order
            .iter()
            .flat_map(|id| match whole.claims.get(id) {
                Some(Claim {
                    conclusion: None,
                    premises: held,
                    ..
                }) => {
                    if concluded.iter().any(|goal| held.contains(*goal)) {
                        vec![(id, held)]
                    } else {
                        Vec::new()
                    }
                }
                Some(Claim {
                    conclusion: Some(_),
                    ..
                })
                | None => Vec::new(),
            })
            .collect();
        let rivals: Vec<&String> = whole
            .order
            .iter()
            .filter(|id| {
                !concluded.contains(id) && nots.iter().any(|&(_, held)| held.contains(*id))
            })
            .collect();
        let bare: BTreeSet<&String> = whole
            .claims
            .iter()
            .filter(|(_, entry)| entry.premises.is_empty())
            .map(|(id, _)| id)
            .collect();
        let keys: Vec<&String> = whole
            .actions
            .iter()
            .map(|action| &action.key)
            .chain(&read.view.keys)
            .fold(Vec::new(), |seen: Vec<&String>, key| {
                if seen.contains(&key) {
                    seen
                } else {
                    seen.into_iter().chain([key]).collect()
                }
            });
        let signed: BTreeSet<(&String, &String)> = whole
            .actions
            .iter()
            .filter(|action| praxis_log::exit(action.exit, || true, || false))
            .map(|action| (&action.key, &action.claim))
            .collect();
        let upheld = read.upheld();
        let focus: BTreeSet<String> = [(figure.id)(&figure.state.focus)].into();
        let quoted = |id: &String| format!("“{}”", (figure.reading)(id));
        let classes = |kind: &str, id: &String| -> String {
            std::iter::once(kind)
                .chain(read.states(id))
                .chain(focus.contains(id).then_some("focus"))
                .chain(upheld.contains(id).then_some("live"))
                .collect::<Vec<&str>>()
                .join(" ")
        };
        let focused = |id: &String| (figure.to)(&format!("focus {}", (figure.label)(id)));
        let left = MARGIN + COLUMN + GAP;
        let wide = (COLUMN
            + if rivals.is_empty() {
                0.0
            } else {
                GAP + real(nots.len()) * SIGN + RIVAL
            })
        .max(real(keys.len()) * (LEVER + GAP) - GAP)
            + 2.0 * MARGIN;
        let bar = MARGIN + real(premises.len()) * ROW;
        let below = bar + BAR;
        let levers = below + real(rivals.len().max(1)) * ROW + 2.0 * GAP;
        let said = |id: &String, place: [f64; 4]| -> Self {
            let text = (figure.reading)(id);
            item("button", &classes("said", id))
                .key(id)
                .title(&format!("{text} It is {}.", status(&read.states(id))))
                .to(&focused(id))
                .place(place)
                .with([item("span", "mark"), item("span", "text").text(&text)])
        };
        let rule = step.iter().map(|&(rule, concluded, _)| {
            item("button", &classes("bar", rule))
                .key(rule)
                .title(&format!(
                    "The step from the statements above the bar to {}. It is {}.",
                    quoted(concluded),
                    status(&read.states(rule))
                ))
                .to(&focused(rule))
                .place([MARGIN, bar, COLUMN, BAR])
                .with([item("span", "line")])
        });
        let beside = rivals.iter().enumerate().flat_map(|(row, rival)| {
            let y = below + real(row) * ROW;
            nots.iter()
                .enumerate()
                .filter(|(_, (_, held))| held.contains(*rival))
                .map(|(column, &(not, held))| {
                    item("button", &classes("sign", not))
                        .key(&format!("{not} {rival}"))
                        .text("⊥")
                        .title(&format!(
                            "A claim that these cannot all be true: {}. It is {}.",
                            whole
                                .order
                                .iter()
                                .filter(|id| held.contains(*id))
                                .map(|id| quoted(id))
                                .collect::<Vec<String>>()
                                .join(" and "),
                            status(&read.states(not))
                        ))
                        .to(&focused(not))
                        .place([left + real(column) * SIGN, y, SIGN, ROW])
                })
                .chain([said(
                    rival,
                    [left + real(nots.len()) * SIGN, y, RIVAL, ROW],
                )])
                .collect::<Vec<Self>>()
        });
        let lever = |(at, key): (usize, &&String)| -> Self {
            let on = read.view.keys.contains(*key);
            let act = format!("trust {key}");
            let name = (figure.named)(key);
            let (stated, related): (Vec<&String>, Vec<&String>) = whole
                .order
                .iter()
                .filter(|id| signed.contains(&(*key, *id)))
                .partition(|id| bare.contains(id));
            let deed = match (stated.as_slice(), related.len()) {
                ([], 0) => "signed no claim".to_owned(),
                ([], 1) => "signed 1 claim with premises".to_owned(),
                ([], many) => format!("signed {many} claims with premises"),
                (stated, _) => format!(
                    "signed {}",
                    stated
                        .iter()
                        .map(|id| quoted(id))
                        .collect::<Vec<String>>()
                        .join(" and ")
                ),
            };
            item("button", if on { "lever on" } else { "lever" })
                .key(key)
                .title(&format!(
                    "{name}, {deed}; press to {} it",
                    if on { "stop trusting" } else { "trust" }
                ))
                .to(&(figure.to)(&act))
                .probe(&act)
                .place([MARGIN + real(at) * (LEVER + GAP), levers, LEVER, THROW])
                .with([
                    item("span", "throw"),
                    item("span", "who").text(&name),
                    item("span", "deed").text(&deed),
                ])
        };
        crate::draw::staged(
            "inference",
            item("div", "field")
                .key("field")
                .place([0.0, 0.0, wide, levers + THROW + MARGIN])
                .with(
                    premises
                        .iter()
                        .enumerate()
                        .map(|(at, id)| said(id, [MARGIN, MARGIN + real(at) * ROW, COLUMN, ROW]))
                        .chain(rule)
                        .chain(step.iter().map(|&(_, concluded, _)| {
                            said(concluded, [MARGIN, below, COLUMN, ROW])
                        }))
                        .chain(beside)
                        .chain(keys.iter().enumerate().map(&lever)),
                ),
            [item("p", "caption")
                .key("caption")
                .text(&match step.as_slice() {
                    [(rule, concluded, _), ..] => format!(
                        "{} is {}. The step above it is {}.",
                        quoted(concluded),
                        status(&read.states(concluded)),
                        status(&read.states(rule))
                    ),
                    [] => "No claim with premises concludes a goal of this view. Make a goal of \
                           a statement that a claim with premises concludes."
                        .to_owned(),
                })],
        )
    }
}
