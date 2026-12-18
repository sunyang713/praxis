use super::focus::{self, Scene};
use super::part::{Still, badge, joined, mark, said, to, visible};
use super::theme::{Lane, Told, Vocabulary};
use super::{Toggled, Word, encode, kept};
use leptos::prelude::*;
use praxis_core::{Action, Exit, Term, Type, View, query};
use std::collections::BTreeSet;
use std::error::Error;

pub struct Verbs {
    pub stated: &'static str,
    pub follows: &'static str,
    pub clash: &'static str,
    pub proved: &'static str,
    pub refused: &'static str,
}

pub struct Reading {
    pub sets: &'static [(&'static str, &'static str)],
    pub lanes: &'static [Lane],
    pub others: &'static [(&'static str, Word)],
    pub otherwise: Word,
    pub flags: &'static [Word],
    pub stated: &'static [(&'static str, &'static str)],
    pub ruled: &'static [(&'static str, &'static str)],
    pub machines: &'static str,
    pub verbs: Verbs,
    pub words: Vocabulary,
    pub glossary: &'static str,
    pub glossed: &'static [(&'static str, &'static str, &'static str)],
}

static NONE: BTreeSet<String> = BTreeSet::new();

pub const MOST: usize = 1;

fn set<'a>(read: &'a View, name: &str) -> &'a BTreeSet<String> {
    read.sets.get(name).unwrap_or(&NONE)
}

fn filled(template: &'static str, parts: Vec<AnyView>) -> AnyView {
    template
        .split("{}")
        .zip(
            parts
                .into_iter()
                .map(Some)
                .chain(std::iter::repeat_with(|| None)),
        )
        .flat_map(|(piece, part)| std::iter::once(piece.into_any()).chain(part))
        .collect::<Vec<AnyView>>()
        .into_any()
}

fn ordered<'a>(read: &'a View, among: &BTreeSet<String>) -> Vec<&'a String> {
    read.order.iter().filter(|id| among.contains(*id)).collect()
}

pub fn status(reading: &Reading, read: &View, id: &str) -> Word {
    reading
        .lanes
        .iter()
        .find(|lane| set(read, lane.set).contains(id))
        .map_or_else(
            || {
                reading
                    .others
                    .iter()
                    .find_map(|(name, word)| set(read, name).contains(id).then_some(*word))
                    .unwrap_or(reading.otherwise)
            },
            |lane| (lane.tone, lane.icon, lane.title),
        )
}

fn flags(reading: &Reading, read: &View, id: &str) -> Vec<AnyView> {
    reading
        .flags
        .iter()
        .filter(|(name, ..)| set(read, name).contains(id))
        .map(|word| badge(*word))
        .collect()
}

pub fn told(
    verbs: &Verbs,
    read: &View,
    action: &Action,
    claim: &dyn Fn(&str) -> AnyView,
) -> (&'static str, AnyView) {
    let machine = |id: &str| view! { <code>{crate::abbrev(id)}</code> }.into_any();
    let all =
        |ids: Vec<&String>| joined(ids.into_iter().map(|id| claim(id)).collect(), ", ").into_any();
    match &action.r#type {
        Type::Claim { claim: id } => match read.claims.get(id) {
            Some(entry) if !entry.premises.is_empty() => match &entry.conclusion {
                Some(conclusion) => (
                    "✎",
                    filled(
                        verbs.follows,
                        vec![claim(conclusion), all(ordered(read, &entry.premises))],
                    ),
                ),
                None => (
                    "⊥",
                    filled(verbs.clash, vec![all(ordered(read, &entry.premises))]),
                ),
            },
            Some(_) | None => ("✎", filled(verbs.stated, vec![claim(id)])),
        },
        Type::Sign {
            claim: id,
            machine: by,
            exit: Exit::Proved,
        } => ("✓", filled(verbs.proved, vec![machine(by), claim(id)])),
        Type::Sign {
            claim: id,
            machine: by,
            exit: Exit::NotProved,
        } => ("✗", filled(verbs.refused, vec![machine(by), claim(id)])),
    }
}

pub fn card(reading: &Reading, read: &View, id: &str) -> AnyView {
    let label = crate::label(read, id);
    view! {
        <article class="job" data-key=id.to_owned()>
            <div class="head">
                <a class="px" href=focus::on(&label) data-claim>
                    {label.clone()}
                </a>
                {badge(status(reading, read, id))}
            </div>
            <a class="text" href=focus::on(&label) data-claim>
                {said(read, id)}
            </a>
            <p class="flags">{flags(reading, read, id)}</p>
        </article>
    }
    .into_any()
}

