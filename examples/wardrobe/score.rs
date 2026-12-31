use praxis_log::Action;
use praxis_scene::{Applies, Item, Surface, glyph, item, real, staged};
use std::collections::{BTreeMap, BTreeSet};

const REACH: usize = 9;

const GUTTER: f64 = 132.0;

const COLUMN: f64 = 48.0;

const ROW: f64 = 14.0;

const LINE: f64 = 12.0;

struct Mark<'a> {
    id: &'a String,
    noun: &'static str,
    class: &'static str,
    text: String,
    place: [f64; 4],
}

fn prefixed<'a>(found: Vec<(&'a String, String)>, sign: &str) -> Vec<(&'a String, String)> {
    found
        .into_iter()
        .map(|(id, text)| (id, format!("{sign}{text}")))
        .collect()
}

fn spread<'a>(
    found: Vec<(&'a String, String)>,
    noun: &'static str,
    class: &'static str,
    [x, y, wide, high]: [f64; 4],
) -> Vec<Mark<'a>> {
    let part = wide / real(found.len().max(1));
    found
        .into_iter()
        .enumerate()
        .map(|(at, (id, text))| Mark {
            id,
            noun,
            class,
            text,
            place: [x + real(at) * part + 1.0, y + 1.0, part - 2.0, high - 2.0],
        })
        .collect()
}

