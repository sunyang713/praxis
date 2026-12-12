use super::log::stroke;
use super::{badge, badges, encode, escape, said, tone};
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

fn proof(read: &View, rule: &str) -> (&'static str, &'static str, &'static str) {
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
            "one machine proved it and another did not",
        ),
        (false, true, ..) => ("accepted", "✓", "a machine proved it"),
        (false, false, true, _) => ("rejected", "✗", "a machine did not prove it"),
        (false, false, false, true) => ("open", "◌", "no machine has run on it yet"),
        (false, false, false, false) => ("open", "○", "no machine is assigned to it"),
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

pub fn listing(read: &View, named_view: &str, keep: &str) -> (String, String) {
    let found = sources(read);
    let cards: String = found
        .iter()
        .map(|id| {
            let label = crate::label(read, id);
            let marks = badges(read, id);
            let shown: String = marks.iter().map(badge).collect();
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
                .unwrap_or_else(|| tone(&marks));
            let text = said(read, id)
                .trim_start_matches('#')
                .trim_start()
                .to_owned();
            let counted = escape(&tally(read, &propositions));
            format!(
                r#"<a class="card {tone}" href="/source/{}?view={}{keep}"><span class="head"><span class="px">{label}</span>{shown}</span><span class="text">{text}</span><span class="tally">{counted}</span></a>"#,
                encode(&label),
                encode(named_view)
            )
        })
        .collect();
    let count = crate::plural(found.len(), "source");
    (
        "sources".to_owned(),
        format!(
            r#"<section class="listing"><h1>{count}</h1><div class="grid">{cards}</div></section>"#
        ),
    )
}

pub fn page(
    read: &View,
    named_view: &str,
    keep: &str,
    name: &str,
) -> Result<(String, String), Box<dyn Error>> {
    let id = crate::named(read, name)?;
    let entry = read
        .claims
        .get(&id)
        .ok_or_else(|| format!("no claim {name}"))?;
    let named_q = encode(named_view);
    let link = |to: &str| {
        let label = crate::label(read, to);
        format!(
            r#"<a href="/claim/{}?view={named_q}{keep}">{}</a>"#,
            encode(&label),
            escape(&label)
        )
    };
    let label = crate::label(read, &id);
    let marks = badges(read, &id);
    let tone = tone(&marks);
    let shown: String = marks.iter().map(badge).collect();
    let given = gives(read, &id);
    let propositions: Vec<&String> = given.iter().map(|(_, proposition)| *proposition).collect();
    let cards: String = given
        .iter()
        .map(|(rule, proposition)| {
            let marks = badges(read, proposition);
            let tone = super::tone(&marks);
            let shown: String = marks.iter().map(badge).collect();
            let text = said(read, proposition);
            let (class, icon, words) = proof(read, rule);
            let (standing, proposed): (Vec<_>, Vec<_>) = read
                .order
                .iter()
                .filter_map(|not| {
                    let entry = read.claims.get(not)?;
                    match (entry.conclusion.is_none(), entry.premises.contains(*proposition)) {
                        (true, true) => {
                            let others = read
                                .order
                                .iter()
                                .filter(|other| entry.premises.contains(*other) && other != proposition)
                                .map(|other| link(other))
                                .collect::<Vec<_>>()
                                .join(", ");
                            let (shade, state) = match (stroke(read, not), badges(read, not).first()) {
                                ("contradiction", _) => ("contradiction", "in a contradiction"),
                                (_, Some(("accepted", ..))) => {
                                    ("accepted", "accepted, and not all its premises are accepted")
                                }
                                (_, _) => ("open", "not accepted"),
                            };
                            let with = if others.is_empty() {
                                "with no other premise".to_owned()
                            } else {
                                format!("with {others}")
                            };
                            Some((
                                shade,
                                format!(r#"<li class="{shade}">⊥ {} {with} · {state}</li>"#, link(not)),
                            ))
                        }
                        _ => None,
                    }
                })
                .partition(|(shade, _)| *shade != "open");
            let shown_nots: String = standing.iter().map(|(_, row)| row.as_str()).collect();
            let folded = if proposed.is_empty() {
                String::new()
            } else {
                format!(
                    r#"<li class="open">and {} it is a premise of that no machine has proved</li>"#,
                    crate::plural(proposed.len(), "NOT")
                )
            };
            format!(
                r#"<article class="prop {tone}"><div class="head"><b class="px">{}</b>{shown}</div><p class="text">{text}</p><p class="states {class}"><i>{icon}</i><span>That the source states it: {words} ({})</span></p><ul class="nots">{shown_nots}{folded}</ul></article>"#,
                link(proposition),
                link(rule)
            )
        })
        .collect();
    let back: String = whole(read, &id)
        .iter()
        .map(|rule| {
            let (class, icon, words) = proof(read, rule);
            format!(
                r#"<p class="whole {class}"><i>{icon}</i><span>That the propositions state all that the source states: {words} ({})</span></p>"#,
                link(rule)
            )
        })
        .collect();
    let text = escape(&String::from_utf8_lossy(&entry.statement));
    let counted = escape(&tally(read, &propositions));
    let map = format!("/claim/{}?view={named_q}{keep}", encode(&label));
    Ok((
        format!("{label} as a source"),
        format!(
            r#"<nav class="trail"><a href="/?view={named_q}{keep}">the store</a> › <a href="/source?view={named_q}{keep}">sources</a> › <b>{label}</b></nav><div class="beside"><article class="document {tone}"><div class="head"><b class="px">{label}</b>{shown}<a class="map" href="{map}">on the map</a></div><div class="body">{text}</div></article><section class="propositions"><h2>{counted}</h2><p class="note">A machine that reads the source proves only that the source states a proposition, not that the proposition is true. Each proposition below is a claim, and a claim with premises has the source as its premise and the proposition as its conclusion.</p>{back}{cards}</section></div>"#
        ),
    ))
}
