use super::focus::{self, Scene};
use super::part::{Still, mark, said, visible};
use super::reading::{self, Reading, Verbs};
use super::theme::{Key, Lane, Rules, Theme, Tile, Vocabulary, capital};
use super::{
    Page, Reply, Served, Toggled, changes, encode, html, keyed, kept, now, panel, parsed, raw,
    reader, shell, shown, toggles,
};
use leptos::prelude::*;
use praxis_core::{Action, View};
use std::collections::BTreeSet;
use std::error::Error;
use std::sync::Arc;

pub const SETS: [(&str, &str); 6] = [
    ("forecasts", "(minus * (image (converse premise) *))"),
    ("in-conflict", "(intersect forecasts contradiction)"),
    (
        "disputed",
        "(minus (intersect forecasts accepted contested) in-conflict)",
    ),
    (
        "undisputed",
        "(minus (intersect forecasts accepted) (union disputed in-conflict))",
    ),
    ("unissued", "(minus forecasts (union accepted aside))"),
    ("discounted", "(intersect forecasts aside)"),
];

const LANES: [Lane; 5] = [
    Lane {
        set: "unissued",
        tone: "",
        icon: "○",
        title: "Unissued",
        words: "A forecast that neither stands nor is discounted: no forecaster issued it, and no standing inference concludes it from standing grounds.",
    },
    Lane {
        set: "undisputed",
        tone: "accepted",
        icon: "✓",
        title: "Undisputed",
        words: "The forecast stands, no report that counts says that a forecaster did not issue it, and it is in no conflict.",
    },
    Lane {
        set: "disputed",
        tone: "contested",
        icon: "±",
        title: "Disputed",
        words: "The forecast stands, one report that counts issued it and another did not, and it is in no conflict.",
    },
    Lane {
        set: "in-conflict",
        tone: "contradiction",
        icon: "⊥",
        title: "In conflict",
        words: "The forecast stands, and so do an exclusion that names it and every other forecast that the exclusion names.",
    },
    Lane {
        set: "discounted",
        tone: "aside",
        icon: "⊖",
        title: "Discounted",
        words: "The named view sets the forecast aside, so the forecast does not stand in this view.",
    },
];

