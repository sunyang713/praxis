use super::canvas::stroke;
use super::part::{badge, joined, said, visible};
use super::theme::{Vocabulary, a};
use super::{badges, encode, tone};
use leptos::prelude::*;
use praxis_core::View;
use std::collections::BTreeSet;
use std::error::Error;

fn gives<'a>(read: &'a View, source: &str) -> Vec<(&'a String, &'a String)> {
    let revised = read.sets.get("revised");
    read.order
        .iter()
        .filter(|rule| !revised.is_some_and(|set| set.contains(*rule)))
        .filter_map(|rule| {
            let entry = read.claims.get(rule)?;
            match (
                entry.premises.len(),
                entry.premises.contains(source),
                &entry.conclusion,
            ) {
                (1, true, Some(proposition)) => Some((rule, proposition)),
                _ => None,
            }
        })
        .collect()
}

fn whole<'a>(read: &'a View, source: &str) -> Vec<&'a String> {
    let stated: BTreeSet<&String> = gives(read, source)
        .into_iter()
        .map(|(_, proposition)| proposition)
        .collect();
    read.order
        .iter()
        .filter(|rule| {
            read.claims.get(*rule).is_some_and(|entry| {
                entry.conclusion.as_deref() == Some(source)
                    && entry.premises.len() > 1
                    && entry
                        .premises
                        .iter()
                        .all(|premise| stated.contains(premise))
            })
        })
        .collect()
}

pub fn sources(read: &View) -> Vec<&String> {
    read.order
        .iter()
        .filter(|id| !whole(read, id).is_empty())
        .collect()
}

fn stated(
    read: &View,
    rule: &str,
    words: &Vocabulary,
) -> (&'static str, &'static str, String, &'static str) {
    let marks = badges(read, rule);
    let within = |set: &str| marks.iter().any(|mark| mark.0 == set);
    let Vocabulary {
        machine,
        proved,
        not_proved,
        ..
    } = *words;
    match (
        within("contested"),
        within("accepted"),
        read.reject.iter().any(|(claim, _)| claim == rule),
        read.assignment.iter().any(|(claim, _)| claim == rule),
    ) {
        (true, ..) => (
            "contested",
            "±",
            format!("one {machine} {proved} "),
            " and another did not",
        ),
        (false, true, ..) => ("accepted", "✓", format!("{} {proved} ", a(machine)), ""),
        (false, false, true, _) => ("rejected", "✗", format!("{} {not_proved} ", a(machine)), ""),
        (false, false, false, true) => ("open", "◌", format!("no {machine} has run on "), " yet"),
        (false, false, false, false) => ("open", "○", format!("no {machine} is assigned to "), ""),
    }
}

fn tally(read: &View, propositions: &[&String], words: &Vocabulary) -> String {
    let count = |set: &str| {
        propositions
            .iter()
            .filter(|id| {
                read.sets
                    .get(set)
                    .is_some_and(|members| members.contains(**id))
            })
            .count()
    };
    format!(
        "{}: {} {}, {} in {}",
        crate::plural(propositions.len(), words.proposition),
        count("accepted"),
        words.accepted,
        count("contradiction"),
        a(words.contradiction)
    )
}

fn shown(read: &View, id: &str) -> Vec<AnyView> {
    badges(read, id).into_iter().map(badge).collect()
}

pub fn listing(read: &View, named_view: &str, keep: &str, words: &Vocabulary) -> (String, AnyView) {
    let found = sources(read);
    let cards: Vec<AnyView> = found
        .iter()
        .map(|id| {
            let label = crate::label(read, id);
            let propositions: Vec<&String> = gives(read, id)
                .into_iter()
                .map(|(_, proposition)| proposition)
                .collect();
            let tone = ["contradiction", "contested"]
                .into_iter()
                .find(|set| {
                    propositions.iter().any(|proposition| {
                        read.sets
                            .get(*set)
                            .is_some_and(|members| members.contains(*proposition))
                    })
                })
                .unwrap_or_else(|| tone(&badges(read, id)));
            let text = said(read, id)
                .trim_start_matches('#')
                .trim_start()
                .to_owned();
            let href = format!(
                "/source/{}?view={}{keep}",
                encode(&label),
                encode(named_view)
            );
            view! {
                <a class=format!("card {tone}") href=super::part::to(href)>
                    <span class="head">
                        <span class="px">{label}</span>
                        {shown(read, id)}
                    </span>
                    <span class="text">{text}</span>
                    <span class="tally">{tally(read, &propositions, words)}</span>
                </a>
            }
            .into_any()
        })
        .collect();
    (
        "sources".to_owned(),
        view! {
            <section class="listing">
                <h1>{crate::plural(found.len(), "source")}</h1>
                <div class="grid">{cards}</div>
            </section>
        }
        .into_any(),
    )
}

