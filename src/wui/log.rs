use super::part::{joined, said, visible};
use super::world::World;
use super::{CHANGES, Change, canvas, encode, focus};
use leptos::prelude::*;
use praxis_core::{Action, Exit, Line, Type, View, Worse};
use std::collections::{BTreeMap, BTreeSet};

const NEAR: usize = 6;

const MARKS: [(&str, &str, &str, &str); 4] = [
    (
        "k",
        "",
        "a claim",
        "A claim: a proposition and a task at once. One that is not accepted is work to do.",
    ),
    (
        "k rule",
        "⇒",
        "a claim with premises",
        "A claim with premises: its premises imply its conclusion, and a machine proves that they do.",
    ),
    (
        "k rule not",
        "⊥",
        "a NOT",
        "A NOT: a claim with premises and no conclusion. Its premises are not all true.",
    ),
    (
        "k rule bundle",
        "⇒⇒⊥",
        "claims with premises among the same claims",
        "Claims with premises among the same claims, drawn as one mark. Point at the mark to see each one.",
    ),
];

const LINES: [(&str, &str); 4] = [
    ("line accepted", "accepted"),
    ("line contested", "contested"),
    ("line contradiction", "in a contradiction"),
    ("line", "not accepted"),
];

pub const KEY: super::theme::Key = super::theme::Key {
    marks: &MARKS,
    focused: "the claim in focus",
    lines: &LINES,
    how: "click a claim to read it · drag to move · pinch to zoom · double-click to see the whole graph",
};

fn key(key: &super::theme::Key) -> AnyView {
    let marks: Vec<AnyView> = key
        .marks
        .iter()
        .map(|&(class, glyph, words, title)| {
            view! { <span title=title><span class=class>{(!glyph.is_empty()).then_some(glyph)}</span>{words}</span> }.into_any()
        })
        .collect();
    let lines: Vec<AnyView> = key
        .lines
        .iter()
        .map(|&(class, words)| {
            view! {
                <span>
                    <svg viewBox="0 0 28 8">
                        <path class=class d="M1 4H27"/>
                    </svg>
                    {words}
                </span>
            }
            .into_any()
        })
        .collect();
    view! {
        <div class="key">
            <b>"Key"</b>
            {marks}
            <span><span class="k focus"></span>{key.focused}</span>
            {lines}
            <span class="how">{key.how}</span>
        </div>
    }
    .into_any()
}

pub struct Moment<'a> {
    pub named_view: &'a str,
    pub keep: &'a str,
    pub mine: Option<&'a str>,
    pub world: &'a World,
    pub end: &'a View,
    pub then: &'a View,
    pub changes: &'a [(Change, Worse)],
    pub at: usize,
}

pub fn frontier(actions: &[Action]) -> BTreeSet<String> {
    let named: BTreeSet<&String> = actions.iter().flat_map(|action| &action.after).collect();
    actions
        .iter()
        .map(|action| &action.id)
        .filter(|id| !named.contains(id))
        .cloned()
        .collect()
}

pub fn named(read: &View, action: &Action) -> BTreeSet<String> {
    match &action.r#type {
        Type::Claim { claim } | Type::Assign { claim, .. } | Type::Sign { claim, .. } => {
            BTreeSet::from([claim.clone()])
        }
        Type::Revise {
            revision: Line::Claim(claim),
            revises,
        } => revises.iter().chain([claim]).cloned().collect(),
        Type::Revise {
            revision: Line::Machine(_),
            ..
        } => BTreeSet::new(),
        Type::Withdraw { assigns } => read
            .actions
            .iter()
            .filter(|earlier| assigns.contains(&earlier.id))
            .flat_map(|earlier| named(read, earlier))
            .collect(),
    }
}

