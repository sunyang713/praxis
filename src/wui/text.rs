use super::focus::{self, Scene};
use super::part::{Still, badge, joined, mark, said, to, visible};
use super::reading::{self, Reading, Verbs};
use super::theme::{Key, Lane, Rules, Theme, Tile, Vocabulary, capital};
use super::{
    Page, Reply, Seen, Served, Toggled, Word, changes, earlier, encode, html, kept, now, panel,
    parsed, raw, reader, shell, shown, toggles,
};
use leptos::prelude::*;
use praxis_core::{Action, Type, View};
use std::collections::BTreeSet;
use std::sync::Arc;

pub const SETS: [(&str, &str); 5] = [
    ("parts", "(minus * (image (converse premise) *))"),
    ("conflicted", "(intersect parts contradiction)"),
    ("in-force", "(minus (intersect parts accepted) conflicted)"),
    ("superseded", "(intersect parts aside)"),
    ("not-in-force", "(minus parts (union accepted aside))"),
];

const LANES: [Lane; 4] = [
    Lane {
        set: "not-in-force",
        tone: "",
        icon: "○",
        title: "Not in force",
        words: "A part that is neither in force nor superseded: no record attested it, and no inference in force concludes it from grounds in force.",
    },
    Lane {
        set: "in-force",
        tone: "accepted",
        icon: "✓",
        title: "In force",
        words: "A record attested the part, or an inference in force concludes it from grounds in force, and the part is in no conflict.",
    },
    Lane {
        set: "conflicted",
        tone: "contradiction",
        icon: "⊥",
        title: "In conflict",
        words: "The part is in force, and so are an exclusion that names it and every other part that the exclusion names.",
    },
    Lane {
        set: "superseded",
        tone: "aside",
        icon: "⊖",
        title: "Superseded",
        words: "The named view sets the part aside, so the part is not in force in this view.",
    },
];

const MARKS: [Word; 4] = [
    ("contradiction", "⊥", "in a conflict"),
    ("contested", "±", "disputed"),
    ("aside", "⊖", "superseded"),
    ("open", "○", "not in force"),
];

const READING: Reading = Reading {
    sets: &SETS,
    lanes: &LANES,
    others: &[
        ("aside", ("aside", "⊖", "Superseded")),
        ("contradiction", ("contradiction", "⊥", "In conflict")),
        ("accepted", ("accepted", "✓", "In force")),
        ("not-proved", ("not-proved", "✗", "Not attested")),
    ],
    otherwise: ("open", "○", "Not in force"),
    flags: &[("contested", "±", "disputed")],
    stated: &[
        (
            "Inferences that conclude it",
            "(image (converse conclusion) {})",
        ),
        (
            "A ground of",
            "(intersect (image (converse premise) {}) (image (converse conclusion) *))",
        ),
        (
            "Exclusions that name it",
            "(minus (image (converse premise) {}) (image (converse conclusion) *))",
        ),
    ],
    ruled: &[
        ("Its grounds", "(image premise {})"),
        ("The part it concludes", "(image conclusion {})"),
    ],
    machines: "Records",
    verbs: Verbs {
        stated: "{} was written",
        follows: "{} follows from {}",
        clash: "{} cannot all be in force",
        proved: "the record {} attested {}",
        refused: "the record {} did not attest {}",
    },
    words: Vocabulary {
        claim: "part",
        premise: "ground",
        proposition: "part",
        rule: "inference",
        not: "exclusion",
        machine: "record",
        key: "clerk",
        action: "entry",
        sign: "finding",
        aside: "superseded",
        goals: "agenda",
        needed: "on the agenda",
        work_left: "pending",
        order: "record order",
        accepted: "in force",
        contradiction: "conflict",
        proved: "attested",
        not_proved: "did not attest",
        listed: "The parts that are not superseded",
        reading: "A record that reads the source attests only that the source states a part, not that the part is in force. Each part below is concluded by an inference whose one ground is the source.",
        level: "At level k, every k parts have their k + 1 inferences: one for each part, that it is in force when the others are, and one exclusion, that they cannot all be in force.",
    },
    glossary: "The text's words, and the word of Praxis that each stands for",
    glossed: &[
        (
            "ground",
            "premise",
            "a part that an inference or an exclusion names as one of its inputs",
        ),
        (
            "inference",
            "claim with premises",
            "its grounds imply the part that it concludes",
        ),
        (
            "exclusion",
            "NOT",
            "an inference with no conclusion: the parts it names cannot all be in force",
        ),
        (
            "record",
            "machine",
            "a program that attests a part or does not; a person's record asks that person",
        ),
        (
            "attested",
            "accept",
            "a record proved the part: a sign of exit 0 that counts",
        ),
        (
            "did not attest",
            "reject",
            "a record did not prove the part: a sign of exit 1 that counts",
        ),
        (
            "finding",
            "sign action",
            "one run of a record on a part, attested or not, signed by a clerk",
        ),
        (
            "in force",
            "accepted",
            "attested, or concluded by an inference in force from grounds in force",
        ),
        (
            "conflict",
            "contradiction",
            "an exclusion is in force, and so is every part that it names",
        ),
        (
            "disputed",
            "contested",
            "one record attested the part, and another did not",
        ),
        (
            "superseded",
            "set aside",
            "the named view sets the part aside, so the part is not in force in this view",
        ),
        (
            "agenda",
            "goals",
            "the parts that the named view wants in force",
        ),
        (
            "on the agenda",
            "needed",
            "a part of the agenda, and each inference for a part on the agenda with the inference's grounds",
        ),
        (
            "pending",
            "work left",
            "on the agenda, and neither in force nor superseded",
        ),
        (
            "record order",
            "machine order",
            "the records that praxis work runs on a pending part, the most exact first",
        ),
        (
            "entry",
            "action",
            "one entry of the log: a part, an inference, or an exclusion written, or a finding",
        ),
        (
            "clerk",
            "key",
            "what signs each entry; its id is the one name of a person, a script, or a session",
        ),
        (
            "year",
            "the slider's stop",
            "the last entry before the first entry on a part of a later year, or the log's end for the last year",
        ),
        (
            "part, year",
            "named relations",
            "the name and the year that the kit for parts reads in a part of the form \"PART (YEAR): TEXT\", where YEAR is four digits",
        ),
    ],
};

