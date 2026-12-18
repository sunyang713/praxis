use super::focus::{self, Scene};
use super::part::{Still, badge, joined, said, to, visible};
use super::reading;
use super::theme::Theme;
use super::{
    Page, RAW, Reply, Served, Toggled, WORDS, Word, changes, encode, html, kept, now, panel, parsed,
    raw, reader, shell, shown, toggles,
};
use leptos::prelude::*;
use praxis_core::View;
use std::collections::BTreeSet;

const MOST: usize = 64;

const GLOSSED: [(&str, &str, &str); 10] = [
    (
        "part",
        "claim without premises",
        "a statement that the relation slot names, drawn as a card in the column of its slot",
    ),
    (
        "slot",
        "named relation",
        "the SLOT that the kit for parts of a design reads in a statement of the form \"The SLOT is the OPTION: MASS g, COST dollars.\", or the same with \"are\" for \"is\"",
    ),
    (
        "option, mass, cost",
        "named relations",
        "the OPTION and the two numbers that the kit for parts of a design reads in the same statement",
    ),
    (
        "design",
        "set aside",
        "the view that sets aside every part but one in each slot",
    ),
    (
        "choose",
        "set aside",
        "restores a part and sets aside every other part of its slot, by restore= and aside= in the address",
    ),
    (
        "filled",
        "accepted",
        "a slot is filled when one of its parts is accepted",
    ),
    (
        "limit",
        "claim without premises",
        "a claim without premises that is no part and shares a NOT with a part",
    ),
    (
        "reached",
        "accepted",
        "a goal of the view is reached when it is accepted",
    ),
    ("faint", "set aside", "the view sets the part aside"),
    (
        "in a contradiction",
        "contradiction",
        "an accepted NOT names the statement, and each premise of the NOT is accepted",
    ),
];

pub const THEME: Theme = Theme {
    name: "design",
    tiles: RAW.tiles,
    search: RAW.search,
    sheet: include_str!("design.css"),
    hint: "No claim is in focus. Click a part, a limit, or a goal to read it here in full.",
    lanes: RAW.lanes,
    rules: RAW.rules,
    key: RAW.key,
    changed: RAW.changed,
    unchanged: RAW.unchanged,
    told: RAW.told,
    words: RAW.words,
    status: RAW.status,
    card: RAW.card,
    pane: RAW.pane,
    glossary,
    page,
};

fn glossary() -> AnyView {
    let words: Vec<AnyView> = GLOSSED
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
            <summary>"The board's words, and the word of Praxis that each stands for"</summary>
            <dl class="glossary">{words}</dl>
        </details>
    }
    .into_any()
}

struct Part {
    id: String,
    slot: String,
    option: String,
    mass: String,
    cost: String,
}

fn first<'a>(read: &'a View, name: &str, id: &str) -> Option<&'a String> {
    read.relation(name)?
        .range((id.to_owned(), String::new())..)
        .take_while(|(of, _)| of.as_str() == id)
        .map(|(_, value)| value)
        .next()
}

fn parts(read: &View) -> Vec<Part> {
    read.order
        .iter()
        .filter_map(|id| {
            let [slot, option, mass, cost] =
                crate::designs::NAMES.map(|name| first(read, name, id).cloned());
            Some(Part {
                id: id.clone(),
                slot: slot?,
                option: option?,
                mass: mass?,
                cost: cost?,
            })
        })
        .collect()
}

fn and(items: Vec<AnyView>) -> Vec<AnyView> {
    let last = items.len().saturating_sub(1);
    items
        .into_iter()
        .enumerate()
        .map(|(at, item)| {
            let mark = match (at, at == last) {
                (0, _) => None,
                (_, true) => Some(" and "),
                (_, false) => Some(", "),
            };
            view! {
                {mark}
                {item}
            }
            .into_any()
        })
        .collect()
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

struct Sheet<'a> {
    read: &'a View,
    named_aside: &'a BTreeSet<String>,
    focused: Option<&'a str>,
    named_view: &'a str,
    toggled: &'a Toggled,
    unchanged: &'a Toggled,
    still: bool,
}

