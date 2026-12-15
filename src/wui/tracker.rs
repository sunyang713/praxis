use super::part::{badge, joined, said, to, visible};
use super::{
    Page, Reply, Served, TEXT, Theme, Toggled, Word, decode, encode, html, named, now, parsed, raw,
    reader, shell, shown,
};
use leptos::prelude::*;
use praxis_core::{Exit, Line, Term, Type, View, query};
use std::collections::BTreeSet;
use std::error::Error;

pub const THEME: Theme = Theme {
    name: "tracker",
    tabs: &[
        ("/", ["tickets", "ticket"], "Board"),
        ("/breakdown", ["breakdown", "breakdown"], "Breakdown"),
        ("/graph", ["graph", "graph"], "Graph"),
    ],
    tiles: &[],
    search: "Search the tickets  ·  press /",
    sheet: include_str!("tracker.css"),
    page,
};

const SETS: [(&str, &str); 7] = [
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

const LANES: [(&str, Word); 5] = [
    ("blocked", ("", "⊘", "Blocked")),
    ("to-do", ("", "○", "To do")),
    ("in-progress", ("", "◐", "In progress")),
    ("failed", ("not-proved", "✗", "Failed")),
    ("done", ("accepted", "✓", "Done")),
];

const WORDS: [(&str, &str, &str); 11] = [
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
        .find(|(lane, _)| set(read, lane).contains(id))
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
            |(_, word)| *word,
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

fn rules<'a>(read: &'a View, id: &str) -> Vec<&'a String> {
    read.order
        .iter()
        .filter(|rule| {
            set(read, "current").contains(*rule)
                && read
                    .claims
                    .get(*rule)
                    .is_some_and(|entry| entry.conclusion.as_deref() == Some(id))
        })
        .collect()
}

fn parts<'a>(read: &'a View, rule: &str) -> Vec<&'a String> {
    read.order
        .iter()
        .filter(|part| {
            read.claims
                .get(rule)
                .is_some_and(|entry| entry.premises.contains(*part))
        })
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
                    <i>{icon}</i>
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

fn board(scene: &Scene<'_>, only: Option<&str>) -> AnyView {
    let read = scene.read;
    let lanes: Vec<AnyView> = LANES
        .iter()
        .map(|(lane, (tone, icon, title))| {
            let cards: Vec<AnyView> = read
                .order
                .iter()
                .filter(|id| {
                    set(read, lane).contains(*id)
                        && only.is_none_or(|machine| {
                            read.assignment
                                .contains(&((*id).clone(), machine.to_owned()))
                        })
                })
                .map(|id| card(scene, id))
                .collect();
            view! {
                <section class=format!("lane {tone}")>
                    <h2 title=format!("The set {lane}: {}", term(lane))>
                        <span><i>{*icon}</i>{format!(" {title}")}</span>
                        <b>{cards.len()}</b>
                    </h2>
                    <div class="jobs">{cards}</div>
                </section>
            }
            .into_any()
        })
        .collect();
    let toggle = scene.mine.map(|_| {
        let (mine, words) = match only {
            Some(_) => ("", "All the tickets"),
            None => ("&mine=1", "Only your tickets"),
        };
        view! {
            <a class="toggle" href=to(format!("/?view={}{mine}", scene.named_q))>
                {words}
            </a>
        }
    });
    view! {
        <nav class="trail">
            <b>{crate::plural(set(read, "tickets").len(), "ticket")}</b>
            {format!("{} done", set(read, "done").len())}
            {toggle}
        </nav>
        <div class="board">{lanes}</div>
    }
    .into_any()
}

