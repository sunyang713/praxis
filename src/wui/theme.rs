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

pub struct Tile {
    pub set: &'static str,
    pub icon: &'static str,
    pub words: &'static str,
    pub term: &'static str,
}

pub struct Key {
    pub marks: &'static [(&'static str, &'static str, &'static str, &'static str)],
    pub focused: &'static str,
    pub lines: &'static [(&'static str, &'static str)],
    pub how: &'static str,
}

pub struct Vocabulary {
    pub claim: &'static str,
    pub premise: &'static str,
    pub proposition: &'static str,
    pub rule: &'static str,
    pub not: &'static str,
    pub machine: &'static str,
    pub key: &'static str,
    pub action: &'static str,
    pub sign: &'static str,
    pub aside: &'static str,
    pub goals: &'static str,
    pub needed: &'static str,
    pub work_left: &'static str,
    pub order: &'static str,
    pub accepted: &'static str,
    pub contradiction: &'static str,
    pub proved: &'static str,
    pub not_proved: &'static str,
    pub reading: &'static str,
    pub listed: &'static str,
    pub level: &'static str,
}

pub fn a(word: &str) -> String {
    let article = if word.starts_with(['a', 'e', 'i', 'o', 'u']) {
        "an"
    } else {
        "a"
    };
    format!("{article} {word}")
}

pub fn capital(word: &str) -> String {
    word.chars()
        .take(1)
        .flat_map(char::to_uppercase)
        .chain(word.chars().skip(1))
        .collect()
}

pub fn plural(count: usize, word: &str) -> String {
    match (
        count,
        word.strip_suffix('y')
            .filter(|stem| !stem.is_empty() && !stem.ends_with(['a', 'e', 'i', 'o', 'u'])),
    ) {
        (1, _) => format!("1 {word}"),
        (_, Some(stem)) => format!("{count} {stem}ies"),
        (_, None) => format!("{count} {word}s"),
    }
}

pub type Told = fn(&View, &Action, &dyn Fn(&str) -> AnyView) -> (&'static str, AnyView);

pub struct Theme {
    pub name: &'static str,
    pub tiles: &'static [Tile],
    pub search: &'static str,
    pub sheet: &'static str,
    pub hint: &'static str,
    pub lanes: &'static [Lane],
    pub rules: Rules,
    pub key: Key,
    pub changed: [&'static str; 4],
    pub unchanged: &'static str,
    pub told: Told,
    pub words: Vocabulary,
    pub status: fn(&View, &str, Option<&str>) -> super::Word,
    pub card: fn(&View, &str, Option<&str>) -> AnyView,
    pub pane: fn(&View, &View, focus::Scene<'_>, &str) -> AnyView,
    pub glossary: fn() -> AnyView,
    pub page: fn(&Served, &str) -> Reply,
}
