use super::focus::{self, Scene};
use super::part::{Still, badge, joined, to, visible};
use super::theme::{Theme, Vocabulary};
use super::{
    Page, RAW, Reply, Served, Toggled, WORDS, Word, changes, encode, html, kept, now, panel, parsed,
    raw, reader, shell, shown, toggles,
};
use leptos::prelude::*;
use praxis_core::{Exit, Type, View};
use std::collections::{BTreeMap, BTreeSet};

const GLOSSED: [(&str, &str, &str); 10] = [
    (
        "statement",
        "claim without premises",
        "a claim that consists of bytes in some language, in SPEC's own word",
    ),
    (
        "step",
        "claim with premises",
        "premises and the statement that they imply",
    ),
    (
        "school",
        "machine",
        "a machine that signed a statement; a machine that signed none keeps its trust under the row's controls",
    ),
    (
        "trusted",
        "trust",
        "the page's view counts the school's signs; drop= and add= in the address change the trust of that page alone",
    ),
    ("proved by", "accept", "a sign of exit 0 that counts"),
    ("not proved by", "reject", "a sign of exit 1 that counts"),
    (
        "derived",
        "derived",
        "the conclusion of an accepted step whose premises are all accepted",
    ),
    (
        "contested",
        "contested",
        "one trusted school proved the statement, and another did not",
    ),
    (
        "in a contradiction",
        "contradiction",
        "an accepted NOT names the statement, and each premise of the NOT is accepted",
    ),
    (
        "set aside",
        "set aside",
        "the named view sets the statement aside, so it is not accepted in this view",
    ),
];