fn reached(read: &View, id: &str, seen: BTreeSet<String>) -> BTreeSet<String> {
    if seen.contains(id) {
        seen
    } else {
        rules(read, id)
            .iter()
            .flat_map(|rule| parts(read, rule))
            .fold(
                seen.into_iter().chain([id.to_owned()]).collect(),
                |seen, part| reached(read, part, seen),
            )
    }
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

fn branch(scene: &Scene<'_>, id: &str, above: &[&str]) -> AnyView {
    let read = scene.read;
    let ways = rules(read, id);
    let under: Vec<AnyView> = if above.contains(&id) {
        Vec::new()
    } else {
        ways.iter()
            .flat_map(|rule| {
                let caption = (ways.len() > 1 || set(read, "not-proved").contains(*rule))
                    .then(|| view! { <li class="way">{way(read, rule)}</li> }.into_any());
                caption
                    .into_iter()
                    .chain(
                        parts(read, rule)
                            .into_iter()
                            .map(|part| branch(scene, part, &[above, &[id]].concat())),
                    )
                    .collect::<Vec<AnyView>>()
            })
            .collect()
    };
    view! {
        <li>
            <div class="branch" data-key=id.to_owned()>
                {badge(status(read, id))} <a class="px" href=href(scene, id) data-claim>
                    {crate::label(read, id)}
                </a> <a class="text" href=href(scene, id) data-claim>
                    {said(read, id)}
                </a> <span class="flags">{chips(scene, id)}{flags(read, id)}</span>
            </div>
            <ul>{under}</ul>
        </li>
    }
    .into_any()
}

fn breakdown(scene: &Scene<'_>) -> AnyView {
    let trees: Vec<AnyView> = heads(scene.read)
        .into_iter()
        .map(|id| branch(scene, id, &[]))
        .collect();
    view! {
        <nav class="trail">
            <b>"Breakdown"</b>
            "each ticket above the tickets that it depends on"
        </nav>
        <ul class="tree">{trees}</ul>
    }
    .into_any()
}

fn found(scene: &Scene<'_>, text: &str) -> Drawn {
    let asked = format!(
        "(intersect tickets (match \"{}\"))",
        text.replace('\\', "\\\\").replace('"', "\\\"")
    );
    let hits: Vec<AnyView> = query(scene.read, &asked.parse::<Term>()?)?
        .iter()
        .map(|id| row(scene, id))
        .collect();
    Ok((
        text.to_owned(),
        view! {
            <section class="listing">
                <div class="above">
                    <h1>{crate::plural(hits.len(), "ticket")}</h1>
                </div>
                <div class="items">{hits}</div>
            </section>
        }
        .into_any(),
    ))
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
                        <i>{icon}</i>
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
                    <i>{icon}</i>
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
            let read = named((*seen.read).clone(), &SETS)?;
            let scene = Scene {
                read: &read,
                named_q: &encode(named_view),
                mine: reader(served).map(|me| me.id.as_str()),
            };
            let (title, body) = draw(&scene)?;
            let sets: Vec<AnyView> = std::iter::once(("ticket", "tickets"))
                .chain(LANES.iter().map(|(lane, (_, _, title))| (*title, *lane)))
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
                            <details class="words">
                                <summary>
                                    "The tracker's words, and the word of Praxis that each stands for"
                                </summary>
                                <dl class="glossary">{sets}{words}</dl>
                            </details>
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

const CARD: (usize, usize) = (14, 7);
const GAP: (usize, usize) = (3, 1);
const FINE: usize = 4;

type Ways<'a> = std::collections::BTreeMap<String, Vec<Vec<&'a String>>>;
type Rows = (std::collections::BTreeMap<String, usize>, usize);

fn heads(read: &View) -> Vec<&String> {
    let tops: Vec<&String> = read
        .order
        .iter()
        .filter(|id| set(read, "top").contains(*id))
        .collect();
    let covered = tops
        .iter()
        .fold(BTreeSet::new(), |seen, id| reached(read, id, seen));
    tops.iter()
        .copied()
        .chain(
            read.order
                .iter()
                .filter(|id| set(read, "tickets").contains(*id) && !covered.contains(*id)),
        )
        .collect()
}

fn placed(ways: &Ways<'_>, id: &str, (rows, next): Rows) -> Rows {
    if rows.contains_key(id) {
        (rows, next)
    } else {
        let (rows, after) = ways.get(id).into_iter().flatten().flatten().fold(
            (
                rows.into_iter().chain([(id.to_owned(), next)]).collect(),
                next,
            ),
            |state, part| placed(ways, part, state),
        );
        (rows, after.max(next + 1))
    }
}

fn chart(scene: &Scene<'_>, group: &BTreeSet<String>, tops: &[&String]) -> AnyView {
    let read = scene.read;
    let ways: Ways<'_> = group
        .iter()
        .map(|id| {
            (
                id.clone(),
                rules(read, id)
                    .iter()
                    .map(|rule| parts(read, rule))
                    .collect(),
            )
        })
        .collect();
    let ranks = group.iter().fold(
        group
            .iter()
            .map(|id| (id.as_str(), 0))
            .collect::<std::collections::BTreeMap<&str, usize>>(),
        |ranks, _| {
            group
                .iter()
                .map(|id| {
                    (
                        id.as_str(),
                        ways.get(id)
                            .into_iter()
                            .flatten()
                            .flatten()
                            .filter_map(|part| ranks.get(part.as_str()))
                            .map(|rank| rank + 1)
                            .max()
                            .unwrap_or(0),
                    )
                })
                .collect()
        },
    );
    let (rows, count) = tops
        .iter()
        .fold((std::collections::BTreeMap::new(), 0), |state, top| {
            placed(&ways, top, state)
        });
    let at = |id: &str| {
        (
            ranks.get(id).copied().unwrap_or(0),
            rows.get(id).copied().unwrap_or(0),
        )
    };
    let (wide, tall, line) = (CARD.0 + GAP.0, CARD.1 + GAP.1, FINE * 3 / 2);
    let columns = ranks.values().max().map_or(1, |rank| rank + 1);
    let cards: Vec<AnyView> = read
        .order
        .iter()
        .filter(|id| group.contains(*id))
        .map(|id| {
            let (column, row) = at(id);
            view! {
                <div style=format!(
                    "grid-column:{};grid-row:{};max-height:calc({} * var(--u));overflow:hidden",
                    column + 1,
                    row + 1,
                    CARD.1,
                )>{card(scene, id)}</div>
            }
            .into_any()
        })
        .collect();
    let paths: Vec<AnyView> = ways
        .iter()
        .flat_map(|(id, needs)| {
            let (column, row) = at(id);
            let (x, y) = (column * wide * FINE, row * tall * FINE + line);
            needs.iter().enumerate().flat_map(move |(nth, parts)| {
                let turn = x.saturating_sub(GAP.0 * FINE * (nth + 1) / (needs.len() + 1));
                parts.iter().map(move |part| {
                    let (from, level) = at(part);
                    let tone = [("done", "accepted"), ("failed", "not-proved")]
                        .into_iter()
                        .find_map(|(lane, tone)| set(read, lane).contains(*part).then_some(tone))
                        .unwrap_or("");
                    view! {
                        <path
                            class=format!("line {tone}")
                            vector-effect="non-scaling-stroke"
                            d=format!(
                                "M{} {}H{turn}V{y}H{x}",
                                (from * wide + CARD.0) * FINE,
                                level * tall * FINE + line,
                            )
                        />
                    }
                    .into_any()
                })
            })
        })
        .collect();
    let named: Vec<AnyView> = tops
        .iter()
        .map(|top| {
            view! {
                <a class="px" href=href(scene, top) data-claim>
                    {crate::label(read, top)}
                </a>
                <span>{said(read, top)}</span>
            }
            .into_any()
        })
        .collect();
    view! {
        <section class="track">
            <div class="head">
                {named}
                <span>
                    {format!(
                        "{} of {} done",
                        group.intersection(set(read, "done")).count(),
                        group.len(),
                    )}
                </span>
            </div>
            <div
                class="chart"
                style=format!(
                    "grid-auto-columns:calc({} * var(--u));grid-auto-rows:calc({} * var(--u));gap:calc({} * var(--u)) calc({} * var(--u))",
                    CARD.0,
                    CARD.1,
                    GAP.1,
                    GAP.0,
                )
            >
                {cards}
                <svg
                    class="lines"
                    viewBox=format!(
                        "0 0 {} {}",
                        (columns * wide - GAP.0) * FINE,
                        (count * tall - GAP.1) * FINE,
                    )
                    preserveAspectRatio="none"
                    style=format!(
                        "width:calc({} * var(--u));height:calc({} * var(--u))",
                        columns * wide - GAP.0,
                        count * tall - GAP.1,
                    )
                >
                    {paths}
                </svg>
            </div>
        </section>
    }
    .into_any()
}

fn graph(scene: &Scene<'_>) -> AnyView {
    let read = scene.read;
    let tops = heads(read);
    let groups = tops.iter().fold(Vec::new(), |groups, top| {
        let reach = reached(read, top, BTreeSet::new());
        let (joined, apart): (Vec<BTreeSet<String>>, Vec<BTreeSet<String>>) = groups
            .into_iter()
            .partition(|group: &BTreeSet<String>| !group.is_disjoint(&reach));
        apart
            .into_iter()
            .chain([joined.into_iter().fold(reach, |all, group| &all | &group)])
            .collect::<Vec<BTreeSet<String>>>()
    });
    let tracks: Vec<AnyView> = groups
        .iter()
        .filter(|group| group.len() > 1)
        .map(|group| {
            let within: Vec<&String> = tops
                .iter()
                .copied()
                .filter(|top| group.contains(*top))
                .collect();
            chart(scene, group, &within)
        })
        .collect();
    let alone: Vec<AnyView> = read
        .order
        .iter()
        .filter(|id| {
            groups
                .iter()
                .any(|group| group.len() == 1 && group.contains(*id))
        })
        .map(|id| row(scene, id))
        .collect();
    view! {
        <nav class="trail">
            <b>"Graph"</b>
            "each ticket to the right of the tickets that it depends on"
        </nav>
        {tracks}
        <section class="track">
            <div class="head">
                <b>"On their own"</b>
                <span>"tickets that depend on nothing and that nothing needs"</span>
            </div>
            <div class="items">{alone}</div>
        </section>
    }
    .into_any()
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
    match (path, path.strip_prefix("/pane/")) {
        ("/events" | "/mark.svg" | "/wui/praxis_islands.js" | "/wui/praxis_islands_bg.wasm", _) => {
            raw(served, target)
        }
        ("/", _) => sheet(
            served,
            &named_view,
            "tickets",
            path,
            &|scene| match param("q").filter(|text| !text.trim().is_empty()) {
                Some(text) => found(scene, text),
                None => Ok((
                    "the board".to_owned(),
                    board(scene, param("mine").and(scene.mine)),
                )),
            },
        ),
        ("/breakdown", _) => sheet(served, &named_view, "breakdown", path, &|scene| {
            Ok(("the breakdown".to_owned(), breakdown(scene)))
        }),
        ("/graph", _) => sheet(served, &named_view, "graph", path, &|scene| {
            Ok(("the graph".to_owned(), graph(scene)))
        }),
        (_, Some(name)) => {
            let asked = decode(name.split('/').next().unwrap_or_default());
            html(
                now(served, &named_view, &Toggled::default()).and_then(|seen| {
                    let read = named((*seen.read).clone(), &SETS)?;
                    let drawn = pane(
                        &Scene {
                            read: &read,
                            named_q: &encode(&named_view),
                            mine: reader(served).map(|me| me.id.as_str()),
                        },
                        &asked,
                    );
                    Ok(Owner::new().with(|| drawn.to_html()))
                }),
            )
        }
        (_, None) => Reply::Page {
            status: "404 Not Found",
            kind: TEXT,
            body: format!("praxis wui has no page {path} in the theme tracker\n").into_bytes(),
        },
    }
}
