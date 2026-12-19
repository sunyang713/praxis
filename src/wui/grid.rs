use super::focus::{self, Scene};
use super::part::{Still, badge, mark, said};
use super::reading::{self, Reading, Verbs};
use super::theme::{Key, Lane, Rules, Theme, Tile, Vocabulary, capital};
use super::{
    Page, Reply, Served, Toggled, encode, html, kept, now, reader, shell, shown, then, toggles,
};
use leptos::prelude::*;
use praxis_core::{Action, View};
use std::collections::BTreeSet;

pub const SETS: [(&str, &str); 7] = [
    ("facts", "(minus * (image (converse premise) *))"),
    (
        "placed",
        "(intersect facts (image (converse cell-1) (image cell-1 *)) \
         (image (converse cell-2) (image cell-2 *)))",
    ),
    ("wrong", "(intersect facts contradiction)"),
    (
        "given",
        "(minus (intersect facts accepted (image (converse accept) (image accept *))) wrong)",
    ),
    (
        "derived",
        "(minus (intersect facts accepted) (union given wrong))",
    ),
    ("empty", "(minus facts (union accepted aside))"),
    ("erased", "(intersect facts aside)"),
];

const ROW: &str = "cell-1";

const COLUMN: &str = "cell-2";

const DIGIT: &str = "cell";

pub const RELATIONS: [&str; 3] = [ROW, COLUMN, DIGIT];

const TONES: [(&str, &str); 2] = [("contradiction", "!"), ("contested", "±")];

const LANES: [Lane; 5] = [
    Lane {
        set: "empty",
        tone: "",
        icon: "○",
        title: "Empty",
        words: "A fact that is neither filled nor erased: no solver confirmed it, and no filled step concludes it from filled reasons.",
    },
    Lane {
        set: "given",
        tone: "accepted",
        icon: "✓",
        title: "Given",
        words: "A solver confirmed the fact, and the fact is in no error.",
    },
    Lane {
        set: "derived",
        tone: "accepted",
        icon: "⇒",
        title: "Derived",
        words: "A filled step concludes the fact from filled reasons, no solver confirmed it, and the fact is in no error.",
    },
    Lane {
        set: "wrong",
        tone: "contradiction",
        icon: "!",
        title: "Wrong",
        words: "The fact is filled, and so are a conflict that names it and every other fact that the conflict names.",
    },
    Lane {
        set: "erased",
        tone: "aside",
        icon: "⊖",
        title: "Erased",
        words: "The named view sets the fact aside, so the fact is not filled in this view.",
    },
];

