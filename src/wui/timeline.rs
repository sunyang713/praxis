use super::focus::{self, Scene};
use super::part::{Still, badge, joined, said, to, visible};
use super::reading;
use super::theme::Theme;
use super::{
    Page, RAW, Reply, Served, WORDS, Word, changes, encode, html, kept, now, panel, parsed, raw,
    reader, shell, shown, toggles,
};
use leptos::prelude::*;
use praxis_core::{Term, View, query};
use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;

const BEFORE: &str = "(union (converse conclusion) premise)";

const AFTER: &str = "(union (converse premise) conclusion)";

const STEPS: [u32; 9] = [10, 25, 50, 100, 250, 500, 1_000, 2_500, 5_000];

const TICKS: u32 = 8;

const MOST: usize = 5_000;

const GLOSSED: [(&str, &str, &str); 8] = [
    (
        "composer",
        "claim without premises",
        "a statement that the relations born and died name, drawn as a bar from its birth to its death",
    ),
    (
        "attribution",
        "claim without premises",
        "a statement that the relation by names, listed under the row of the composer of that name",
    ),
    (
        "rests on",
        "claim with premises",
        "a composer rests on each premise of a claim with premises that concludes it, and on all that each premise rests on",
    ),
    (
        "before",
        "rests on",
        "the composer in focus rests on this composer",
    ),
    (
        "after",
        "rests on",
        "this composer rests on the composer in focus",
    ),
    (
        "faint",
        "rests on",
        "this composer neither rests on the composer in focus nor is rested on by it",
    ),
    (
        "composer, born, died",
        "named relations",
        "the name and the two years that the kit for composers reads in a statement of the form \"NAME (BORN-DIED) is a composer of the Western tradition.\"",
    ),
    (
        "by",
        "named relation",
        "the name that the kit for composers reads in a statement that ends \" is by NAME.\"",
    ),
];

pub const THEME: Theme = Theme {
    name: "timeline",
    tiles: RAW.tiles,
    search: RAW.search,
    sheet: include_str!("timeline.css"),
    hint: "No claim is in focus. Click a composer to root the timeline at it, or another claim to read it here in full.",
    lanes: RAW.lanes,
    rules: RAW.rules,
    key: RAW.key,
    changed: RAW.changed,
    unchanged: RAW.unchanged,
    told: RAW.told,
    words: RAW.words,
    status: RAW.status,
    card: RAW.card,
    pane,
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
            <summary>"The timeline's words, and the word of Praxis that each stands for"</summary>
            <dl class="glossary">{words}</dl>
        </details>
    }
    .into_any()
}

struct Life {
    id: String,
    name: String,
    born: u32,
    died: u32,
}

fn first<'a>(read: &'a View, name: &str, id: &str) -> Option<&'a String> {
    read.relation(name)?
        .range((id.to_owned(), String::new())..)
        .take_while(|(of, _)| of.as_str() == id)
        .map(|(_, value)| value)
        .next()
}

