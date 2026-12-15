use super::{Reply, Served, focus};
use leptos::prelude::AnyView;
use praxis_core::{Action, View};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Rules {
    Marks,
    Lines,
}

pub struct Lane {
    pub set: &'static str,
    pub tone: &'static str,
    pub icon: &'static str,
    pub title: &'static str,
    pub words: &'static str,
}

pub struct Key {
    pub marks: &'static [(&'static str, &'static str, &'static str, &'static str)],
    pub focused: &'static str,
    pub lines: &'static [(&'static str, &'static str)],
    pub how: &'static str,
}

pub type Told = fn(&View, &Action, &dyn Fn(&str) -> AnyView) -> (&'static str, AnyView);

pub struct Theme {
    pub name: &'static str,
    pub tiles: &'static [(&'static str, &'static str)],
    pub search: &'static str,
    pub sheet: &'static str,
    pub hint: &'static str,
    pub lanes: &'static [Lane],
    pub narrow: [&'static str; 2],
    pub rules: Rules,
    pub key: Key,
    pub changed: [&'static str; 4],
    pub unchanged: &'static str,
    pub told: Told,
    pub card: fn(&View, &str, Option<&str>) -> AnyView,
    pub pane: fn(&View, &View, focus::Scene<'_>, &str) -> AnyView,
    pub glossary: fn() -> AnyView,
    pub page: fn(&Served, &str) -> Reply,
}
