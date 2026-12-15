use super::encode;
use super::part::{Still, Up, badge, joined, said, to, visible};
use leptos::prelude::*;
use praxis_core::{Term, View, query};
use std::collections::BTreeSet;
use std::error::Error;

const WITH_CONCLUSION: &str = "(image (converse conclusion) *)";

#[derive(Clone)]
pub struct Here(pub String);

#[derive(Clone, Copy)]
pub struct Scene<'a> {
    pub named_view: &'a str,
    pub keep: &'a str,
    pub me: Option<&'a str>,
}

enum Fold {
    Unaccepted,
    Nothing,
}

struct Around {
    term: String,
    shown: Vec<String>,
    folded: Vec<String>,
}

pub fn on(label: &str) -> String {
    let focus = encode(label);
    match use_context::<Still>() {
        Some(still) => still
            .found
            .send(format!("/pane/{focus}"))
            .map_or_else(|e| e.to_string(), |()| format!("?focus={focus}")),
        None => match use_context::<Here>() {
            Some(Here(rest)) if !rest.is_empty() => format!("?{rest}&focus={focus}"),
            Some(_) | None => format!("?focus={focus}"),
        },
    }
}

pub fn claim(id: &str, label: &str) -> AnyView {
    view! {
        <a class="ref" href=on(label) data-claim data-key=id.to_owned()>
            {visible(label)}
        </a>
    }
    .into_any()
}

pub fn beside(
    drawing: AnyView,
    pane: Option<AnyView>,
    hint: &'static str,
    rest: AnyView,
) -> AnyView {
    let base = use_context::<Still>().map_or_else(
        || "/pane/".to_owned(),
        |_| {
            format!(
                "{}pane/",
                use_context::<Up>().map_or_else(String::new, |up| up.0)
            )
        },
    );
    view! {
        <div class="drawing">{drawing}</div>
        <aside class="inspector" data-pane=base>
            {pane
                .unwrap_or_else(|| {
                    view! { <section class="focus" data-asked=""></section> }.into_any()
                })}
            <p class="note nofocus">{hint}</p>
            {rest}
        </aside>
    }
    .into_any()
}

fn around(read: &View, term: String, fold: &Fold) -> Result<Around, Box<dyn Error>> {
    let members = query(read, &term.parse::<Term>()?)?;
    let few = members.len() <= super::FEW;
    let (shown, folded): (Vec<String>, Vec<String>) =
        members.into_iter().partition(|id| match (fold, few) {
            (Fold::Nothing, _) | (_, true) => true,
            (Fold::Unaccepted, false) => super::badges(read, id)
                .iter()
                .any(|(set, ..)| ["accepted", "contested"].contains(set)),
        });
    Ok(Around {
        term,
        shown,
        folded,
    })
}

fn premises(read: &View, id: &str) -> Vec<String> {
    read.claims.get(id).map_or_else(Vec::new, |entry| {
        read.order
            .iter()
            .filter(|premise| entry.premises.contains(*premise))
            .cloned()
            .collect()
    })
}

pub fn pane(end: &View, read: &View, scene: Scene<'_>, asked: &str) -> AnyView {
    drawn(end, read, scene, asked).unwrap_or_else(|e| {
        view! {
            <section class="focus" data-asked=asked.to_owned()>
                <p class="note">{visible(&e.to_string())}</p>
            </section>
        }
        .into_any()
    })
}

