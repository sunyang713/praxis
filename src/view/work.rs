use super::{SETS, encode, escape, said};
use praxis_core::View as Reconciliation;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    All,
    Mine,
}

const LANES: [(&str, &str, &str); 5] = [
    (
        "no-machine",
        "No machine",
        "Not accepted, and no machine that the tag trusts is assigned to it. An agent assigns one, or writes premises that give it.",
    ),
    (
        "waiting",
        "Waiting on premises",
        "A machine is assigned and has not signed, and a premise is not accepted yet.",
    ),
    (
        "ready-now",
        "Ready",
        "A machine is assigned and has not signed, and every premise is accepted: an agent that trusts the machine runs it now.",
    ),
    (
        "running",
        "Running",
        "An agent holds the lease of an unsigned assignment and is running its machine.",
    ),
    (
        "not-proved",
        "Not proved",
        "Every machine assigned to it has signed, and none proved it. An agent revises the claim, or assigns another machine.",
    ),
];

pub fn page(
    read: &Reconciliation,
    tag: &str,
    keep: &str,
    mine: Option<&str>,
    scope: Scope,
) -> (String, String) {
    let tagged = encode(tag);
    let accepted = read.sets.get("accepted");
    let link = |id: &str| {
        let label = crate::label(read, id);
        format!(
            r#"<a href="/claim/{}?tag={tagged}{keep}">{}</a>"#,
            encode(&label),
            escape(&label)
        )
    };
    let lanes: String = LANES
        .iter()
        .map(|(set, title, words)| {
            let jobs: Vec<String> = read
                .order
                .iter()
                .filter(|id| {
                    let yours = read
                        .assignment
                        .iter()
                        .any(|(claim, machine)| claim == *id && mine == Some(machine.as_str()));
                    read.claims.contains_key(*id)
                        && read.sets.get(*set).is_some_and(|members| members.contains(*id))
                        && (scope == Scope::All || yours)
                })
                .map(|id| {
                    let label = crate::label(read, id);
                    let machines: String = read
                        .assignment
                        .iter()
                        .filter(|(claim, _)| claim == id)
                        .map(|(claim, machine)| {
                            let pair = (claim.clone(), machine.clone());
                            let (state, icon, ran) = match (
                                read.lease.contains(&pair),
                                read.accept.contains(&pair),
                                read.reject.contains(&pair),
                            ) {
                                (true, ..) => ("leased", "⧗", "is running on it"),
                                (false, true, _) => ("accepted", "✓", "proved it"),
                                (false, false, true) => ("rejected", "✗", "did not prove it"),
                                (false, false, false) => ("open", "◌", "has not run on it"),
                            };
                            let abbrev = crate::abbrev(machine);
                            let (yours, shown) = if mine == Some(machine.as_str()) {
                                (" yours", "you".to_owned())
                            } else {
                                ("", abbrev.clone())
                            };
                            format!(
                                r#"<span class="machine {state}{yours}" title="the machine {abbrev} {ran}"><i>{icon}</i>{shown}</span>"#
                            )
                        })
                        .collect();
                    let missing: Vec<String> = read
                        .claims
                        .get(id)
                        .map(|entry| {
                            read.order
                                .iter()
                                .filter(|premise| {
                                    entry.premises.contains(*premise)
                                        && !accepted.is_some_and(|set| set.contains(*premise))
                                })
                                .map(|premise| link(premise))
                                .collect()
                        })
                        .unwrap_or_default();
                    let waits = if missing.is_empty() {
                        String::new()
                    } else {
                        format!(r#"<p class="waits">waits on {}</p>"#, missing.join(", "))
                    };
                    let text = said(read, id);
                    format!(
                        r#"<article class="job"><div class="head"><a class="px" href="/claim/{}?tag={tagged}{keep}">{label}</a><span class="machines">{machines}</span></div><p class="text">{text}</p>{waits}</article>"#,
                        encode(&label)
                    )
                })
                .collect();
            let count = jobs.len();
            let body = jobs.concat();
            let term = escape(
                SETS.iter()
                    .find(|(name, _)| name == set)
                    .map_or("", |(_, term)| term),
            );
            format!(
                r#"<section class="lane {set}"><h2 title="the set {set}: {term}"><span>{title}</span><b>{count}</b></h2><p class="note">{words}</p><div class="jobs">{body}</div></section>"#
            )
        })
        .collect();
    let done = accepted.map_or(0, std::collections::BTreeSet::len);
    let filter = match (mine, scope) {
        (None, _) => String::new(),
        (Some(_), Scope::All) => format!(
            r#"<a class="toggle" href="/work?tag={tagged}{keep}&mine=1">Only the work of your machine</a>"#
        ),
        (Some(_), Scope::Mine) => {
            format!(r#"<a class="toggle" href="/work?tag={tagged}{keep}">All the work</a>"#)
        }
    };
    (
        "the work".to_owned(),
        format!(
            r#"<nav class="trail"><a href="/?tag={tagged}{keep}">the store</a> › <b>the work</b></nav><div class="intro"><p class="note">A claim that is not accepted is work to do, and work is one run of a machine on a claim. No queue exists: each lane below is a reading of the log, as accepted is, and {done} claims are accepted and done. Point at a lane's name to read its query.</p>{filter}</div><div class="board">{lanes}</div>"#
        ),
    )
}
