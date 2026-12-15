use super::part::said;
use super::{SETS, encode, focus};
use leptos::prelude::*;
use praxis_core::View;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    All,
    Mine,
}

pub const LANES: [super::theme::Lane; 5] = [
    super::theme::Lane {
        set: "no-machine",
        tone: "no-machine",
        icon: "○",
        title: "No machine",
        words: "A claim that is not accepted, with no machine of the named view assigned. An agent assigns a machine to the claim, or writes a claim with premises that concludes the claim.",
    },
    super::theme::Lane {
        set: "waiting",
        tone: "waiting",
        icon: "…",
        title: "Waiting on premises",
        words: "A machine is assigned to the claim and has not run, and a premise is not accepted yet.",
    },
    super::theme::Lane {
        set: "ready-now",
        tone: "ready-now",
        icon: "▸",
        title: "Ready to run",
        words: "A machine is assigned to the claim and has not run, and every premise is accepted, so an agent that trusts the machine can run the machine now.",
    },
    super::theme::Lane {
        set: "running",
        tone: "running",
        icon: "⧗",
        title: "Running",
        words: "An agent holds the lease of an unsigned assignment and is running its machine.",
    },
    super::theme::Lane {
        set: "not-proved",
        tone: "not-proved",
        icon: "✗",
        title: "Not proved",
        words: "Every machine assigned to the claim has run, and none proved the claim. An agent revises the claim, or assigns another machine.",
    },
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
    theme: &super::theme::Theme,
    named_view: &str,
    keep: &str,
    mine: Option<&str>,
    scope: Scope,
) -> (String, AnyView) {
    let named_q = encode(named_view);
    let lanes: Vec<AnyView> = theme
        .lanes
        .iter()
        .map(|lane| {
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
                            .get(lane.set)
                            .is_some_and(|members| members.contains(*id))
                        && (scope == Scope::All || yours)
                })
                .map(|id| (theme.card)(read, id, mine))
                .collect();
            let term = SETS
                .iter()
                .chain(&super::tracker::SETS)
                .chain(&super::argument::SETS)
                .chain(&super::changes::SETS)
                .find(|(name, _)| *name == lane.set)
                .map_or("", |(_, term)| term);
            view! {
                <section class=format!("lane {}", lane.tone)>
                    <h2 title=format!("{} The set {}: {term}", lane.words, lane.set)>
                        <span>{super::part::mark(lane.icon)}{format!(" {}", lane.title)}</span>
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
                    {theme.narrow[0]}
                </a>
            }
            .into_any(),
        ),
        (Some(_), Scope::Mine) => Some(
            view! {
                <a class="toggle" href=super::part::to(format!("/work?view={named_q}{keep}"))>
                    {theme.narrow[1]}
                </a>
            }
            .into_any(),
        ),
    };
    (
        "the board".to_owned(),
        view! {
            <nav class="trail">
                <b>"board"</b>
                {filter}
            </nav>
            <div class="board">{lanes}</div>
        }
        .into_any(),
    )
}