pub fn told(
    read: &View,
    action: &Action,
    claim: &dyn Fn(&str) -> AnyView,
) -> (&'static str, AnyView) {
    let machine = |id: &str| view! { "the machine "<code>{crate::abbrev(id)}</code> }.into_any();
    let all = |ids: &BTreeSet<String>, each: &dyn Fn(&str) -> AnyView| {
        joined(ids.iter().map(|id| each(id)).collect(), ", ")
    };
    match &action.r#type {
        Type::Claim { claim: id } => ("✎", view! { <code>"claim"</code>" "{claim(id)} }.into_any()),
        Type::Revise {
            revision: Line::Claim(id),
            revises,
        } => (
            "↻",
            view! { <code>"revise"</code>": "{claim(id)}" revises "{all(revises, claim)} }
                .into_any(),
        ),
        Type::Revise {
            revision: Line::Machine(id),
            revises,
        } => (
            "↻",
            view! { <code>"revise"</code>": "{machine(id)}" revises "{all(revises, &machine)} }
                .into_any(),
        ),
        Type::Assign {
            claim: id,
            machine: by,
        } => (
            "→",
            view! { <code>"assign"</code>" "{claim(id)}" to "{machine(by)} }.into_any(),
        ),
        Type::Withdraw { assigns } => (
            "⨯",
            view! {
                <code>"withdraw"</code>
                " "
                {all(
                    assigns,
                    &|assign| {
                        read.actions
                            .iter()
                            .find(|earlier| earlier.id == assign)
                            .and_then(|earlier| match &earlier.r#type {
                                Type::Assign { claim: id, machine: by } => {
                                    Some(
                                        view! { "the assignment of "{claim(id)}" to "{machine(by)} }
                                            .into_any(),
                                    )
                                }
                                Type::Claim { .. }
                                | Type::Revise { .. }
                                | Type::Withdraw { .. }
                                | Type::Sign { .. } => None,
                            })
                            .unwrap_or_else(|| {
                                view! { "the action "<code>{crate::abbrev(assign)}</code> }
                                    .into_any()
                            })
                    },
                )}
            }
            .into_any(),
        ),
        Type::Sign {
            claim: id,
            machine: by,
            exit: Exit::Proved,
        } => (
            "✓",
            view! { <code>"sign"</code>" "{machine(by)}" proved "{claim(id)} }.into_any(),
        ),
        Type::Sign {
            claim: id,
            machine: by,
            exit: Exit::NotProved,
        } => (
            "✗",
            view! { <code>"sign"</code>" "{machine(by)}" did not prove "{claim(id)} }.into_any(),
        ),
    }
}

