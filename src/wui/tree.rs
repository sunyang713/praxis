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

type Drawn = (Vec<AnyView>, BTreeSet<String>);

fn branch(read: &View, words: &Words<'_>, (drawn, shown): Drawn, id: &str) -> Drawn {
    if shown.contains(id) {
        let again = view! {
            <li>
                <div class="branch">
                    <span></span>
                    <a class="px" href=format!("#in-full-{id}")>
                        {crate::label(read, id)}
                    </a>
                    <span class="text">"shown in full above"</span>
                </div>
            </li>
        }
        .into_any();
        (drawn.into_iter().chain([again]).collect(), shown)
    } else {
        let ways = rules(read, id);
        let (under, shown) = ways.iter().fold(
            (
                Vec::new(),
                shown.into_iter().chain([id.to_owned()]).collect(),
            ),
            |(under, shown), rule| {
                parts(read, rule).into_iter().fold(
                    (
                        under
                            .into_iter()
                            .chain((words.way)(rule, ways.len()).map(|caption| {
                                view! { <li class="way">{caption}</li> }.into_any()
                            }))
                            .collect(),
                        shown,
                    ),
                    |under, part| branch(read, words, under, part),
                )
            },
        );
        let full = view! {
            <li>
                <div class="branch" id=format!("in-full-{id}") data-key=id.to_owned()>
                    {(words.row)(id)}
                </div>
                <ul>{under}</ul>
            </li>
        }
        .into_any();
        (drawn.into_iter().chain([full]).collect(), shown)
    }
}

pub fn tree(read: &View, words: &Words<'_>) -> AnyView {
    let (trees, _) = heads(read).into_iter().fold(
        (Vec::new(), BTreeSet::new()),
        |drawn, id| branch(read, words, drawn, id),
    );
    view! { <ul class="tree">{trees}</ul> }.into_any()
}