const READING: Reading = Reading {
    sets: &SETS,
    lanes: &LANES,
    others: &[
        ("aside", ("aside", "⊖", "Discounted")),
        ("contradiction", ("contradiction", "⊥", "In conflict")),
        ("accepted", ("accepted", "✓", "Standing")),
        ("not-proved", ("not-proved", "✗", "Not issued")),
    ],
    otherwise: ("open", "○", "Unissued"),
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
        ("The forecast it concludes", "(image conclusion {})"),
    ],
    machines: "Forecasters",
    verbs: Verbs {
        stated: "{} was written",
        follows: "{} follows from {}",
        clash: "{} cannot all stand",
        proved: "the forecaster {} issued {}",
        refused: "the forecaster {} did not issue {}",
    },
    words: Vocabulary {
        claim: "forecast",
        premise: "ground",
        proposition: "forecast",
        rule: "inference",
        not: "exclusion",
        machine: "forecaster",
        key: "office",
        action: "entry",
        sign: "report",
        aside: "discounted",
        goals: "watch list",
        needed: "on watch",
        work_left: "unsettled",
        order: "forecaster order",
        accepted: "standing",
        contradiction: "conflict",
        proved: "issued",
        not_proved: "did not issue",
        listed: "The forecasts that are not discounted",
        reading: "A forecaster that reads the source issues only that the source states a forecast, not that the forecast holds. Each forecast below is concluded by an inference whose one ground is the source.",
        level: "At level k, every k forecasts have their k + 1 inferences: one for each forecast, that it stands when the others do, and one exclusion, that they cannot all stand.",
    },
    glossary: "The maps' words, and the word of Praxis that each stands for",
    glossed: &[
        (
            "ground",
            "premise",
            "a forecast that an inference or an exclusion names as one of its inputs",
        ),
        (
            "inference",
            "claim with premises",
            "its grounds imply the forecast that it concludes",
        ),
        (
            "exclusion",
            "NOT",
            "an inference with no conclusion: the forecasts it names cannot all stand",
        ),
        (
            "forecaster",
            "machine",
            "a program that issues a forecast or does not; a person's forecaster asks that person",
        ),
        (
            "issued",
            "accept",
            "a forecaster proved the forecast: a sign of exit 0 that counts",
        ),
        (
            "did not issue",
            "reject",
            "a forecaster did not prove the forecast: a sign of exit 1 that counts",
        ),
        (
            "report",
            "sign action",
            "one run of a forecaster on a forecast, issued or not, signed by an office",
        ),
        (
            "standing",
            "accepted",
            "issued, or concluded by a standing inference from standing grounds",
        ),
        (
            "conflict",
            "contradiction",
            "an exclusion stands, and so does every forecast that it names",
        ),
        (
            "disputed",
            "contested",
            "one report that counts issued the forecast, and another did not",
        ),
        (
            "discounted",
            "set aside",
            "the named view sets the forecast aside, so the forecast does not stand in this view",
        ),
        (
            "watch list",
            "goals",
            "the forecasts that the named view wants standing",
        ),
        (
            "on watch",
            "needed",
            "on the watch list, and each inference for a forecast on watch with the inference's grounds",
        ),
        (
            "unsettled",
            "work left",
            "on watch, and neither standing nor discounted",
        ),
        (
            "forecaster order",
            "machine order",
            "the forecasters that praxis work runs on an unsettled forecast, the most exact first",
        ),
        (
            "entry",
            "action",
            "one entry of the log: a forecast, an inference, or an exclusion written, or a report",
        ),
        (
            "office",
            "key",
            "what signs each entry; its id is the one name of a person, a script, or a session",
        ),
        (
            "map",
            "view",
            "the view with one office alone trusted: the named view's forecasters, that office, and the forecasts that the view discounts; the map of the view trusts every office",
        ),
        (
            "day, place, row, column, sky",
            "named relations",
            "the parts that the kit for forecasts reads in a forecast of the form \"The forecast of DAY for PLACE, at row R, column C of the map, is SKY.\"",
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
    name: "maps",
    tiles: &[
        Tile {
            set: "unissued",
            icon: "○",
            words: "unissued",
            term: "unissued",
        },
        Tile {
            set: "undisputed",
            icon: "✓",
            words: "undisputed",
            term: "undisputed",
        },
        Tile {
            set: "contested",
            icon: "±",
            words: "disputed",
            term: "contested",
        },
        Tile {
            set: "in-conflict",
            icon: "⊥",
            words: "in a conflict",
            term: "in-conflict",
        },
        Tile {
            set: "discounted",
            icon: "⊖",
            words: "discounted",
            term: "discounted",
        },
    ],
    search: "Search the forecasts  ·  press /",
    sheet: include_str!("maps.css"),
    hint: "No forecast is in focus. Click a sky to read its forecast here in full.",
    lanes: &LANES,
    rules: Rules::Lines,
    key: Key {
        marks: &[("k", "", "a forecast", "A claim with no premises.")],
        focused: "the forecast in focus",
        lines: &[
            (
                "line accepted",
                "from a standing forecast to the forecast that an inference concludes from it",
            ),
            ("line contested", "from a disputed forecast"),
            ("line contradiction", "from a forecast in a conflict"),
            ("line", "from a forecast that does not stand"),
        ],
        how: "click a forecast to read it · drag to move · pinch to zoom · double-click to see the whole graph",
    },
    changed: [
        "no longer standing",
        "newly in a conflict",
        "newly standing",
        "no longer in a conflict",
    ],
    unchanged: "No forecast began or stopped standing at this entry, and no conflict began or ended.",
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
        reading::control(end, read, scene, asked, ["discount", "restore"]),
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
        let read: &View = &seen.read;
        let charts: Vec<(String, Arc<View>)> = read
            .keys
            .iter()
            .map(|key| Ok((key.clone(), keyed(served, &seen, &toggled, key)?)))
            .collect::<Result<_, Box<dyn Error>>>()?;
        let trust = panel(
            served,
            &seen,
            &named_view,
            &toggled,
            &changes(&seen),
            &|other| format!("/?view={}{}", encode(&named_view), kept(other)),
        );
        let scene = Scene {
            named_view: &named_view,
            keep: &keep,
            me: reader(served).map(|me| me.id.as_str()),
            toggled: &toggled,
        };
        let drawing = atlas(&Atlas {
            read,
            charts: &charts,
            asked: asked.as_deref(),
            mine: reader(served).map(|me| me.key.as_str()),
            toggled: &toggled,
        });
        shell(
            served,
            &seen,
            Page {
                class: "list",
                named_view: &named_view,
                search: "",
                keep: &keep,
                toggled: &toggled,
                title: "the maps".to_owned(),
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

struct Atlas<'a> {
    read: &'a View,
    charts: &'a [(String, Arc<View>)],
    asked: Option<&'a str>,
    mine: Option<&'a str>,
    toggled: &'a Toggled,
}

fn atlas(atlas: &Atlas<'_>) -> AnyView {
    let Atlas {
        read,
        charts,
        asked,
        mine,
        toggled,
    } = *atlas;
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
    let axis = |name: &str| -> Vec<String> {
        read.relation(name)
            .into_iter()
            .flatten()
            .map(|(_, value)| (value.len(), value.clone()))
            .collect::<BTreeSet<(usize, String)>>()
            .into_iter()
            .map(|(_, value)| value)
            .collect()
    };
    let (rows, columns) = (axis("row"), axis("column"));
    let member = |drawn: &View, set: &str, id: &str| {
        drawn
            .sets
            .get(set)
            .is_some_and(|members| members.contains(id))
    };
    let here = |row: &String, column: &String| -> Vec<&String> {
        read.order
            .iter()
            .filter(|id| {
                values("row", id.as_str()).contains(&row)
                    && values("column", id.as_str()).contains(&column)
            })
            .collect()
    };
    let figure = |id: &str| -> String {
        let skies: Vec<String> = values("sky", id)
            .into_iter()
            .map(|sky| visible(sky))
            .collect();
        if skies.is_empty() {
            crate::label(read, id)
        } else {
            skies.join(",")
        }
    };
    let skies = |drawn: &View, row: &String, column: &String| -> BTreeSet<String> {
        here(row, column)
            .into_iter()
            .filter(|id| member(drawn, "accepted", id.as_str()))
            .map(|id| figure(id.as_str()))
            .collect()
    };
    let focused = asked.and_then(|asked| crate::named(read, asked).ok());
    let square = |drawn: &View, compared: bool, row: &String, column: &String| -> AnyView {
        let placed = here(row, column);
        let places = placed
            .iter()
            .flat_map(|id| values("place", id.as_str()))
            .map(|place| visible(place))
            .collect::<BTreeSet<String>>()
            .into_iter()
            .collect::<Vec<String>>()
            .join(" / ");
        let standing: Vec<&String> = placed
            .into_iter()
            .filter(|id| member(drawn, "accepted", id.as_str()))
            .collect();
        let wrong = standing
            .iter()
            .any(|id| member(drawn, "contradiction", id.as_str()));
        let these = skies(drawn, row, column);
        let differs = compared
            && !these.is_empty()
            && charts.iter().any(|(_, other)| {
                let theirs = skies(other, row, column);
                !theirs.is_empty() && theirs != these
            });
        let marks: Vec<AnyView> = [(differs, "≠"), (wrong, "⊥")]
            .into_iter()
            .filter(|(on, _)| *on)
            .map(|(_, icon)| mark(icon))
            .collect();
        let class = ["spot cell"]
            .into_iter()
            .chain(differs.then_some("differs"))
            .chain(wrong.then_some("contradiction"))
            .collect::<Vec<&str>>()
            .join(" ");
        let items: Vec<AnyView> = standing
            .iter()
            .map(|id| {
                let label = crate::label(read, id);
                let disputed = member(drawn, "contested", id.as_str());
                let state = if disputed { "on contested" } else { "on" };
                let class = if focused.as_ref() == Some(*id) {
                    "sky focus"
                } else {
                    "sky"
                };
                view! {
                    <li class=state>
                        <a
                            class=class
                            href=focus::on(&label)
                            data-claim
                            data-key=(*id).clone()
                            title=format!("{label}: {}", said(read, id))
                        >
                            {figure(id.as_str())}
                        </a>
                        {disputed.then(|| mark("±"))}
                    </li>
                }
                .into_any()
            })
            .collect();
        view! {
            <div
                class=class
                data-row=row.clone()
                data-column=column.clone()
                title=format!("row {row}, column {column}")
            >
                {(!marks.is_empty()).then(|| view! { <span class="badge">{marks}</span> })}
                {(!places.is_empty()).then(|| view! { <span class="place">{places}</span> })}
                <ul class="nots skies">{items}</ul>
            </div>
        }
        .into_any()
    };
    let chart = |drawn: &View, compared: bool, signer: Option<&String>, heading: AnyView| {
        let ranks: Vec<AnyView> = rows
            .iter()
            .map(|row| {
                let squares: Vec<AnyView> = columns
                    .iter()
                    .map(|column| square(drawn, compared, row, column))
                    .collect();
                view! { <div class="rank">{squares}</div> }.into_any()
            })
            .collect();
        view! {
            <section class="chart" data-signer=signer.cloned()>
                <h2>{heading}</h2>
                <div class="frame">{ranks}</div>
            </section>
        }
        .into_any()
    };
    let maps: Vec<AnyView> = charts
        .iter()
        .map(|(key, drawn)| {
            let yours = (mine == Some(key.as_str()))
                .then(|| format!(" · your {}", READING.words.key));
            chart(
                drawn,
                true,
                Some(key),
                view! {
                    {format!("{} ", READING.words.key)}
                    <code>{crate::abbrev(key)}</code>
                    {yours}
                }
                .into_any(),
            )
        })
        .collect();
    let whole = chart(
        read,
        false,
        None,
        format!(
            "The view of this page, with the {} that it trusts",
            crate::plural(charts.len(), READING.words.key)
        )
        .into_any(),
    );
    let days: Vec<String> = read
        .relation("day")
        .into_iter()
        .flatten()
        .map(|(_, day)| visible(day))
        .collect::<BTreeSet<String>>()
        .into_iter()
        .collect();
    let dated = (!days.is_empty()).then(|| {
        view! {
            <p class="note">
                {format!("{}s of {}.", capital(READING.words.claim), days.join("; "))}
            </p>
        }
    });
    let still = use_context::<Still>().is_some();
    let alone = (still && toggled.aside.len() + toggled.restore.len() >= reading::MOST).then(|| {
        view! {
            <p class="note">
                "A written site holds the maps in the view's file and at each single change that a pane's control makes, so no pane of this page draws a control that would make a second."
            </p>
        }
    });
    view! {
        <section class="maps">
            <div class="above">
                <h1>
                    {format!(
                        "{} of {} squares",
                        crate::plural(charts.len(), "map"),
                        rows.len() * columns.len(),
                    )}
                </h1>
            </div>
            {dated}
            {alone}
            <div class="atlas">{maps}</div>
            <div class="whole-view">{whole}</div>
        </section>
    }
    .into_any()
}