fn status(read: &View, id: &str, _: Option<&str>) -> Word {
    reading::status(&READING, read, id)
}

fn told(read: &View, action: &Action, claim: &dyn Fn(&str) -> AnyView) -> (&'static str, AnyView) {
    reading::told(&READING.verbs, read, action, claim)
}

pub const THEME: Theme = Theme {
    name: "text",
    tiles: &[
        Tile {
            set: "not-in-force",
            icon: "○",
            words: "not in force",
            term: "not-in-force",
        },
        Tile {
            set: "in-force",
            icon: "✓",
            words: "in force",
            term: "in-force",
        },
        Tile {
            set: "contested",
            icon: "±",
            words: "disputed",
            term: "contested",
        },
        Tile {
            set: "conflicted",
            icon: "⊥",
            words: "in a conflict",
            term: "conflicted",
        },
        Tile {
            set: "superseded",
            icon: "⊖",
            words: "superseded",
            term: "superseded",
        },
    ],
    search: "Search the parts  ·  press /",
    sheet: include_str!("text.css"),
    hint: "No part is in focus. Click a part to read it here in full.",
    lanes: &LANES,
    rules: Rules::Lines,
    key: Key {
        marks: &[("k", "", "a part", "A part: a claim with no premises.")],
        focused: "the part in focus",
        lines: &[
            (
                "line accepted",
                "from a part in force to the part that an inference concludes from it",
            ),
            ("line contested", "from a disputed part"),
            ("line contradiction", "from a part in a conflict"),
            ("line", "from a part not in force"),
        ],
        how: "click a part to read it · drag to move · pinch to zoom · double-click to see the whole graph",
    },
    changed: [
        "no longer in force",
        "newly in a conflict",
        "newly in force",
        "no longer in a conflict",
    ],
    unchanged: "No part came into force or left it at this entry, and no conflict began or ended.",
    told,
    words: READING.words,
    status,
    card: |read, id, _| reading::card(&READING, read, id),
    pane,
    glossary: || reading::glossary(&READING),
    page,
};

fn pane(end: &View, read: &View, scene: Scene<'_>, asked: &str) -> AnyView {
    reading::controlled(
        &READING,
        told,
        end,
        read,
        scene,
        asked,
        reading::control(end, read, scene, asked, ["supersede", "restore"]),
    )
}

