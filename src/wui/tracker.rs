use super::part::{badge, joined, said, to, visible};
use super::tree::{parts, rules};
use super::{
    Page, Reply, Served, TEXT, Theme, Toggled, Word, decode, encode, html, named, now, parsed, raw,
    reader, shell, shown,
};
use leptos::prelude::*;
use praxis_core::{Exit, Line, Type, View};
use std::collections::BTreeSet;
use std::error::Error;

pub const THEME: Theme = Theme {
    name: "tracker",
    tiles: &[
        super::theme::Tile {
            set: "blocked",
            icon: "⊘",
            words: "blocked",
            term: "blocked",
        },
        super::theme::Tile {
            set: "to-do",
            icon: "○",
            words: "to do",
            term: "to-do",
        },
        super::theme::Tile {
            set: "in-progress",
            icon: "◐",
            words: "in progress",
            term: "in-progress",
        },
        super::theme::Tile {
            set: "failed",
            icon: "✗",
            words: "failed",
            term: "failed",
        },
        super::theme::Tile {
            set: "done",
            icon: "✓",
            words: "done",
            term: "done",
        },
        super::theme::Tile {
            set: "contradiction",
            icon: "!",
            words: "in a conflict",
            term: "contradiction",
        },
        super::theme::Tile {
            set: "contested",
            icon: "±",
            words: "disputed",
            term: "contested",
        },
    ],
    search: "Search the tickets  ·  press /",
    sheet: include_str!("tracker.css"),
    hint: "No ticket is in focus. Click a ticket to read it here in full.",
    lanes: &LANES,
    narrow: ["Only your tickets", "All the tickets"],
    rules: super::theme::Rules::Lines,
    key: super::theme::Key {
        marks: &[(
            "k",
            "",
            "a ticket",
            "A ticket: a claim with no premises that no claim revises.",
        )],
        focused: "the ticket in focus",
        lines: &[
            (
                "line accepted",
                "from a done ticket to one that depends on it",
            ),
            ("line contested", "from a disputed ticket"),
            ("line contradiction", "from a ticket in a conflict"),
            ("line", "from a ticket not done"),
        ],
        how: "click a ticket to read it · drag to move · pinch to zoom · double-click to see the whole graph",
    },
    changed: [
        "no longer done",
        "newly in a conflict",
        "newly done",
        "no longer in a conflict",
    ],
    unchanged: "No ticket became done or stopped being done at this action, and no conflict began or ended.",
    words: super::theme::Vocabulary {
        claim: "ticket",
        premise: "ticket",
        proposition: "ticket",
        rule: "check",
        not: "conflict check",
        machine: "assignee",
        key: "account",
        action: "event",
        sign: "sign-off",
        revision: "replacement",
        accepted: "done",
        contradiction: "conflict",
        proved: "signed off",
        not_proved: "sent back",
        listed: "The current tickets",
        reading: "An assignee that reads the source signs off only that the source states a ticket, not that the ticket is done. Each ticket below is the conclusion of a check whose one ticket is the source.",
        level: "At level k, every k current tickets have their k + 1 checks: one for each ticket, that it is done when the others are done, and one conflict check, that they cannot all be done.",
    },
    told: |read, action, ticket| {
        let scene = Scene {
            read,
            named_q: "",
            mine: None,
        };
        let tickets = |ids: &[&String]| joined(ids.iter().map(|id| ticket(id)).collect(), ", ");
        match &action.r#type {
            Type::Claim { claim } => match read.claims.get(claim) {
                Some(entry) if !entry.premises.is_empty() => {
                    let premises: Vec<&String> = entry.premises.iter().collect();
                    entry.conclusion.as_ref().map_or_else(
                        || {
                            (
                                "⊥",
                                view! { {tickets(&premises)}" cannot all be done" }.into_any(),
                            )
                        },
                        |conclusion| {
                            (
                                "✎",
                                view! { {ticket(conclusion)}" depends on "{tickets(&premises)} }
                                    .into_any(),
                            )
                        },
                    )
                }
                Some(_) | None => ("✎", view! { {ticket(claim)}" was written" }.into_any()),
            },
            Type::Revise {
                revision: Line::Claim(revision),
                revises,
            } => (
                "↻",
                view! {
                    {ticket(revision)}
                    " replaces "
                    {tickets(&revises.iter().collect::<Vec<_>>())}
                }
                .into_any(),
            ),
            Type::Revise {
                revision: Line::Machine(machine),
                ..
            } => (
                "↻",
                view! { "the assignee "{who(&scene, machine)}" replaces an earlier assignee" }
                    .into_any(),
            ),
            Type::Assign { claim, machine } => (
                "→",
                view! { {ticket(claim)}" is assigned to "{who(&scene, machine)} }.into_any(),
            ),
            Type::Withdraw { .. } => ("⨯", "an assignment was withdrawn".into_any()),
            Type::Sign {
                claim,
                machine,
                exit: Exit::Proved,
            } => (
                "✓",
                view! { "the assignee "{who(&scene, machine)}" signed off "{ticket(claim)} }
                    .into_any(),
            ),
            Type::Sign {
                claim,
                machine,
                exit: Exit::NotProved,
            } => (
                "✗",
                view! { "the assignee "{who(&scene, machine)}" sent back "{ticket(claim)} }
                    .into_any(),
            ),
        }
    },
    status: |read, id, _| status(read, id),
    card: |read, id, mine| {
        card(
            &Scene {
                read,
                named_q: "",
                mine,
            },
            id,
        )
    },
    pane: |_, read, scene, asked| {
        pane(
            &Scene {
                read,
                named_q: &encode(scene.named_view),
                mine: scene.me,
            },
            asked,
        )
    },
    glossary: || {
        let sets: Vec<AnyView> = std::iter::once(("ticket", "tickets"))
            .chain(LANES.iter().map(|lane| (lane.title, lane.set)))
            .map(|(word, name)| {
                view! {
                    <dt>{word}</dt>
                    <dd>"the set "<code>{name}</code>": "<code>{term(name)}</code></dd>
                }
                .into_any()
            })
            .collect();
        let words: Vec<AnyView> = WORDS
            .iter()
            .map(|(word, stands, gloss)| {
                view! {
                    <dt>{*word}</dt>
                    <dd>
                        <b>{*stands}</b>
                        {format!(": {gloss}")}
                    </dd>
                }
                .into_any()
            })
            .collect();
        view! {
            <details class="words">
                <summary>"The tracker's words, and the word of Praxis that each stands for"</summary>
                <dl class="glossary">{sets}{words}</dl>
            </details>
        }
        .into_any()
    },
    page,
};

