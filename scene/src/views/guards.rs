use super::panel::status;
use crate::draw::{Item, item, real};
use crate::state::State;
use crate::world::Read;
use praxis_log::View;
use std::collections::BTreeSet;

pub(crate) struct Guards<'a> {
    pub(crate) state: &'a State,
    pub(crate) read: &'a Read,
    pub(crate) end: &'a Read,
    pub(crate) whole: &'a View,
    pub(crate) to: &'a dyn Fn(&str) -> String,
    pub(crate) id: &'a dyn Fn(&str) -> String,
    pub(crate) label: &'a dyn Fn(&str) -> String,
    pub(crate) reading: &'a dyn Fn(&str) -> String,
    pub(crate) named: &'a dyn Fn(&str) -> String,
}

const MARGIN: f64 = 24.0;

const GAP: f64 = 16.0;

const DOOR: f64 = 176.0;

const TALL: f64 = 264.0;

const SPAN: f64 = 96.0;

const SIGN: f64 = 40.0;

const POST: f64 = 148.0;

const LEVER: f64 = 176.0;

const THROW: f64 = 124.0;

impl From<Guards<'_>> for Item {
    fn from(figure: Guards<'_>) -> Self {
        let (read, whole) = (figure.read, figure.whole);
        let doors: Vec<&String> = match figure.end.view.relations.get("safe-1") {
            Some(pairs) => {
                let stated: BTreeSet<&String> =
                    pairs.iter().map(|(statement, _)| statement).collect();
                whole
                    .order
                    .iter()
                    .filter(|id| stated.contains(id))
                    .collect()
            }
            None => Vec::new(),
        };
        let nots: Vec<(&String, &BTreeSet<String>)> = whole
            .order
            .iter()
            .flat_map(|id| match whole.claims.get(id) {
                Some(entry) => match (
                    &entry.conclusion,
                    doors.iter().any(|door| entry.premises.contains(*door)),
                ) {
                    (None, true) => vec![(id, &entry.premises)],
                    (None, false) | (Some(_), _) => Vec::new(),
                },
                None => Vec::new(),
            })
            .collect();
        let signed: BTreeSet<(&String, &String)> = whole
            .actions
            .iter()
            .filter(|action| praxis_log::exit(action.exit, || true, || false))
            .map(|action| (&action.key, &action.claim))
            .collect();
        let keys = super::panel::keys(whole, read);
        let stood: BTreeSet<(&String, &String)> = keys
            .iter()
            .flat_map(|key| {
                doors
                    .iter()
                    .filter(|door| signed.contains(&(*key, **door)))
                    .take(1)
                    .map(|door| (*door, *key))
                    .collect::<Vec<(&String, &String)>>()
            })
            .collect();
        let guards: Vec<Vec<&String>> = doors
            .iter()
            .map(|door| {
                keys.iter()
                    .copied()
                    .filter(|key| stood.contains(&(*door, *key)))
                    .take(1)
                    .collect()
            })
            .collect();
        let others: Vec<&String> = keys
            .iter()
            .copied()
            .filter(|key| !guards.iter().any(|posted| posted.contains(key)))
            .collect();
        let upheld = read.upheld();
        let focus: BTreeSet<String> = [(figure.id)(&figure.state.focus)].into();
        let quoted = |id: &String| format!("“{}”", (figure.reading)(id));
        let listed = |ids: Vec<&String>| -> String {
            ids.into_iter()
                .map(&quoted)
                .collect::<Vec<String>>()
                .join(" and ")
        };
        let counted = |count: usize, noun: &str| -> String {
            format!("{count} {noun}{}", if count == 1 { "" } else { "s" })
        };
        let classes = |kind: &str, id: &String| -> String {
            [kind]
                .into_iter()
                .chain(read.states(id))
                .chain(focus.contains(id).then_some("focus"))
                .chain(upheld.contains(id).then_some("live"))
                .collect::<Vec<&str>>()
                .join(" ")
        };
        let focused = |id: &String| (figure.to)(&format!("focus {}", (figure.label)(id)));
        let row = real(doors.len()) * (DOOR + SPAN);
        let below = real(others.len()) * (LEVER + GAP);
        let wide = (row - SPAN).max(below - GAP).max(DOOR) + 2.0 * MARGIN;
        let across = |at: usize| (wide - row + SPAN) / 2.0 + real(at) * (DOOR + SPAN);
        let posts = MARGIN + TALL + GAP;
        let levers = posts + POST + 2.0 * GAP;
        let gate = |(at, door): (usize, &&String)| -> Self {
            let text = (figure.reading)(door);
            item("button", &classes("door", door))
                .key(door)
                .title(&format!("{text} It is {}.", status(&read.states(door))))
                .to(&focused(door))
                .place([across(at), MARGIN, DOOR, TALL])
                .with([
                    item("span", "frame").with([item("span", "leaf")]),
                    item("span", "mark"),
                    item("span", "text").text(&text),
                ])
        };
        let sign = |(at, (not, held)): (usize, &(&String, &BTreeSet<String>))| -> Self {
            item("button", &classes("sign", not))
                .key(not)
                .text("⊥")
                .title(&format!(
                    "A claim that these cannot all be true: {}. It is {}.",
                    listed(whole.order.iter().filter(|id| held.contains(*id)).collect()),
                    status(&read.states(not))
                ))
                .to(&focused(not))
                .place([
                    across(0) + DOOR + (SPAN - SIGN) / 2.0,
                    MARGIN + 2.0 * GAP + real(at) * SIGN,
                    SIGN,
                    SIGN,
                ])
        };
        let switch = |kind: &str, stands: &str, key: &String, place: [f64; 4]| -> Self {
            let on = read.view.keys.contains(key);
            let act = format!("trust {key}");
            let name = (figure.named)(key);
            let (stated, related): (Vec<&String>, Vec<&String>) = whole
                .order
                .iter()
                .filter(|id| signed.contains(&(key, *id)))
                .partition(|id| match whole.claims.get(*id) {
                    Some(entry) => entry.premises.is_empty(),
                    None => false,
                });
            let deed = match (stated.len(), related.len()) {
                (0, 0) => "signed no claim".to_owned(),
                (some, 0) => format!("signed {}", counted(some, "statement")),
                (0, some) => format!("signed {} with premises", counted(some, "claim")),
                (some, more) => format!(
                    "signed {} and {} with premises",
                    counted(some, "statement"),
                    counted(more, "claim")
                ),
            };
            item("button", &format!("{kind}{}", if on { " on" } else { "" }))
                .key(key)
                .title(&format!(
                    "{stands}{name}, {deed}{}; press to {} it",
                    if stated.is_empty() {
                        String::new()
                    } else {
                        format!(": {}", listed(stated))
                    },
                    if on { "stop trusting" } else { "trust" }
                ))
                .to(&(figure.to)(&act))
                .probe(&act)
                .place(place)
                .with([
                    item("span", "token"),
                    item("span", "who").text(&name),
                    item("span", "holds").text(if on { "trusted" } else { "not trusted" }),
                    item("span", "deed").text(&deed),
                ])
        };
        let posted = doors
            .iter()
            .zip(&guards)
            .enumerate()
            .flat_map(|(at, (door, stood))| {
                stood
                    .iter()
                    .map(|key| {
                        switch(
                            "guard",
                            &format!("The guard at the door of {}: ", quoted(door)),
                            key,
                            [across(at), posts, DOOR, POST],
                        )
                    })
                    .collect::<Vec<Self>>()
            });
        let rest = others.iter().enumerate().map(|(at, key)| {
            switch(
                "lever",
                "",
                key,
                [
                    (wide - below + GAP) / 2.0 + real(at) * (LEVER + GAP),
                    levers,
                    LEVER,
                    THROW,
                ],
            )
        });
        crate::draw::staged(
            "guards",
            item("div", "field")
                .key("field")
                .place([0.0, 0.0, wide, levers + THROW + MARGIN])
                .with(
                    doors
                        .iter()
                        .enumerate()
                        .map(&gate)
                        .chain(nots.iter().enumerate().map(&sign))
                        .chain(posted)
                        .chain(rest),
                ),
            [item("p", "caption")
                .key("caption")
                .text(&if doors.is_empty() {
                    "A door is a statement that asserts an equation of the symbol safe, and \
                     this log has none."
                        .to_owned()
                } else {
                    doors
                        .iter()
                        .map(|door| {
                            format!("{} is {}.", quoted(door), status(&read.states(door)))
                        })
                        .chain(["Press a guard or a switch to trust its key, or to stop \
                                 trusting it."
                            .to_owned()])
                        .collect::<Vec<String>>()
                        .join(" ")
                })],
        )
    }
}
