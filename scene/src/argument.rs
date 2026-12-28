use crate::draw::{Item, item};
use crate::views::{Applies, Context, Surface};
use crate::world::glyph;
use praxis_log::Action;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) static PAGE: Surface = Surface {
    name: "argument",
    sheet: include_str!("argument.css"),
    applies: |_| Applies::Yes,
    draw: |context| Ok(Item::from(Argument(context))),
};

struct Argument<'a, 'b>(&'a Context<'b>);

impl From<Argument<'_, '_>> for Item {
    fn from(Argument(context): Argument<'_, '_>) -> Self {
        let read = context.read;
        let view = &read.view;
        let numbers = &context.whole.numbers;
        let number = |id: &String| match numbers.get(id) {
            Some(number) => *number,
            None => usize::MAX,
        };
        let steps: BTreeMap<(&String, usize), &String> = view
            .conclusion
            .iter()
            .map(|(rule, concluded)| ((concluded, number(rule)), rule))
            .collect();
        let premises: BTreeMap<(&String, usize), &String> = view
            .premise
            .iter()
            .map(|(rule, premise)| ((rule, number(premise)), premise))
            .collect();
        let signs: BTreeMap<(&String, usize), &Action> = view
            .actions
            .iter()
            .enumerate()
            .map(|(at, action)| ((&action.claim, at), action))
            .collect();
        let concluders: BTreeSet<&String> = view.conclusion.iter().map(|(rule, _)| rule).collect();
        let stepped: BTreeSet<&String> = view
            .conclusion
            .iter()
            .map(|(_, concluded)| concluded)
            .collect();
        let upheld = read.upheld();
        let focus = BTreeSet::from([(context.id)(&context.state.focus)]);
        let voices = |id: &String| -> Vec<Item> {
            signs
                .range((id, 0)..=(id, usize::MAX))
                .map(|(_, action)| {
                    let heard = view.keys.contains(&action.key);
                    let by = (context.named)(&action.key);
                    let (class, words, verb) = praxis_log::exit(
                        action.exit,
                        || ("voice says", by.clone(), "signed this as true"),
                        || {
                            (
                                "voice doubts",
                                format!("not proved by {by}"),
                                "signed this as not proved",
                            )
                        },
                    );
                    item(
                        "span",
                        &format!("{class}{}", if heard { " heard" } else { "" }),
                    )
                    .key(&action.key)
                    .text(&format!("{} {words}", if heard { "■" } else { "□" }))
                    .title(&format!(
                        "{by} {verb}, and you {} the word of {by}",
                        if heard { "take" } else { "do not take" }
                    ))
                })
                .collect()
        };
        let statement = |id: &String, role: &str| -> Item {
            let states = read.states(id);
            let reading = (context.reading)(id);
            let state = match (
                states.contains(&"contradiction"),
                states.contains(&"accepted"),
            ) {
                (true, _) => "in a contradiction",
                (false, true) => "accepted",
                (false, false) => "not accepted",
            };
            item(
                "button",
                &format!(
                    "statement {role} {}{}",
                    states.join(" "),
                    if focus.contains(id) { " focus" } else { "" }
                ),
            )
            .key(id)
            .title(&format!("{reading} It is {state}."))
            .to(&(context.to)(&format!("focus {}", (context.label)(id))))
            .with([
                item("span", "glyph").text(glyph(&states)),
                item("span", "words").text(&reading),
                item("span", "state").text(state),
                item("span", "voices").with(voices(id)),
            ])
        };
        let figure =
            |rule: &String, kind: &str, told: [&str; 3], above: Vec<Item>, below: Item| -> Item {
                let states = read.states(rule);
                let live = upheld.contains(rule);
                let [holds, lacks, unheard] = told;
                item(
                    "div",
                    &format!(
                        "figure {kind} {}{}",
                        states.join(" "),
                        if live { " upheld" } else { "" }
                    ),
                )
                .key(rule)
                .with([
                    item("div", "premises").with(above),
                    item("button", "bar")
                        .key(rule)
                        .title(match (live, states.contains(&"accepted")) {
                            (true, _) => holds,
                            (false, true) => lacks,
                            (false, false) => unheard,
                        })
                        .to(&(context.to)(&format!("focus {}", (context.label)(rule))))
                        .with([
                            item("span", "line"),
                            item("span", "voices").with(voices(rule)),
                        ]),
                    below,
                ])
            };
        let goals: BTreeSet<(usize, &String)> = match view.sets.get("goals") {
            Some(named) => named
                .iter()
                .flat_map(|goal| match view.claims.get_key_value(&(context.id)(goal)) {
                    Some((id, _)) => vec![(number(id), id)],
                    None => Vec::new(),
                })
                .collect(),
            None => BTreeSet::new(),
        };
        let drawn: Vec<(Item, BTreeSet<&String>)> = goals
            .iter()
            .map(|(_, goal)| {
                let (under, order, _) = std::iter::successors(
                    Some((
                        BTreeMap::from([(*goal, usize::MAX)]),
                        vec![*goal],
                        vec![*goal],
                    )),
                    |(under, order, frontier)| match frontier.is_empty() {
                        true => None,
                        false => Some(frontier.iter().fold(
                            (under.clone(), order.clone(), Vec::new()),
                            |grown, conclusion| {
                                steps
                                    .range((*conclusion, 0)..=(*conclusion, usize::MAX))
                                    .fold(grown, |grown, ((_, at), rule)| {
                                        premises.range((*rule, 0)..=(*rule, usize::MAX)).fold(
                                            grown,
                                            |(under, order, next), (_, premise)| {
                                                match under.contains_key(*premise) {
                                                    true => (under, order, next),
                                                    false => (
                                                        under
                                                            .into_iter()
                                                            .chain([(*premise, *at)])
                                                            .collect(),
                                                        order
                                                            .into_iter()
                                                            .chain([*premise])
                                                            .collect(),
                                                        next.into_iter()
                                                            .chain([*premise])
                                                            .collect(),
                                                    ),
                                                }
                                            },
                                        )
                                    })
                            },
                        )),
                    },
                )
                .last()
                .unwrap();
                let figures = order.iter().rev().fold(
                    BTreeMap::<&String, Vec<Item>>::new(),
                    |figures, conclusion| {
                        let made: Vec<Item> = steps
                            .range((*conclusion, 0)..=(*conclusion, usize::MAX))
                            .map(|((_, at), rule)| {
                                figure(
                                    rule,
                                    "step",
                                    [
                                        "This step holds here: a key whose word you take proved \
                                         it, and each statement over the bar is accepted.",
                                        "A key whose word you take proved this step, and a \
                                         statement over the bar is not accepted.",
                                        "This step rests on the word of the keys beside the \
                                         bar, and you take the word of none of them.",
                                    ],
                                    premises
                                        .range((*rule, 0)..=(*rule, usize::MAX))
                                        .flat_map(|(_, premise)| {
                                            match (
                                                under.get(*premise),
                                                figures.get(*premise),
                                                stepped.contains(*premise),
                                            ) {
                                                (Some(opened), Some(above), _) if opened == at => {
                                                    above.clone()
                                                }
                                                (_, _, true) => vec![
                                                    statement(premise, "leaf again").title(
                                                        "The steps that lead to this statement \
                                                         stand at another place in this tree, \
                                                         nearer the question.",
                                                    ),
                                                ],
                                                (_, _, false) => vec![statement(premise, "leaf")],
                                            }
                                        })
                                        .collect(),
                                    statement(conclusion, "conclusion"),
                                )
                            })
                            .collect();
                        match made.is_empty() {
                            true => figures,
                            false => figures.into_iter().chain([(*conclusion, made)]).collect(),
                        }
                    },
                );
                let nots: BTreeSet<(usize, &String)> = view
                    .premise
                    .iter()
                    .filter(|(rule, premise)| {
                        under.contains_key(premise) && !concluders.contains(rule)
                    })
                    .map(|(rule, _)| (number(rule), rule))
                    .collect();
                let shown: BTreeSet<&String> = under
                    .keys()
                    .flat_map(|conclusion| {
                        steps
                            .range((*conclusion, 0)..=(*conclusion, usize::MAX))
                            .map(|(_, rule)| *rule)
                            .chain([*conclusion])
                    })
                    .chain(nots.iter().flat_map(|(_, not)| {
                        premises
                            .range((*not, 0)..=(*not, usize::MAX))
                            .map(|(_, premise)| *premise)
                            .chain([*not])
                    }))
                    .collect();
                (
                    item("section", "proof").key(goal).with([
                        item("div", "question")
                            .key("question")
                            .with([statement(goal, "goal")]),
                        item("div", "steps")
                            .key("steps")
                            .with(match figures.get(*goal) {
                                Some(made) => made.clone(),
                                None => vec![item("p", "none").text(
                                    "No step in the log leads to this statement: it rests on \
                                     the word of the keys named under it.",
                                )],
                            }),
                        item("div", "nots")
                            .key("nots")
                            .with(nots.iter().map(|(_, not)| {
                                figure(
                                    not,
                                    "not",
                                    [
                                        "A key whose word you take says that these cannot all \
                                         be true, and each of them is accepted here, so they \
                                         are in a contradiction.",
                                        "A key whose word you take says that these cannot all \
                                         be true, and one of them is not accepted here.",
                                        "The keys beside the bar say that these cannot all be \
                                         true, and you take the word of none of them.",
                                    ],
                                    premises
                                        .range((*not, 0)..=(*not, usize::MAX))
                                        .map(|(_, premise)| statement(premise, "leaf"))
                                        .collect(),
                                    item("span", "absurd").text("⊥ These cannot all be true."),
                                )
                            })),
                    ]),
                    shown,
                )
            })
            .collect();
        let switches = view
            .actions
            .iter()
            .enumerate()
            .rev()
            .filter(|(_, action)| drawn.iter().any(|(_, shown)| shown.contains(&action.claim)))
            .map(|(at, action)| (&action.key, at))
            .collect::<BTreeMap<&String, usize>>()
            .into_iter()
            .map(|(key, at)| (at, key))
            .collect::<BTreeMap<usize, &String>>()
            .into_values()
            .map(|key| {
                let on = view.keys.contains(key);
                let name = (context.named)(key);
                let act = format!("trust {key}");
                item("button", if on { "switch key on" } else { "switch key" })
                    .key(key)
                    .title(&format!(
                        "{name}: press to {} the word of {name}",
                        if on { "stop taking" } else { "take" }
                    ))
                    .to(&(context.to)(&act))
                    .probe(&act)
                    .with([
                        item("span", "held").text(if on { "■" } else { "□" }),
                        item("span", "called").text(&name),
                    ])
            })
            .collect::<Vec<Item>>();
        item("div", "argument").with([
            item("div", "notes").key("notes").with(
                [
                    item("h2", "whose").key("whose").text("Whose word do you take?"),
                    item("p", "legend").key("voices").text(
                        "■ before a name: you take that key's word. □ before a name: you do \
                         not. Press a name here to change it.",
                    ),
                ]
                .into_iter()
                .chain(switches)
                .chain([item("p", "legend").key("legend").text(
                    "✓ accepted. ○ not accepted. ⊥ in a contradiction. The statements over a \
                     bar lead to the statement under it, and the names beside the bar signed \
                     that step. A heavy bar is a step that is proved and whose statements \
                     above are all accepted.",
                )]),
            ),
            item("div", "proofs")
                .key("proofs")
                .with(match drawn.is_empty() {
                    true => vec![item("p", "none").text(
                        "This view has no goal in the log at this position. Make a goal of a \
                         claim in the row of goals above, and its argument stands here.",
                    )],
                    false => drawn.into_iter().map(|(proof, _)| proof).collect(),
                }),
        ])
    }
}