pub const SETS: [(&str, &str); 7] = [
    ("tickets", "(minus current (image (converse premise) *))"),
    ("done", "(intersect tickets accepted)"),
    ("in-progress", "(intersect tickets running)"),
    ("failed", "(intersect tickets not-proved)"),
    (
        "blocked",
        "(minus (intersect tickets (image conclusion (intersect current \
         (image (converse premise) (minus current accepted))))) \
         (union done (union in-progress (union failed ready-now))))",
    ),
    (
        "to-do",
        "(minus tickets (union done (union in-progress (union failed blocked))))",
    ),
    (
        "top",
        "(minus tickets (image premise (intersect current (image (converse conclusion) *))))",
    ),
];

const LANES: [super::theme::Lane; 5] = [
    super::theme::Lane {
        set: "blocked",
        tone: "",
        icon: "⊘",
        title: "Blocked",
        words: "",
    },
    super::theme::Lane {
        set: "to-do",
        tone: "",
        icon: "○",
        title: "To do",
        words: "",
    },
    super::theme::Lane {
        set: "in-progress",
        tone: "",
        icon: "◐",
        title: "In progress",
        words: "",
    },
    super::theme::Lane {
        set: "failed",
        tone: "not-proved",
        icon: "✗",
        title: "Failed",
        words: "",
    },
    super::theme::Lane {
        set: "done",
        tone: "accepted",
        icon: "✓",
        title: "Done",
        words: "",
    },
];

