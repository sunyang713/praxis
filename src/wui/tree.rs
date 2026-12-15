use leptos::prelude::*;
use praxis_core::View;
use std::collections::BTreeSet;

pub struct Words<'a> {
    pub row: &'a dyn Fn(&str) -> AnyView,
    pub way: &'a dyn Fn(&str, usize) -> Option<String>,
}

static NONE: BTreeSet<String> = BTreeSet::new();

fn set<'a>(read: &'a View, name: &str) -> &'a BTreeSet<String> {
    read.sets.get(name).unwrap_or(&NONE)
}

pub fn rules<'a>(read: &'a View, id: &str) -> Vec<&'a String> {
    read.order
        .iter()
        .filter(|rule| {
            set(read, "current").contains(*rule)
                && read
                    .claims
                    .get(*rule)
                    .is_some_and(|entry| entry.conclusion.as_deref() == Some(id))
        })
        .collect()
}

pub fn parts<'a>(read: &'a View, rule: &str) -> Vec<&'a String> {
    read.order
        .iter()
        .filter(|part| {
            read.claims
                .get(rule)
                .is_some_and(|entry| entry.premises.contains(*part))
        })
        .collect()
}

fn reached(read: &View, id: &str, seen: BTreeSet<String>) -> BTreeSet<String> {
    if seen.contains(id) {
        seen
    } else {
        rules(read, id)
            .iter()
            .flat_map(|rule| parts(read, rule))
            .fold(
                seen.into_iter().chain([id.to_owned()]).collect(),
                |seen, part| reached(read, part, seen),
            )
    }
}

fn heads(read: &View) -> Vec<&String> {
    let tops: Vec<&String> = read
        .order
        .iter()
        .filter(|id| set(read, "top").contains(*id))
        .collect();
    let covered = tops
        .iter()
        .fold(BTreeSet::new(), |seen, id| reached(read, id, seen));
    tops.iter()
        .copied()
        .chain(
            read.order
                .iter()
                .filter(|id| set(read, "tickets").contains(*id) && !covered.contains(*id)),
        )
        .collect()
}

fn branch(read: &View, words: &Words<'_>, id: &str, above: &[&str]) -> AnyView {
    let ways = rules(read, id);
    let under: Vec<AnyView> = if above.contains(&id) {
        Vec::new()
    } else {
        ways.iter()
            .flat_map(|rule| {
                (words.way)(rule, ways.len())
                    .map(|caption| view! { <li class="way">{caption}</li> }.into_any())
                    .into_iter()
                    .chain(
                        parts(read, rule)
                            .into_iter()
                            .map(|part| branch(read, words, part, &[above, &[id]].concat())),
                    )
                    .collect::<Vec<AnyView>>()
            })
            .collect()
    };
    view! {
        <li>
            <div class="branch" data-key=id.to_owned()>
                {(words.row)(id)}
            </div>
            <ul>{under}</ul>
        </li>
    }
    .into_any()
}

pub fn tree(read: &View, words: &Words<'_>) -> AnyView {
    let trees: Vec<AnyView> = heads(read)
        .into_iter()
        .map(|id| branch(read, words, id, &[]))
        .collect();
    view! { <ul class="tree">{trees}</ul> }.into_any()
}