const READING: Reading = Reading {
    sets: &SETS,
    lanes: &LANES,
    others: &[
        ("aside", ("aside", "⊖", "Erased")),
        ("contradiction", ("contradiction", "!", "Wrong")),
        ("accepted", ("accepted", "✓", "Filled")),
        ("not-proved", ("not-proved", "✗", "Not confirmed")),
    ],
    otherwise: ("open", "○", "Empty"),
    flags: &[("contested", "±", "disputed")],
    stated: &[
        ("Steps that conclude it", "(image (converse conclusion) {})"),
        (
            "A reason of",
            "(intersect (image (converse premise) {}) (image (converse conclusion) *))",
        ),
        (
            "Conflicts that name it",
            "(minus (image (converse premise) {}) (image (converse conclusion) *))",
        ),
    ],
    ruled: &[
        ("Its reasons", "(image premise {})"),
        ("The fact it concludes", "(image conclusion {})"),
    ],
    machines: "Solvers",
    verbs: Verbs {
        stated: "{} was written",
        follows: "{} follows from {}",
        clash: "{} cannot all be filled",
        proved: "the solver {} confirmed {}",
        refused: "the solver {} did not confirm {}",
    },
    words: Vocabulary {
        claim: "fact",
        premise: "reason",
        proposition: "fact",
        rule: "step",
        not: "conflict",
        machine: "solver",
        key: "player",
        action: "move",
        sign: "check",
        aside: "erased",
        goals: "objectives",
        needed: "in play",
        work_left: "unsolved",
        order: "solver order",
        accepted: "filled",
        contradiction: "error",
        proved: "confirmed",
        not_proved: "did not confirm",
        listed: "The facts that are not erased",
        reading: "A solver that reads the source confirms only that the source states a fact, not that the fact holds. Each fact below is concluded by a step whose one reason is the source.",
        level: "At level k, every k facts have their k + 1 steps: one for each fact, that it is filled when the others are, and one conflict, that they cannot all be filled.",
    },
    glossary: "The grid's words, and the word of Praxis that each stands for",
    glossed: &[
        (
            "reason",
            "premise",
            "a fact that a step names as one of its inputs",
        ),
        (
            "step",
            "claim with premises",
            "its reasons imply the fact that it concludes",
        ),
        (
            "conflict",
            "NOT",
            "a step with no conclusion: the facts it names cannot all be filled",
        ),
        (
            "solver",
            "machine",
            "a program that confirms a fact or does not; a person's solver asks that person",
        ),
        (
            "confirmed",
            "accept",
            "a solver proved the fact: a sign of exit 0 that counts",
        ),
        (
            "did not confirm",
            "reject",
            "a solver did not prove the fact: a sign of exit 1 that counts",
        ),
        (
            "check",
            "sign action",
            "one run of a solver on a fact, confirmed or not, signed by a player",
        ),
        (
            "filled",
            "accepted",
            "confirmed, or concluded by a filled step from filled reasons",
        ),
        (
            "error",
            "contradiction",
            "a conflict is filled, and so is every fact that it names",
        ),
        (
            "disputed",
            "contested",
            "one solver confirmed the fact and another did not",
        ),
        (
            "erased",
            "set aside",
            "the named view sets the fact aside, so the fact is not filled in this view",
        ),
        (
            "objectives",
            "goals",
            "the facts that the named view wants filled",
        ),
        (
            "in play",
            "needed",
            "an objective, and each step for a fact in play with the step's reasons",
        ),
        (
            "unsolved",
            "work left",
            "in play, and neither filled nor erased",
        ),
        (
            "solver order",
            "machine order",
            "the solvers that praxis work runs on an unsolved fact, the most exact first",
        ),
        (
            "move",
            "action",
            "one entry of the log: a fact or a step written, or a check",
        ),
        (
            "player",
            "key",
            "what signs each move; its id is the one name of a person, a script, or a session",
        ),
        (
            "cell-1, cell-2, cell",
            "named relations",
            "the row, the column, and the digit that the logic kit reads in a fact that asserts (= (cell R C) D)",
        ),
    ],
};

fn english(read: &View, id: &str) -> String {
    read.relation(crate::logic::READING)
        .into_iter()
        .flatten()
        .find(|(claim, _)| claim == id)
        .map_or_else(|| said(read, id), |(_, line)| line.clone())
}

fn status(read: &View, id: &str, _: Option<&str>) -> super::Word {
    reading::status(&READING, read, id)
}

fn told(read: &View, action: &Action, claim: &dyn Fn(&str) -> AnyView) -> (&'static str, AnyView) {
    reading::told(&READING.verbs, read, action, claim)
}

pub const THEME: Theme = Theme {
    name: "grid",
    tiles: &[
        Tile {
            set: "empty",
            icon: "○",
            words: "empty",
            term: "empty",
        },
        Tile {
            set: "given",
            icon: "✓",
            words: "given",
            term: "given",
        },
        Tile {
            set: "derived",
            icon: "⇒",
            words: "derived",
            term: "derived",
        },
        Tile {
            set: "wrong",
            icon: "!",
            words: "wrong",
            term: "wrong",
        },
        Tile {
            set: "contested",
            icon: "±",
            words: "disputed",
            term: "contested",
        },
        Tile {
            set: "erased",
            icon: "⊖",
            words: "erased",
            term: "erased",
        },
    ],
    search: "Search the facts  ·  press /",
    sheet: include_str!("grid.css"),
    hint: "No fact is in focus. Click a digit or a fact to read it here in full.",
    lanes: &LANES,
    rules: Rules::Lines,
    key: Key {
        marks: &[("k", "", "a fact", "A fact: a claim with no premises.")],
        focused: "the fact in focus",
        lines: &[
            (
                "line accepted",
                "from a filled fact to the fact that a step concludes from it",
            ),
            ("line contested", "from a disputed fact"),
            ("line contradiction", "from a fact in an error"),
            ("line", "from a fact not filled"),
        ],
        how: "click a fact to read it · drag to move · pinch to zoom · double-click to see the whole graph",
    },
    changed: [
        "no longer filled",
        "newly in an error",
        "newly filled",
        "no longer in an error",
    ],
    unchanged: "No fact became filled or stopped being filled at this move, and no error began or ended.",
    told,
    words: READING.words,
    status,
    card: |read, id, _| reading::card(&READING, read, id),
    pane,
    glossary: || reading::glossary(&READING),
};

