use crate::draw::{Item, item, real};
use crate::state::State;
use crate::world::Read;
use praxis_log::View;
use std::collections::BTreeSet;

pub(crate) struct Panel<'a> {
    pub(crate) state: &'a State,
    pub(crate) read: &'a Read,
    pub(crate) whole: &'a View,
    pub(crate) to: &'a dyn Fn(&str) -> String,
    pub(crate) id: &'a dyn Fn(&str) -> String,
    pub(crate) label: &'a dyn Fn(&str) -> String,
    pub(crate) reading: &'a dyn Fn(&str) -> String,
    pub(crate) named: &'a dyn Fn(&str) -> String,
}

const QUOTA: usize = 5;

const WIDE: f64 = 176.0;

const GAP: f64 = 16.0;

const LAMP: f64 = 168.0;

const LEVER: f64 = 148.0;

const MARGIN: f64 = 24.0;

const HEAD: f64 = 28.0;

pub(super) fn status(states: &[&str]) -> &'static str {
    match [
        ("unborn", "not in the log at this position"),
        ("contradiction", "in a contradiction"),
        ("aside", "set aside"),
        ("contested", "contested"),
        ("derived", "accepted: it follows from accepted statements"),
        ("accepted", "accepted: a trusted key signed it"),
    ]
    .iter()
    .find(|(state, _)| states.contains(state))
    {
        Some((_, words)) => words,
        None => "not accepted",
    }
}

pub(super) fn keys<'a>(whole: &'a View, read: &'a Read) -> Vec<&'a String> {
    whole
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
        })
}

pub(super) fn signers(whole: &View) -> BTreeSet<(&String, &String)> {
    whole
        .actions
        .iter()
        .filter(|action| praxis_log::exit(action.exit, || true, || false))
        .map(|action| (&action.key, &action.claim))
        .collect()
}

fn band(count: usize, tall: f64) -> f64 {
    real(count.div_ceil(QUOTA)) * (tall + GAP)
}

fn spot(at: usize, count: usize, wide: f64, top: f64, tall: f64) -> [f64; 4] {
    let row = at / QUOTA;
    let held = count.saturating_sub(row * QUOTA).min(QUOTA);
    let span = real(held) * (WIDE + GAP) - GAP;
    [
        (wide - span) / 2.0 + real(at % QUOTA) * (WIDE + GAP),
        top + real(row) * (tall + GAP),
        WIDE,
        tall,
    ]
}

