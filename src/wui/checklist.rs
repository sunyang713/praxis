use super::focus::{self, Scene};
use super::part::{Still, badge, joined, mark, said, to, visible};
use super::reading::{self, Reading, Verbs};
use super::theme::{Key, Lane, Rules, Theme, Tile, Vocabulary, capital};
use super::{
    CHANGES, Change, Page, Reply, Served, Toggled, changes, encode, html, kept, now, panel, parsed,
    raw, reader, shell, shown, toggles,
};
use leptos::prelude::*;
use praxis_core::{Action, Reason, View, diff};
use std::collections::BTreeSet;

pub const SETS: [(&str, &str); 5] = [
    ("checklist", "(minus * (image (converse premise) *))"),
    ("clashing", "(intersect checklist contradiction)"),
    ("checked", "(minus (intersect checklist accepted) clashing)"),
    ("crossed-out", "(intersect checklist aside)"),
    ("unchecked", "(minus checklist (union accepted aside))"),
];

const PAGES: usize = 5_000;

const REACH: [(usize, &str); 2] = [
    (
        2,
        "A written site holds the pages within two changes of the view's file, so this page draws no control that would make a third.",
    ),
    (
        1,
        "A written site holds the pages within one change of the view's file, because the pages within two would number more than 5,000, so this page draws no control that would make a second.",
    ),
];

const ALONE: (usize, &str) = (
    0,
    "A written site holds this checklist in the view's file alone, because its pages within one change would number more than 5,000, so this page draws no control.",
);

const LANES: [Lane; 4] = [
    Lane {
        set: "unchecked",
        tone: "",
        icon: "○",
        title: "Unchecked",
        words: "An item that is neither checked nor crossed out: no checker ticked it, and no checked rule concludes it from checked conditions.",
    },
    Lane {
        set: "checked",
        tone: "accepted",
        icon: "✓",
        title: "Checked",
        words: "A checker ticked the item, or a checked rule concludes it from checked conditions, and the item is in no clash.",
    },
    Lane {
        set: "clashing",
        tone: "contradiction",
        icon: "!",
        title: "Clashing",
        words: "The item is checked, and so are an exclusion that names it and every other item that the exclusion names.",
    },
    Lane {
        set: "crossed-out",
        tone: "aside",
        icon: "⊖",
        title: "Crossed out",
        words: "The named view sets the item aside, so the item is not checked in this view.",
    },
];

const READING: Reading = Reading {
    sets: &SETS,
    lanes: &LANES,
    others: &[
        ("aside", ("aside", "⊖", "Crossed out")),
        ("contradiction", ("contradiction", "!", "Clashing")),
        ("accepted", ("accepted", "✓", "Checked")),
        ("not-proved", ("not-proved", "✗", "Not ticked")),
    ],
    otherwise: ("open", "○", "Unchecked"),
    flags: &[("contested", "±", "disputed")],
    stated: &[
        ("Rules that conclude it", "(image (converse conclusion) {})"),
        (
            "A condition of",
            "(intersect (image (converse premise) {}) (image (converse conclusion) *))",
        ),
        (
            "Exclusions that name it",
            "(minus (image (converse premise) {}) (image (converse conclusion) *))",
        ),
    ],
    ruled: &[
        ("Its conditions", "(image premise {})"),
        ("The item it concludes", "(image conclusion {})"),
    ],
    machines: "Checkers",
    verbs: Verbs {
        stated: "{} was listed",
        follows: "{} follows from {}",
        clash: "{} cannot all be checked",
        proved: "the checker {} ticked {}",
        refused: "the checker {} did not tick {}",
    },
    words: Vocabulary {
        claim: "item",
        premise: "condition",
        proposition: "item",
        rule: "rule",
        not: "exclusion",
        machine: "checker",
        key: "account",
        action: "entry",
        sign: "mark",
        aside: "crossed out",
        goals: "aims",
        needed: "required",
        work_left: "outstanding",
        order: "checker order",
        accepted: "checked",
        contradiction: "clash",
        proved: "ticked",
        not_proved: "did not tick",
        listed: "The items that are not crossed out",
        reading: "A checker that reads the source ticks only that the source states an item, not that the item is so. Each item below is the conclusion of a rule whose one condition is the source.",
        level: "At level k, every k items have their k + 1 rules: one for each item, that it is checked when the others are, and one exclusion, that they cannot all be checked.",
    },
    glossary: "The checklist's words, and the word of Praxis that each stands for",
    glossed: &[
        (
            "condition",
            "premise",
            "an item that a rule names as one of its inputs",
        ),
        (
            "rule",
            "claim with premises",
            "its conditions imply the item that it concludes",
        ),
        (
            "exclusion",
            "NOT",
            "a rule with no conclusion: the items it names cannot all be checked",
        ),
        (
            "checker",
            "machine",
            "a program that ticks an item or does not; a person's checker asks that person",
        ),
        (
            "ticked",
            "accept",
            "a checker proved the item: a sign of exit 0 that counts",
        ),
        (
            "did not tick",
            "reject",
            "a checker did not prove the item: a sign of exit 1 that counts",
        ),
        (
            "mark",
            "sign action",
            "one run of a checker on an item, ticked or not, signed by an account",
        ),
        (
            "checked",
            "accepted",
            "ticked, or concluded by a checked rule from checked conditions",
        ),
        (
            "clash",
            "contradiction",
            "an exclusion is checked, and so is every item it names",
        ),
        (
            "disputed",
            "contested",
            "one checker ticked the item and another did not",
        ),
        (
            "crossed out",
            "set aside",
            "the named view sets the item aside, so the item is not checked in this view",
        ),
        (
            "aims",
            "goals",
            "the items that the named view wants checked",
        ),
        (
            "required",
            "needed",
            "an aim, and each rule for a required item with the rule's conditions",
        ),
        (
            "outstanding",
            "work left",
            "required, and neither checked nor crossed out",
        ),
        (
            "checker order",
            "machine order",
            "the checkers that praxis work runs on an outstanding item, the most exact first",
        ),
        (
            "entry",
            "action",
            "one entry of the log: an item or a rule listed, or a mark",
        ),
        (
            "account",
            "key",
            "what signs each entry; its id is the one name of a person, a script, or a session",
        ),
    ],
};