pub const VIEW: Surface = Surface {
    name: "score",
    sheet: include_str!("score.css"),
    applies: |_| Applies::No,
    draw: |context| {
        let end = &context.end.view;
        let read = context.read;
        let stated: BTreeMap<String, &String> = end
            .claims
            .keys()
            .filter(|id| end.claims[*id].premises.is_empty())
            .map(|id| ((context.reading)(id), id))
            .collect();
        let find = |text: String| -> Vec<&String> {
            match stated.get(&text) {
                Some(id) => vec![*id],
                None => Vec::new(),
            }
        };
        let named = |text: String, label: &str| -> Vec<(&String, String)> {
            find(text)
                .into_iter()
                .map(|id| (id, label.to_owned()))
                .collect()
        };
        let counted =
            |low: i32, high: i32, said: &dyn Fn(i32) -> String| -> Vec<(&String, String)> {
                (low..=high)
                    .flat_map(|count| {
                        find(said(count))
                            .into_iter()
                            .map(move |id| (id, count.to_string()))
                    })
                    .collect()
            };
        let part = |word: String| -> Vec<&String> {
            match context.parts.get(&word) {
                Some(value) => vec![value],
                None => Vec::new(),
            }
        };
        let pick = |id: &String| -> Vec<&String> {
            match end.claims.get_key_value(id) {
                Some((key, _)) => vec![key],
                None => Vec::new(),
            }
        };
        let days: Vec<(usize, &String)> = (1..=REACH)
            .flat_map(|at| {
                part(format!("day-{at}"))
                    .into_iter()
                    .map(move |day| (at, day))
            })
            .collect();
        let hours: Vec<&String> = (1..=REACH)
            .flat_map(|at| part(format!("hour-{at}")))
            .collect();
        let rails: Vec<(&'static str, Vec<&String>)> = ["top", "legwear", "footwear"]
            .into_iter()
            .map(|place| {
                (
                    place,
                    (1..=REACH)
                        .flat_map(|at| part(format!("{place}-{at}")))
                        .collect(),
                )
            })
            .collect();
        let events = ROW + (real(hours.len()) + 3.0) * LINE;
        let needs = events + LINE;
        let verdicts = needs + LINE;
        let (bottom, bands) = rails.iter().fold(
            (verdicts + LINE + 6.0, Vec::<f64>::new()),
            |(y, held), (_, names)| {
                (
                    y + LINE + real(names.len()) * ROW + 6.0,
                    held.into_iter().chain([y]).collect(),
                )
            },
        );
        let across = |at: usize| -> f64 { GUTTER + real(at) * COLUMN - COLUMN };
        let skies: Vec<Mark<'_>> = days
            .iter()
            .flat_map(|(at, day)| {
                let row = |index: usize| -> [f64; 4] {
                    [across(*at), ROW + real(index) * LINE, COLUMN, LINE]
                };
                hours
                    .iter()
                    .enumerate()
                    .flat_map(|(index, hour)| {
                        spread(
                            counted(-30, 50, &|count| {
                                format!(
                                    "At {hour}:00 on {day} the temperature is {count} degrees \
                                     Celsius."
                                )
                            }),
                            "A reading",
                            "token reading",
                            row(index),
                        )
                    })
                    .chain(spread(
                        named(format!("On {day} no rain falls."), "0")
                            .into_iter()
                            .chain(counted(1, 150, &|count| {
                                format!("On {day}, {count} mm of rain falls.")
                            }))
                            .collect(),
                        "A reading",
                        "token reading",
                        row(hours.len()),
                    ))
                    .chain(spread(
                        counted(0, 200, &|count| {
                            format!("On {day} the wind blows at {count} km/h.")
                        }),
                        "A reading",
                        "token reading",
                        row(hours.len() + 1),
                    ))
                    .chain(spread(
                        named(format!("On {day} the sun does not shine."), "0")
                            .into_iter()
                            .chain(named(format!("On {day} the sun shines for 1 hour."), "1"))
                            .chain(counted(2, 24, &|count| {
                                format!("On {day} the sun shines for {count} hours.")
                            }))
                            .collect(),
                        "A reading",
                        "token reading",
                        row(hours.len() + 2),
                    ))
                    .collect::<Vec<Mark<'_>>>()
            })
            .collect();
        let dated: Vec<Mark<'_>> = days
            .iter()
            .flat_map(|(at, _)| {
                spread(
                    [("formal", "▣"), ("sport", "△"), ("outdoors", "∿")]
                        .iter()
                        .flat_map(|(word, sign)| {
                            part(format!("{word}-{at}"))
                                .into_iter()
                                .flat_map(|label| pick(&(context.id)(label)))
                                .map(|id| (id, (*sign).to_owned()))
                                .collect::<Vec<(&String, String)>>()
                        })
                        .collect(),
                    "An appointment",
                    "token event",
                    [across(*at), events, COLUMN, LINE],
                )
            })
            .collect();
        let warmths: Vec<Mark<'_>> = days
            .iter()
            .flat_map(|(at, day)| {
                let half = COLUMN / 2.0;
                [
                    spread(
                        prefixed(
                            counted(-40, 40, &|count| {
                                format!(
                                    "On {day} the top and the legwear have a warmth of at least \
                                     {count} together."
                                )
                            }),
                            "≥",
                        ),
                        "A bound of warmth",
                        "token bound",
                        [across(*at), needs, half, LINE],
                    ),
                    spread(
                        prefixed(
                            counted(-40, 40, &|count| {
                                format!(
                                    "On {day} the top and the legwear have a warmth of at most \
                                     {count} together."
                                )
                            }),
                            "≤",
                        ),
                        "A bound of warmth",
                        "token bound",
                        [across(*at) + half, needs, half, LINE],
                    ),
                    spread(
                        named(format!("On {day} the wearer is warm enough."), "warm"),
                        "A verdict",
                        "token verdict",
                        [across(*at), verdicts, half, LINE],
                    ),
                    spread(
                        named(format!("On {day} the wearer is not too warm."), "cool"),
                        "A verdict",
                        "token verdict",
                        [across(*at) + half, verdicts, half, LINE],
                    ),
                ]
                .into_iter()
                .flatten()
                .collect::<Vec<Mark<'_>>>()
            })
            .collect();
        let facts: Vec<Mark<'_>> = rails
            .iter()
            .zip(&bands)
            .flat_map(|((_, names), top)| {
                names
                    .iter()
                    .enumerate()
                    .flat_map(|(row, name)| {
                        let y = top + LINE + real(row) * ROW;
                        [
                            spread(
                                prefixed(
                                    counted(0, 9, &|count| {
                                        format!("The warmth of {name} is {count}.")
                                    }),
                                    "w",
                                ),
                                "A fact of a garment",
                                "token fact",
                                [84.0, y, 16.0, ROW],
                            ),
                            spread(
                                prefixed(
                                    counted(0, 9, &|count| {
                                        format!("The formality of {name} is {count}.")
                                    }),
                                    "f",
                                ),
                                "A fact of a garment",
                                "token fact",
                                [100.0, y, 16.0, ROW],
                            ),
                            spread(
                                named(format!("Water gets into {name}."), "≈"),
                                "A fact of a garment",
                                "token fact",
                                [116.0, y, 14.0, ROW],
                            ),
                        ]
                        .into_iter()
                        .flatten()
                        .collect::<Vec<Mark<'_>>>()
                    })
                    .collect::<Vec<Mark<'_>>>()
            })
            .collect();
        let wash = match bands.as_slice() {
            [first, _, third, ..] => [first + LINE, third - first - LINE - 6.0],
            _ => [0.0, 0.0],
        };
        let frames: Vec<Mark<'_>> = days
            .iter()
            .flat_map(|(at, day)| {
                rails
                    .iter()
                    .zip(&bands)
                    .flat_map(|((place, names), top)| {
                        spread(
                            named(
                                format!(
                                    "On {day} the wearer's {place} is one of {}.",
                                    match names.as_slice() {
                                        [] => String::new(),
                                        [only] => (*only).clone(),
                                        [rest @ .., last] => format!(
                                            "{} or {last}",
                                            rest.iter()
                                                .map(|word| word.as_str())
                                                .collect::<Vec<&str>>()
                                                .join(", ")
                                        ),
                                    }
                                ),
                                "",
                            ),
                            "A list of a place",
                            "list",
                            [across(*at), top + LINE, 6.0, real(names.len()) * ROW],
                        )
                    })
                    .chain(spread(
                        named(
                            format!("The wearer does the laundry on the evening of {day}."),
                            "",
                        ),
                        "The laundry",
                        "laundry",
                        [across(*at) + COLUMN - 4.0, wash[0], 8.0, wash[1]],
                    ))
                    .collect::<Vec<Mark<'_>>>()
            })
            .collect();
        let dressed: Vec<Mark<'_>> = days
            .iter()
            .flat_map(|(at, day)| {
                rails
                    .iter()
                    .zip(&bands)
                    .flat_map(|((place, names), top)| {
                        names
                            .iter()
                            .enumerate()
                            .flat_map(|(row, name)| {
                                let y = top + LINE + real(row) * ROW;
                                [
                                    spread(
                                        named(
                                            format!(
                                                "On {day} the wearer wants {name} as the {place}."
                                            ),
                                            "",
                                        ),
                                        "A wish",
                                        "wish",
                                        [across(*at) + 9.0, y, 22.0, ROW],
                                    ),
                                    spread(
                                        named(
                                            format!("On {day} the wearer's {place} is {name}."),
                                            "",
                                        ),
                                        "A piece of an outfit",
                                        "piece",
                                        [across(*at) + 13.0, y, 14.0, ROW],
                                    ),
                                    spread(
                                        named(
                                            format!("On {day} the wearer's {place} is not {name}."),
                                            "×",
                                        ),
                                        "A denial",
                                        "denial",
                                        [across(*at) + 31.0, y, 14.0, ROW],
                                    ),
                                ]
                                .into_iter()
                                .flatten()
                                .collect::<Vec<Mark<'_>>>()
                            })
                            .collect::<Vec<Mark<'_>>>()
                    })
                    .collect::<Vec<Mark<'_>>>()
            })
            .collect();
        let marks: Vec<Mark<'_>> = [skies, dated, warmths, facts, frames, dressed]
            .into_iter()
            .flatten()
            .collect();
        let nouns: BTreeMap<&String, &'static str> =
            marks.iter().map(|mark| (mark.id, mark.noun)).collect();
        let noun = |id: &String| -> &'static str {
            let entry = &end.claims[id];
            match (nouns.get(id), entry.premises.is_empty(), &entry.conclusion) {
                (Some(known), _, _) => known,
                (None, true, _) => "A statement",
                (None, false, Some(_)) => "A step",
                (None, false, None) => "A NOT",
            }
        };
        let focused: Vec<&String> = pick(&(context.id)(&context.state.focus));
        let current: Vec<&String> = match read.view.actions.last() {
            Some(action) => pick(&action.claim),
            None => Vec::new(),
        };
        let acting: Vec<&String> = current
            .iter()
            .copied()
            .chain(current.iter().flat_map(|id| &end.claims[*id].conclusion))
            .collect();
        let chosen: Vec<&String> = focused.iter().chain(&current).copied().take(1).collect();
        let ordered: Vec<&String> = end
            .order
            .iter()
            .filter(|id| end.claims.contains_key(*id))
            .collect();
        let within = |id: &String| -> Vec<&String> {
            ordered
                .iter()
                .copied()
                .filter(|premise| end.claims[id].premises.contains(*premise))
                .collect()
        };
        let vouched = |id: &String| -> bool {
            read.view
                .accept
                .iter()
                .any(|(claim, _)| [id].contains(&claim))
        };
        let concluding = |id: &String| -> Vec<&String> {
            ordered
                .iter()
                .copied()
                .filter(|step| {
                    read.view
                        .conclusion
                        .contains(&((**step).clone(), id.clone()))
                })
                .collect()
        };
        let upheld = read.upheld();
        let basis = |id: &String| -> Vec<&String> {
            let steps = concluding(id);
            steps
                .iter()
                .copied()
                .filter(|step| upheld.contains(*step))
                .chain(
                    steps
                        .iter()
                        .copied()
                        .filter(|step| read.accepted.contains(*step)),
                )
                .chain(steps.iter().copied())
                .filter(|_| !vouched(id))
                .take(1)
                .flat_map(|step| within(step))
                .collect()
        };
        let outline: Vec<(Vec<&'static str>, Vec<&String>)> = chosen
            .iter()
            .flat_map(|id| {
                let entry = &end.claims[*id];
                match (entry.premises.is_empty(), &entry.conclusion) {
                    (true, _) => vec![
                        (Vec::new(), vec![*id]),
                        (vec!["which a step concludes from"], basis(id)),
                    ],
                    (false, Some(conclusion)) => vec![
                        (vec!["From"], within(id)),
                        (vec!["it follows that"], pick(conclusion)),
                    ],
                    (false, None) => vec![(vec!["These cannot all be true:"], within(id))],
                }
            })
            .collect();
        let told: BTreeSet<&String> = outline
            .iter()
            .flat_map(|(_, ids)| ids.iter().copied())
            .collect();
        let classes = |base: &str, id: &String| -> String {
            std::iter::once(base)
                .chain(read.states(id))
                .chain(told.contains(id).then_some("told"))
                .chain(acting.contains(&id).then_some("now"))
                .chain(focused.contains(&id).then_some("focus"))
                .collect::<Vec<&str>>()
                .join(" ")
        };
        let shown = |base: &str, id: &String| -> Item {
            item("button", &classes(base, id))
                .key(id)
                .title(&format!(
                    "{} ({})",
                    (context.reading)(id),
                    read.states(id).join(", ")
                ))
                .to(&(context.to)(&format!("focus {}", (context.label)(id))))
        };
        let account: Vec<Item> = outline
            .iter()
            .filter(|(_, ids)| !ids.is_empty())
            .flat_map(|(lead, ids)| {
                lead.iter()
                    .map(|words| item("p", "lead").key(words).text(words))
                    .chain(ids.iter().map(|id| {
                    shown("line", id).with([
                        item("span", "glyph")
                            .key("glyph")
                            .text(glyph(&read.states(id))),
                        item("span", "words")
                            .key("words")
                            .text(&(context.reading)(id)),
                    ])
                }))
                .collect::<Vec<Item>>()
            })
            .collect();
        let proved = |exit: u8| -> bool { praxis_log::exit(exit, || true, || false) };
        let firsts: BTreeMap<&String, &Action> = context
            .whole
            .actions
            .iter()
            .rev()
            .map(|action| (&action.claim, action))
            .collect();
        let who: Vec<Item> = chosen
            .iter()
            .map(|id| {
                let writer = match firsts.get(*id) {
                    Some(first) => (context.named)(&first.key),
                    None => "no key".to_owned(),
                };
                item("p", "who").key("who").text(
                    &match (focused.is_empty(), read.view.actions.last()) {
                        (true, Some(action)) => match (
                            firsts
                                .values()
                                .any(|first| [&first.id].contains(&&action.id)),
                            proved(action.exit),
                            context.machines.contains_key(&action.key),
                        ) {
                            (true, _, _) => format!("{}, written by {writer}:", noun(id)),
                            (false, true, true) => format!(
                                "{} that {writer} wrote, proved by {}:",
                                noun(id),
                                (context.named)(&action.key)
                            ),
                            (false, true, false) => format!(
                                "{} that {writer} wrote, signed by {}:",
                                noun(id),
                                (context.named)(&action.key)
                            ),
                            (false, false, _) => format!(
                                "{} that {writer} wrote, run and not proved by {}:",
                                noun(id),
                                (context.named)(&action.key)
                            ),
                        },
                        (false, _) | (true, None) => {
                            format!("{} in focus, written by {writer}:", noun(id))
                        }
                    },
                )
            })
            .collect();
        let lacking = |id: &String| -> usize {
            end.claims[id]
                .premises
                .iter()
                .filter(|premise| !read.accepted.contains(*premise))
                .count()
        };
        let member = |set: &str, id: &String| -> bool {
            match read.view.sets.get(set) {
                Some(members) => members.contains(id),
                None => false,
            }
        };
        let meant = |id: &String| -> String {
            let entry = &end.claims[id];
            let total = entry.premises.len();
            match (
                read.view.claims.contains_key(id),
                read.view.aside.contains(id),
                member("contested", id),
                (entry.premises.is_empty(), &entry.conclusion),
                read.accepted.contains(id),
            ) {
                (false, ..) => "At this position the log does not hold this claim yet.".to_owned(),
                (true, true, ..) => "Set aside: this view leaves the sentence out, so a step \
                                     that rests on it gives its conclusion no support."
                    .to_owned(),
                (true, false, true, ..) => "Contested: one key that this view trusts signed the \
                                            sentence, and another ran it and did not prove it."
                    .to_owned(),
                (true, false, false, (true, _), true) => {
                    match (member("contradiction", id), vouched(id)) {
                        (true, _) => "A contradiction: the view accepts this sentence and every \
                                      other sentence of a proved NOT."
                            .to_owned(),
                        (false, true) => format!(
                            "Accepted: this view trusts {}, who signed the sentence.",
                            read.view
                                .accept
                                .iter()
                                .filter(|(claim, _)| [id].contains(&claim))
                                .map(|(_, key)| (context.named)(key))
                                .collect::<Vec<String>>()
                                .join(" and ")
                        ),
                        (false, false) => "Derived: a proved step concludes the sentence, and \
                                           the view accepts every premise of that step."
                            .to_owned(),
                    }
                }
                (true, false, false, (true, _), false) => match (
                    concluding(id)
                        .into_iter()
                        .filter(|step| read.accepted.contains(*step))
                        .map(|step| lacking(step))
                        .collect::<Vec<usize>>()
                        .as_slice(),
                    concluding(id).as_slice(),
                    read.view
                        .actions
                        .iter()
                        .filter(|action| proved(action.exit) && [id].contains(&&action.claim))
                        .map(|action| (context.named)(&action.key))
                        .collect::<BTreeSet<String>>()
                        .into_iter()
                        .collect::<Vec<String>>()
                        .as_slice(),
                ) {
                    ([lack, ..], _, _) => format!(
                        "Not accepted: a proved step concludes the sentence, and the view does \
                         not accept {lack} of that step's premises."
                    ),
                    ([], [_, ..], _) => "Not accepted: a step concludes the sentence, and no \
                                         key that this view trusts has proved the step."
                        .to_owned(),
                    ([], [], []) => "Not accepted: no key has signed the sentence.".to_owned(),
                    ([], [], some) => format!(
                        "Not accepted: {} signed the sentence, and this view does not trust \
                         that key.",
                        some.join(" and ")
                    ),
                },
                (true, false, false, (false, Some(_)), true) => match lacking(id) {
                    0 => format!(
                        "Proved, and the view accepts all {total} premises, so it accepts the \
                         conclusion."
                    ),
                    lack => format!(
                        "Proved. The view does not accept {lack} of the {total} premises, so \
                         the step gives its conclusion no support here."
                    ),
                },
                (true, false, false, (false, None), true) => match lacking(id) {
                    0 => format!(
                        "A contradiction: the view accepts all {total} sentences, and they \
                         cannot all be true."
                    ),
                    lack => format!(
                        "Proved: the {total} sentences cannot all be true. The view does not \
                         accept {lack} of them, so it reads no contradiction here."
                    ),
                },
                (true, false, false, (false, _), false) => "Written, not yet proved: no key \
                                                            that this view trusts has signed \
                                                            the claim."
                    .to_owned(),
            }
        };
        let label = |key: String, class: &str, text: &str, place: [f64; 4]| -> Item {
            item("span", class).key(&key).text(text).place(place)
        };
        let captions: Vec<Item> = days
            .iter()
            .map(|(at, day)| {
                label(
                    format!("day {at}"),
                    "day",
                    match part(format!("name-{at}")).as_slice() {
                        [short, ..] => short,
                        [] => day,
                    },
                    [across(*at), 0.0, COLUMN, ROW],
                )
            })
            .chain(
                hours
                    .iter()
                    .map(|hour| format!("{hour}:00 °C"))
                    .chain(
                        [
                            "rain mm",
                            "wind km/h",
                            "sun h",
                            "appointment",
                            "warmth",
                            "verdict",
                        ]
                        .map(str::to_owned),
                    )
                    .enumerate()
                    .map(|(index, text)| {
                        label(format!("row {index}"), "side", &text, [
                            0.0,
                            ROW + real(index) * LINE,
                            GUTTER - 4.0,
                            LINE,
                        ])
                    }),
            )
            .chain(rails.iter().zip(&bands).flat_map(|((place, names), top)| {
                std::iter::once(label(format!("band {place}"), "band", place, [
                    0.0,
                    *top,
                    GUTTER + real(days.len()) * COLUMN,
                    LINE,
                ]))
                .chain(names.iter().enumerate().map(|(row, name)| {
                    label(format!("name {name}"), "garment", name, [
                        0.0,
                        top + LINE + real(row) * ROW,
                        82.0,
                        ROW,
                    ])
                }))
                .collect::<Vec<Item>>()
            }))
            .collect();
        let field = item("div", "sheet")
            .key("sheet")
            .place([0.0, 0.0, GUTTER + real(days.len()) * COLUMN, bottom])
            .with(captions.into_iter().chain(marks.iter().map(|mark| {
                shown(mark.class, mark.id)
                    .text(&mark.text)
                    .place(mark.place)
            })));
        let legend = item("div", "legend").key("legend").with(
            [
                ("piece accepted", "", "worn, signed"),
                ("piece accepted derived", "", "worn, derived"),
                ("piece open", "", "not accepted"),
                ("denial accepted", "×", "not worn"),
                ("wish accepted", "", "a wish"),
                ("token accepted", "7", "a reading or a fact"),
                ("token accepted told", "7", "in this step"),
                ("token accepted contradiction", "7", "in a contradiction"),
            ]
            .map(|(class, text, words)| {
                item("span", "entry").key(words).with([
                    item("span", &format!("sample {class}"))
                        .key("sample")
                        .text(text),
                    item("span", "words").key("words").text(words),
                ])
            }),
        );
        let means = chosen.iter().map(|id| {
            item(
                "p",
                match (upheld.contains(*id), member("contradiction", id)) {
                    (false, false) => "means",
                    (true, _) | (false, true) => "means contradiction",
                },
            )
            .key("means")
            .text(&meant(id))
        });
        let position = format!(
            "Step {} of {}",
            read.view.actions.len(),
            context.whole.actions.len()
        );
        Ok(staged(
            "score",
            field,
            std::iter::once(item("p", "step").key("step").text(&position))
                .chain(who)
                .chain(std::iter::once(
                    item("div", "account").key("account").with(account),
                ))
                .chain(means)
                .chain([
                    legend,
                    item("p", "hint")
                        .key("hint")
                        .text("Press a mark or a sentence to read its reasons."),
                ]),
        ))
    },
};
