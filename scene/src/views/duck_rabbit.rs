use super::panel::status;
use crate::draw::{Item, item, real};
use crate::world::Read;
use praxis_log::View;
use std::collections::BTreeSet;

pub(crate) struct Figure<'a> {
    pub(crate) read: &'a Read,
    pub(crate) end: &'a Read,
    pub(crate) whole: &'a View,
    pub(crate) to: &'a dyn Fn(&str) -> String,
    pub(crate) reading: &'a dyn Fn(&str) -> String,
    pub(crate) named: &'a dyn Fn(&str) -> String,
}

const MARGIN: f64 = 24.0;

const GAP: f64 = 16.0;

const WIDE: f64 = 264.0;

const TALL: f64 = 220.0;

const LEVER: f64 = 176.0;

const THROW: f64 = 108.0;

impl From<Figure<'_>> for Item {
    fn from(figure: Figure<'_>) -> Self {
        let (read, whole) = (figure.read, figure.whole);
        let of = |animal: &str| -> Vec<&String> {
            match figure.end.view.relations.get("drawn") {
                Some(pairs) => whole
                    .order
                    .iter()
                    .filter(|id| pairs.contains(&((*id).clone(), animal.to_owned())))
                    .take(1)
                    .collect(),
                None => Vec::new(),
            }
        };
        let (duck, rabbit) = (of("duck"), of("rabbit"));
        let states = |ids: &[&String]| -> BTreeSet<&'static str> {
            ids.iter().flat_map(|id| read.states(id)).collect()
        };
        let (ducks, rabbits) = (states(&duck), states(&rabbit));
        let (pose, name, drawn): (&str, &str, BTreeSet<&str>) =
            match (ducks.contains("accepted"), rabbits.contains("accepted")) {
                (true, false) => ("duck", "bill", ducks),
                (false, true) => ("rabbit", "ears", rabbits),
                (true, true) => ("both", "⊥", ducks.union(&rabbits).copied().collect()),
                (false, false) => ("neither", "", BTreeSet::new()),
            };
        let told: Vec<String> = duck
            .iter()
            .chain(&rabbit)
            .map(|id| {
                format!(
                    "“{}” is {}.",
                    (figure.reading)(id),
                    status(&read.states(id))
                )
            })
            .collect();
        let signed = super::panel::signers(whole);
        let keys = super::panel::keys(whole, read);
        let row = real(keys.len()) * (LEVER + GAP) - GAP;
        let wide = row.max(WIDE) + 2.0 * MARGIN;
        let levers = MARGIN + TALL + 2.0 * GAP;
        let switch = |(at, key): (usize, &&String)| -> Self {
            let on = read.view.keys.contains(*key);
            let act = format!("trust {key}");
            let who = (figure.named)(key);
            let wrote: Vec<String> = whole
                .order
                .iter()
                .filter(|id| signed.contains(&(*key, *id)))
                .map(|id| (figure.reading)(id))
                .collect();
            let deed = match wrote.len() {
                0 => "signed no claim".to_owned(),
                1 => "signed 1 claim".to_owned(),
                count => format!("signed {count} claims"),
            };
            item("button", if on { "lever on" } else { "lever" })
                .key(key)
                .title(&format!(
                    "{who}, {deed}{}; press to {} it",
                    wrote
                        .iter()
                        .map(|line| format!(" “{line}”"))
                        .collect::<String>(),
                    if on { "stop trusting" } else { "trust" }
                ))
                .to(&(figure.to)(&act))
                .probe(&act)
                .place([
                    (wide - row) / 2.0 + real(at) * (LEVER + GAP),
                    levers,
                    LEVER,
                    THROW,
                ])
                .with([
                    item("span", "token"),
                    item("span", "who").text(&who),
                    item("span", "holds").text(if on { "trusted" } else { "not trusted" }),
                    item("span", "deed").text(&deed),
                ])
        };
        crate::draw::staged(
            "duck-rabbit",
            item("div", "field")
                .key("field")
                .place([0.0, 0.0, wide, levers + THROW + MARGIN])
                .with(
                    std::iter::once(
                        item(
                            "div",
                            &["drawing", pose]
                                .into_iter()
                                .chain(drawn)
                                .collect::<Vec<&str>>()
                                .join(" "),
                        )
                        .key("drawing")
                        .title(&told.join(" "))
                        .place([(wide - WIDE) / 2.0, MARGIN, WIDE, TALL])
                        .with([
                            item("span", "strokes").with([
                                item("span", "long upper").key("upper"),
                                item("span", "long lower").key("lower"),
                                item("span", "head").key("head"),
                                item("span", "eye").key("eye"),
                            ]),
                            item("span", "name").key("name").text(name),
                        ]),
                    )
                    .chain(keys.iter().enumerate().map(&switch)),
                ),
            [item("p", "caption")
                .key("caption")
                .text(&if told.is_empty() {
                    "A reading of the drawing is a statement that equates the symbol drawn \
                     with duck or with rabbit, and this log has none."
                        .to_owned()
                } else {
                    told.iter()
                        .cloned()
                        .chain(["Press a switch to trust its key, or to stop trusting it."
                            .to_owned()])
                        .collect::<Vec<String>>()
                        .join(" ")
                })],
        )
    }
}