impl From<Panel<'_>> for Item {
    fn from(panel: Panel<'_>) -> Self {
        let (read, whole) = (panel.read, panel.whole);
        let statements: Vec<&String> = whole
            .order
            .iter()
            .filter(|id| match whole.claims.get(*id) {
                Some(entry) => entry.premises.is_empty(),
                None => false,
            })
            .collect();
        let keys: Vec<&String> = whole
            .actions
            .iter()
            .map(|action| &action.key)
            .chain(&read.view.keys)
            .fold(Vec::new(), |seen: Vec<&String>, key| {
                match seen.contains(&key) {
                    true => seen,
                    false => seen.into_iter().chain([key]).collect(),
                }
            });
        let signed = signers(whole);
        let focus = (panel.id)(&panel.state.focus);
        let lit = statements.contains(&&focus);
        let derived = lit && read.states(&focus).contains(&"derived");
        let upheld = read.upheld();
        let rests: Vec<&String> = whole
            .order
            .iter()
            .filter(|premise| {
                derived
                    && upheld.iter().any(|step| {
                        read.view
                            .conclusion
                            .contains(&(step.clone(), focus.clone()))
                            && read
                                .view
                                .premise
                                .contains(&(step.clone(), (*premise).clone()))
                    })
            })
            .collect();
        let quoted = |id: &String| format!("“{}”", (panel.reading)(id));
        let wide = real(statements.len().max(keys.len()).clamp(1, QUOTA)) * (WIDE + GAP) - GAP
            + 2.0 * MARGIN;
        let lamps = MARGIN + HEAD;
        let divide = lamps + band(statements.len(), LAMP);
        let levers = divide + GAP + HEAD;
        let lamp = |(at, id): (usize, &&String)| -> Self {
            let states = read.states(id);
            let said = (panel.reading)(id);
            item(
                "button",
                &std::iter::once("lamp")
                    .chain(states.iter().copied())
                    .chain([&focus].contains(id).then_some("focus"))
                    .chain(rests.contains(id).then_some("rests"))
                    .collect::<Vec<&str>>()
                    .join(" "),
            )
            .key(id)
            .title(&format!("{said} It is {}.", status(&states)))
            .to(&(panel.to)(&format!("focus {}", (panel.label)(id))))
            .place(spot(at, statements.len(), wide, lamps, LAMP))
            .with([
                item("span", "bulb"),
                item("span", "text").text(&said),
                item("span", "status").text(status(&states)),
            ])
        };
        let lever = |(at, key): (usize, &&String)| -> Self {
            let on = read.view.keys.contains(*key);
            let act = format!("trust {key}");
            let name = (panel.named)(key);
            let told = match (
                statements
                    .iter()
                    .filter(|id| signed.contains(&(*key, **id)))
                    .map(|id| quoted(id))
                    .collect::<Vec<String>>()
                    .as_slice(),
                whole
                    .order
                    .iter()
                    .filter(|id| !statements.contains(id) && signed.contains(&(*key, *id)))
                    .count(),
            ) {
                ([], 0) => "signed no claim".to_owned(),
                ([], 1) => "signed 1 claim that relates statements".to_owned(),
                ([], many) => format!("signed {many} claims that relate statements"),
                (stated, _) => format!("signed {}", stated.join(" and ")),
            };
            item("button", if on { "lever on" } else { "lever" })
                .key(key)
                .title(&format!(
                    "{name}, {told}; press to {} it",
                    if on { "stop trusting" } else { "trust" }
                ))
                .to(&(panel.to)(&act))
                .probe(&act)
                .place(spot(at, keys.len(), wide, levers, LEVER))
                .with([
                    item("span", "throw"),
                    item("span", "who").text(&name),
                    item("span", "holds").text(if on { "trusted" } else { "not trusted" }),
                    item("span", "deed").text(&told),
                ])
        };
        let label = |key: &str, text: &str, top: f64| -> Self {
            item("span", "label")
                .key(key)
                .text(text)
                .place([MARGIN, top, wide - 2.0 * MARGIN, HEAD - 8.0])
        };
        crate::draw::staged(
            "console",
            item("div", "field")
                .key("field")
                .place([
                    0.0,
                    0.0,
                    wide,
                    levers + band(keys.len(), LEVER) - GAP + MARGIN,
                ])
                .with(
                    std::iter::once(label("statements", "Statements", MARGIN))
                        .chain(statements.iter().enumerate().map(&lamp))
                        .chain([
                            item("span", "divide")
                                .key("divide")
                                .place([0.0, divide, wide, 1.0]),
                            label("keys", "Keys", divide + GAP),
                        ])
                        .chain(keys.iter().enumerate().map(&lever)),
                ),
            [item("p", "caption")
                .key("caption")
                .text(&match (lit, rests.is_empty()) {
                    (false, _) => "Press a switch to trust its key, or to stop trusting it. \
                                   Press a statement that follows from accepted statements to \
                                   see the statements that it rests on."
                        .to_owned(),
                    (true, true) => {
                        format!("{} is {}.", quoted(&focus), status(&read.states(&focus)))
                    }
                    (true, false) => format!(
                        "{} is accepted because it follows from {}.",
                        quoted(&focus),
                        rests
                            .iter()
                            .map(|id| quoted(id))
                            .collect::<Vec<String>>()
                            .join(" and ")
                    ),
                })],
        )
    }
}