fn page(served: &Served, target: &str) -> Reply {
    let (path, params) = parsed(target);
    let searched = params
        .iter()
        .any(|(name, value)| name == "q" && !value.trim().is_empty());
    match (path, searched) {
        ("/", false) => listed(served, &params),
        _ => raw(served, target),
    }
}

fn stops(end: &View) -> Vec<(Option<String>, usize)> {
    let total = end.actions.len();
    let year = |claim: &str| -> Option<&String> {
        end.relation("year").and_then(|pairs| {
            pairs
                .range((claim.to_owned(), String::new())..)
                .take_while(|(of, _)| of.as_str() == claim)
                .map(|(_, year)| year)
                .next()
        })
    };
    let written: Vec<Option<&String>> = end
        .actions
        .iter()
        .map(|action| match &action.r#type {
            Type::Claim { claim } | Type::Sign { claim, .. } => year(claim),
        })
        .collect();
    let years: Vec<(Option<String>, usize)> = end
        .relation("year")
        .into_iter()
        .flatten()
        .map(|(_, year)| year)
        .collect::<BTreeSet<&String>>()
        .into_iter()
        .map(|year| {
            let stop = written
                .iter()
                .position(|then| then.is_some_and(|then| then > year))
                .unwrap_or(total);
            (Some(year.clone()), stop.max(1).min(total))
        })
        .collect();
    if years.is_empty() {
        vec![(None, total)]
    } else {
        years
    }
}

struct Sheet<'a> {
    end: &'a View,
    read: &'a View,
    set: &'a BTreeSet<String>,
    asked: Option<&'a str>,
    named_view: &'a str,
    toggled: &'a Toggled,
    at: usize,
    stops: &'a [(Option<String>, usize)],
}

fn listed(served: &Served, params: &[(String, String)]) -> Reply {
    let param = |name: &str| {
        params
            .iter()
            .find(|(named, _)| named == name)
            .map(|(_, value)| value.clone())
    };
    let named_view = param("view")
        .filter(|named| !named.contains('/'))
        .unwrap_or_else(|| shown(&served.view));
    let toggled = toggles(params);
    let keep = kept(&toggled);
    let asked = param("focus").filter(|focus| !focus.is_empty());
    html(now(served, &named_view, &toggled).and_then(|seen| {
        let total = seen.read.actions.len();
        let at = param("at")
            .and_then(|at| at.parse::<usize>().ok())
            .map_or(total, |at| at.clamp(1, total.max(1)));
        let moment = Seen {
            read: if at == total {
                Arc::clone(&seen.read)
            } else {
                earlier(served, &seen, &toggled, at)?
            },
            base: None,
            trusted: seen.trusted.clone(),
            last: seen.last.clone(),
        };
        let own = Toggled {
            aside: BTreeSet::new(),
            restore: BTreeSet::new(),
            ..toggled.clone()
        };
        let set = if own == toggled {
            seen.read.aside.clone()
        } else {
            now(served, &named_view, &own)?.read.aside.clone()
        };
        let held = if at == total {
            String::new()
        } else {
            format!("&at={at}")
        };
        let trust = panel(
            served,
            &seen,
            &named_view,
            &toggled,
            &changes(&seen),
            &|other| format!("/?view={}{held}{}", encode(&named_view), kept(other)),
        );
        let scene = Scene {
            named_view: &named_view,
            keep: &keep,
            me: reader(served).map(|me| me.id.as_str()),
            toggled: &toggled,
        };
        let stops = stops(&seen.read);
        let title = match (
            stops
                .iter()
                .find(|(_, stop)| *stop == at)
                .and_then(|(year, _)| year.clone()),
            at == total,
        ) {
            (Some(year), _) => format!("the text of {}", visible(&year)),
            (None, true) => "the text".to_owned(),
            (None, false) => format!(
                "the text after {at} of {}",
                crate::plural(total, READING.words.action)
            ),
        };
        let drawing = text(&Sheet {
            end: &seen.read,
            read: &moment.read,
            set: &set,
            asked: asked.as_deref(),
            named_view: &named_view,
            toggled: &toggled,
            at,
            stops: &stops,
        });
        shell(
            served,
            &moment,
            Page {
                class: "list",
                named_view: &named_view,
                search: "",
                keep: &keep,
                toggled: &toggled,
                title,
                body: focus::beside(
                    view! {
                        {trust}
                        {drawing}
                        {(THEME.glossary)()}
                    }
                    .into_any(),
                    asked
                        .as_deref()
                        .map(|asked| (THEME.pane)(&seen.read, &moment.read, scene, asked)),
                    THEME.hint,
                    ().into_any(),
                ),
                address: &|other| format!("/?view={}{held}", encode(other)),
            },
        )
    }))
}

