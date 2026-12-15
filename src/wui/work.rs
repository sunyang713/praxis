use super::part::said;
use super::{SETS, encode, focus};
use leptos::prelude::*;
use praxis_core::View;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    All,
    Mine,
}

const LANES: [(&str, &str, &str, &str); 5] = [
    (
        "no-machine",
        "○",
        "No machine",
        "A claim that is not accepted, with no machine of the named view assigned. An agent assigns a machine to the claim, or writes a claim with premises that concludes the claim.",
    ),
    (
        "waiting",
        "…",
        "Waiting on premises",
        "A machine is assigned to the claim and has not run, and a premise is not accepted yet.",
    ),
    (
        "ready-now",
        "▸",
        "Ready to run",
        "A machine is assigned to the claim and has not run, and every premise is accepted, so an agent that trusts the machine can run the machine now.",
    ),
    (
        "running",
        "⧗",
        "Running",
        "An agent holds the lease of an unsigned assignment and is running its machine.",
    ),
    (
        "not-proved",
        "✗",
        "Not proved",
        "Every machine assigned to the claim has run, and none proved the claim. An agent revises the claim, or assigns another machine.",
    ),
];

pub fn job(read: &View, id: &str, mine: Option<&str>) -> AnyView {
    let machines: Vec<AnyView> = read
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
                (true, ..) => ("leased", "⧗", "is running on"),
                (false, true, _) => ("accepted", "✓", "proved"),
                (false, false, true) => ("rejected", "✗", "did not prove"),
                (false, false, false) => ("open", "◌", "has not run on"),
            };
            let abbrev = crate::abbrev(machine);
            let (yours, shown) = if mine == Some(machine.as_str()) {
                (" yours", "you".to_owned())
            } else {
                ("", abbrev.clone())
            };
            view! {
                <span
                    class=format!("machine {state}{yours}")
                    title=format!("the machine {abbrev} {ran} {}", crate::label(read, claim))
                >
                    {super::part::mark(icon)}
                    {shown}
                </span>
            }
            .into_any()
        })
        .collect();
    let accepted = read.sets.get("accepted");
    let missing: Vec<AnyView> = read
        .claims
        .get(id)
        .map(|entry| {
            read.order
                .iter()
                .filter(|premise| {
                    entry.premises.contains(*premise)
                        && !accepted.is_some_and(|set| set.contains(*premise))
                })
                .enumerate()
                .map(|(at, premise)| {
                    let comma = (at > 0).then_some(", ");
                    view! {
                        {comma}
                        {focus::claim(premise, &crate::label(read, premise))}
                    }
                    .into_any()
                })
                .collect()
        })
        .unwrap_or_default();
    let waits = (!missing.is_empty()).then(|| view! { <p class="waits">"waits on "{missing}</p> });
    let label = crate::label(read, id);
    view! {
        <article class="job" data-key=id.to_owned()>
            <div class="head">
                <a class="px" href=focus::on(&label) data-claim>
                    {label.clone()}
                </a>
                <span class="machines">{machines}</span>
            </div>
            <p class="text">{said(read, id)}</p>
            {waits}
        </article>
    }
    .into_any()
}

pub fn page(
    read: &View,
    named_view: &str,
    keep: &str,
    mine: Option<&str>,
    scope: Scope,
) -> (String, AnyView) {
    let named_q = encode(named_view);
    let lanes: Vec<AnyView> = LANES
        .iter()
        .map(|(set, icon, title, words)| {
            let jobs: Vec<AnyView> = read
                .order
                .iter()
                .filter(|id| {
                    let yours = read
                        .assignment
                        .iter()
                        .any(|(claim, machine)| claim == *id && mine == Some(machine.as_str()));
                    read.claims.contains_key(*id)
                        && read
                            .sets
                            .get(*set)
                            .is_some_and(|members| members.contains(*id))
                        && (scope == Scope::All || yours)
                })
                .map(|id| job(read, id, mine))
                .collect();
            let term = SETS
                .iter()
                .find(|(name, _)| name == set)
                .map_or("", |(_, term)| term);
            view! {
                <section class=format!("lane {set}")>
                    <h2 title=format!("{words} The set {set}: {term}")>
                        <span>{super::part::mark(icon)}{format!(" {title}")}</span>
                        <b>{jobs.len()}</b>
                    </h2>
                    <div class="jobs">{jobs}</div>
                </section>
            }
            .into_any()
        })
        .collect();
    let filter = match (mine, scope) {
        (None, _) => None,
        (Some(_), Scope::All) => Some(
            view! {
                <a
                    class="toggle"
                    href=super::part::to(format!("/work?view={named_q}{keep}&mine=1"))
                >
                    "Only the work of your machine"
                </a>
            }
            .into_any(),
        ),
        (Some(_), Scope::Mine) => Some(
            view! {
                <a class="toggle" href=super::part::to(format!("/work?view={named_q}{keep}"))>
                    "All the work"
                </a>
            }
            .into_any(),
        ),
    };
    (
        "the work".to_owned(),
        view! {
            <nav class="trail">
                <a href=super::part::to(format!("/?view={named_q}{keep}"))>"the store"</a>
                " › "
                <b>"the work"</b>
                {filter}
            </nav>
            <div class="board">{lanes}</div>
        }
        .into_any(),
    )
}