const WORDS: [(&str, &str, &str); 15] = [
    (
        "check",
        "claim with premises",
        "the tickets it names imply the ticket it concludes",
    ),
    (
        "conflict check",
        "NOT",
        "a check with no conclusion: the tickets it names cannot all be done",
    ),
    (
        "event",
        "action",
        "one entry of the log: a ticket or a check written, a replacement, an assignment, a withdrawal, or a sign-off",
    ),
    (
        "account",
        "key",
        "what signs each event; its id is the one name of a person, a script, or a session",
    ),
    (
        "depends on",
        "premise",
        "the ticket is the conclusion of a claim with premises, and depends on each premise of that claim",
    ),
    (
        "needed for",
        "conclusion",
        "the ticket is a premise of a claim, and is needed for that claim's conclusion",
    ),
    (
        "confirmed",
        "accepted",
        "said of a claim with premises: its premises imply its conclusion",
    ),
    (
        "assignee",
        "assignment",
        "a machine that an assignment asks to run on the ticket; a person's machine asks that person",
    ),
    (
        "signed off",
        "accept",
        "an assignee proved the ticket: a sign of exit 0 that counts",
    ),
    (
        "sent back",
        "reject",
        "an assignee did not prove the ticket: a sign of exit 1 that counts",
    ),
    (
        "working on it",
        "lease",
        "an agent holds the lease of the ticket and the assignee, and is running the assignee",
    ),
    (
        "conflict",
        "contradiction",
        "a NOT is accepted and so is every one of its premises, the ticket among them",
    ),
    (
        "disputed",
        "contested",
        "one assignee signed the ticket off and another sent it back",
    ),
    (
        "replaces",
        "revises",
        "the ticket is a revision of an earlier ticket",
    ),
    (
        "replaced",
        "revised",
        "a revision of the ticket counts, so the ticket is no longer current",
    ),
];

static NONE: BTreeSet<String> = BTreeSet::new();

struct Scene<'a> {
    read: &'a View,
    named_q: &'a str,
    mine: Option<&'a str>,
}

type Drawn = Result<(String, AnyView), Box<dyn Error>>;

fn set<'a>(read: &'a View, name: &str) -> &'a BTreeSet<String> {
    read.sets.get(name).unwrap_or(&NONE)
}

fn term(name: &str) -> &'static str {
    SETS.iter()
        .find(|(known, _)| *known == name)
        .map_or("", |(_, term)| term)
}

fn status(read: &View, id: &str) -> Word {
    LANES
        .iter()
        .find(|lane| set(read, lane.set).contains(id))
        .map_or_else(
            || {
                [
                    ("revised", ("revised", "↻", "Replaced")),
                    ("accepted", ("accepted", "✓", "Confirmed")),
                ]
                .into_iter()
                .find_map(|(name, word)| set(read, name).contains(id).then_some(word))
                .unwrap_or(("open", "○", "Not confirmed"))
            },
            |lane| (lane.tone, lane.icon, lane.title),
        )
}

fn flags(read: &View, id: &str) -> Vec<AnyView> {
    [
        ("contradiction", "!", "conflict"),
        ("contested", "±", "disputed"),
    ]
    .into_iter()
    .filter(|(name, ..)| set(read, name).contains(id))
    .map(badge)
    .collect()
}

fn signed(read: &View, pair: &(String, String)) -> Word {
    match (
        read.lease.contains(pair),
        read.accept.contains(pair),
        read.reject.contains(pair),
    ) {
        (true, ..) => ("leased", "◐", "is working on it"),
        (false, true, _) => ("accepted", "✓", "signed off"),
        (false, false, true) => ("rejected", "✗", "sent back"),
        (false, false, false) => ("open", "○", "has not signed off"),
    }
}

fn href(scene: &Scene<'_>, id: &str) -> String {
    super::focus::on(&crate::label(scene.read, id))
}

fn who(scene: &Scene<'_>, machine: &str) -> AnyView {
    if scene.mine == Some(machine) {
        "you".into_any()
    } else {
        view! { <code>{crate::abbrev(machine)}</code> }.into_any()
    }
}

