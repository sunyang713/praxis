use super::log::stroke;
use super::part::{badge, joined, link, said, visible};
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

fn stated(read: &View, rule: &str) -> (&'static str, &'static str, &'static str, &'static str) {
    let marks = badges(read, rule);
    let within = |set: &str| marks.iter().any(|mark| mark.0 == set);
    match (
        within("contested"),
        within("accepted"),
        read.reject.iter().any(|(claim, _)| claim == rule),
        read.assignment.iter().any(|(claim, _)| claim == rule),
    ) {
        (true, ..) => (
            "contested",
            "±",
            "one machine proved ",
            " and another did not",
        ),
        (false, true, ..) => ("accepted", "✓", "a machine proved ", ""),
        (false, false, true, _) => ("rejected", "✗", "a machine did not prove ", ""),
        (false, false, false, true) => ("open", "◌", "no machine has run on ", " yet"),
        (false, false, false, false) => ("open", "○", "no machine is assigned to ", ""),
    }
}

fn tally(read: &View, propositions: &[&String]) -> String {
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
        "{}: {} accepted, {} in a contradiction",
        crate::plural(propositions.len(), "proposition"),
        count("accepted"),
        count("contradiction")
    )
}

fn shown(read: &View, id: &str) -> Vec<AnyView> {
    badges(read, id).into_iter().map(badge).collect()
}

pub fn listing(read: &View, named_view: &str, keep: &str) -> (String, AnyView) {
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
                    <span class="tally">{tally(read, &propositions)}</span>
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
) -> Result<(String, AnyView), Box<dyn Error>> {
    let id = crate::named(read, name)?;
    let entry = read
        .claims
        .get(&id)
        .ok_or_else(|| format!("no claim {name}"))?;
    let named_q = encode(named_view);
    let linked = |to: &str| {
        let label = crate::label(read, to);
        link(
            format!("/claim/{}?view={named_q}{keep}", encode(&label)),
            &label,
        )
    };
    let label = crate::label(read, &id);
    let map = format!("/claim/{}?view={named_q}{keep}", encode(&label));
    let given = gives(read, &id);
    let propositions: Vec<&String> = given.iter().map(|(_, proposition)| *proposition).collect();
    let cards: Vec<AnyView> = given
        .iter()
        .map(|(rule, proposition)| {
            let (class, icon, before, after) = stated(read, rule);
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
                                    ("contradiction", _) => ("contradiction", "in a contradiction"),
                                    (_, Some(("accepted", ..))) => (
                                        "accepted",
                                        "accepted, and not all its premises are accepted",
                                    ),
                                    (_, _) => ("open", "not accepted"),
                                };
                            let with = if others.is_empty() {
                                "with no other premise".into_any()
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
                            "and {} with the premise {} that no machine has proved",
                            crate::plural(proposed.len(), "NOT"),
                            crate::label(read, proposition),
                        )}
                    </li>
                }
            });
            let nots: Vec<AnyView> = standing.into_iter().map(|(_, row)| row).collect();
            view! {
                <article class=format!("prop {}", tone(&badges(read, proposition)))>
                    <div class="head">
                        <b class="px">{linked(proposition)}</b>
                        {shown(read, proposition)}
                    </div>
                    <p class="text">{said(read, proposition)}</p>
                    <p class=format!("states {class}")>
                        <i>{icon}</i>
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
            let (class, icon, before, after) = stated(read, rule);
            view! {
                <p class=format!("whole {class}")>
                    <i>{icon}</i>
                    <span>
                        {format!(
                            "That the propositions state all that the source states: {before}",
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
                    <h2>{tally(read, &propositions)}</h2>
                    <p class="note">
                        "A machine that reads the source proves only that the source states a proposition, not that the proposition is true. Each proposition below is a claim, and a claim with premises has the source as its premise and the proposition as its conclusion."
                    </p>
                    {back}
                    {cards}
                </section>
            </div>
        }
        .into_any(),
    ))
}
