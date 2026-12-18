use super::part::{joined, said, visible};
use super::theme::capital;
use super::{SETS, encode, focus};
use leptos::prelude::*;
use praxis_core::View;
use std::collections::BTreeSet;

pub const LANES: [super::theme::Lane; 4] = [
    super::theme::Lane {
        set: "not-needed",
        tone: "none",
        icon: "○",
        title: "Not needed",
        words: "A claim that is neither accepted nor set aside, that no machine of the named view has failed to prove, and that no goal needs, so praxis work runs no machine on it. Make the claim a goal, or a premise of a claim that a goal needs.",
    },
    super::theme::Lane {
        set: "to-run",
        tone: "ready",
        icon: "▸",
        title: "Work left",
        words: "A claim that the goals need, that is neither accepted nor set aside, and that no machine of the named view has failed to prove. praxis work runs the machine order on it.",
    },
    super::theme::Lane {
        set: "not-proved",
        tone: "not-proved",
        icon: "✗",
        title: "Not proved",
        words: "A machine of the named view did not prove the claim, and none proved it. Write claims with premises that conclude the claim, or write a different claim and set this one aside.",
    },
    super::theme::Lane {
        set: "aside",
        tone: "aside",
        icon: "⊖",
        title: "Set aside",
        words: "The named view sets the claim aside, so the claim is not accepted in this view.",
    },
];

pub fn job(read: &View, id: &str, mine: Option<&str>) -> AnyView {
    let machines: Vec<AnyView> = read
        .accept
        .iter()
        .chain(&read.reject)
        .filter(|(claim, _)| claim == id)
        .map(|(_, machine)| machine)
        .collect::<BTreeSet<&String>>()
        .into_iter()
        .map(|machine| {
            let (state, icon, ran) = if read.accept.contains(&(id.to_owned(), machine.clone())) {
                ("accepted", "✓", "proved")
            } else {
                ("rejected", "✗", "did not prove")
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
                    title=format!("the machine {abbrev} {ran} {}", crate::label(read, id))
                >
                    {super::part::mark(icon)}
                    {shown}
                </span>
            }
            .into_any()
        })
        .collect();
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
    order: &[String],
) -> (String, AnyView) {
    let named_q = encode(named_view);
    let words = &theme.words;
    let members = |name: &str| -> Vec<&String> {
        read.order
            .iter()
            .filter(|id| read.sets.get(name).is_some_and(|set| set.contains(*id)))
            .collect()
    };
    let counted = |name: &str| {
        let these = members(name);
        let href = format!(
            "/?q={}&view={named_q}{keep}",
            encode(&format!("(intersect * {name})"))
        );
        view! {
            <a href=super::part::to(href)>{crate::plural(these.len(), super::noun(read, &these, words.claim))}</a>
        }
        .into_any()
    };
    let goals: Vec<AnyView> = members("goals")
        .into_iter()
        .map(|id| focus::claim(id, &crate::label(read, id)))
        .collect();
    let wanted = if goals.is_empty() {
        format!(
            "none: the named view {} has no {}",
            visible(named_view),
            words.goals
        )
        .into_any()
    } else {
        joined(goals, ", ").into_any()
    };
    let machines = if order.is_empty() {
        format!(
            "none, so praxis work runs {}, installed beside praxis",
            crate::ORDER.join(", ")
        )
        .into_any()
    } else {
        joined(
            order
                .iter()
                .map(|machine| {
                    let yours = (mine == Some(machine.as_str())).then_some(" (yours)");
                    view! { <code>{crate::abbrev(machine)}</code>{yours} }.into_any()
                })
                .collect(),
            ", ",
        )
        .into_any()
    };
    let lanes: Vec<AnyView> = theme
        .lanes
        .iter()
        .map(|lane| {
            let jobs: Vec<AnyView> = read
                .order
                .iter()
                .filter(|id| {
                    read.claims.contains_key(*id)
                        && read
                            .sets
                            .get(lane.set)
                            .is_some_and(|members| members.contains(*id))
                })
                .map(|id| (theme.card)(read, id, mine))
                .collect();
            let term = SETS
                .iter()
                .chain(&super::tracker::SETS)
                .chain(&super::argument::SETS)
                .chain(&super::changes::SETS)
                .chain(&super::checklist::SETS)
                .chain(&super::grid::SETS)
                .chain(&super::maps::SETS)
                .chain(&super::text::SETS)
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
    (
        "the board".to_owned(),
        view! {
            <nav class="trail">
                <b>"board"</b>
            </nav>
            <dl class="plan">
                <dt>{capital(words.goals)}</dt>
                <dd>{wanted}</dd>
                <dt>{capital(words.needed)}</dt>
                <dd>{counted("needed")}</dd>
                <dt>{capital(words.work_left)}</dt>
                <dd>{counted("work-left")}</dd>
                <dt>{capital(words.order)}</dt>
                <dd>{machines}</dd>
            </dl>
            <div class="board">{lanes}</div>
        }
        .into_any(),
    )
}