fn chips(scene: &Scene<'_>, id: &str) -> Vec<AnyView> {
    scene
        .read
        .assignment
        .iter()
        .filter(|(claim, _)| claim == id)
        .map(|pair| {
            let (state, icon, did) = signed(scene.read, pair);
            let yours = if scene.mine == Some(pair.1.as_str()) {
                " yours"
            } else {
                ""
            };
            view! {
                <span
                    class=format!("state {state}{yours}")
                    title=format!("the assignee {} {did}", crate::abbrev(&pair.1))
                >
                    {super::part::mark(icon)}
                    {who(scene, &pair.1)}
                </span>
            }
            .into_any()
        })
        .collect()
}

fn row(scene: &Scene<'_>, id: &str) -> AnyView {
    view! {
        <a class="item" href=href(scene, id) data-claim data-key=id.to_owned()>
            <span class="head">
                <span class="px">{crate::label(scene.read, id)}</span>
                {badge(status(scene.read, id))}
            </span>
            <span class="text">{said(scene.read, id)}</span>
        </a>
    }
    .into_any()
}

fn card(scene: &Scene<'_>, id: &str) -> AnyView {
    let read = scene.read;
    let blockers: Vec<AnyView> = read
        .order
        .iter()
        .filter(|part| {
            !set(read, "accepted").contains(*part)
                && rules(read, id).iter().any(|rule| {
                    read.claims
                        .get(*rule)
                        .is_some_and(|entry| entry.premises.contains(*part))
                })
        })
        .map(|part| super::focus::claim(part, &crate::label(read, part)))
        .collect();
    let waits = (!blockers.is_empty())
        .then(|| view! { <p class="waits">"blocked by "{joined(blockers, ", ")}</p> });
    view! {
        <article class="job" data-key=id.to_owned()>
            <div class="head">
                <span class="flags">
                    <a class="px" href=href(scene, id) data-claim>
                        {crate::label(read, id)}
                    </a>
                    {badge(status(read, id))}
                </span>
                <span class="machines">{chips(scene, id)}</span>
            </div>
            <a class="text" href=href(scene, id) data-claim>
                {said(read, id)}
            </a>
            {waits}
            <p class="flags">{flags(read, id)}</p>
        </article>
    }
    .into_any()
}

fn way(read: &View, rule: &str) -> &'static str {
    [
        (
            "not-proved",
            "Done when all of these are done, which an assignee did not confirm",
        ),
        ("accepted", "Done when all of these are done: confirmed"),
    ]
    .into_iter()
    .find_map(|(name, words)| set(read, name).contains(rule).then_some(words))
    .unwrap_or("Done when all of these are done")
}

fn breakdown(scene: &Scene<'_>) -> AnyView {
    let read = scene.read;
    let drawn = super::tree::tree(
        read,
        &super::tree::Words {
            row: &|id| {
                view! {
                    {badge(status(read, id))}
                    <a class="px" href=href(scene, id) data-claim>
                        {crate::label(read, id)}
                    </a>
                    <a class="text" href=href(scene, id) data-claim>
                        {said(read, id)}
                    </a>
                    <span class="flags">{chips(scene, id)}{flags(read, id)}</span>
                }
                .into_any()
            },
            way: &|rule, ways| {
                (ways > 1 || set(read, "not-proved").contains(rule))
                    .then(|| way(read, rule).to_owned())
            },
        },
    );
    view! {
        <nav class="trail">
            <b>"breakdown"</b>
            "each ticket above the tickets that it depends on"
        </nav>
        {drawn}
    }
    .into_any()
}