pub const THEME: Theme = Theme {
    name: "schools",
    tiles: RAW.tiles,
    search: "Search the statements, or write a query  ·  press /",
    sheet: include_str!("schools.css"),
    hint: "No claim is in focus. Click a statement to read it here in full.",
    lanes: RAW.lanes,
    rules: RAW.rules,
    key: RAW.key,
    changed: RAW.changed,
    unchanged: RAW.unchanged,
    told: RAW.told,
    words: Vocabulary {
        claim: "statement",
        rule: "step",
        listed: "The statements that the named view does not set aside",
        ..RAW.words
    },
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
            <summary>"The argument's words, and the word of Praxis that each stands for"</summary>
            <dl class="glossary">{words}</dl>
        </details>
    }
    .into_any()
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
    trusted: &'a BTreeSet<String>,
    asked: Option<&'a str>,
    named_view: &'a str,
    toggled: &'a Toggled,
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
        let trust = panel(
            served,
            &seen,
            &named_view,
            &toggled,
            &changes(&seen),
            &|other| format!("/?view={}{}", encode(&named_view), kept(other)),
        );
        let read: &View = &seen.read;
        let drawing = argument(&Sheet {
            read,
            trusted: &seen.trusted.machines,
            asked: asked.as_deref(),
            named_view: &named_view,
            toggled: &toggled,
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
                title: "the argument".to_owned(),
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

fn argument(sheet: &Sheet<'_>) -> AnyView {
    let Sheet {
        read,
        trusted,
        asked,
        named_view,
        toggled,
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
    let statements: Vec<&String> = read
        .order
        .iter()
        .filter(|id| stated(id.as_str()))
        .collect();
    let signed: BTreeSet<(&String, &String, bool)> = read
        .actions
        .iter()
        .filter_map(|action| match &action.r#type {
            Type::Sign {
                claim,
                machine,
                exit,
            } if stated(claim.as_str()) => Some((machine, claim, *exit == Exit::Proved)),
            Type::Sign { .. } | Type::Claim { .. } => None,
        })
        .collect();
    let first: BTreeMap<&String, usize> = read
        .actions
        .iter()
        .enumerate()
        .rev()
        .filter_map(|(at, action)| match &action.r#type {
            Type::Sign { claim, machine, .. } if stated(claim.as_str()) => Some((machine, at)),
            Type::Sign { .. } | Type::Claim { .. } => None,
        })
        .collect();
    let schools: Vec<&String> = first
        .into_iter()
        .map(|(machine, at)| (at, machine))
        .collect::<BTreeMap<usize, &String>>()
        .into_values()
        .collect();
    let machined = |machine: &str| format!("machine:{machine}");
    let entries: BTreeSet<String> = schools
        .iter()
        .map(|school| machined(school.as_str()))
        .collect();
    let on: BTreeSet<&String> = schools
        .iter()
        .copied()
        .filter(|school| read.machines.contains(*school))
        .collect();
    let held: BTreeSet<&String> = schools
        .iter()
        .copied()
        .filter(|school| trusted.contains(*school))
        .collect();
    let others = |set: &BTreeSet<String>| -> BTreeSet<String> {
        set.iter()
            .filter(|named| !entries.contains(*named))
            .cloned()
            .collect()
    };
    let toward = |wanted: &BTreeSet<&String>| -> Toggled {
        Toggled {
            drop: others(&toggled.drop)
                .into_iter()
                .chain(
                    held.iter()
                        .filter(|school| !wanted.contains(*school))
                        .map(|school| machined(school.as_str())),
                )
                .collect(),
            add: others(&toggled.add)
                .into_iter()
                .chain(
                    schools
                        .iter()
                        .filter(|school| !held.contains(*school) && wanted.contains(*school))
                        .map(|school| machined(school.as_str())),
                )
                .collect(),
            ..toggled.clone()
        }
    };
    let still = use_context::<Still>().is_some();
    let written: Vec<BTreeSet<&String>> = std::iter::once(held.clone())
        .chain(held.iter().map(|dropped| {
            held.iter()
                .copied()
                .filter(|school| school != dropped)
                .collect::<BTreeSet<&String>>()
        }))
        .chain(schools.iter().map(|school| BTreeSet::from([*school])))
        .collect();
    let named_q = encode(named_view);
    let control = |words: &'static str, wanted: &BTreeSet<&String>| -> (bool, AnyView) {
        let unwritten = still && !written.contains(wanted);
        if *wanted == on || unwritten {
            (
                unwritten,
                view! { <span class="unlinked">{words}</span> }.into_any(),
            )
        } else {
            (
                false,
                view! {
                    <a class="pill" href=to(format!("/?view={named_q}{}", kept(&toward(wanted))))>
                        {words}
                    </a>
                }
                .into_any(),
            )
        }
    };
    let labelled = |school: &String, proved: bool| -> Vec<String> {
        read.order
            .iter()
            .filter(|claim| signed.contains(&(school, *claim, proved)))
            .map(|claim| crate::label(read, claim))
            .collect()
    };
    let rows: Vec<(bool, AnyView)> = schools
        .iter()
        .map(|&school| {
            let trusting = on.contains(&school);
            let flipped: BTreeSet<&String> = if trusting {
                on.iter().copied().filter(|other| *other != school).collect()
            } else {
                on.iter().copied().chain([school]).collect()
            };
            let (away, flip) = control(if trusting { "drop" } else { "add" }, &flipped);
            let (alone, only) = control("only", &BTreeSet::from([school]));
            let notes = [
                ("proved", labelled(school, true)),
                ("did not prove", labelled(school, false)),
            ]
            .into_iter()
            .filter(|(_, labels)| !labels.is_empty())
            .map(|(verb, labels)| format!("{verb} {}", labels.join(", ")))
            .collect::<Vec<String>>()
            .join(" · ");
            let (class, mark, standing) = if trusting {
                ("member on", Some("✓"), " · trusted")
            } else {
                ("member off", None, " · not trusted")
            };
            (
                away || alone,
                view! {
                    <li class=class data-machine=school.clone()>
                        <span class="box">{mark}</span>
                        <span class="what">
                            <span class="head">
                                <span>"school "<code>{crate::abbrev(school)}</code>{standing}</span>
                                {flip}
                                {only}
                            </span>
                            <span class="note">{notes}</span>
                        </span>
                    </li>
                }
                .into_any(),
            )
        })
        .collect();
    let unwritten = rows.iter().any(|(far, _)| *far);
    let members: Vec<AnyView> = rows.into_iter().map(|(_, row)| row).collect();
    let unchanged = Toggled {
        drop: BTreeSet::new(),
        add: BTreeSet::new(),
        ..toggled.clone()
    };
    let reset = (unchanged != *toggled).then(|| {
        view! {
            <p class="pills">
                <a class="pill reset" href=to(format!("/?view={named_q}{}", kept(&unchanged)))>
                    "the view's trust"
                </a>
            </p>
        }
    });
    let empty = schools.is_empty().then(|| {
        view! {
            <p class="note">
                "No machine signed a statement of this store, so the store has no school."
            </p>
        }
    });
    let note = unwritten.then(|| {
        view! {
            <p class="note">
                "A written site holds the argument in the view's file, with each school that the view's file trusts dropped, and with each school alone, so a control that would reach another trust is drawn without a link."
            </p>
        }
    });
    let accepted = statements
        .iter()
        .filter(|id| member("accepted", id.as_str()))
        .count();
    let wrong = statements
        .iter()
        .filter(|id| member("contradiction", id.as_str()))
        .count();
    let heading = format!(
        "{} of {} trusted, {accepted} of {} accepted, {} in a contradiction",
        on.len(),
        crate::plural(schools.len(), "school"),
        crate::plural(statements.len(), THEME.words.claim),
        if wrong == 0 {
            "none".to_owned()
        } else {
            wrong.to_string()
        },
    );
    let focused = asked.and_then(|asked| crate::named(read, asked).ok());
    let link = |id: &String| focus::claim(id, &crate::label(read, id));
    let items: Vec<AnyView> = statements
        .iter()
        .map(|&id| {
            let label = crate::label(read, id);
            let accepted = member("accepted", id.as_str());
            let aside = read.aside.contains(id);
            let wrong = member("contradiction", id.as_str());
            let contested = member("contested", id.as_str());
            let (state, word): (&str, Word) = match (accepted, aside) {
                (true, _) => ("on", WORDS[2]),
                (false, true) => ("aside", WORDS[4]),
                (false, false) => ("open", WORDS[3]),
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
            let marks: Vec<AnyView> = [(true, word), (wrong, WORDS[0]), (contested, WORDS[1])]
                .into_iter()
                .filter(|(present, _)| *present)
                .map(|(_, word)| badge(word))
                .collect();
            let words = read.claims.get(id).map_or_else(String::new, |entry| {
                visible(&String::from_utf8_lossy(&entry.statement))
            });
            let text = if aside {
                view! { <s>{words}</s> }.into_any()
            } else {
                words.into_any()
            };
            let by = |pairs: &BTreeSet<(String, String)>| -> Vec<AnyView> {
                schools
                    .iter()
                    .filter(|school| pairs.contains(&(id.clone(), (**school).clone())))
                    .map(|school| view! { <code>{crate::abbrev(school)}</code> }.into_any())
                    .collect()
            };
            let proved = by(&read.accept);
            let unproved = proved.is_empty();
            let signers: Vec<AnyView> = [("proved by ", proved), ("not proved by ", by(&read.reject))]
                .into_iter()
                .filter(|(_, who)| !who.is_empty())
                .map(|(verb, who)| {
                    view! {
                        {verb}
                        {and(who)}
                    }
                    .into_any()
                })
                .collect();
            let schooled = (accepted && !signers.is_empty())
                .then(|| view! { <p class="why">{joined(signers, "; ")}</p> });
            let steps: Vec<AnyView> = read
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
            let derived = (accepted && unproved && !steps.is_empty())
                .then(|| view! { <p class="why">{joined(steps, "; ")}</p> });
            let sharing: BTreeSet<&String> = read
                .order
                .iter()
                .filter(|not| member("refuting", not.as_str()))
                .filter_map(|not| read.claims.get(not.as_str()))
                .filter(|entry| entry.premises.contains(id))
                .flat_map(|entry| entry.premises.iter())
                .filter(|other| *other != id)
                .collect();
            let partners: Vec<AnyView> = read
                .order
                .iter()
                .filter(|other| sharing.contains(other))
                .map(&link)
                .collect();
            let with = (wrong && !partners.is_empty()).then(|| {
                view! { <p class="with">"in a contradiction with "{and(partners)}</p> }
            });
            view! {
                <li class=class data-key=id.clone()>
                    <span class="head">
                        <a class="px" href=focus::on(&label) data-claim>
                            {label.clone()}
                        </a>
                        {marks}
                    </span>
                    <p class="said">{text}</p>
                    {schooled}
                    {derived}
                    {with}
                </li>
            }
            .into_any()
        })
        .collect();
    view! {
        <section class="argued">
            <nav class="schools" aria-label="schools">
                <ul class="members">{members}</ul>
                {reset}
            </nav>
            {empty}
            {note}
            <div class="above">
                <h1>{heading}</h1>
            </div>
            <ol class="nots statements">{items}</ol>
        </section>
    }
    .into_any()
}
