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
        let roots: Vec<&String> = goals.iter().map(|(_, goal)| *goal).collect();
        let (under, order, _) = std::iter::successors(
            Some((
                roots
                    .iter()
                    .map(|goal| (*goal, ((usize::MAX, usize::MAX), *goal)))
                    .collect::<BTreeMap<&String, ((usize, usize), &String)>>(),
                roots.clone(),
                roots.clone(),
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
                                        let tree = match under.get(*conclusion) {
                                            Some((_, tree)) => *tree,
                                            None => *conclusion,
                                        };
                                        match under.contains_key(*premise) {
                                            true => (under, order, next),
                                            false => (
                                                under
                                                    .into_iter()
                                                    .chain([(
                                                        *premise,
                                                        ((*at, number(*conclusion)), tree),
                                                    )])
                                                    .collect(),
                                                order.into_iter().chain([*premise]).collect(),
                                                next.into_iter().chain([*premise]).collect(),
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
        let nots: BTreeSet<(usize, usize, &String)> = view
            .premise
            .iter()
            .filter(|(rule, _)| !concluders.contains(rule))
            .flat_map(|(rule, premise)| match under.get(premise) {
                Some((_, tree)) => vec![(rule, number(*tree))],
                None => Vec::new(),
            })
            .collect::<BTreeSet<(&String, usize)>>()
            .into_iter()
            .rev()
            .collect::<BTreeMap<&String, usize>>()
            .into_iter()
            .map(|(not, tree)| (tree, number(not), not))
            .collect();
        let beside: BTreeMap<&String, usize> =
            nots.iter()
                .fold(BTreeMap::new(), |beside, (_, at, not)| {
                    premises
                        .range((*not, 0)..=(*not, usize::MAX))
                        .fold(beside, |beside, (_, premise)| {
                            match under.contains_key(*premise) || beside.contains_key(*premise) {
                                true => beside,
                                false => beside.into_iter().chain([(*premise, *at)]).collect(),
                            }
                        })
                });
        let home = |id: &String| -> (usize, usize) {
            match (under.get(id), beside.get(id)) {
                (Some((opened, _)), _) => *opened,
                (None, Some(at)) => (*at, usize::MAX),
                (None, None) => (usize::MAX, usize::MAX),
            }
        };
        let letters: BTreeMap<&String, String> = steps
            .iter()
            .filter(|((concluded, _), _)| under.contains_key(*concluded))
            .map(|((concluded, at), rule)| ((*at, number(*concluded)), *rule))
            .chain(nots.iter().map(|(_, at, not)| ((*at, usize::MAX), *not)))
            .flat_map(|(place, rule)| {
                premises
                    .range((rule, 0)..=(rule, usize::MAX))
                    .filter(move |(_, premise)| home(**premise) != place)
                    .map(|(_, premise)| (number(*premise), *premise))
            })
            .collect::<BTreeSet<(usize, &String)>>()
            .into_iter()
            .zip((0_usize..).flat_map(|round| {
                ('a'..='z').map(move |letter| match round {
                    0 => letter.to_string(),
                    _ => format!("{letter}{round}"),
                })
            }))
            .map(|((_, id), letter)| (id, letter))
            .collect();
        let upheld = read.upheld();
        let focus = BTreeSet::from([(context.id)(&context.state.focus)]);
        let voices = |id: &String| -> Vec<Item> {
            signs
                .range((id, 0)..=(id, usize::MAX))
                .map(|(_, action)| {
                    let heard = view.keys.contains(&action.key);
                    let by = (context.named)(&action.key);
                    let machine = context.machines.contains_key(&action.key);
                    let kind = if machine { ", a machine," } else { "" };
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
                    .title(&format!(
                        "{by}{kind} {verb}. {mark} {yours} the word of {by}: press to {press} it."
                    ))
                    .to(&(context.to)(&act))
                    .probe(&act)
                    .with(
                        [item("span", "signer").text(&format!("{mark} {words}"))]
                            .into_iter()
                            .chain(machine.then(|| item("span", "machine").text("machine"))),
                    )
                })
                .collect()
        };
        let standing = |states: &[&str]| -> &'static str {
            match (
                states.contains(&"contradiction"),
                states.contains(&"accepted"),
            ) {
                (true, _) => "in a contradiction",
                (false, true) => "accepted",
                (false, false) => "not accepted",
            }
        };
        let pointer = |id: &String| -> Item {
            let states = read.states(id);
            let letter = match letters.get(id) {
                Some(letter) => letter.as_str(),
                None => "",
            };
            item(
                "button",
                &format!(
                    "pointer {}{}",
                    states.join(" "),
                    if focus.contains(id) { " focus" } else { "" }
                ),
            )
            .key(id)
            .title(&format!(
                "This figure uses the statement marked {letter}, which the page draws once: {} \
                 It is {}. Press to bring it into focus.",
                (context.reading)(id),
                standing(&states)
            ))
            .to(&(context.to)(&format!("focus {}", (context.label)(id))))
            .with([
                item("span", "glyph").text(glyph(&states)),
                item("span", "arrow").text("→"),
                item("span", "letter").text(letter),
            ])
        };
        let statement = |id: &String, role: &str| -> Item {
            let states = read.states(id);
            let reading = (context.reading)(id);
            let state = standing(&states);
            let (lettered, marked) = match letters.get(id) {
                Some(letter) => (
                    vec![item("span", "letter").text(letter)],
                    format!(
                        " The page draws it once, here, marked {letter}: each other figure that \
                         uses it shows → {letter}."
                    ),
                ),
                None => (Vec::new(), String::new()),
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
            .title(&format!("{reading} It is {state}.{marked}"))
            .to(&(context.to)(&format!("focus {}", (context.label)(id))))
            .with(
                [item("span", "glyph").text(glyph(&states))]
                    .into_iter()
                    .chain(lettered)
                    .chain([
                        item("span", "words").text(&reading),
                        item("span", "state").text(state),
                    ]),
            )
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
                                "This step holds here: a key whose word you take proved it, and \
                                 each statement under the bar is accepted.",
                                "A key whose word you take proved this step, and a statement \
                                 under the bar is not accepted.",
                                "This step rests on the word of the keys beside the bar, and you \
                                 take the word of none of them.",
                            ],
                            Vec::new(),
                            vec![item("div", "premises").key("premises").with(
                                premises.range((*rule, 0)..=(*rule, usize::MAX)).map(
                                    |(_, premise)| {
                                        match home(*premise) == (*at, number(*conclusion)) {
                                            true => node(
                                                premise,
                                                statement(premise, "premise"),
                                                match figures.get(*premise) {
                                                    Some(stood) => vec![
                                                        item("div", "steps")
                                                            .key("steps")
                                                            .with(stood.clone()),
                                                    ],
                                                    None => Vec::new(),
                                                },
                                            ),
                                            false => pointer(premise),
                                        }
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
        let drawn: Vec<Item> = goals
            .iter()
            .map(|(tree, goal)| {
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
                        .with(nots.iter().filter(|(of, _, _)| of == tree).map(|(_, at, not)| {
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
                                        |(_, premise)| match home(*premise) == (*at, usize::MAX) {
                                            true => node(
                                                premise,
                                                statement(premise, "premise"),
                                                Vec::new(),
                                            ),
                                            false => pointer(premise),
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