fn ticket(scene: &Scene<'_>, name: &str) -> Result<AnyView, Box<dyn Error>> {
    let read = scene.read;
    let id = crate::named(read, name)?;
    let label = crate::label(read, &id);
    let stated = read
        .claims
        .get(&id)
        .filter(|entry| entry.premises.is_empty())
        .map_or_else(
            || said(read, &id),
            |entry| visible(&String::from_utf8_lossy(&entry.statement)),
        );
    let listed = |ids: Vec<&String>| -> AnyView {
        if ids.is_empty() {
            view! { <p>"None."</p> }.into_any()
        } else {
            let rows: Vec<AnyView> = ids.into_iter().map(|other| row(scene, other)).collect();
            view! { <div class="items">{rows}</div> }.into_any()
        }
    };
    let depends: Vec<AnyView> = rules(read, &id)
        .iter()
        .map(|rule| {
            view! {
                <p class="way">{way(read, rule)}</p>
                {listed(parts(read, rule))}
            }
            .into_any()
        })
        .collect();
    let needed: Vec<&String> = read
        .order
        .iter()
        .filter(|other| {
            rules(read, other).iter().any(|rule| {
                read.claims
                    .get(*rule)
                    .is_some_and(|entry| entry.premises.contains(&id))
            })
        })
        .collect();
    let conflicts: Vec<AnyView> =
        read.order
            .iter()
            .filter(|not| {
                set(read, "accepted").contains(*not)
                    && read.claims.get(*not).is_some_and(|entry| {
                        entry.conclusion.is_none() && entry.premises.contains(&id)
                    })
            })
            .map(|not| {
                let others: Vec<&String> = parts(read, not)
                    .into_iter()
                    .filter(|part| **part != id)
                    .collect();
                let caption = if others.is_empty() {
                    "This ticket cannot be done: confirmed"
                } else {
                    "This ticket and all of these cannot all be done: confirmed"
                };
                view! {
                    <p class="way">{caption}</p>
                    {listed(others)}
                }
                .into_any()
            })
            .collect();
    let section = |title: &'static str, items: Vec<AnyView>| {
        (!items.is_empty()).then(|| {
            view! {
                <h3>{title}</h3>
                {items}
            }
        })
    };
    let earlier: Vec<AnyView> = read
        .revises
        .iter()
        .filter(|(revision, _)| *revision == id)
        .map(|(_, revised)| row(scene, revised))
        .collect();
    let later: Vec<AnyView> = read
        .revises
        .iter()
        .filter(|(_, revised)| *revised == id)
        .map(|(revision, _)| row(scene, revision))
        .collect();
    let people: Vec<AnyView> = read
        .assignment
        .iter()
        .filter(|(claim, _)| *claim == id)
        .map(|pair| {
            let (state, icon, did) = signed(read, pair);
            view! {
                <li>
                    <span class=format!("state {state}")>
                        {super::part::mark(icon)}
                        {who(scene, &pair.1)}
                    </span>
                    {did}
                </li>
            }
            .into_any()
        })
        .collect();
    let history: Vec<AnyView> = read
        .actions
        .iter()
        .enumerate()
        .filter(|(_, action)| super::log::named(read, action).contains(&id))
        .map(|(index, action)| {
            let (icon, told) = match &action.r#type {
                Type::Claim { .. } => ("✎", "created".into_any()),
                Type::Assign { machine, .. } => (
                    "→",
                    view! { "assigned to "{who(scene, machine)} }.into_any(),
                ),
                Type::Sign {
                    machine,
                    exit: Exit::Proved,
                    ..
                } => (
                    "✓",
                    view! { "signed off by "{who(scene, machine)} }.into_any(),
                ),
                Type::Sign {
                    machine,
                    exit: Exit::NotProved,
                    ..
                } => (
                    "✗",
                    view! { "sent back by "{who(scene, machine)} }.into_any(),
                ),
                Type::Revise {
                    revision: Line::Claim(revision),
                    revises,
                } if *revision == id => (
                    "↻",
                    format!("written to replace {}", crate::labels(read, revises)).into_any(),
                ),
                Type::Revise {
                    revision: Line::Claim(revision),
                    ..
                } => (
                    "↻",
                    view! {
                        {super::focus::claim(revision, &crate::label(read, revision))}
                        " was written to replace it"
                    }
                    .into_any(),
                ),
                Type::Revise {
                    revision: Line::Machine(_),
                    ..
                } => ("↻", "an assignee was replaced".into_any()),
                Type::Withdraw { .. } => ("⨯", "an assignment was withdrawn".into_any()),
            };
            let trusted = read.keys.contains(&action.key);
            let counts = match &action.r#type {
                Type::Claim { .. } => true,
                Type::Sign { machine, .. } | Type::Assign { machine, .. } => {
                    trusted && read.machines.contains(machine)
                }
                Type::Revise { .. } | Type::Withdraw { .. } => trusted,
            };
            let (class, aside) = if counts {
                ("act", None)
            } else {
                ("act foreign", Some(" · does not count in the named view"))
            };
            view! {
                <div class=class>
                    <span class="n">{index + 1}</span>
                    {super::part::mark(icon)}
                    <span class="said">{told}{aside}</span>
                </div>
            }
            .into_any()
        })
        .collect();
    let depending = if depends.is_empty() {
        view! { <p>"None."</p> }.into_any()
    } else {
        depends.into_any()
    };
    let (tone, ..) = status(read, &id);
    Ok(view! {
        <section class=format!("focus {tone}") data-key=id.clone() data-asked=name.to_owned()>
            <div class="title">
                <b class="px">{label}</b>
                {badge(status(read, &id))}
                {flags(read, &id)}
            </div>
            <p class="stated">{stated}</p>
            <h3>"Assignees"</h3>
            {if people.is_empty() {
                view! { <p>"None."</p> }.into_any()
            } else {
                view! { <ul class="people">{people}</ul> }.into_any()
            }}
            <h3>"Depends on"</h3>
            {depending}
            <h3>"Needed for"</h3>
            {listed(needed)}
            {section("Conflicts", conflicts)}
            {section("Replaces", earlier)}
            {section("Replaced by", later)}
            <details class="drawer">
                <summary>"History"</summary>
                <div class="acts">{history}</div>
            </details>
            <details class="drawer">
                <summary>"Details"</summary>
                <dl class="details">
                    <dt>"Id"</dt>
                    <dd>
                        <code>{id.clone()}</code>
                    </dd>
                </dl>
            </details>
        </section>
    }
    .into_any())
}

