use super::{Reply, Served, focus};
use leptos::prelude::AnyView;
use praxis_core::View;

pub struct Theme {
    pub name: &'static str,
    pub tiles: &'static [(&'static str, &'static str)],
    pub search: &'static str,
    pub sheet: &'static str,
    pub hint: &'static str,
    pub pane: fn(&View, &View, focus::Scene<'_>, &str) -> AnyView,
    pub page: fn(&Served, &str) -> Reply,
}
