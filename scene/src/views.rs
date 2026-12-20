pub mod airframe;
pub mod approach;
pub mod deduction;
pub mod dispatch;
pub mod elimination;
pub mod river;
pub mod terrain;

use crate::draw::Item;
use crate::state::State;
use crate::world::{Kind, Marks, Read};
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
    pub named: &'a dyn Fn(Kind, &str) -> String,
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

pub static LIST: [Surface; 7] = [
    deduction::VIEW,
    approach::VIEW,
    dispatch::VIEW,
    river::VIEW,
    elimination::VIEW,
    terrain::VIEW,
    airframe::VIEW,
];