fn text(sheet: &Sheet<'_>) -> AnyView {
    let Sheet {
        end,
        read,
        set,
        asked,
        named_view,
        toggled,
        at,
        stops,
    } = *sheet;
    let member = |name: &str, id: &str| {
        read.sets
            .get(name)
            .is_some_and(|members| members.contains(id))
    };
    let values = |name: &str, id: &str| -> Vec<&String> {
        read.relation(name)
            .into_iter()
            .flat_map(move |pairs| {
                pairs
                    .range((id.to_owned(), String::new())..)
                    .take_while(move |(claim, _)| claim.as_str() == id)
            })
            .map(|(_, value)| value)
            .collect()
    };
    let first = |name: &str, id: &str| -> String {
        values(name, id)
            .first()
            .map_or_else(String::new, |value| (*value).clone())
    };
    let named = |id: &str| -> String {
        values("part", id)
            .first()
            .map_or_else(|| crate::label(end, id), |part| visible(part))
    };
    let still = use_context::<Still>().is_some();
    let total = end.actions.len();
    let focused = asked.and_then(|asked| crate::named(end, asked).ok());
    let parts: Vec<&String> = read
        .order
        .iter()
        .filter(|id| !values("part", id.as_str()).is_empty())
        .collect();
    let in_force = parts
        .iter()
        .filter(|id| member("accepted", id.as_str()))
        .count();
    let partners = |id: &String, among: &str| -> Vec<&String> {
        let others: BTreeSet<&String> = read
            .order
            .iter()
            .filter(|not| member(among, not.as_str()))
            .filter_map(|not| read.claims.get(not))
            .filter(|entry| entry.premises.contains(id))
            .flat_map(|entry| entry.premises.iter())
            .filter(|other| *other != id && member("accepted", other.as_str()))
            .collect();
        read.order
            .iter()
            .filter(|other| others.contains(other))
            .collect()
    };
    let rows: Vec<AnyView> = parts
        .iter()
        .map(|&id| {
            let label = crate::label(end, id);
            let accepted = member("accepted", id.as_str());
            let aside = read.aside.contains(id);
            let wrong = member("contradiction", id.as_str());
            let contested = member("contested", id.as_str());
            let state = match (accepted, aside) {
                (true, _) => "on",
                (false, true) => "aside",
                (false, false) => "open",
            };
            let class = [
                Some(state),
                wrong.then_some("contradiction"),
                contested.then_some("contested"),
                (focused.as_deref() == Some(id.as_str())).then_some("focus"),
            ]
            .into_iter()
            .flatten()
            .collect::<Vec<&str>>()
            .join(" ");
            let (part, year) = (first("part", id), first("year", id));
            let words = read.claims.get(id).map_or_else(String::new, |entry| {
                String::from_utf8_lossy(&entry.statement).into_owned()
            });
            let body = visible(
                words
                    .strip_prefix(&format!("{part} ({year}): "))
                    .unwrap_or(&words),
            );
            let stated = if aside {
                view! { <s>{body}</s> }.into_any()
            } else {
                body.into_any()
            };
            let marks: Vec<AnyView> = [wrong, contested, aside, !accepted && !aside]
                .into_iter()
                .zip(MARKS)
                .filter(|(on, _)| *on)
                .map(|(_, word)| badge(word))
                .collect();
            let among = if wrong { "refuting" } else { "nots" };
            let with: Vec<AnyView> = if aside || wrong {
                partners(id, among)
            } else {
                Vec::new()
            }
            .into_iter()
            .map(|other| {
                let label = crate::label(end, other);
                view! {
                    <a class="ref" href=focus::on(&label) data-claim data-key=other.clone()>
                        {named(other)}
                    </a>
                }
                .into_any()
            })
            .collect();
            let under = (!with.is_empty())
                .then(|| view! { <p class="with">"with "{joined(with, ", ")}</p> });
            view! {
                <li class=class data-key=id.clone()>
                    <h3 class="head">
                        <a class="px" href=focus::on(&label) data-claim>
                            {visible(&part)}
                        </a>
                        <span class="year">{visible(&year)}</span>
                        {marks}
                    </h3>
                    <p class="said">{stated}</p>
                    {under}
                </li>
            }
            .into_any()
        })
        .collect();
    let option = |words: String, href: String, on: bool| -> AnyView {
        let (class, icon, checked) = if on {
            ("on", "◉", "true")
        } else {
            ("", "○", "false")
        };
        view! {
            <a class=class href=href role="radio" aria-checked=checked>
                {mark(icon)}
                {words}
            </a>
        }
        .into_any()
    };
    let own = Toggled {
        aside: BTreeSet::new(),
        restore: BTreeSet::new(),
        ..toggled.clone()
    };
    let none = Toggled {
        aside: BTreeSet::new(),
        restore: set
            .iter()
            .filter(|id| end.claims.contains_key(*id))
            .map(|id| crate::label(end, id))
            .collect(),
        ..toggled.clone()
    };
    let mine = toggled.aside.is_empty() && toggled.restore.is_empty();
    let bare = !mine && read.aside.iter().all(|id| !end.claims.contains_key(id));
    let slid = match (still, bare) {
        (false, _) => toggled,
        (true, true) => &none,
        (true, false) => &own,
    };
    let address = |next: &Toggled, stop: usize| {
        let held = if stop == total {
            String::new()
        } else {
            format!("&at={stop}")
        };
        to(format!(
            "/?view={}{held}{}",
            encode(named_view),
            kept(next)
        ))
    };
    let years: Vec<AnyView> = stops
        .iter()
        .map(|(year, stop)| {
            option(
                year.as_deref()
                    .map_or_else(|| "the log's end".to_owned(), visible),
                address(slid, *stop),
                *stop == at,
            )
        })
        .collect();
    let choices: Vec<AnyView> = [
        ("the view's", address(&own, at), mine),
        ("none", address(&none, at), bare),
    ]
    .into_iter()
    .map(|(words, href, on)| option(words.to_owned(), href, on))
    .collect();
    let aside = READING.words.aside;
    let then = (at < total).then(|| {
        view! {
            <p class="note">
                {format!(
                    "The text after the store's first {at} of {}.",
                    crate::plural(total, READING.words.action),
                )}
            </p>
        }
    });
    let alone = (still && toggled.aside.len() + toggled.restore.len() >= reading::MOST).then(|| {
        view! {
            <p class="note">
                "A written site holds the text at each year in the view's file and with nothing superseded, and at the log's end at each single change that a pane's control makes in the view's file, so no pane of this page draws a control that would make a second."
            </p>
        }
    });
    let off: Vec<AnyView> = read
        .order
        .iter()
        .filter(|id| member("parts", id.as_str()) && values("part", id.as_str()).is_empty())
        .map(|id| {
            view! {
                <li>
                    {badge(status(read, id, None))}
                    {focus::claim(id, &crate::label(end, id))}
                    <span class="said">{said(read, id)}</span>
                </li>
            }
            .into_any()
        })
        .collect();
    let outside = (!off.is_empty()).then(|| {
        view! {
            <h2>{format!("{}s outside the text", capital(READING.words.claim))}</h2>
            <ul class="nots unplaced">{off}</ul>
        }
    });
    view! {
        <section class="law">
            <div class="above">
                <h1>
                    {format!(
                        "{in_force} of {} {}",
                        crate::plural(parts.len(), READING.words.claim),
                        READING.words.accepted,
                    )}
                </h1>
            </div>
            <div class="controls">
                <nav class="choice stops" role="radiogroup" aria-label="year">
                    <span>"year"</span>
                    <span class="options">{years}</span>
                </nav>
                <nav class="choice superseded" role="radiogroup" aria-label=aside>
                    <span>{aside}</span>
                    <span class="options">{choices}</span>
                </nav>
            </div>
            {then}
            {alone}
            <ol class="nots parts">{rows}</ol>
            {outside}
        </section>
    }
    .into_any()
}