fn sheet(
    served: &Served,
    named_view: &str,
    class: &str,
    address: &str,
    draw: &dyn Fn(&Scene<'_>) -> Drawn,
) -> Reply {
    html(
        now(served, named_view, &Toggled::default()).and_then(|seen| {
            let scene = Scene {
                read: &seen.read,
                named_q: &encode(named_view),
                mine: reader(served).map(|me| me.id.as_str()),
            };
            let (title, body) = draw(&scene)?;
            shell(
                served,
                &seen,
                Page {
                    class,
                    named_view,
                    search: "",
                    keep: "",
                    toggled: &Toggled::default(),
                    title,
                    body: super::focus::beside(
                        view! {
                            {body}
                            {(THEME.glossary)()}
                        }
                        .into_any(),
                        served
                            .chosen
                            .iter()
                            .find(|(name, _)| *name == "focus")
                            .map(|(_, asked)| pane(&scene, asked)),
                        "No ticket is in focus. Click a ticket to read it here in full.",
                        ().into_any(),
                    ),
                    address: &|other| format!("{address}?view={}", encode(other)),
                },
            )
        }),
    )
}

fn pane(scene: &Scene<'_>, asked: &str) -> AnyView {
    ticket(scene, asked).unwrap_or_else(|e| {
        view! {
            <section class="focus" data-asked=asked.to_owned()>
                <p class="note">{visible(&e.to_string())}</p>
            </section>
        }
        .into_any()
    })
}

fn page(served: &Served, target: &str) -> Reply {
    let (path, params) = parsed(target);
    let param = |name: &str| {
        params
            .iter()
            .find(|(named, _)| named == name)
            .map(|(_, value)| value.as_str())
    };
    let named_view = param("view")
        .filter(|named| !named.contains('/'))
        .map_or_else(|| shown(&served.view), str::to_owned);
    match path {
        "/breakdown" => sheet(served, &named_view, "breakdown", path, &|scene| {
            Ok(("the breakdown".to_owned(), breakdown(scene)))
        }),
        _ => raw(served, target),
    }
}