pub fn glossary(reading: &Reading) -> AnyView {
    let term = |name: &str| {
        reading
            .sets
            .iter()
            .find(|(known, _)| *known == name)
            .map_or("", |(_, term)| term)
    };
    let sets: Vec<AnyView> = reading
        .sets
        .iter()
        .take(1)
        .map(|(name, _)| (reading.words.claim, *name))
        .chain(reading.lanes.iter().map(|lane| (lane.title, lane.set)))
        .map(|(word, name)| {
            view! {
                <dt>{word}</dt>
                <dd>"the set "<code>{name}</code>": "<code>{term(name)}</code></dd>
            }
            .into_any()
        })
        .collect();
    let words: Vec<AnyView> = reading
        .glossed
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
            <summary>{reading.glossary}</summary>
            <dl class="glossary">{sets}{words}</dl>
        </details>
    }
    .into_any()
}

pub fn pane(
    reading: &Reading,
    told: Told,
    end: &View,
    read: &View,
    scene: Scene<'_>,
    asked: &str,
) -> AnyView {
    controlled(reading, told, end, read, scene, asked, None)
}

pub fn controlled(
    reading: &Reading,
    told: Told,
    end: &View,
    read: &View,
    scene: Scene<'_>,
    asked: &str,
    control: Option<AnyView>,
) -> AnyView {
    drawn(reading, told, end, read, scene, asked, control).unwrap_or_else(|e| {
        view! {
            <section class="focus" data-asked=asked.to_owned()>
                <p class="note">{visible(&e.to_string())}</p>
            </section>
        }
        .into_any()
    })
}

pub fn flipped(end: &View, read: &View, toggled: &Toggled, id: &str, label: &str) -> Toggled {
    let naming = |entry: &String| crate::named(end, entry).ok().as_deref() == Some(id);
    let without = |set: &BTreeSet<String>| -> BTreeSet<String> {
        set.iter().filter(|entry| !naming(entry)).cloned().collect()
    };
    let with = |set: &BTreeSet<String>| -> BTreeSet<String> {
        set.iter().cloned().chain([label.to_owned()]).collect()
    };
    match (
        read.aside.contains(id),
        toggled.aside.iter().any(naming),
        toggled.restore.iter().any(naming),
    ) {
        (true, true, _) => Toggled {
            aside: without(&toggled.aside),
            ..toggled.clone()
        },
        (true, false, _) => Toggled {
            restore: with(&toggled.restore),
            ..toggled.clone()
        },
        (false, _, true) => Toggled {
            restore: without(&toggled.restore),
            ..toggled.clone()
        },
        (false, _, false) => Toggled {
            aside: with(&toggled.aside),
            ..toggled.clone()
        },
    }
}