fn status(read: &View, id: &str, _: Option<&str>) -> super::Word {
    reading::status(&READING, read, id)
}

fn told(read: &View, action: &Action, claim: &dyn Fn(&str) -> AnyView) -> (&'static str, AnyView) {
    reading::told(&READING.verbs, read, action, claim)
}

pub const THEME: Theme = Theme {
    name: "checklist",
    tiles: &[
        Tile {
            set: "unchecked",
            icon: "○",
            words: "unchecked",
            term: "unchecked",
        },
        Tile {
            set: "checked",
            icon: "✓",
            words: "checked",
            term: "checked",
        },
        Tile {
            set: "clashing",
            icon: "!",
            words: "clashing",
            term: "clashing",
        },
        Tile {
            set: "contested",
            icon: "±",
            words: "disputed",
            term: "contested",
        },
        Tile {
            set: "crossed-out",
            icon: "⊖",
            words: "crossed out",
            term: "crossed-out",
        },
    ],
    search: "Search the items  ·  press /",
    sheet: include_str!("checklist.css"),
    hint: "No item is in focus. Click an item's number to read it here in full.",
    lanes: &LANES,
    rules: Rules::Lines,
    key: Key {
        marks: &[("k", "", "an item", "An item: a claim with no premises.")],
        focused: "the item in focus",
        lines: &[
            (
                "line accepted",
                "from a checked item to the item that a rule concludes from it",
            ),
            ("line contested", "from a disputed item"),
            ("line contradiction", "from an item in a clash"),
            ("line", "from an item not checked"),
        ],
        how: "click an item to read it · drag to move · pinch to zoom · double-click to see the whole graph",
    },
    changed: [
        "no longer checked",
        "newly in a clash",
        "newly checked",
        "no longer in a clash",
    ],
    unchanged: "No item became checked or stopped being checked at this entry, and no clash began or ended.",
    told,
    words: READING.words,
    status,
    card: |read, id, _| reading::card(&READING, read, id),
    pane: |end, read, scene, asked| reading::pane(&READING, told, end, read, scene, asked),
    glossary: || reading::glossary(&READING),
    page,
};