fn drawn(
    end: &View,
    read: &View,
    scene: Scene<'_>,
    asked: &str,
) -> Result<AnyView, Box<dyn Error>> {
    let Scene {
        named_view,
        keep,
        me,
    } = scene;
    let id = crate::named(end, asked)?;
    let entry = read
        .claims
        .get(&id)
        .ok_or_else(|| format!("{asked} is not yet written at this point of the log"))?;
    let label = crate::label(end, &id);
    let back = encode(named_view);
    let named = format!("\"{label}\"");
    let gives_it = around(
        read,
        format!("(image (converse conclusion) {named})"),
        &Fold::Unaccepted,
    )?;
    let it_gives = around(
        read,
        format!("(intersect (image (converse premise) {named}) {WITH_CONCLUSION})"),
        &Fold::Unaccepted,
    )?;
    let nots = around(
        read,
        format!("(minus (image (converse premise) {named}) {WITH_CONCLUSION})"),
        &Fold::Unaccepted,
    )?;
    let own = around(read, format!("(image premise {named})"), &Fold::Nothing)?;
    let concluded = around(read, format!("(image conclusion {named})"), &Fold::Nothing)?;
    let earlier = around(read, format!("(image revises {named})"), &Fold::Nothing)?;
    let later = around(
        read,
        format!("(image (converse revises) {named})"),
        &Fold::Nothing,
    )?;
    let now = super::status(read, &id, me);
    let stated = if entry.premises.is_empty() {
        view! {
            <div class="statement">{visible(&String::from_utf8_lossy(&entry.statement))}</div>
        }
        .into_any()
    } else {
        let joined = match premises(read, &id)
            .iter()
            .map(|premise| crate::label(read, premise))
            .collect::<Vec<_>>()
            .as_slice()
        {
            [] => String::new(),
            [one] => one.clone(),
            [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
        };
        let one = entry.premises.len() == 1;
        let sentence = match (&entry.conclusion, one) {
            (Some(conclusion), true) => format!(
                "{joined} implies {}: {}",
                crate::label(read, conclusion),
                said(read, conclusion)
            ),
            (Some(conclusion), false) => format!(
                "{joined} imply {}: {}",
                crate::label(read, conclusion),
                said(read, conclusion)
            ),
            (None, true) => format!("{joined} is not true."),
            (None, false) => format!("{joined} cannot all be true."),
        };
        view! {
            <div class="statement shape" title=said(read, &id)>
                {sentence}
            </div>
        }
        .into_any()
    };
    let link = |to: &str| claim(to, &crate::label(end, to));
    let within = |set: &str, claim: &str| {
        read.sets
            .get(set)
            .is_some_and(|members| members.contains(claim))
    };
    let signers = |pairs: &BTreeSet<(String, String)>| -> Vec<AnyView> {
        joined(
            pairs
                .iter()
                .filter(|(claim, _)| *claim == id)
                .map(|(_, machine)| view! { <code>{crate::abbrev(machine)}</code> }.into_any())
                .collect(),
            ", ",
        )
    };
    let givers: Vec<AnyView> = read
        .order
        .iter()
        .filter(|rule| {
            within("giving", rule)
                && read
                    .claims
                    .get(*rule)
                    .is_some_and(|entry| entry.conclusion.as_deref() == Some(id.as_str()))
        })
        .map(|rule| link(rule))
        .collect();
    let refuting: Vec<AnyView> = read
        .order
        .iter()
        .filter(|not| {
            within("refuting", not)
                && read
                    .claims
                    .get(*not)
                    .is_some_and(|entry| entry.premises.contains(&id))
        })
        .map(|not| {
            let others: Vec<AnyView> = premises(read, not)
                .iter()
                .filter(|premise| **premise != id)
                .map(|premise| link(premise))
                .collect();
            if others.is_empty() {
                view! {
                    "In a contradiction: the NOT "
                    {link(not)}
                    " is accepted, and so is this claim, its one premise."
                }
                .into_any()
            } else {
                view! {
                    "In a contradiction: the NOT "
                    {link(not)}
                    " is accepted, and so are this claim and "
                    {joined(others, ", ")}
                    ", its premises."
                }
                .into_any()
            }
        })
        .collect();
    let (proved, refused) = (signers(&read.accept), signers(&read.reject));
    let breaking = within("refuting", &id).then(|| {
        view! {
            "This NOT is accepted, and so is each of its premises, so "
            {joined(premises(read, &id).iter().map(|premise| link(premise)).collect(), ", ")}
            " are in a contradiction."
        }
        .into_any()
    });
    let waiting: Vec<AnyView> = crate::unaccepted(read, named_view, &id)
        .iter()
        .map(|line| {
            line.split('`')
                .enumerate()
                .map(|(at, part)| {
                    if at % 2 == 1 {
                        view! { <code>{visible(part)}</code> }.into_any()
                    } else {
                        visible(part).into_any()
                    }
                })
                .collect::<Vec<AnyView>>()
                .into_any()
        })
        .collect();
    let asks = (now.0 == "mine").then(|| {
        view! {
            {format!("Your machine is assigned to {label}: run ")}
            <code>"praxis work"</code>
            {format!(" in a terminal, and your machine asks you whether {label} is true.")}
        }
        .into_any()
    });
    let more = waiting.len().saturating_sub(6);
    let why: Vec<AnyView> = [
        (!proved.is_empty()).then(|| view! { "Proved by the machine "{proved}"." }.into_any()),
        (!refused.is_empty())
            .then(|| view! { "Not proved by the machine "{refused}"." }.into_any()),
        (!givers.is_empty()).then(|| {
            view! { "Derived from "{joined(givers, ", ")}", whose premises are all accepted." }
                .into_any()
        }),
        breaking,
        asks,
    ]
    .into_iter()
    .flatten()
    .chain(refuting)
    .chain(waiting.into_iter().take(6))
    .chain((more > 0).then(|| format!("and {more} more ways to derive {label}").into_any()))
    .map(|line| view! { <li>{line}</li> }.into_any())
    .collect();
    let assigned: BTreeSet<&String> = [&read.assignment, &read.accept, &read.reject]
        .into_iter()
        .flat_map(|pairs| {
            pairs
                .iter()
                .filter(|(on, _)| *on == id)
                .map(|(_, machine)| machine)
        })
        .collect();
    let machines: Vec<AnyView> = if assigned.is_empty() {
        vec![
            view! {
                <li class="none">
                    {format!("no machine of the named view is assigned to {label}")}
                </li>
            }
            .into_any(),
        ]
    } else {
        assigned
            .iter()
            .map(|machine| {
                let pair = (id.clone(), (*machine).clone());
                let (icon, words) = match (
                    read.accept.contains(&pair),
                    read.reject.contains(&pair),
                    read.lease.contains(&pair),
                ) {
                    (true, true, _) => (
                        "±",
                        format!("proved {label} under one key, not under another"),
                    ),
                    (true, false, _) => ("✓", format!("proved {label}")),
                    (false, true, _) => ("✗", format!("did not prove {label}")),
                    (false, false, true) => ("⧗", format!("is running on {label}")),
                    (false, false, false) => ("◌", format!("has not run on {label}")),
                };
                let q = encode(&format!("(image (converse assignment) \"{machine}\")"));
                let bytes = read
                    .bytes
                    .get(*machine)
                    .filter(|bytes| bytes.len() < 600)
                    .and_then(|bytes| std::str::from_utf8(bytes).ok())
                    .map(visible)
                    .unwrap_or_default();
                let mine = (me == Some(machine.as_str())).then_some(" your machine");
                view! {
                    <li>
                        <a href=to(format!("/?q={q}&view={back}{keep}")) title=bytes>
                            <code>{crate::abbrev(machine)}</code>
                            {mine}
                        </a>
                        " "
                        <span class="badge">{super::part::mark(icon)}{words}</span>
                    </li>
                }
                .into_any()
            })
            .collect()
    };
    let directions: Vec<(String, &Around)> = if entry.premises.is_empty() {
        vec![
            (format!("Claims that conclude {label}"), &gives_it),
            (format!("Claims with the premise {label}"), &it_gives),
        ]
    } else {
        vec![
            ("Its premises".to_owned(), &own),
            ("Its conclusion".to_owned(), &concluded),
        ]
    }
    .into_iter()
    .chain([
        (format!("NOTs with the premise {label}"), &nots),
        (format!("Claims that {label} revises"), &earlier),
        ("Its revisions".to_owned(), &later),
    ])
    .collect();
    let row = |to: &str| {
        let now = super::status(read, to, me);
        view! {
            <a
                class=format!("row {}", now.0)
                href=on(&crate::label(end, to))
                data-claim
                data-key=to.to_owned()
            >
                <span class="head">
                    <b class="px">{visible(&crate::label(end, to))}</b>
                    {badge(now)}
                </span>
                <span class="said">{said(read, to)}</span>
            </a>
        }
        .into_any()
    };
    let linked: Vec<AnyView> = directions
        .iter()
        .filter(|(_, around)| !around.shown.is_empty() || !around.folded.is_empty())
        .map(|(title, around)| {
            let rows: Vec<AnyView> = around.shown.iter().map(|to| row(to)).collect();
            let folded = (!around.folded.is_empty()).then(|| {
                let rows: Vec<AnyView> = around.folded.iter().map(|to| row(to)).collect();
                view! {
                    <details class="folded">
                        <summary>{format!("and {} not accepted", around.folded.len())}</summary>
                        <div class="rows">{rows}</div>
                    </details>
                }
            });
            view! {
                <section class="links">
                    <h4>
                        <span>{title.clone()}</span>
                        <b>{around.shown.len() + around.folded.len()}</b>
                        <a
                            class="term"
                            href=to(format!("/?q={}&view={back}{keep}", encode(&around.term)))
                            title=visible(&around.term)
                        >
                            "as a query"
                        </a>
                    </h4>
                    <div class="rows">{rows}</div>
                    {folded}
                </section>
            }
            .into_any()
        })
        .collect();
    let listed = if linked.is_empty() {
        vec![view! { <p class="none">{format!("No claim is linked to {label}.")}</p> }.into_any()]
    } else {
        linked
    };
    let reader = super::source::sources(read).contains(&&id).then(|| {
        view! {
            <p>
                <a
                    class="toggle"
                    href=to(format!("/source/{}?view={back}{keep}", encode(&label)))
                >
                    {format!("Read {label} as a source, beside its propositions")}
                </a>
            </p>
        }
    });
    let total = end.actions.len();
    let at = read.actions.len();
    let moment = (at != total).then(|| {
        view! {
            <p class="note untrusted">
                {format!("This pane shows {label} after the store's first {at} of {total} actions.")}
            </p>
        }
    });
    let plain = |to: &str| visible(&crate::label(end, to)).into_any();
    let acted: Vec<(usize, &praxis_core::Action)> = read
        .actions
        .iter()
        .enumerate()
        .filter(|(_, action)| super::log::named(end, action).contains(&id))
        .map(|(index, action)| (index + 1, action))
        .collect();
    let history: Vec<AnyView> = acted
        .iter()
        .map(|(number, action)| {
            let (icon, sentence) = super::log::told(end, action, &plain);
            let trusted = end.keys.contains(&action.key);
            let counts = match &action.r#type {
                praxis_core::Type::Claim { .. } => true,
                praxis_core::Type::Sign { machine, .. }
                | praxis_core::Type::Assign { machine, .. } => {
                    trusted && end.machines.contains(machine)
                }
                praxis_core::Type::Revise { .. } | praxis_core::Type::Withdraw { .. } => trusted,
            };
            let (class, aside) = if counts {
                ("", None)
            } else {
                (" foreign", Some(" · does not count in the named view"))
            };
            view! {
                <a
                    class=format!("act{class}")
                    href=to(
                        format!(
                            "/log?view={back}{keep}&at={number}&focus={}",
                            encode(&label),
                        ),
                    )
                    title=format!("the graph after action {number}")
                >
                    <span class="n">{*number}</span>
                    {super::part::mark(icon)}
                    <span class="said">{sentence}{aside}</span>
                </a>
            }
            .into_any()
        })
        .collect();
    let written = acted.first().map(|(number, action)| {
        view! {
            {format!("at action {number}, signed by the key ")}
            <code>{crate::abbrev(&action.key)}</code>
        }
    });
    Ok(view! {
        <section
            class=format!("focus {}", now.0)
            data-key=id.clone()
            data-asked=asked.to_owned()
        >
            {moment}
            <div class="title">
                <b class="px">{label.clone()}</b>
                {badge(now)}
            </div>
            {stated}
            {reader}
            <section class="because">
                <h3>"Its state"</h3>
                <p class="reads">{visible(&crate::state(read, &id))}</p>
                <ul>{why}</ul>
            </section>
            <h3>"Linked claims"</h3>
            {listed}
            <h3>"Machines"</h3>
            <ul class="machines">{machines}</ul>
            <details class="drawer">
                <summary>"History"</summary>
                <div class="acts">{history}</div>
            </details>
            <details class="drawer">
                <summary>"Details"</summary>
                <dl class="details">
                    <dt>"Number"</dt>
                    <dd>{label}</dd>
                    <dt>"Written"</dt>
                    <dd>{written}</dd>
                    <dt>"Id"</dt>
                    <dd><code>{id.clone()}</code></dd>
                </dl>
            </details>
        </section>
    }
    .into_any())
}
