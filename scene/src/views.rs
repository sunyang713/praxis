pub mod airframe;
pub mod approach;
pub mod deduction;
pub mod dispatch;
mod duck_rabbit;
pub mod elimination;
mod guards;
mod inference;
mod panel;
pub mod river;
mod score;
pub mod terrain;

use crate::draw::Item;
use crate::state::State;
use crate::world::{Marks, Read};
use praxis_log::View;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

pub type Relations = BTreeMap<String, BTreeSet<(String, String)>>;

pub struct Context<'a> {
    pub state: &'a State,
    pub read: &'a Read,
    pub end: &'a Read,
    pub whole: &'a View,
    pub depths: &'a BTreeMap<String, usize>,
    pub marks: &'a Marks,
    pub query: &'a dyn Fn(&str) -> Result<Vec<String>, String>,
    pub probe: &'a dyn Fn(&str) -> Result<Rc<Marks>, String>,
    pub to: &'a dyn Fn(&str) -> String,
    pub id: &'a dyn Fn(&str) -> String,
    pub label: &'a dyn Fn(&str) -> String,
    pub reading: &'a dyn Fn(&str) -> String,
    pub named: &'a dyn Fn(&str) -> String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Applies {
    Yes,
    No,
}

pub struct Surface {
    pub name: &'static str,
    pub sheet: &'static str,
    pub applies: fn(&Relations) -> Applies,
    pub draw: fn(&Context<'_>) -> Result<Item, String>,
}

fn declares(relations: &Relations, symbols: [&str; 2]) -> Applies {
    match relations.get("declares") {
        Some(pairs) => {
            let declared: BTreeSet<&str> =
                pairs.iter().map(|(_, symbol)| symbol.as_str()).collect();
            if symbols.iter().all(|symbol| declared.contains(symbol)) {
                Applies::Yes
            } else {
                Applies::No
            }
        }
        None => Applies::No,
    }
}

pub static LIST: [Surface; 12] = [
    deduction::VIEW,
    approach::VIEW,
    dispatch::VIEW,
    river::VIEW,
    elimination::VIEW,
    terrain::VIEW,
    airframe::VIEW,
    Surface {
        name: "panel",
        sheet: include_str!("views/panel.css"),
        applies: |relations| declares(relations, ["pass", "may-ship"]),
        draw: |context| {
            Ok(Item::from(panel::Panel {
                state: context.state,
                read: context.read,
                whole: context.whole,
                to: context.to,
                id: context.id,
                label: context.label,
                reading: context.reading,
                named: context.named,
            }))
        },
    },
    Surface {
        name: "inference",
        sheet: include_str!("views/inference.css"),
        applies: |relations| declares(relations, ["man", "mortal"]),
        draw: |context| {
            Ok(Item::from(inference::Inference {
                state: context.state,
                read: context.read,
                whole: context.whole,
                to: context.to,
                id: context.id,
                label: context.label,
                reading: context.reading,
                named: context.named,
            }))
        },
    },
    Surface {
        name: "guards",
        sheet: include_str!("views/guards.css"),
        applies: |relations| declares(relations, ["safe", "answers"]),
        draw: |context| {
            Ok(Item::from(guards::Guards {
                state: context.state,
                read: context.read,
                end: context.end,
                whole: context.whole,
                to: context.to,
                id: context.id,
                label: context.label,
                reading: context.reading,
                named: context.named,
            }))
        },
    },
    Surface {
        name: "duck-rabbit",
        sheet: include_str!("views/duck_rabbit.css"),
        applies: |relations| declares(relations, ["duck", "rabbit"]),
        draw: |context| {
            Ok(Item::from(duck_rabbit::Figure {
                read: context.read,
                end: context.end,
                whole: context.whole,
                to: context.to,
                reading: context.reading,
                named: context.named,
            }))
        },
    },
    Surface {
        name: "score",
        sheet: include_str!("views/score.css"),
        applies: |relations| {
            if ["date-1", "temp-1", "layer-1", "warmth-1"]
                .iter()
                .all(|name| match relations.get(*name) {
                    Some(pairs) => !pairs.is_empty(),
                    None => false,
                })
            {
                Applies::Yes
            } else {
                Applies::No
            }
        },
        draw: |context| {
            Ok(Item::from(score::Score {
                state: context.state,
                read: context.read,
                end: context.end,
                whole: context.whole,
                to: context.to,
                id: context.id,
                label: context.label,
                reading: context.reading,
                named: context.named,
            }))
        },
    },
];