fn lives(read: &View) -> Vec<Life> {
    read.order
        .iter()
        .enumerate()
        .filter_map(|(at, id)| {
            let year =
                |name: &str| first(read, name, id).and_then(|year| year.parse::<u32>().ok());
            let life = Life {
                id: id.clone(),
                name: first(read, "composer", id)?.clone(),
                born: year("born")?,
                died: year("died")?,
            };
            Some(((life.born, at), life))
        })
        .collect::<BTreeMap<(u32, usize), Life>>()
        .into_values()
        .collect()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Site {
    Whole,
    Alone,
}

fn site(end: &View, lives: usize) -> Site {
    if (1 + lives) * (1 + end.claims.len()) + lives <= MOST {
        Site::Whole
    } else {
        Site::Alone
    }
}

fn pane(end: &View, read: &View, scene: Scene<'_>, asked: &str) -> AnyView {
    focus::controlled(end, read, scene, asked, control(end, read, scene, asked))
}

fn control(end: &View, read: &View, scene: Scene<'_>, asked: &str) -> Option<AnyView> {
    let lived = lives(end);
    let id = crate::named(end, asked)
        .ok()
        .filter(|id| lived.iter().any(|life| life.id == *id))?;
    let label = crate::label(end, &id);
    let next = reading::flipped(end, read, scene.toggled, &id, &label);
    let changes = next.aside.len() + next.restore.len();
    let still = use_context::<Still>().is_some();
    (!still || (site(end, lived.len()) == Site::Whole && changes <= reading::MOST)).then(|| {
        let rooted = if still && changes == 0 {
            format!("&root={}", encode(&label))
        } else {
            String::new()
        };
        let words = if read.aside.contains(&id) {
            "restore"
        } else {
            "set aside"
        };
        view! {
            <a
                class="pill flip"
                href=to(
                    format!(
                        "/?view={}{}{rooted}&focus={}",
                        encode(scene.named_view),
                        kept(&next),
                        encode(&label),
                    ),
                )
            >
                {words}
            </a>
        }
        .into_any()
    })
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
    lives: &'a [Life],
    root: Option<&'a Life>,
    before: &'a BTreeSet<String>,
    after: &'a BTreeSet<String>,
    focused: Option<&'a str>,
    named_view: &'a str,
    keep: &'a str,
    changed: bool,
    rooting: bool,
    written: Site,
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
    let still = use_context::<Still>().is_some();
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
        let lived = lives(read);
        let changed: Vec<&String> = toggled.aside.iter().chain(&toggled.restore).collect();
        let single = match changed.as_slice() {
            [one] if still => Some((*one).clone()),
            _ => None,
        };
        let root = [param("root"), asked.clone(), single]
            .into_iter()
            .flatten()
            .find_map(|name| {
                crate::named(read, &name)
                    .ok()
                    .and_then(|id| lived.iter().find(|life| life.id == id))
            });
        let reach = |relation: &str| -> Result<BTreeSet<String>, Box<dyn Error>> {
            root.map_or_else(
                || Ok(BTreeSet::new()),
                |root| {
                    let term = format!("(image (closure {relation}) \"{}\")", root.id)
                        .parse::<Term>()?;
                    Ok(query(read, &term)?.into_iter().collect())
                },
            )
        };
        let before = reach(BEFORE)?;
        let after = reach(AFTER)?;
        let focused = asked
            .as_deref()
            .and_then(|asked| crate::named(read, asked).ok());
        let written = site(read, lived.len());
        let drawing = timeline(&Sheet {
            read,
            lives: &lived,
            root,
            before: &before,
            after: &after,
            focused: focused.as_deref(),
            named_view: &named_view,
            keep: &keep,
            changed: !changed.is_empty(),
            rooting: !still || (changed.is_empty() && written == Site::Whole),
            written,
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
                title: root.map_or_else(
                    || "the timeline".to_owned(),
                    |root| format!("the timeline rooted at {}", visible(&root.name)),
                ),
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

fn timeline(sheet: &Sheet<'_>) -> AnyView {
    let Sheet {
        read,
        lives,
        root,
        before,
        after,
        focused,
        named_view,
        keep,
        changed,
        rooting,
        written,
    } = *sheet;
    let still = use_context::<Still>().is_some();
    let member = |set: &str, id: &str| {
        read.sets
            .get(set)
            .is_some_and(|members| members.contains(id))
    };
    let composers: BTreeSet<&str> = lives.iter().map(|life| life.id.as_str()).collect();
    let names: BTreeSet<&str> = lives.iter().map(|life| life.name.as_str()).collect();
    let attributions: Vec<&String> = read
        .order
        .iter()
        .filter(|id| first(read, "by", id).is_some())
        .collect();
    let years: Vec<u32> = lives
        .iter()
        .flat_map(|life| [life.born, life.died])
        .collect();
    let start = years.iter().min().copied().unwrap_or_default();
    let end = years.iter().max().copied().unwrap_or_default();
    let span = f64::from(end.saturating_sub(start).max(1));
    let at = |year: u32| f64::from(year.saturating_sub(start)) * 100.0 / span;
    let encoded = encode(named_view);
    let toward = |id: &str, class: &'static str| -> AnyView {
        let label = crate::label(read, id);
        let named = lives
            .iter()
            .find(|life| life.id == id)
            .map_or_else(|| visible(&label), |life| visible(&life.name));
        let asked = encode(&label);
        match (rooting && composers.contains(id), still) {
            (true, false) => view! {
                <a
                    class=class
                    href=to(format!("/?view={encoded}{keep}&focus={asked}"))
                    data-root
                >
                    {named}
                </a>
            }
            .into_any(),
            (true, true) => view! {
                <a
                    class=class
                    href=to(format!("/?view={encoded}&root={asked}&focus={asked}"))
                    data-root
                >
                    {named}
                </a>
            }
            .into_any(),
            (false, _) => view! {
                <a class=class href=focus::on(&label) data-claim>
                    {named}
                </a>
            }
            .into_any(),
        }
    };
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
    let item = |id: &String| -> AnyView {
        let (classes, marks) = standing(id);
        let label = crate::label(read, id);
        let words = said(read, id);
        let text = if read.aside.contains(id) {
            view! { <s>{words}</s> }.into_any()
        } else {
            words.into_any()
        };
        view! {
            <li class=classes.join(" ") data-key=id.clone()>
                <a class="px" href=focus::on(&label) data-claim>
                    {label.clone()}
                </a>
                {marks}
                <span class="said">{text}</span>
            </li>
        }
        .into_any()
    };
    let through = |rule: &String| focus::claim(rule, &crate::label(read, rule));
    let direct = |id: &str| -> AnyView {
        let from: Vec<AnyView> = read
            .order
            .iter()
            .filter_map(|rule| read.claims.get(rule).map(|entry| (rule, entry)))
            .filter(|(_, entry)| entry.conclusion.as_deref() == Some(id))
            .map(|(rule, entry)| {
                let premises: Vec<AnyView> = read
                    .order
                    .iter()
                    .filter(|premise| entry.premises.contains(*premise))
                    .map(|premise| toward(premise, "ref"))
                    .collect();
                view! {
                    {joined(premises, " and ")}
                    " through "
                    {through(rule)}
                }
                .into_any()
            })
            .collect();
        let onto: Vec<AnyView> = read
            .order
            .iter()
            .filter_map(|rule| read.claims.get(rule).map(|entry| (rule, entry)))
            .filter(|(_, entry)| entry.premises.contains(id))
            .filter_map(|(rule, entry)| {
                entry
                    .conclusion
                    .as_ref()
                    .map(|conclusion| (rule, conclusion))
            })
            .map(|(rule, conclusion)| {
                view! {
                    {toward(conclusion, "ref")}
                    " through "
                    {through(rule)}
                }
                .into_any()
            })
            .collect();
        view! {
            {(!from.is_empty())
                .then(|| view! { <p class="why">"rests directly on "{joined(from, "; ")}</p> })}
            {(!onto.is_empty())
                .then(|| view! { <p class="why">"rested on directly by "{joined(onto, "; ")}</p> })}
        }
        .into_any()
    };
    let rows: Vec<AnyView> = lives
        .iter()
        .map(|life| {
            let id = life.id.as_str();
            let (classes, marks) = standing(id);
            let rooted = root.is_some_and(|root| root.id == life.id);
            let sides: Vec<&str> = [("before", before), ("after", after)]
                .into_iter()
                .filter(|(_, reached)| root.is_some() && !rooted && reached.contains(id))
                .map(|(side, _)| side)
                .collect();
            let faint = root.is_some() && !rooted && sides.is_empty();
            let class = classes
                .into_iter()
                .chain((rooted || focused == Some(id)).then_some("focus"))
                .chain(faint.then_some("faint"))
                .collect::<Vec<&str>>()
                .join(" ");
            let tags: Vec<AnyView> = sides
                .iter()
                .map(|side| view! { <span class=format!("side {side}")>{*side}</span> }.into_any())
                .collect();
            let who = view! {
                {toward(id, "px")}
                " "
                <span class="years">{format!("{:04}–{:04}", life.born, life.died)}</span>
            }
            .into_any();
            let struck = if read.aside.contains(id) {
                view! { <s>{who}</s> }.into_any()
            } else {
                who
            };
            let style = format!(
                "margin-left: {:.2}%; width: {:.2}%",
                at(life.born),
                at(life.died.max(life.born)) - at(life.born)
            );
            let works: Vec<AnyView> = attributions
                .iter()
                .filter(|work| first(read, "by", work).is_some_and(|name| *name == life.name))
                .map(|work| item(work))
                .collect();
            view! {
                <li class=class data-key=life.id.clone()>
                    <span class="who">{struck}{marks}{tags}</span>
                    <span class="track">
                        <span class="life" style=style></span>
                    </span>
                    {rooted.then(|| direct(id))}
                    {(!works.is_empty()).then(|| view! { <ul class="nots works">{works}</ul> })}
                </li>
            }
            .into_any()
        })
        .collect();
    let drawn: BTreeSet<&str> = composers
        .iter()
        .copied()
        .chain(
            attributions
                .iter()
                .filter(|work| {
                    first(read, "by", work).is_some_and(|name| names.contains(name.as_str()))
                })
                .map(|work| work.as_str()),
        )
        .collect();
    let off: Vec<AnyView> = read
        .order
        .iter()
        .filter(|id| {
            read.claims
                .get(*id)
                .is_some_and(|entry| entry.premises.is_empty())
                && !drawn.contains(id.as_str())
        })
        .map(&item)
        .collect();
    let step = STEPS
        .iter()
        .copied()
        .find(|step| (end - start) / step <= TICKS);
    let inner: Vec<u32> = step.map_or_else(Vec::new, |step| {
        ((start / step + 1)..=(end / step))
            .map(|multiple| multiple * step)
            .filter(|year| year - start >= step / 2 && end - year >= step / 2)
            .collect()
    });
    let tick = |year: u32| {
        view! {
            <span class="tick" style=format!("left: {:.2}%", at(year))>
                {format!("{year:04}")}
            </span>
        }
        .into_any()
    };
    let axis = (!lives.is_empty()).then(|| {
        let marks: Vec<AnyView> = std::iter::once(start)
            .chain(inner)
            .map(tick)
            .chain((end > start).then(|| {
                view! { <span class="tick last">{format!("{end:04}")}</span> }.into_any()
            }))
            .collect();
        view! {
            <div class="axis">
                <span class="years">"years"</span>
                <span class="ticks">{marks}</span>
            </div>
        }
    });
    let accepted = lives
        .iter()
        .filter(|life| member("accepted", &life.id))
        .count();
    let contested = attributions
        .iter()
        .filter(|id| member("contested", id))
        .count();
    let counted = format!(
        "{accepted} of {} accepted, {contested} of {} contested",
        crate::plural(lives.len(), "composer"),
        crate::plural(attributions.len(), "attribution"),
    );
    let heading = root.map_or_else(
        || counted.clone(),
        |root| {
            let count = |reached: &BTreeSet<String>| {
                lives
                    .iter()
                    .filter(|life| life.id != root.id && reached.contains(&life.id))
                    .count()
            };
            let name = visible(&root.name);
            let on = match count(before) {
                0 => "no composer".to_owned(),
                many => crate::plural(many, "composer"),
            };
            let under = match count(after) {
                0 => "none rests".to_owned(),
                1 => "1 rests".to_owned(),
                many => format!("{many} rest"),
            };
            format!("{name} rests on {on}, and {under} on {name}")
        },
    );
    let notes: Vec<AnyView> = [
        (root.is_some(), counted),
        (
            lives.is_empty(),
            "No statement of this store has the form \"NAME (BORN-DIED) is a composer of the Western tradition.\", so the timeline has no row.".to_owned(),
        ),
        (
            still && changed,
            "A written site holds the timeline in the view's file, rooted at each composer, and at each single change that a pane's control makes, so a click on a composer here shows it in the pane and keeps the root.".to_owned(),
        ),
        (
            still && written == Site::Alone && !lives.is_empty(),
            "A written site holds this store's timeline in the view's file alone, because the timeline rooted at each composer and at each change would hold more than 5,000 pages, so a click on a composer here shows it in the pane.".to_owned(),
        ),
    ]
    .into_iter()
    .filter(|(on, _)| *on)
    .map(|(_, words)| view! { <p class="note">{words}</p> }.into_any())
    .collect();
    let outside = (!off.is_empty()).then(|| {
        view! {
            <h2>"Claims without premises outside the timeline"</h2>
            <ul class="nots unplaced">{off}</ul>
        }
    });
    view! {
        <section class="timeline">
            <div class="above">
                <h1>{heading}</h1>
            </div>
            {notes}
            {axis}
            <ol class="nots lives">{rows}</ol>
            {outside}
        </section>
    }
    .into_any()
}