fn pane(end: &View, read: &View, scene: Scene<'_>, asked: &str) -> AnyView {
    reading::controlled(
        &READING,
        told,
        end,
        read,
        scene,
        asked,
        reading::control(end, read, scene, asked, ["erase", "restore"]),
    )
}

struct Sheet<'a> {
    end: &'a View,
    read: &'a View,
    asked: Option<&'a str>,
    toggled: &'a Toggled,
    at: usize,
}

pub fn listed(served: &Served, params: &[(String, String)]) -> Reply {
    let param = |name: &str| {
        params
            .iter()
            .find(|(named, _)| named == name)
            .map(|(_, value)| value.clone())
    };
    let named_view = param("named")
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
        let moment = then(served, &named_view, &toggled, Some(at))?;
        let scene = Scene {
            named_view: &named_view,
            keep: &keep,
            me: reader(served).map(|me| me.id.as_str()),
            toggled: &toggled,
        };
        let drawing = grid(&Sheet {
            end: &seen.read,
            read: &moment.read,
            asked: asked.as_deref(),
            toggled: &toggled,
            at,
        });
        let title = if at == total {
            "the grid".to_owned()
        } else {
            format!(
                "the grid after {at} of {}",
                crate::plural(total, READING.words.action)
            )
        };
        shell(
            served,
            &moment,
            Page {
                class: "list",
                view: THEME.name,
                named_view: &named_view,
                search: "",
                keep: &keep,
                toggled: &toggled,
                title,
                body: focus::beside(
                    view! {
                        {drawing}
                        {(served.theme.glossary)()}
                    }
                    .into_any(),
                    asked.as_deref().map(|asked| {
                        (served.theme.pane)(&seen.read, &moment.read, scene, asked)
                    }),
                    served.theme.hint,
                    ().into_any(),
                ),
                address: &|other| format!("/?named={}", encode(other)),
            },
        )
    }))
}