fn listed(served: &Served, params: &[(String, String)]) -> Reply {
    let param = |name: &str| {
        params
            .iter()
            .find(|(named, _)| named == name)
            .map(|(_, value)| value.clone())
            .filter(|value| !value.is_empty())
    };
    let named_view = param("view")
        .filter(|named| !named.contains('/'))
        .unwrap_or_else(|| shown(&served.view));
    let toggled = toggles(params);
    let keep = kept(&toggled);
    let asked = param("focus");
    let still = use_context::<Still>();
    still.iter().for_each(|still| {
        provide_context(Still {
            shift: String::new(),
            ..still.clone()
        });
    });
    html(now(served, &named_view, &toggled).and_then(|seen| {
        let unchanged = Toggled {
            aside: BTreeSet::new(),
            restore: BTreeSet::new(),
            ..toggled.clone()
        };
        let filed = if unchanged == toggled {
            None
        } else {
            Some(now(served, &named_view, &unchanged)?)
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
        let focused = asked
            .as_deref()
            .and_then(|asked| crate::named(read, asked).ok());
        let drawing = board(&Sheet {
            read,
            named_aside: filed
                .as_ref()
                .map_or(&seen.trusted.aside, |filed| &filed.trusted.aside),
            focused: focused.as_deref(),
            named_view: &named_view,
            toggled: &toggled,
            unchanged: &unchanged,
            still: still.is_some(),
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
                title: "the board".to_owned(),
                body: focus::beside(
                    view! {
                        {trust}
                        {drawing}
                        {glossary()}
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

fn board(sheet: &Sheet<'_>) -> AnyView {
    let Sheet {
        read,
        named_aside,
        focused,
        named_view,
        toggled,
        unchanged,
        still,
    } = *sheet;
    let member = |set: &str, id: &str| {
        read.sets
            .get(set)
            .is_some_and(|members| members.contains(id))
    };
    let stated = |id: &str| {
        read.claims
            .get(id)
            .is_some_and(|entry| entry.premises.is_empty())
    };
    let found = parts(read);
    let ids: BTreeSet<&str> = found.iter().map(|part| part.id.as_str()).collect();
    let names: Vec<&str> = found.iter().fold(Vec::new(), |names: Vec<&str>, part| {
        if names.contains(&part.slot.as_str()) {
            names
        } else {
            names.into_iter().chain([part.slot.as_str()]).collect()
        }
    });
    let slots: Vec<(&str, Vec<&Part>)> = names
        .into_iter()
        .map(|name| (name, found.iter().filter(|part| part.slot == name).collect()))
        .collect();
    let nots: Vec<&BTreeSet<String>> = read
        .claims
        .values()
        .filter(|entry| !entry.premises.is_empty() && entry.conclusion.is_none())
        .map(|entry| &entry.premises)
        .collect();
    let limits: Vec<&String> = read
        .order
        .iter()
        .filter(|id| {
            stated(id.as_str())
                && !ids.contains(id.as_str())
                && nots.iter().any(|premises| {
                    premises.contains(id.as_str())
                        && premises
                            .iter()
                            .any(|premise| ids.contains(premise.as_str()))
                })
        })
        .collect();
    let goals: Vec<&String> = read
        .order
        .iter()
        .filter(|id| member("goals", id.as_str()))
        .collect();
    let placed: BTreeSet<&str> = ids
        .iter()
        .copied()
        .chain(limits.iter().map(|id| id.as_str()))
        .chain(goals.iter().map(|id| id.as_str()))
        .collect();
    let outside: Vec<&String> = read
        .order
        .iter()
        .filter(|id| stated(id.as_str()) && !placed.contains(id.as_str()))
        .collect();
    let states = slots.iter().fold(1_usize, |boards, (_, members)| {
        let open = members
            .iter()
            .filter(|part| !named_aside.contains(&part.id))
            .count();
        boards.saturating_mul(members.len() + usize::from(open != 1))
    });
    let boards = limits
        .iter()
        .fold(states, |boards, _| boards.saturating_mul(2));
    let whole = boards <= MOST;
    let changed = !toggled.aside.is_empty() || !toggled.restore.is_empty();
    let named_q = encode(named_view);
    let control = |words: &'static str, next: &Toggled| -> AnyView {
        let home = next.aside.is_empty() && next.restore.is_empty();
        if !still || whole || !changed || home {
            view! {
                <a class="pill flip" href=to(format!("/?view={named_q}{}", kept(next)))>
                    {words}
                </a>
            }
            .into_any()
        } else {
            view! { <span class="unlinked">{words}</span> }.into_any()
        }
    };
    let flip =
        |next: Toggled, id: &str| reading::flipped(read, read, &next, id, &crate::label(read, id));
    let standing = |id: &str| -> (Vec<&'static str>, Vec<AnyView>) {
        let (state, word): (&'static str, Word) =
            match (member("accepted", id), read.aside.contains(id)) {
                (true, _) => ("on", WORDS[2]),
                (false, true) => ("aside", WORDS[4]),
                (false, false) => ("open", WORDS[3]),
            };
        let wrong = member("contradiction", id);
        let contested = member("contested", id);
        (
            [
                Some(state),
                wrong.then_some("contradiction"),
                contested.then_some("contested"),
            ]
            .into_iter()
            .flatten()
            .collect(),
            [(true, word), (wrong, WORDS[0]), (contested, WORDS[1])]
                .into_iter()
                .filter(|(on, _)| *on)
                .map(|(_, word)| badge(word))
                .collect(),
        )
    };
    let classes = |id: &str, more: Vec<&'static str>| -> (String, Vec<AnyView>) {
        let (named, marks) = standing(id);
        (
            more.into_iter()
                .chain(named)
                .chain((focused == Some(id)).then_some("focus"))
                .collect::<Vec<&str>>()
                .join(" "),
            marks,
        )
    };
    let link = |id: &String| focus::claim(id, &crate::label(read, id));
    let struck = |id: &str| -> AnyView {
        let words = said(read, id);
        if read.aside.contains(id) {
            view! { <s>{words}</s> }.into_any()
        } else {
            words.into_any()
        }
    };
    let card = |part: &Part, members: &[&Part], open: usize| -> AnyView {
        let id = part.id.as_str();
        let aside = read.aside.contains(id);
        let (class, marks) = classes(
            id,
            std::iter::once("card")
                .chain(aside.then_some("faint"))
                .collect(),
        );
        let label = crate::label(read, id);
        let choose = (aside || open > 1).then(|| {
            let next = members
                .iter()
                .filter(|other| read.aside.contains(&other.id) == (other.id == part.id))
                .fold(toggled.clone(), |next, other| flip(next, &other.id));
            control("choose", &next)
        });
        view! {
            <li class=class data-key=part.id.clone()>
                <span class="head">
                    <a class="px" href=focus::on(&label) data-claim>
                        {label.clone()}
                    </a>
                    {marks}
                </span>
                <a class="option" href=focus::on(&label) data-claim>
                    {visible(&part.option)}
                </a>
                <span class="numbers">{format!("{} g, {} dollars", part.mass, part.cost)}</span>
                {choose}
            </li>
        }
        .into_any()
    };
    let columns: Vec<AnyView> = slots
        .iter()
        .map(|(name, members)| {
            let open = members
                .iter()
                .filter(|part| !read.aside.contains(&part.id))
                .count();
            let cards: Vec<AnyView> = members
                .iter()
                .map(|part| card(part, members, open))
                .collect();
            view! {
                <section class="slot">
                    <h2>{visible(name)}</h2>
                    <ul class="nots parts">{cards}</ul>
                </section>
            }
            .into_any()
        })
        .collect();
    let row = |id: &String, pill: Option<AnyView>, foot: Option<AnyView>| -> AnyView {
        let (class, marks) = classes(id, Vec::new());
        let label = crate::label(read, id);
        view! {
            <li class=class data-key=id.clone()>
                <span class="head">
                    <a class="px" href=focus::on(&label) data-claim>
                        {label.clone()}
                    </a>
                    {marks}
                    {pill}
                </span>
                <span class="said">{struck(id)}</span>
                {foot}
            </li>
        }
        .into_any()
    };
    let limited: Vec<AnyView> = limits
        .iter()
        .map(|&id| {
            let sharing: BTreeSet<&String> = read
                .claims
                .iter()
                .filter(|(not, entry)| {
                    member("refuting", not.as_str()) && entry.premises.contains(id)
                })
                .flat_map(|(_, entry)| entry.premises.iter())
                .filter(|other| *other != id && ids.contains(other.as_str()))
                .collect();
            let partners: Vec<AnyView> = read
                .order
                .iter()
                .filter(|other| sharing.contains(other))
                .map(&link)
                .collect();
            let with = (member("contradiction", id) && !partners.is_empty()).then(|| {
                view! { <p class="with">"in a contradiction with "{and(partners)}</p> }.into_any()
            });
            let words = if read.aside.contains(id) {
                "restore"
            } else {
                "set aside"
            };
            row(id, Some(control(words, &flip(toggled.clone(), id))), with)
        })
        .collect();
    let aimed: Vec<AnyView> = goals
        .iter()
        .map(|&id| {
            let ways: Vec<AnyView> = read
                .order
                .iter()
                .filter(|step| member("giving", step.as_str()))
                .filter_map(|step| read.claims.get(step.as_str()).map(|entry| (step, entry)))
                .filter(|(_, entry)| entry.conclusion.as_deref() == Some(id.as_str()))
                .map(|(step, entry)| {
                    let premises: Vec<AnyView> = read
                        .order
                        .iter()
                        .filter(|premise| entry.premises.contains(*premise))
                        .map(&link)
                        .collect();
                    view! {
                        "derived by "
                        {link(step)}
                        " from "
                        {and(premises)}
                    }
                    .into_any()
                })
                .collect();
            let why = (member("accepted", id) && !ways.is_empty())
                .then(|| view! { <p class="why">{joined(ways, "; ")}</p> }.into_any());
            row(id, None, why)
        })
        .collect();
    let others: Vec<AnyView> = outside.iter().map(|&id| row(id, None, None)).collect();
    let filled = slots
        .iter()
        .filter(|(_, members)| members.iter().any(|part| member("accepted", &part.id)))
        .count();
    let reached = goals
        .iter()
        .filter(|id| member("accepted", id.as_str()))
        .count();
    let wrong = read.sets.get("contradiction").map_or(0, BTreeSet::len);
    let heading = format!(
        "{filled} of {} filled, {reached} of {} reached, {}",
        crate::plural(slots.len(), "slot"),
        crate::plural(goals.len(), "goal"),
        match wrong {
            0 => "no statement in a contradiction".to_owned(),
            1 => "1 statement in a contradiction".to_owned(),
            many => format!("{many} statements in a contradiction"),
        },
    );
    let notes: Vec<AnyView> = [
        (
            found.is_empty(),
            "No statement of this store has the form \"The SLOT is the OPTION: MASS g, COST dollars.\", so the board has no column.",
        ),
        (
            still && changed,
            "A written site holds the pane of each claim in the view's file alone, so the right pane beside this board shows a claim as the view's file reads it.",
        ),
        (
            still && changed && !whole,
            "A written site holds this board in the view's file and at each single control, because the boards of every choice of parts and limits would number more than 64, so a control here that would make a second change is drawn without a link.",
        ),
    ]
    .into_iter()
    .filter(|(on, _)| *on)
    .map(|(_, words)| view! { <p class="note">{words}</p> }.into_any())
    .collect();
    let quoted = format!("“{}”", visible(named_view));
    let back = if changed {
        view! {
            <p class="pills">
                <a class="pill reset" href=to(format!("/?view={named_q}{}", kept(unchanged)))>
                    {format!("back to the claims that the named view {quoted} sets aside")}
                </a>
            </p>
        }
        .into_any()
    } else {
        view! {
            <p class="note">
                {format!("The board reads the claims that the named view {quoted} sets aside.")}
            </p>
        }
        .into_any()
    };
    let limits_drawn = if limited.is_empty() {
        view! { <p class="note">"No claim without premises shares a NOT with a part."</p> }
            .into_any()
    } else {
        view! { <ul class="nots limits">{limited}</ul> }.into_any()
    };
    let goals_drawn = if aimed.is_empty() {
        view! { <p class="note">{format!("The named view {quoted} has no goal.")}</p> }.into_any()
    } else {
        view! { <ul class="nots goals">{aimed}</ul> }.into_any()
    };
    let unplaced = (!others.is_empty()).then(|| {
        view! {
            <h2>"Claims without premises outside the board"</h2>
            <ul class="nots unplaced">{others}</ul>
        }
    });
    view! {
        <section class="design">
            <div class="above">
                <h1>{heading}</h1>
            </div>
            {notes}
            {back}
            <div class="slots">{columns}</div>
            <h2>"Limits"</h2>
            {limits_drawn}
            <h2>"Goals"</h2>
            {goals_drawn}
            {unplaced}
        </section>
    }
    .into_any()
}