pub fn page(
    read: &View,
    named_view: &str,
    keep: &str,
    name: &str,
    words: &Vocabulary,
) -> Result<(String, AnyView), Box<dyn Error>> {
    let id = crate::named(read, name)?;
    let entry = read
        .claims
        .get(&id)
        .ok_or_else(|| format!("no {} {name}", words.claim))?;
    let named_q = encode(named_view);
    let linked = |to: &str| super::focus::claim(to, &crate::label(read, to));
    let label = crate::label(read, &id);
    let map = format!("/log?view={named_q}{keep}&focus={}", encode(&label));
    let given = gives(read, &id);
    let propositions: Vec<&String> = given.iter().map(|(_, proposition)| *proposition).collect();
    let cards: Vec<AnyView> = given
        .iter()
        .map(|(rule, proposition)| {
            let (class, icon, before, after) = stated(read, rule, words);
            let (standing, proposed): (Vec<_>, Vec<_>) = read
                .order
                .iter()
                .filter_map(|not| {
                    let entry = read.claims.get(not)?;
                    match (
                        entry.conclusion.is_none(),
                        entry.premises.contains(*proposition),
                    ) {
                        (true, true) => {
                            let others: Vec<AnyView> = read
                                .order
                                .iter()
                                .filter(|other| {
                                    entry.premises.contains(*other) && other != proposition
                                })
                                .map(|other| linked(other))
                                .collect();
                            let (shade, state) =
                                match (stroke(read, not), badges(read, not).first()) {
                                    ("contradiction", _) => {
                                        ("contradiction", format!("in {}", a(words.contradiction)))
                                    }
                                    (_, Some(("accepted", ..))) => (
                                        "accepted",
                                        format!(
                                            "{accepted}, and not all its {premise}s are {accepted}",
                                            accepted = words.accepted,
                                            premise = words.premise,
                                        ),
                                    ),
                                    (_, _) => ("open", format!("not {}", words.accepted)),
                                };
                            let with = if others.is_empty() {
                                format!("with no other {}", words.premise).into_any()
                            } else {
                                view! { "with "{joined(others, ", ")} }.into_any()
                            };
                            Some((
                                shade,
                                view! {
                                    <li class=shade>
                                        "⊥ "
                                        {linked(not)}
                                        " "
                                        {with}
                                        {format!(" · {state}")}
                                    </li>
                                }
                                .into_any(),
                            ))
                        }
                        _ => None,
                    }
                })
                .partition(|(shade, _)| *shade != "open");
            let folded = (!proposed.is_empty()).then(|| {
                view! {
                    <li class="open">
                        {format!(
                            "and {} with the {} {} that no {} has {}",
                            crate::plural(proposed.len(), words.not),
                            words.premise,
                            crate::label(read, proposition),
                            words.machine,
                            words.proved,
                        )}
                    </li>
                }
            });
            let nots: Vec<AnyView> = standing.into_iter().map(|(_, row)| row).collect();
            view! {
                <article
                    class=format!("prop {}", tone(&badges(read, proposition)))
                    data-key=(*proposition).clone()
                >
                    <div class="head">
                        <b class="px">{linked(proposition)}</b>
                        {shown(read, proposition)}
                    </div>
                    <p class="text">{said(read, proposition)}</p>
                    <p class=format!("states {class}")>
                        {super::part::mark(icon)}
                        <span>
                            {format!(
                                "That the source states {}: {before}",
                                crate::label(read, proposition),
                            )}
                            {linked(rule)}
                            {after}
                        </span>
                    </p>
                    <ul class="nots">{nots}{folded}</ul>
                </article>
            }
            .into_any()
        })
        .collect();
    let back: Vec<AnyView> = whole(read, &id)
        .iter()
        .map(|rule| {
            let (class, icon, before, after) = stated(read, rule, words);
            view! {
                <p class=format!("whole {class}")>
                    {super::part::mark(icon)}
                    <span>
                        {format!(
                            "That the {}s state all that the source states: {before}",
                            words.proposition,
                        )}
                        {linked(rule)}
                        {after}
                    </span>
                </p>
            }
            .into_any()
        })
        .collect();
    Ok((
        format!("{label} as a source"),
        view! {
            <nav class="trail">
                <a href=super::part::to(format!("/?view={named_q}{keep}"))>"the store"</a>
                " › "
                <a href=super::part::to(format!("/source?view={named_q}{keep}"))>"sources"</a>
                " › "
                <b>{label.clone()}</b>
            </nav>
            <div class="beside">
                <article class=format!("document {}", tone(&badges(read, &id)))>
                    <div class="head">
                        <b class="px">{label}</b>
                        {shown(read, &id)}
                        <a class="map" href=super::part::to(map)>
                            "on the map"
                        </a>
                    </div>
                    <div class="body">{visible(&String::from_utf8_lossy(&entry.statement))}</div>
                </article>
                <section class="propositions">
                    <h2>{tally(read, &propositions, words)}</h2>
                    <p class="note">{words.reading}</p>
                    {back}
                    {cards}
                </section>
            </div>
        }
        .into_any(),
    ))
}