pub fn control(
    end: &View,
    read: &View,
    scene: Scene<'_>,
    asked: &str,
    [away, back]: [&'static str; 2],
) -> Option<AnyView> {
    let id = crate::named(end, asked).ok()?;
    let label = crate::label(end, &id);
    let erased = read.aside.contains(&id);
    let next = flipped(end, read, scene.toggled, &id, &label);
    let (at, total) = (read.actions.len(), end.actions.len());
    let held = if at == total {
        String::new()
    } else {
        format!("&at={at}")
    };
    let wrong = read
        .sets
        .get("contradiction")
        .is_some_and(|members| members.contains(&id));
    let still = use_context::<Still>().is_some();
    ((erased || wrong) && (!still || next.aside.len() + next.restore.len() <= MOST)).then(|| {
        let words = if erased { back } else { away };
        let href = to(format!(
            "/?view={}{}{held}&focus={}",
            encode(scene.named_view),
            kept(&next),
            encode(&label)
        ));
        view! {
            <a class="pill flip" href=href>
                {words}
            </a>
        }
        .into_any()
    })
}

fn drawn(
    reading: &Reading,
    told: Told,
    end: &View,
    read: &View,
    scene: Scene<'_>,
    asked: &str,
    control: Option<AnyView>,
) -> Result<AnyView, Box<dyn Error>> {
    let id = crate::named(end, asked)?;
    let entry = read
        .claims
        .get(&id)
        .ok_or_else(|| format!("{asked} is not yet written at this point of the log"))?;
    let label = crate::label(end, &id);
    let link = |to: &str| focus::claim(to, &crate::label(end, to));
    let stated = if entry.premises.is_empty() {
        visible(&String::from_utf8_lossy(&entry.statement)).into_any()
    } else {
        let reasons = joined(
            ordered(read, &entry.premises)
                .into_iter()
                .map(|premise| link(premise))
                .collect(),
            ", ",
        )
        .into_any();
        match &entry.conclusion {
            Some(conclusion) => filled(reading.verbs.follows, vec![link(conclusion), reasons]),
            None => filled(reading.verbs.clash, vec![reasons]),
        }
    };
    let named = format!("\"{label}\"");
    let row = |to: &str| {
        let now = status(reading, read, to);
        view! {
            <a
                class=format!("row {}", now.0)
                href=focus::on(&crate::label(end, to))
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
    let groups = if entry.premises.is_empty() {
        reading.stated
    } else {
        reading.ruled
    };
    let linked: Vec<AnyView> = groups
        .iter()
        .map(|(title, term)| {
            Ok::<_, Box<dyn Error>>((
                *title,
                query(read, &term.replace("{}", &named).parse::<Term>()?)?,
            ))
        })
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .filter(|(_, members)| !members.is_empty())
        .map(|(title, members)| {
            let rows: Vec<AnyView> = members.iter().map(|to| row(to)).collect();
            view! {
                <h3>{title}</h3>
                <div class="rows">{rows}</div>
            }
            .into_any()
        })
        .collect();
    let people: Vec<AnyView> = read
        .accept
        .iter()
        .chain(&read.reject)
        .filter(|(on, _)| *on == id)
        .map(|(_, machine)| machine)
        .collect::<BTreeSet<&String>>()
        .into_iter()
        .map(|machine| {
            let (state, icon, did) = if read.accept.contains(&(id.clone(), machine.clone())) {
                ("accepted", "✓", reading.words.proved)
            } else {
                ("rejected", "✗", reading.words.not_proved)
            };
            let who = if scene.me == Some(machine.as_str()) {
                "you".to_owned()
            } else {
                crate::abbrev(machine)
            };
            view! {
                <li>
                    <span class=format!("state {state}")>{mark(icon)}<code>{who}</code></span>
                    {did}
                </li>
            }
            .into_any()
        })
        .collect();
    let needs: Vec<AnyView> = crate::waits(read, &id)
        .iter()
        .map(|line| view! { <li>{visible(line)}</li> }.into_any())
        .collect();
    let plain = |to: &str| visible(&crate::label(end, to)).into_any();
    let history: Vec<AnyView> = read
        .actions
        .iter()
        .enumerate()
        .filter(|(_, action)| super::log::named(end, action).contains(&id))
        .map(|(index, action)| {
            let (icon, sentence) = told(end, action, &plain);
            let trusted = end.keys.contains(&action.key);
            let counts = match &action.r#type {
                Type::Claim { .. } => true,
                Type::Sign { machine, .. } => trusted && end.machines.contains(machine),
            };
            let (class, aside) = if counts {
                ("act", None)
            } else {
                ("act foreign", Some(" · does not count in the named view"))
            };
            view! {
                <div class=class>
                    <span class="n">{index + 1}</span>
                    {mark(icon)}
                    <span class="said">{sentence}{aside}</span>
                </div>
            }
            .into_any()
        })
        .collect();
    let (at, total) = (read.actions.len(), end.actions.len());
    let moment = (at != total).then(|| {
        view! {
            <p class="note untrusted">
                {format!(
                    "This pane shows {label} after the store's first {at} of {total} {}s.",
                    reading.words.action,
                )}
            </p>
        }
    });
    let now = status(reading, read, &id);
    let reviewers = if people.is_empty() {
        view! { <p>"None."</p> }.into_any()
    } else {
        view! { <ul class="people">{people}</ul> }.into_any()
    };
    let marked: Vec<AnyView> = flags(reading, read, &id)
        .into_iter()
        .chain(control)
        .collect();
    Ok(view! {
        <section class=format!("focus {}", now.0) data-key=id.clone() data-asked=asked.to_owned()>
            {moment}
            <div class="title">
                <b class="px">{label}</b>
                {badge(now)}
                {marked}
            </div>
            <p class="stated">{stated}</p>
            {linked}
            <h3>{reading.machines}</h3>
            {reviewers}
            {(!needs.is_empty())
                .then(|| {
                    view! {
                        <h3>{format!("Before it is {}", reading.words.accepted)}</h3>
                        <ul>{needs}</ul>
                    }
                })}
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
