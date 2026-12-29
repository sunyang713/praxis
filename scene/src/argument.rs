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
                    let act = format!("trust {}", action.key);
                    let (mark, yours, press) = if heard {
                        ("■", "You take", "stop taking")
                    } else {
                        ("□", "You do not take", "take")
                    };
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
                        "button",
                        &format!("{class}{}", if heard { " heard" } else { "" }),
                    )
                    .key(&action.key)
                    .text(&format!("{mark} {words}"))
                    .title(&format!(
                        "{by} {verb}. {mark} {yours} the word of {by}: press to {press} it."
                    ))
                    .to(&(context.to)(&act))
                    .probe(&act)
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
            ])
        };
        let node = |id: &String, said: Item, under: Vec<Item>| -> Item {
            item("div", "stated").key(id).with(
                [
                    said,
                    item("div", "voices").key("voices").with(voices(id)),
                ]
                .into_iter()
                .chain(under),
            )
        };
        let figure =
            |rule: &String, kind: &str, told: [&str; 3], top: Vec<Item>, end: Vec<Item>| -> Item {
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
                .with(
                    top.into_iter()
                        .chain([item("div", "rule").key("rule").with([
                            item("button", "bar")
                                .key(rule)
                                .title(match (live, states.contains(&"accepted")) {
                                    (true, _) => holds,
                                    (false, true) => lacks,
                                    (false, false) => unheard,
                                })
                                .to(&(context.to)(&format!("focus {}", (context.label)(rule))))
                                .with([item("span", "line")]),
                            item("span", "voices").with(voices(rule)),
                        ])])
                        .chain(end),
                )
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
        let drawn: Vec<Item> = goals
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
                                         it, and each statement under the bar is accepted.",
                                        "A key whose word you take proved this step, and a \
                                         statement under the bar is not accepted.",
                                        "This step rests on the word of the keys beside the \
                                         bar, and you take the word of none of them.",
                                    ],
                                    Vec::new(),
                                    vec![item("div", "premises").key("premises").with(
                                        premises.range((*rule, 0)..=(*rule, usize::MAX)).map(
                                            |(_, premise)| {
                                                let (said, below) = match (
                                                    under.get(*premise),
                                                    figures.get(*premise),
                                                    stepped.contains(*premise),
                                                ) {
                                                    (Some(opened), Some(stood), _)
                                                        if opened == at =>
                                                    {
                                                        (
                                                            statement(premise, "premise"),
                                                            vec![
                                                                item("div", "steps")
                                                                    .key("steps")
                                                                    .with(stood.clone()),
                                                            ],
                                                        )
                                                    }
                                                    (_, _, true) => (
                                                        statement(premise, "premise again").title(
                                                            "The steps that lead to this \
                                                             statement stand at another place in \
                                                             this tree, nearer the question.",
                                                        ),
                                                        Vec::new(),
                                                    ),
                                                    (_, _, false) => {
                                                        (statement(premise, "premise"), Vec::new())
                                                    }
                                                };
                                                node(premise, said, below)
                                            },
                                        ),
                                    )],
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
                item("section", "proof").key(goal).with([
                    node(
                        goal,
                        statement(goal, "goal"),
                        vec![
                            item("div", "steps")
                                .key("steps")
                                .with(match figures.get(*goal) {
                                    Some(made) => made.clone(),
                                    None => vec![item("p", "none").text(
                                        "No step in the log leads to this statement: it rests \
                                         on the word of the keys named under it.",
                                    )],
                                }),
                        ],
                    ),
                    item("div", "nots")
                        .key("nots")
                        .with(nots.iter().map(|(_, not)| {
                            figure(
                                not,
                                "not",
                                [
                                    "A key whose word you take says that these cannot all be \
                                     true, and each of them is accepted here, so they are in a \
                                     contradiction.",
                                    "A key whose word you take says that these cannot all be \
                                     true, and one of them is not accepted here.",
                                    "The keys beside the bar say that these cannot all be true, \
                                     and you take the word of none of them.",
                                ],
                                vec![item("div", "premises").key("premises").with(
                                    premises.range((*not, 0)..=(*not, usize::MAX)).map(
                                        |(_, premise)| {
                                            node(premise, statement(premise, "premise"), Vec::new())
                                        },
                                    ),
                                )],
                                vec![item("span", "absurd").text("⊥ These cannot all be true.")],
                            )
                        })),
                ])
            })
            .collect();
        item("div", "argument").with([item("div", "proofs").key("proofs").with(
            match drawn.is_empty() {
                true => vec![item("p", "none").text(
                    "This view has no goal in the log at this position. Make a goal of a claim \
                     in the row of goals above, and its argument stands here.",
                )],
                false => drawn,
            },
        )])
    }
}