struct Sheet<'a> {
    read: &'a View,
    before: Option<&'a View>,
    named_view: &'a str,
    toggled: &'a Toggled,
    unchanged: &'a Toggled,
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
        let unchanged = Toggled {
            aside: BTreeSet::new(),
            restore: BTreeSet::new(),
            ..toggled.clone()
        };
        let before = if unchanged == toggled {
            None
        } else {
            Some(now(served, &named_view, &unchanged)?.read)
        };
        let trust = panel(
            served,
            &seen,
            &named_view,
            &toggled,
            &changes(&seen),
            &|other| format!("/?view={}{}", encode(&named_view), kept(other)),
        );
        let read: &View = &seen.read;
        let drawing = checklist(&Sheet {
            read,
            before: before.as_deref(),
            named_view: &named_view,
            toggled: &toggled,
            unchanged: &unchanged,
        });
        let scene = Scene {
            named_view: &named_view,
            keep: &keep,
            me: reader(served).map(|me| me.id.as_str()),
            toggled: &toggled,
        };
        shell(
            served,
            &seen,
            Page {
                class: "list",
                named_view: &named_view,
                search: "",
                keep: &keep,
                toggled: &toggled,
                title: "the checklist".to_owned(),
                body: focus::beside(
                    view! {
                        {trust}
                        {drawing}
                        {(THEME.glossary)()}
                    }
                    .into_any(),
                    asked
                        .as_deref()
                        .map(|asked| (THEME.pane)(read, read, scene, asked)),
                    THEME.hint,
                    ().into_any(),
                ),
                address: &|other| format!("/?view={}", encode(other)),
            },
        )
    }))
}