fn grid(sheet: &Sheet<'_>) -> AnyView {
    let Sheet {
        end,
        read,
        asked,
        toggled,
        at,
    } = *sheet;
    let member = |set: &str, id: &str| {
        read.sets
            .get(set)
            .is_some_and(|members| members.contains(id))
    };
    let values = |name: &str, id: &str| -> Vec<&String> {
        read.relation(name)
            .into_iter()
            .flatten()
            .filter(|(claim, _)| claim == id)
            .map(|(_, value)| value)
            .collect()
    };
    let axis = |name: &str| -> Vec<String> {
        end.relation(name)
            .into_iter()
            .flatten()
            .map(|(_, value)| (value.len(), value.clone()))
            .collect::<BTreeSet<(usize, String)>>()
            .into_iter()
            .map(|(_, value)| value)
            .collect()
    };
    let side = |count: usize| {
        (1..=count)
            .find(|side| side * side == count)
            .unwrap_or(count)
            .max(1)
    };
    let (rows, columns) = (axis(ROW), axis(COLUMN));
    let still = use_context::<Still>().is_some();
    let total = end.actions.len();
    let focused = asked.and_then(|asked| crate::named(end, asked).ok());
    let signed: BTreeSet<&String> = read.accept.iter().map(|(claim, _)| claim).collect();
    let rests: BTreeSet<(&String, &String)> = read
        .order
        .iter()
        .filter_map(|rule| read.claims.get(rule).map(|entry| (rule, entry)))
        .filter(|(rule, entry)| {
            !entry.premises.is_empty()
                && member("accepted", rule.as_str())
                && entry
                    .premises
                    .iter()
                    .all(|premise| member("accepted", premise.as_str()))
        })
        .flat_map(|(rule, entry)| {
            std::iter::once(rule)
                .chain(entry.conclusion.iter().filter(|fact| {
                    member("accepted", fact.as_str()) && !signed.contains(fact)
                }))
                .flat_map(move |top| entry.premises.iter().map(move |premise| (top, premise)))
        })
        .collect();
    let cell = |row: &String, column: &String| -> AnyView {
        let here: Vec<&String> = read
            .order
            .iter()
            .filter(|id| {
                !read.aside.contains(*id)
                    && values(ROW, id.as_str()).contains(&row)
                    && values(COLUMN, id.as_str()).contains(&column)
            })
            .collect();
        let tone = TONES
            .iter()
            .find(|(set, _)| here.iter().any(|id| member(set, id.as_str())))
            .copied();
        let marks: Vec<AnyView> = rests
            .iter()
            .filter(|(_, premise)| here.contains(premise))
            .map(|(top, _)| *top)
            .collect::<BTreeSet<&String>>()
            .into_iter()
            .map(|top| {
                let class = if focused.as_ref() == Some(top) {
                    "rest focus"
                } else {
                    "rest"
                };
                view! { <span class=class data-key=top.clone()></span> }.into_any()
            })
            .collect();
        let digits: Vec<AnyView> = here
            .iter()
            .map(|id| {
                let label = crate::label(end, id);
                let written = values(DIGIT, id.as_str())
                    .iter()
                    .map(|digit| digit.as_str())
                    .collect::<Vec<&str>>()
                    .join(",");
                let figure = if written.is_empty() {
                    label.clone()
                } else {
                    written
                };
                let on = member("accepted", id.as_str());
                let text = match (on, signed.contains(*id)) {
                    (true, true) => view! { <b>{figure}</b> }.into_any(),
                    (true, false) => view! { <span>{figure}</span> }.into_any(),
                    (false, _) => view! { <small>{figure}</small> }.into_any(),
                };
                let state = if on { "on" } else { "open" };
                let class = if focused.as_ref() == Some(*id) {
                    "digit focus"
                } else {
                    "digit"
                };
                view! {
                    <li class=state>
                        <a
                            class=class
                            href=focus::on(&label)
                            data-claim
                            data-key=(*id).clone()
                            title=format!("{label}: {}", english(read, id))
                        >
                            {text}
                        </a>
                    </li>
                }
                .into_any()
            })
            .collect();
        let class = tone.map_or_else(
            || "spot cell".to_owned(),
            |(set, _)| format!("spot cell {set}"),
        );
        view! {
            <div
                class=class
                data-row=row.clone()
                data-column=column.clone()
                title=format!("row {row}, column {column}")
            >
                {marks}
                {tone.map(|(_, icon)| view! { <span class="badge">{mark(icon)}</span> })}
                <ul class="nots digits">{digits}</ul>
            </div>
        }
        .into_any()
    };
    let bands: Vec<AnyView> = rows
        .chunks(side(rows.len()))
        .map(|band| {
            let boxes: Vec<AnyView> = columns
                .chunks(side(columns.len()))
                .map(|stack| {
                    let ranks: Vec<AnyView> = band
                        .iter()
                        .map(|row| {
                            let cells: Vec<AnyView> =
                                stack.iter().map(|column| cell(row, column)).collect();
                            view! { <div class="rank">{cells}</div> }.into_any()
                        })
                        .collect();
                    view! { <div class="box">{ranks}</div> }.into_any()
                })
                .collect();
            view! { <div class="band">{boxes}</div> }.into_any()
        })
        .collect();
    let filled = rows
        .iter()
        .flat_map(|row| columns.iter().map(move |column| (row, column)))
        .filter(|(row, column)| {
            read.order.iter().any(|id| {
                member("accepted", id.as_str())
                    && values(ROW, id.as_str()).contains(row)
                    && values(COLUMN, id.as_str()).contains(column)
            })
        })
        .count();
    let off: Vec<AnyView> = read
        .order
        .iter()
        .filter(|id| member("facts", id.as_str()) && !member("placed", id.as_str()))
        .map(|id| {
            view! {
                <li>
                    {badge(status(read, id, None))}
                    {focus::claim(id, &crate::label(end, id))}
                    <span class="said">{english(read, id)}</span>
                </li>
            }
            .into_any()
        })
        .collect();
    let then = (at < total).then(|| {
        view! {
            <p class="note">
                {format!(
                    "The grid after the store's first {at} of {}.",
                    crate::plural(total, READING.words.action),
                )}
            </p>
        }
    });
    let alone = (still && toggled.aside.len() + toggled.restore.len() >= reading::MOST).then(|| {
        view! {
            <p class="note">
                "A written site holds the grid in the view's file and at each single change that a pane's control makes, so no pane of this page draws a control that would make a second."
            </p>
        }
    });
    view! {
        <section class="puzzle">
            <div class="above">
                <h1>
                    {format!(
                        "{filled} of {} cells {}",
                        rows.len() * columns.len(),
                        READING.words.accepted,
                    )}
                </h1>
            </div>
            {then}
            {alone}
            <div class="frame">{bands}</div>
            <h2>{format!("{}s that no cell holds", capital(READING.words.claim))}</h2>
            <ul class="nots unplaced">{off}</ul>
        </section>
    }
    .into_any()
}