pub fn page(
    moment: &Moment<'_>,
    trust: AnyView,
    card: &dyn Fn(&str) -> AnyView,
    theme: &super::theme::Theme,
) -> (String, AnyView, AnyView) {
    let Moment {
        named_view,
        keep,
        mine,
        world,
        end,
        then,
        changes,
        at,
    } = *moment;
    let total = end.actions.len();
    let action = at.checked_sub(1).and_then(|index| end.actions.get(index));
    let back = encode(named_view);
    let linked = |id: &str| focus::claim(id, &crate::label(end, id));
    let now = action.map_or_else(BTreeSet::new, |action| named(end, action));
    let marked: BTreeMap<&str, &str> = changes
        .iter()
        .filter_map(|(change, worse)| {
            CHANGES
                .iter()
                .find(|(known, ..)| known == change)
                .map(|(_, class, ..)| (worse.claim.as_str(), *class))
        })
        .collect();
    let plane = canvas::claims(
        end,
        then,
        world,
        &|id| {
            format!(
                "{}{}",
                if now.contains(id) { " now" } else { "" },
                marked
                    .get(id)
                    .map_or_else(String::new, |class| format!(" m-{class}")),
            )
        },
        card,
        theme.rules,
    );
    let detail = action.map_or_else(
        || view! { <p class="note">"The store has no action yet."</p> }.into_any(),
        |action| {
            let (icon, sentence) = (theme.told)(end, action, &linked);
            let word = match &action.r#type {
                Type::Sign {
                    exit: Exit::Proved, ..
                } => "sign proved",
                Type::Sign {
                    exit: Exit::NotProved,
                    ..
                } => "sign rejected",
                other => other.word(),
            };
            let statement = match &action.r#type {
                Type::Claim { claim } => Some(view! { <p class="shape">{said(end, claim)}</p> }),
                Type::Revise { .. }
                | Type::Assign { .. }
                | Type::Withdraw { .. }
                | Type::Sign { .. } => None,
            };
            let key = crate::abbrev(&action.key);
            let yours = (mine == Some(action.key.as_str())).then_some(" · your key");
            let (machine, what) = match &action.r#type {
                Type::Sign { machine, .. } => {
                    (Some(machine), Some(view! { <code>"sign"</code> }.into_any()))
                }
                Type::Assign { machine, .. } => (Some(machine), Some("assignment".into_any())),
                Type::Revise { .. } => (None, Some("revision".into_any())),
                Type::Withdraw { .. } => (None, Some("withdrawal".into_any())),
                Type::Claim { .. } => (None, None),
            };
            let shown = visible(named_view);
            let untrusted = match (
                what,
                end.keys.contains(&action.key),
                machine.is_none_or(|machine| end.machines.contains(machine)),
            ) {
                (None, ..) | (Some(_), true, true) => None,
                (Some(what), false, _) => Some(
                    view! {
                        <p class="note untrusted">
                            "This "
                            {what}
                            {format!(
                                " does not count in the named view {shown}, whose keys do not include ",
                            )}
                            <code>{key.clone()}</code>
                            "."
                        </p>
                    }
                    .into_any(),
                ),
                (Some(what), true, false) => Some(
                    view! {
                        <p class="note untrusted">
                            "This "
                            {what}
                            {format!(
                                " does not count in the named view {shown}, whose machines do not include ",
                            )}
                            <code>
                                {machine.map_or_else(String::new, |machine| crate::abbrev(machine))}
                            </code>
                            "."
                        </p>
                    }
                    .into_any(),
                ),
            };
            view! {
                <h3>{format!("Action {at} of {total}")}</h3>
                <p class=format!("told {word}")>
                    {super::part::mark(icon)}
                    <span>{sentence}</span>
                </p>
                {statement}
                <p class="by">"signed by the key "<code>{key}</code>{yours}</p>
                {untrusted}
            }
            .into_any()
        },
    );
    let changed: Vec<AnyView> = if changes.is_empty() {
        vec![
            view! {
                <p class="note">{theme.unchanged}</p>
            }
            .into_any(),
        ]
    } else {
        CHANGES
            .iter()
            .zip(theme.changed)
            .filter_map(|((change, class, icon), words)| {
                let these: Vec<AnyView> = changes
                    .iter()
                    .filter(|(other, _)| other == change)
                    .map(|(_, worse)| linked(&worse.claim))
                    .collect();
                (!these.is_empty()).then(|| {
                    view! {
                        <h4 class=*class>
                            {super::part::mark(icon)}
                            {format!("{} {words}", these.len())}
                        </h4>
                        <p class="claims">{joined(these, " ")}</p>
                    }
                    .into_any()
                })
            })
            .collect()
    };
    let plain = |id: &str| visible(&crate::label(end, id)).into_any();
    let rows: Vec<AnyView> = end
        .actions
        .iter()
        .enumerate()
        .skip(at.saturating_sub(NEAR + 1))
        .take(2 * NEAR + 1)
        .map(|(index, action)| {
            let number = index + 1;
            let (icon, sentence) = (theme.told)(end, action, &plain);
            let current = if number == at { " current" } else { "" };
            view! {
                <a
                    class=format!("act{current}")
                    href=super::part::to(format!("/log?view={back}&at={number}{keep}"))
                >
                    <span class="n">{number}</span>
                    {super::part::mark(icon)}
                    <span class="said">{sentence}</span>
                </a>
            }
            .into_any()
        })
        .collect();
    (
        format!("the graph after {at} of {total} actions"),
        view! {
            {plane}
            <div class="strip">
                <div class="scrub">
                    <button type="button" data-step="-1" title="the action before">
                        {super::part::mark("▸")}
                    </button>
                    <button type="button" class="play">
                        <span class="off">{super::part::mark("▶")}"play"</span>
                        <span class="on">{super::part::mark("❚❚")}"pause"</span>
                    </button>
                    <button type="button" data-step="1" title="the action after">
                        {super::part::mark("▸")}
                    </button>
                    <input
                        type="range"
                        min="1"
                        max=total
                        value=at
                        aria-label="the number of actions shown"
                    />
                    <span class="at">{format!("{at} / {total}")}</span>
                </div>
            </div>
        }
        .into_any(),
        view! {
            <section class="action">
                {detail}
                <h3>"What this action changed"</h3>
                {changed}
                <h3>"The actions before and after this action"</h3>
                <div class="acts">{rows}</div>
            </section>
            {trust}
            {key(&theme.key)}
        }
        .into_any(),
    )
}
