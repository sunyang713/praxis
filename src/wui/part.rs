use super::{Word, line};
use leptos::prelude::*;
use praxis_core::View;

pub fn visible(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            '\n' | '\t' => c,
            c if c < ' ' => char::from_u32(0x2400 + u32::from(c)).unwrap_or(c),
            c => c,
        })
        .collect()
}

pub fn said(read: &View, id: &str) -> String {
    read.claims.get(id).map_or_else(
        || format!("machine {}", crate::abbrev(id)),
        |entry| {
            let shape = visible(&line(read, id));
            match (entry.premises.is_empty(), &entry.conclusion) {
                (true, _) => shape,
                (false, Some(conclusion)) => {
                    format!("{shape}: {}", visible(&line(read, conclusion)))
                }
                (false, None) => format!("{shape}: not all true"),
            }
        },
    )
}

pub fn badge((set, icon, words): Word) -> AnyView {
    view! { <span class=format!("badge {set}")><i>{icon}</i>{words}</span> }.into_any()
}

pub fn link(href: String, label: &str) -> AnyView {
    view! { <a href=href>{visible(label)}</a> }.into_any()
}

pub fn joined(items: Vec<AnyView>, mark: &'static str) -> Vec<AnyView> {
    items
        .into_iter()
        .enumerate()
        .map(|(at, item)| {
            view! {
                {(at > 0).then_some(mark)}
                {item}
            }
            .into_any()
        })
        .collect()
}