fn checklist(sheet: &Sheet<'_>) -> AnyView {
    let Sheet {
        read,
        before,
        named_view,
        toggled,
        unchanged,
    } = *sheet;
    let member = |set: &str, id: &str| {
        read.sets
            .get(set)
            .is_some_and(|members| members.contains(id))
    };
    let items: Vec<&String> = read
        .order
        .iter()
        .filter(|id| member("checklist", id.as_str()))
        .collect();
    let checked = items
        .iter()
        .filter(|id| member("accepted", id.as_str()))
        .count();
    let still = use_context::<Still>().is_some();
    let (most, note) = REACH
        .into_iter()
        .find(|(reached, _)| {
            (0..=*reached)
                .map(|taken| {
                    (0..taken).fold(1_usize, |ways, at| {
                        ways.saturating_mul(items.len().saturating_sub(at)) / (at + 1)
                    })
                })
                .sum::<usize>()
                .saturating_mul(read.claims.len() + 1)
                <= PAGES
        })
        .unwrap_or(ALONE);
    let named_q = encode(named_view);
    let named_aside = before.map_or(&read.aside, |before| &before.aside);
    let flipped = |set: &BTreeSet<String>, id: &str, label: &str| -> BTreeSet<String> {
        let rest: BTreeSet<String> = set
            .iter()
            .filter(|entry| crate::named(read, entry).ok().as_deref() != Some(id))
            .cloned()
            .collect();
        if rest.len() == set.len() {
            rest.into_iter().chain([label.to_owned()]).collect()
        } else {
            rest
        }
    };
    let control = |id: &str, label: &str| -> Option<AnyView> {
        let next = if named_aside.contains(id) {
            Toggled {
                restore: flipped(&toggled.restore, id, label),
                ..toggled.clone()
            }
        } else {
            Toggled {
                aside: flipped(&toggled.aside, id, label),
                ..toggled.clone()
            }
        };
        let words = if read.aside.contains(id) {
            "restore"
        } else {
            "cross out"
        };
        (!still || next.aside.len() + next.restore.len() <= most).then(|| {
            view! {
                <a class="pill flip" href=to(format!("/?view={named_q}{}", kept(&next)))>
                    {words}
                </a>
            }
            .into_any()
        })
    };
    let flags = |id: &str| -> Vec<AnyView> {
        [("contradiction", "!", "clashing"), ("contested", "±", "disputed")]
            .into_iter()
            .filter(|(set, ..)| member(set, id))
            .map(badge)
            .collect()
    };
    let derived = |id: &str| -> Option<AnyView> {
        let ways: Vec<AnyView> = read
            .order
            .iter()
            .filter(|rule| member("giving", rule.as_str()))
            .filter_map(|rule| read.claims.get(rule))
            .filter(|entry| entry.conclusion.as_deref() == Some(id))
            .map(|entry| {
                joined(
                    read.order
                        .iter()
                        .filter(|premise| entry.premises.contains(*premise))
                        .map(|premise| focus::claim(premise, &crate::label(read, premise)))
                        .collect(),
                    ", ",
                )
                .into_any()
            })
            .collect();
        (member("accepted", id) && !ways.is_empty()).then(|| {
            view! { <span class="way">"follows from " {joined(ways, "; or from ")}</span> }
                .into_any()
        })
    };
    let row = |id: &String, head: AnyView, foot: Option<AnyView>| -> AnyView {
        let label = crate::label(read, id);
        let on = member("accepted", id.as_str());
        let class = if on { "member on" } else { "member off open" };
        let text = said(read, id);
        let stated = if read.aside.contains(id) {
            view! { <s>{text}</s> }.into_any()
        } else {
            text.into_any()
        };
        view! {
            <li class=class data-key=id.clone()>
                <span class="box">{on.then_some("✓")}</span>
                <span class="what">
                    <span class="head">
                        <a class="px" href=focus::on(&label) data-claim>
                            {label.clone()}
                        </a>
                        {head}
                    </span>
                    <span class="said">{stated}</span>
                    {foot}
                </span>
            </li>
        }
        .into_any()
    };
    let entries: Vec<AnyView> = items
        .iter()
        .map(|&id| {
            let label = crate::label(read, id);
            let head = view! {
                {flags(id.as_str())}
                {control(id.as_str(), &label)}
            }
            .into_any();
            row(id, head, derived(id.as_str()))
        })
        .collect();
    let aims: Vec<AnyView> = read
        .order
        .iter()
        .filter(|id| member("goals", id.as_str()))
        .map(|id| row(id, badge(status(read, id, None)), None))
        .collect();
    let aimed = if aims.is_empty() {
        view! {
            <p class="note">
                {format!("none: the named view {} has no aims", visible(named_view))}
            </p>
        }
        .into_any()
    } else {
        view! { <ul class="nots aims">{aims}</ul> }.into_any()
    };
    let found: Vec<(Change, String)> = before.map_or_else(Vec::new, |before| {
        diff(before, read)
            .into_iter()
            .map(|worse| match worse.reason {
                Reason::NoLongerAccepted => (Change::Lost, worse.claim),
                Reason::Contradiction { .. } => (Change::Broken, worse.claim),
            })
            .chain(
                diff(read, before)
                    .into_iter()
                    .map(|worse| match worse.reason {
                        Reason::NoLongerAccepted => (Change::Gained, worse.claim),
                        Reason::Contradiction { .. } => (Change::Mended, worse.claim),
                    }),
            )
            .collect()
    });
    let lists: Vec<AnyView> = CHANGES
        .iter()
        .zip(THEME.changed)
        .filter_map(|((change, class, icon), words)| {
            let these: Vec<&String> = items
                .iter()
                .copied()
                .filter(|id| {
                    found
                        .iter()
                        .any(|(other, claim)| other == change && claim == *id)
                })
                .collect();
            (!these.is_empty()).then(|| {
                let rows: Vec<AnyView> = these
                    .iter()
                    .map(|id| {
                        let label = crate::label(read, id);
                        view! {
                            <li>
                                <a href=focus::on(&label) data-claim data-key=(*id).clone()>
                                    <b class="px">{label.clone()}</b>
                                    {format!(" {}", said(read, id))}
                                </a>
                            </li>
                        }
                        .into_any()
                    })
                    .collect();
                view! {
                    <h4>
                        <span class=format!("badge {class}")>
                            {mark(icon)}
                            {format!("{} {words}", these.len())}
                        </span>
                    </h4>
                    <ul class=format!("changes {class}")>{rows}</ul>
                }
                .into_any()
            })
        })
        .collect();
    let resolved = |set: &BTreeSet<String>| -> BTreeSet<String> {
        set.iter()
            .filter_map(|entry| crate::named(read, entry).ok())
            .collect()
    };
    let moves: Vec<String> = [("crosses out", &toggled.aside), ("restores", &toggled.restore)]
        .into_iter()
        .filter(|(_, set)| !set.is_empty())
        .map(|(verb, set)| format!("{verb} {}", crate::labels(read, &resolved(set))))
        .collect();
    let tally = before.map(|_| {
        let effect = if lists.is_empty() {
            "The change makes no item worse or better than the same address without it."
        } else {
            "Against the same address without it, the change makes these items worse and better:"
        };
        view! {
            <section class="tally">
                <p class="summary">{format!("This page {}. {effect}", moves.join(" and "))}</p>
                {lists}
                <div class="pills">
                    <a class="pill reset" href=to(format!("/?view={named_q}{}", kept(unchanged)))>
                        {format!(
                            "back to the items that the named view {} crosses out",
                            visible(named_view),
                        )}
                    </a>
                </div>
            </section>
        }
    });
    let full = (still && toggled.aside.len() + toggled.restore.len() >= most)
        .then(|| view! { <p class="note">{note}</p> });
    view! {
        <section class="checklist">
            <div class="above">
                <h1>
                    {format!(
                        "{checked} of {} checked",
                        crate::plural(items.len(), READING.words.claim),
                    )}
                </h1>
            </div>
            {tally}
            {full}
            <h2>{capital(READING.words.goals)}</h2>
            {aimed}
            <h2>{format!("{}s", capital(READING.words.claim))}</h2>
            <ul class="nots entries">{entries}</ul>
        </section>
    }
    .into_any()
}
