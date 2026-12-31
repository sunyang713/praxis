use praxis_log::Action;
use praxis_scene::{Applies, Item, Mark, Surface, glyph, item, real, staged};
use std::collections::{BTreeMap, BTreeSet};

const REACH: usize = 9;

const KEYS: usize = 3;

const WIDE: f64 = 264.0;

const HIGH: f64 = 221.0;

const FROM: f64 = 9.0;

const CLEAR: f64 = 4.5;

const GAUGE: f64 = 6.6;

fn found<'a, T>(
    stated: &BTreeMap<String, &'a String>,
    tries: impl Iterator<Item = (String, T)>,
) -> Vec<(&'a String, T)> {
    tries
        .flat_map(|(sentence, what)| match stated.get(&sentence) {
            Some(id) => vec![(*id, what)],
            None => Vec::new(),
        })
        .collect()
}

fn triples() -> impl Iterator<Item = [usize; 3]> {
    (1..=REACH).flat_map(|down| {
        (1..=REACH).flat_map(move |across| (1..=REACH).map(move |digit| [down, across, digit]))
    })
}

fn spans() -> impl Iterator<Item = [usize; 2]> {
    (1..=REACH).flat_map(|low| (low..=REACH).map(move |high| [low, high]))
}

fn holds([down, across, digit]: [usize; 3]) -> String {
    format!("The cell at row {down}, column {across} of the puzzle holds {digit}.")
}

fn slot([wide, high]: [f64; 2], digit: usize) -> [f64; 2] {
    let share = |place: usize, spread: f64| -> f64 {
        0.5 + (real(place) - real(KEYS - 1) / 2.0) * spread / real(KEYS)
    };
    [
        wide * share(digit.saturating_sub(1) % KEYS, 0.75),
        high * share(digit.saturating_sub(1) / KEYS, 0.8),
    ]
}

fn about([x, y]: [f64; 2], [wide, high]: [f64; 2]) -> [f64; 4] {
    [x - wide / 2.0, y - high / 2.0, wide, high]
}

fn listed(words: &[String]) -> String {
    match words {
        [] => String::new(),
        [only] => only.clone(),
        [first, second] => format!("{first} and {second}"),
        [rest @ .., last] => format!("{}, and {last}", rest.join(", ")),
    }
}

fn every(count: usize) -> String {
    match count {
        1 => "the one premise".to_owned(),
        2 => "both premises".to_owned(),
        more => format!("all {more} premises"),
    }
}

fn those(names: &[String]) -> &'static str {
    match names {
        [_] => "that key",
        _ => "those keys",
    }
}

pub const VIEW: Surface = Surface {
    name: "deduction",
    sheet: include_str!("deduction.css"),
    applies: |relations| match relations.get("statement") {
        Some(pairs) => {
            match found(
                &pairs.iter().map(|(id, text)| (text.clone(), id)).collect(),
                triples().map(|numbers| (holds(numbers), ())),
            )
            .as_slice()
            {
                [] => Applies::No,
                _ => Applies::Yes,
            }
        }
        None => Applies::No,
    },
    draw: |context| {
        let end = &context.end.view;
        let read = context.read;
        let logged: Vec<&String> = end
            .order
            .iter()
            .filter(|id| end.claims.contains_key(*id))
            .collect();
        let stated: BTreeMap<String, &String> = logged
            .iter()
            .copied()
            .filter(|id| end.claims[*id].premises.is_empty())
            .map(|id| {
                (
                    String::from_utf8_lossy(&end.claims[id].statement).into_owned(),
                    id,
                )
            })
            .collect();
        let digits = found(&stated, triples().map(|numbers| (holds(numbers), numbers)));
        let strikes = found(
            &stated,
            triples().map(|[down, across, digit]| {
                (
                    format!(
                        "The cell at row {down}, column {across} of the puzzle does not hold \
                         {digit}."
                    ),
                    [down, across, digit],
                )
            }),
        );
        let ranges = found(
            &stated,
            triples()
                .filter(|[_, _, digit]| *digit == 1)
                .map(|[down, across, _]| {
                    (
                        format!(
                            "The cell at row {down}, column {across} of the puzzle holds a digit \
                             from 1 to 9."
                        ),
                        [down, across, 0],
                    )
                }),
        );
        let lanes = found(
            &stated,
            (1..=REACH)
                .map(|row| {
                    (
                        format!(
                            "The nine cells of row {row} of the puzzle hold nine different digits."
                        ),
                        ([row, row, 1, REACH], "A rule of a row"),
                    )
                })
                .chain((1..=REACH).map(|column| {
                    (
                        format!(
                            "The nine cells of column {column} of the puzzle hold nine different \
                             digits."
                        ),
                        ([1, REACH, column, column], "A rule of a column"),
                    )
                })),
        );
        let boxes = found(
            &stated,
            spans().flat_map(|[top, bottom]| {
                spans().map(move |[left, right]| {
                    (
                        format!(
                            "The nine cells of the box of rows {top} to {bottom} and columns \
                             {left} to {right} of the puzzle hold nine different digits."
                        ),
                        ([top, bottom, left, right], "A rule of a box"),
                    )
                })
            }),
        );
        let proved = |exit: u8| -> bool { praxis_log::exit(exit, || true, || false) };
        let backed: BTreeSet<&String> = end
            .conclusion
            .iter()
            .map(|(_, conclusion)| conclusion)
            .chain(
                context
                    .whole
                    .actions
                    .iter()
                    .filter(|action| {
                        proved(action.exit) && context.machines.contains_key(&action.key)
                    })
                    .map(|action| &action.claim),
            )
            .collect();
        let supposed: Vec<[usize; 3]> = digits
            .iter()
            .filter(|(id, _)| !backed.contains(*id))
            .map(|(_, numbers)| *numbers)
            .collect();
        let given = |first: [usize; 3], then: [usize; 3], list: usize| {
            (
                format!(
                    "If the cell at row {}, column {} of the puzzle holds {}, then the cell at \
                     row {}, column {} of the puzzle {} {}.",
                    first[0],
                    first[1],
                    first[2],
                    then[0],
                    then[1],
                    ["holds", "does not hold"][list],
                    then[2]
                ),
                (first, then, list),
            )
        };
        let sequels = found(
            &stated,
            supposed.iter().flat_map(|first| {
                triples().flat_map(move |then| [given(*first, then, 0), given(*first, then, 1)])
            }),
        );
        let links = found(
            &stated,
            supposed
                .iter()
                .copied()
                .chain(
                    sequels
                        .iter()
                        .filter(|(_, (_, _, list))| *list == 0)
                        .map(|(_, (_, then, _))| *then),
                )
                .collect::<BTreeSet<[usize; 3]>>()
                .into_iter()
                .flat_map(|first| {
                    triples()
                        .filter(move |[_, _, digit]| *digit == first[2])
                        .map(move |then| given(first, then, 1))
                }),
        );
        let ifs: BTreeMap<&String, ([usize; 3], [usize; 3], usize)> =
            sequels.into_iter().chain(links).collect();
        let placed = || digits.iter().chain(&strikes).chain(&ranges);
        let axis = |part: usize| -> Vec<usize> {
            placed()
                .map(|(_, numbers)| numbers[part])
                .collect::<BTreeSet<usize>>()
                .into_iter()
                .collect()
        };
        let (rows, columns) = (axis(0), axis(1));
        let size = [
            WIDE / real(columns.len().max(1)),
            HIGH / real(rows.len().max(1)),
        ];
        let seat = |[down, across, _]: [usize; 3]| -> Vec<[usize; 2]> {
            rows.iter()
                .enumerate()
                .filter(|(_, row)| **row == down)
                .flat_map(|(y, _)| {
                    columns
                        .iter()
                        .enumerate()
                        .filter(move |(_, column)| **column == across)
                        .map(move |(x, _)| [y, x])
                })
                .collect()
        };
        let spot: BTreeMap<&String, [usize; 2]> = placed()
            .map(|(id, [down, across, _])| {
                (
                    *id,
                    [
                        rows.iter().position(|row| row == down).unwrap(),
                        columns.iter().position(|column| column == across).unwrap(),
                    ],
                )
            })
            .collect();
        let figure: BTreeMap<&String, usize> = strikes
            .iter()
            .map(|(id, numbers)| (*id, numbers[2]))
            .collect();
        let cellular: BTreeSet<&String> = digits.iter().map(|(id, _)| *id).collect();
        let ruling: BTreeSet<&String> = lanes.iter().chain(&boxes).map(|(id, _)| *id).collect();
        let pick = |id: &String| -> Vec<&String> {
            match end.claims.get_key_value(id) {
                Some((key, _)) => vec![key],
                None => Vec::new(),
            }
        };
        let asked: BTreeSet<String> = (context.query)("goals").unwrap().into_iter().collect();
        let kinds: BTreeMap<&String, [&'static str; 2]> = digits
            .iter()
            .map(|(id, _)| (*id, ["A digit of a cell", "the digit"]))
            .chain(
                strikes
                    .iter()
                    .map(|(id, _)| (*id, ["An exclusion", "the exclusion"])),
            )
            .chain(
                ranges
                    .iter()
                    .map(|(id, _)| (*id, ["A rule of one cell", "the rule"])),
            )
            .chain(
                lanes
                    .iter()
                    .chain(&boxes)
                    .map(|(id, (_, a))| (*id, [*a, "the rule"])),
            )
            .chain(
                ifs.keys()
                    .map(|id| (*id, ["A conditional", "the conditional"])),
            )
            .collect();
        let goal: Vec<&String> = logged
            .iter()
            .copied()
            .filter(|id| asked.contains(*id) && !kinds.contains_key(*id))
            .take(1)
            .collect();
        let noun = |id: &String| -> [&'static str; 2] {
            let entry = &end.claims[id];
            match (
                kinds.get(id),
                goal.contains(&id),
                entry.premises.is_empty(),
                &entry.conclusion,
            ) {
                (Some(known), _, _, _) => *known,
                (None, true, _, _) => ["The goal", "the goal"],
                (None, false, true, _) => ["A statement", "the statement"],
                (None, false, false, Some(_)) => ["A step", "the step"],
                (None, false, false, None) => ["A NOT", "the NOT"],
            }
        };
        let focus = (context.id)(&context.state.focus);
        let focused: BTreeSet<&String> = pick(&focus).into_iter().collect();
        let current: BTreeSet<&String> = read
            .view
            .actions
            .iter()
            .rev()
            .take(1)
            .flat_map(|action| pick(&action.claim))
            .collect();
        let chosen: Vec<&String> = focused.iter().chain(&current).copied().take(1).collect();
        let born = |id: &String| -> bool { read.view.claims.contains_key(id) };
        let upheld = read.upheld();
        let vouched: BTreeSet<&String> =
            read.view.accept.iter().map(|(claim, _)| claim).collect();
        let within = |id: &String| -> Vec<&String> {
            logged
                .iter()
                .copied()
                .filter(|premise| end.claims[id].premises.contains(*premise))
                .collect()
        };
        let concluding: BTreeSet<(&String, &String)> = read
            .view
            .conclusion
            .iter()
            .map(|(step, conclusion)| (conclusion, step))
            .collect();
        let best = |id: &String| -> Vec<&String> {
            let all: Vec<&String> = logged
                .iter()
                .copied()
                .filter(|step| concluding.contains(&(id, *step)))
                .collect();
            all.iter()
                .copied()
                .filter(|step| upheld.contains(*step))
                .chain(
                    all.iter()
                        .copied()
                        .filter(|step| read.accepted.contains(*step)),
                )
                .chain(all.iter().copied())
                .take(1)
                .collect()
        };
        let basis: Vec<&String> = chosen
            .iter()
            .flat_map(|id| {
                match (
                    end.claims[*id].premises.is_empty(),
                    vouched.contains(*id),
                ) {
                    (false, _) => vec![*id],
                    (true, false) => best(id),
                    (true, true) => Vec::new(),
                }
            })
            .collect();
        let rests: Vec<&String> = basis.iter().flat_map(|step| within(step)).collect();
        let concluded: Vec<&String> = chosen
            .iter()
            .flat_map(|id| &end.claims[*id].conclusion)
            .flat_map(|id| pick(id))
            .collect();
        let told: BTreeSet<&String> = chosen
            .iter()
            .chain(&rests)
            .chain(&concluded)
            .copied()
            .collect();
        let premised: BTreeSet<&String> = rests.iter().copied().collect();
        let fall: BTreeSet<String> = focused
            .iter()
            .filter(|id| read.accepted.contains(**id))
            .flat_map(|id| {
                (context.probe)(&format!("aside {}", (context.label)(id)))
                    .unwrap()
                    .iter()
                    .filter(|(other, mark)| {
                        matches!(**mark, Mark::Unaccepted) && !focused.contains(*other)
                    })
                    .map(|(other, _)| other.clone())
                    .collect::<Vec<String>>()
            })
            .collect();
        let flags = |id: &String| -> Vec<&'static str> {
            [
                premised.contains(id).then_some("premise"),
                concluded.contains(&id).then_some("concluded"),
                focused.contains(id).then_some("focus"),
                current.contains(id).then_some("now"),
                fall.contains(id).then_some("fall"),
            ]
            .into_iter()
            .flatten()
            .collect()
        };
        let classes = |base: &str, id: &String| -> String {
            std::iter::once(base)
                .chain(read.states(id))
                .chain(flags(id))
                .collect::<Vec<&str>>()
                .join(" ")
        };
        let quoted = |id: &String| -> String { format!("“{}”", (context.reading)(id)) };
        let titled = |id: &String| -> String {
            format!(
                "{} Here it is {}.",
                (context.reading)(id),
                read.states(id)
                    .into_iter()
                    .map(|state| match state {
                        "unborn" => "outside the log at this position",
                        "contradiction" => "in a contradiction",
                        "aside" => "set aside",
                        "contested" => "contested",
                        "derived" => "derived",
                        "accepted" => "accepted",
                        "open" => "not yet accepted",
                        _ => "in a state that the page does not name",
                    })
                    .collect::<Vec<&str>>()
                    .join(" and ")
            )
        };
        let focusing =
            |id: &String| -> String { (context.to)(&format!("focus {}", (context.label)(id))) };
        let shown = |base: &str, id: &String| -> Item {
            item("button", &classes(base, id))
                .key(id)
                .title(&titled(id))
                .to(&focusing(id))
        };
        let line = |id: &String| -> Item {
            shown("line", id).with([
                item("span", "glyph")
                    .key("glyph")
                    .text(glyph(&read.states(id))),
                item("span", "words")
                    .key("words")
                    .text(&(context.reading)(id)),
            ])
        };
        let lead = |key: &str, text: &str| -> Item { item("p", "lead").key(key).text(text) };
        let account: Vec<Item> = chosen
            .iter()
            .flat_map(|id| {
                let entry = &end.claims[*id];
                let from = rests.iter().map(|premise| line(premise));
                match (
                    entry.premises.is_empty(),
                    &entry.conclusion,
                    basis.as_slice(),
                ) {
                    (true, _, []) => vec![line(id)],
                    (true, _, [_, ..]) => std::iter::once(line(id))
                        .chain([lead("by", "which a step concludes from")])
                        .chain(from)
                        .collect(),
                    (false, Some(_), _) => std::iter::once(lead("from", "From"))
                        .chain(from)
                        .chain([lead("so", "it follows that")])
                        .chain(concluded.iter().map(|held| line(held)))
                        .collect(),
                    (false, None, _) => {
                        std::iter::once(lead("not", "These cannot all be true:"))
                            .chain(from)
                            .collect()
                    }
                }
            })
            .collect();
        let firsts: BTreeMap<&String, &Action> = context
            .whole
            .actions
            .iter()
            .rev()
            .map(|action| (&action.claim, action))
            .collect();
        let signed = |id: &String| -> Vec<String> {
            read.view
                .actions
                .iter()
                .filter(|action| proved(action.exit) && [id].contains(&&action.claim))
                .map(|action| (context.named)(&action.key))
                .fold(Vec::new(), |held: Vec<String>, name| {
                    if held.contains(&name) {
                        held
                    } else {
                        held.into_iter().chain([name]).collect()
                    }
                })
        };
        let keyed = |pairs: &BTreeSet<(String, String)>, id: &String| -> Vec<String> {
            pairs
                .iter()
                .filter(|(claim, _)| [id].contains(&claim))
                .map(|(_, key)| (context.named)(key))
                .collect()
        };
        let who: Vec<Item> = chosen
            .iter()
            .map(|id| {
                let [a, _] = noun(id);
                item("p", "who").key("who").text(
                    &match (
                        focused.contains(*id),
                        read.view.actions.last(),
                        signed(id).as_slice(),
                    ) {
                        (false, Some(action), _) => {
                            match (
                                firsts.get(&action.claim),
                                firsts
                                    .values()
                                    .any(|first| [&first.id].contains(&&action.id)),
                            ) {
                                (Some(first), false) => format!(
                                    "{a} that {} wrote, {} {}:",
                                    (context.named)(&first.key),
                                    match (
                                        proved(action.exit),
                                        context.machines.contains_key(&action.key),
                                    ) {
                                        (true, true) => "proved by",
                                        (true, false) => "signed by",
                                        (false, _) => "not proved by",
                                    },
                                    (context.named)(&action.key)
                                ),
                                (Some(_), true) | (None, _) => format!(
                                    "{a}, written by {}:",
                                    (context.named)(&action.key)
                                ),
                            }
                        }
                        (true, _, []) | (false, None, []) => format!("{a} in focus:"),
                        (true, _, some) | (false, None, some) => {
                            format!("{a} in focus, signed by {}:", listed(some))
                        }
                    },
                )
            })
            .collect();
        let member = |set: &str, id: &String| -> bool {
            match read.view.sets.get(set) {
                Some(members) => members.contains(id),
                None => false,
            }
        };
        let lacking = |id: &String| -> Vec<&String> {
            within(id)
                .into_iter()
                .filter(|premise| !read.accepted.contains(*premise))
                .collect()
        };
        let balked = |id: &String| -> String {
            match keyed(&read.view.reject, id).as_slice() {
                [] => String::new(),
                some => format!(" {} ran it and did not prove it.", listed(some)),
            }
        };
        let proving: Vec<(&String, &String)> = logged
            .iter()
            .copied()
            .filter(|step| read.accepted.contains(*step))
            .flat_map(|step| match &end.claims[step].conclusion {
                Some(conclusion) => vec![(step, conclusion)],
                None => Vec::new(),
            })
            .filter(|(_, conclusion)| !read.accepted.contains(*conclusion))
            .collect();
        let reached = |seed: &String| -> BTreeSet<&String> {
            std::iter::successors(
                Some(pick(seed).into_iter().collect::<BTreeSet<&String>>()),
                |held| {
                    let more: BTreeSet<&String> = held
                        .iter()
                        .copied()
                        .chain(
                            proving
                                .iter()
                                .filter(|(step, _)| {
                                    end.claims[*step].premises.iter().all(|premise| {
                                        read.accepted.contains(premise) || held.contains(premise)
                                    })
                                })
                                .map(|(_, conclusion)| *conclusion),
                        )
                        .collect();
                    (more.len() > held.len()).then_some(more)
                },
            )
            .last()
            .unwrap()
        };
        let derived: BTreeSet<&String> =
            proving.iter().map(|(_, conclusion)| *conclusion).collect();
        let loose: BTreeSet<&String> = proving
            .iter()
            .flat_map(|(step, _)| end.claims[*step].premises.iter())
            .filter(|premise| !read.accepted.contains(*premise) && !derived.contains(*premise))
            .collect();
        let culprits = |lacked: &[&String]| -> Vec<&String> {
            logged
                .iter()
                .copied()
                .filter(|root| {
                    loose.contains(*root) && (lacked.len() > 1 || !lacked.contains(root))
                })
                .filter(|root| {
                    let held = reached(root);
                    lacked.iter().all(|sentence| held.contains(*sentence))
                })
                .collect()
        };
        let traced = |lacked: &[&String], roots: &[&String]| -> String {
            let them = match lacked {
                [_] => "it",
                _ => "them",
            };
            match roots {
                [] => String::new(),
                [root] => format!(
                    " Proved steps conclude {them} from sentences that the view accepts and \
                     one more, {} {}, which therefore cannot be true here.",
                    noun(root)[1],
                    quoted(root)
                ),
                more => format!(
                    " Proved steps conclude {them} from sentences that the view accepts and \
                     any one of {}, so none of those can be true here.",
                    listed(
                        &more
                            .iter()
                            .map(|root| quoted(root))
                            .collect::<Vec<String>>()
                    )
                ),
            }
        };
        let denied = |id: &String| -> bool {
            logged.iter().copied().any(|not| {
                match (
                    &end.claims[not].conclusion,
                    end.claims[not].premises.contains(id),
                ) {
                    (None, true) => read.accepted.contains(not) && lacking(not).len() == 1,
                    (Some(_), _) | (None, false) => false,
                }
            })
        };
        let clashing = |id: &String| -> bool {
            let held = reached(id);
            logged.iter().copied().any(|not| {
                match (
                    &end.claims[not].conclusion,
                    end.claims[not].premises.is_empty(),
                    read.accepted.contains(not),
                ) {
                    (None, false, true) => match lacking(not).as_slice() {
                        [] => false,
                        some => some.iter().all(|sentence| held.contains(*sentence)),
                    },
                    (Some(_), _, _) | (None, true, _) | (None, false, false) => false,
                }
            })
        };
        let meant = |id: &String| -> String {
            let entry = &end.claims[id];
            let [_, the] = noun(id);
            let total = entry.premises.len();
            let missing = lacking(id);
            match (
                born(id),
                read.view.aside.contains(id),
                member("contested", id),
                read.accepted.contains(id),
            ) {
                (true, false, false, held) => {
                    match (entry.premises.is_empty(), &entry.conclusion, held) {
                        (true, _, true) => match (
                            member("contradiction", id),
                            keyed(&read.view.accept, id).as_slice(),
                            basis.as_slice(),
                        ) {
                            (true, _, _) => format!(
                                "In a contradiction: the view accepts {the} and every other \
                                 sentence of a proved NOT over it."
                            ),
                            (false, [], [step, ..]) => format!(
                                "Forced: the view accepts {} of a step that {} proved, and the \
                                 step concludes {the}.",
                                every(end.claims[*step].premises.len()),
                                match keyed(&read.view.accept, step).as_slice() {
                                    [] => "a trusted key".to_owned(),
                                    some => listed(some),
                                }
                            ),
                            (false, [], []) => {
                                format!("Accepted: the view accepts {the} by derivation.")
                            }
                            (false, some, _) => format!(
                                "Accepted: {} signed {the}, and this view trusts {}.",
                                listed(some),
                                those(some)
                            ),
                        },
                        (true, _, false) => match (
                            denied(id) || clashing(id),
                            basis.as_slice(),
                            signed(id).as_slice(),
                            (
                                end.accept.iter().any(|(claim, _)| [id].contains(&claim)),
                                end.conclusion
                                    .iter()
                                    .any(|(_, concluded)| [id].contains(&concluded)),
                            ),
                        ) {
                            (true, _, _, _) => {
                                if denied(id) {
                                    format!(
                                        "Refuted: the view accepts every other sentence of a \
                                         proved NOT over {the}, so {the} cannot be true here."
                                    )
                                } else {
                                    format!(
                                        "Refuted: from {the} and sentences that the view \
                                         accepts, proved steps conclude each sentence that the \
                                         view does not accept of a proved NOT, so {the} cannot \
                                         be true here."
                                    )
                                }
                            }
                            (false, [step, ..], _, _) => {
                                match (read.accepted.contains(*step), lacking(step).len()) {
                                    (true, lack) => format!(
                                        "Not yet accepted: a proved step concludes {the}, and \
                                         the view does not accept {lack} of the step's {} \
                                         premises.",
                                        end.claims[*step].premises.len()
                                    ),
                                    (false, _) => format!(
                                        "Not yet accepted: a step concludes {the}, and no key \
                                         that this view trusts has proved the step."
                                    ),
                                }
                            }
                            (false, [], [], _) => {
                                format!("Not accepted: no key has signed {the}.")
                            }
                            (false, [], some, (true, _)) => format!(
                                "Not yet accepted: {} signed {the}, and this view does not \
                                 trust {}. A key that this view trusts signs {the} later in \
                                 the log.",
                                listed(some),
                                those(some)
                            ),
                            (false, [], some, (false, true)) => format!(
                                "Not yet accepted: {} signed {the}, this view does not trust \
                                 {}, and at this position no step concludes {the}.",
                                listed(some),
                                those(some)
                            ),
                            (false, [], some, (false, false)) => format!(
                                "Supposed, not accepted: {} signed {the}, this view does not \
                                 trust {}, and no step of the log concludes {the}.",
                                listed(some),
                                those(some)
                            ),
                        },
                        (false, Some(conclusion), true) => match (
                            missing.len(),
                            read.accepted.contains(conclusion),
                        ) {
                            (0, true) => format!(
                                "Forced: the view accepts {}, so it accepts the conclusion.",
                                every(total)
                            ),
                            (0, false) => format!(
                                "Proved: the view accepts {}, and it sets the conclusion aside.",
                                every(total)
                            ),
                            (lack, _) => format!(
                                "Proved. The conclusion follows once the view accepts every \
                                 premise: here it does not accept {lack} of the {total}."
                            ),
                        },
                        (false, Some(_), false) => format!(
                            "Proposed, not yet proved: no key that this view trusts has signed \
                             the step.{}",
                            balked(id)
                        ),
                        (false, None, true) => match (
                            missing.as_slice(),
                            total,
                            culprits(&missing).as_slice(),
                        ) {
                            ([], _, _) => format!(
                                "A contradiction: the view accepts all {total} sentences, and \
                                 they cannot all be true."
                            ),
                            ([only], 1, _) => format!(
                                "Refuted: a proved NOT says that {} {} is not true.",
                                noun(only)[1],
                                quoted(only)
                            ),
                            ([only], 2, roots) => format!(
                                "Refuted: the view accepts the other sentence, so {} {} cannot \
                                 be true here.{}",
                                noun(only)[1],
                                quoted(only),
                                traced(&missing, roots)
                            ),
                            ([only], all, roots) => format!(
                                "Refuted: the view accepts the other {} sentences, so {} {} \
                                 cannot be true here.{}",
                                all - 1,
                                noun(only)[1],
                                quoted(only),
                                traced(&missing, roots)
                            ),
                            (more, _, []) => format!(
                                "No contradiction here: the view does not accept {} of the \
                                 {total} sentences.",
                                more.len()
                            ),
                            (more, _, roots) => format!(
                                "Refuted: the view does not accept {} of the {total} \
                                 sentences.{}",
                                more.len(),
                                traced(more, roots)
                            ),
                        },
                        (false, None, false) => format!(
                            "Claimed, not yet proved: no key that this view trusts has signed \
                             the NOT.{}",
                            balked(id)
                        ),
                    }
                }
                (false, _, _, _) => {
                    format!("At this position the log does not hold {the} yet.")
                }
                (true, true, _, _) => format!("Set aside: this view leaves {the} out."),
                (true, false, true, _) => format!(
                    "Contested: one key that this view trusts signed {the}, and another ran it \
                     and did not prove it."
                ),
            }
        };
        let toll: Vec<Item> = match [
            match fall.iter().filter(|id| cellular.contains(*id)).count() {
                0 => Vec::new(),
                1 => vec!["1 digit".to_owned()],
                more => vec![format!("{more} digits")],
            },
            goal.iter()
                .filter(|id| fall.contains(**id))
                .map(|_| "the goal".to_owned())
                .collect(),
        ]
        .concat()
        .as_slice()
        {
            [] => Vec::new(),
            some => vec![item("p", "toll").key("toll").text(&format!(
                "If the claim in focus were set aside, {} would stop being accepted. A notched \
                 corner marks the cell of each such digit.",
                listed(some)
            ))],
        };
        let cells = |ids: &[&String]| -> BTreeSet<[usize; 2]> {
            ids.iter()
                .flat_map(|id| spot.get(*id))
                .copied()
                .chain(
                    ids.iter()
                        .flat_map(|id| ifs.get(*id))
                        .flat_map(|(first, then, _)| [seat(*first), seat(*then)].concat()),
                )
                .collect()
        };
        let hints: Vec<([usize; 2], usize, usize, &'static str, &String)> = concluded
            .iter()
            .chain(&chosen)
            .chain(&rests)
            .copied()
            .filter(|id| born(id))
            .flat_map(|id| std::iter::repeat(id).zip(ifs.get(id)))
            .flat_map(|(id, (first, then, list))| {
                seat(*first)
                    .into_iter()
                    .map(move |at| (at, first[2], 0, "if", id))
                    .chain(
                        seat(*then)
                            .into_iter()
                            .map(move |at| (at, then[2], *list, "then", id)),
                    )
            })
            .collect();
        let subject = cells(
            &chosen
                .iter()
                .chain(&concluded)
                .copied()
                .collect::<Vec<&String>>(),
        );
        let under = cells(&rests);
        let acting = cells(
            &current
                .iter()
                .copied()
                .chain(current.iter().flat_map(|id| &end.claims[*id].conclusion))
                .collect::<Vec<&String>>(),
        );
        let at = |list: usize, here: [usize; 2]| -> Vec<(&String, usize)> {
            [&digits, &strikes][list]
                .iter()
                .filter(|(id, _)| {
                    spot[*id] == here
                        && born(id)
                        && (read.accepted.contains(*id) || told.contains(*id))
                })
                .map(|(id, numbers)| (*id, numbers[2]))
                .collect()
        };
        let cell = |here: [usize; 2]| -> Item {
            let (marks, outs) = (at(0, here), at(1, here));
            let halves: BTreeSet<(usize, usize)> = hints
                .iter()
                .filter(|hint| hint.0 == here)
                .map(|hint| (hint.1, hint.2))
                .collect();
            let keypad = !marks.iter().any(|(id, _)| read.accepted.contains(*id))
                || outs.iter().any(|(id, _)| told.contains(*id))
                || !halves.is_empty();
            let big = marks.len();
            let rule: Vec<&String> = ranges
                .iter()
                .filter(|(id, _)| spot[*id] == here)
                .map(|(id, _)| *id)
                .take(1)
                .collect();
            let drawn = item(
                "div",
                &std::iter::once("cell")
                    .chain(rule.iter().flat_map(|id| read.states(id)))
                    .chain(subject.contains(&here).then_some("subject"))
                    .chain((subject.contains(&here) && !focused.is_empty()).then_some("focus"))
                    .chain((under.contains(&here) && !subject.contains(&here)).then_some("premise"))
                    .chain(acting.contains(&here).then_some("now"))
                    .chain(
                        digits
                            .iter()
                            .any(|(id, _)| spot[*id] == here && fall.contains(*id))
                            .then_some("fall"),
                    )
                    .collect::<Vec<&str>>()
                    .join(" "),
            )
            .place([
                real(here[1]) * size[0],
                real(here[0]) * size[1],
                size[0],
                size[1],
            ])
            .with(
                std::iter::once(
                    item("span", "face")
                        .key("face")
                        .place([0.0, 0.0, size[0], size[1]])
                        .with([
                            item("span", "inner").key("inner"),
                            item("span", "ruled").key("ruled"),
                        ]),
                )
                .chain(
                    marks
                        .iter()
                        .filter(|(id, digit)| {
                            !keypad
                                || told.contains(*id)
                                || !outs.iter().any(|(_, other)| other == digit)
                        })
                        .enumerate()
                        .map(|(index, (id, digit))| {
                            shown(if keypad { "digit keyed" } else { "digit" }, id)
                                .text(&digit.to_string())
                                .place(if keypad {
                                    about(slot(size, *digit), [13.0, 12.0])
                                } else {
                                    about(
                                        [
                                            size[0] / 2.0
                                                + (real(index) - real(big.max(1) - 1) / 2.0)
                                                    * ((size[0] * 0.75 - 9.5)
                                                        / real(big.max(2) - 1))
                                                    .min(14.4),
                                            size[1] / 2.0,
                                        ],
                                        match big {
                                            1 => [34.0, 34.0],
                                            _ => [18.0, 28.0],
                                        },
                                    )
                                })
                        }),
                )
                .chain(
                    outs.iter()
                        .filter(|(_, digit)| {
                            keypad
                                && !marks
                                    .iter()
                                    .any(|(id, other)| other == digit && told.contains(*id))
                        })
                        .map(|(id, digit)| {
                            shown("digit struck", id)
                                .text(&digit.to_string())
                                .place(about(slot(size, *digit), [12.0, 11.0]))
                        }),
                )
                .chain(
                    halves
                        .iter()
                        .filter(|(digit, _)| {
                            !marks.iter().chain(&outs).any(|(_, other)| other == digit)
                        })
                        .map(|(digit, list)| {
                            let mine = || {
                                hints.iter().filter(move |hint| {
                                    hint.0 == here && hint.1 == *digit && hint.2 == *list
                                })
                            };
                            let id = mine().map(|hint| hint.4).next().unwrap();
                            item(
                                "button",
                                &["digit", ["keyed", "struck"][*list], "hint"]
                                    .into_iter()
                                    .chain(mine().map(|hint| hint.3))
                                    .chain((!read.accepted.contains(id)).then_some("open"))
                                    .chain(focused.contains(id).then_some("focus"))
                                    .collect::<BTreeSet<&str>>()
                                    .into_iter()
                                    .collect::<Vec<&str>>()
                                    .join(" "),
                            )
                            .key(&format!("{id} {digit} {list}"))
                            .title(&titled(id))
                            .to(&focusing(id))
                            .text(&digit.to_string())
                            .place(about(
                                slot(size, *digit),
                                [[13.0, 12.0], [12.0, 11.0]][*list],
                            ))
                        }),
                ),
            );
            match rule.as_slice() {
                [id, ..] => drawn.key(id).title(&titled(id)).to(&focusing(id)),
                [] => drawn
                    .key(&format!("cell {} {}", rows[here[0]], columns[here[1]]))
                    .title(&format!(
                        "The cell at row {}, column {}.",
                        rows[here[0]], columns[here[1]]
                    )),
            }
        };
        let spots: Vec<[usize; 2]> = (0..rows.len())
            .flat_map(|down| (0..columns.len()).map(move |across| [down, across]))
            .collect();
        let deepest = digits
            .iter()
            .flat_map(|(id, _)| context.depths.get(*id))
            .fold(1, |deep, depth| deep.max(*depth));
        let gauges = spots.iter().flat_map(|here| {
            let depth = digits
                .iter()
                .filter(|(id, _)| spot[*id] == *here && read.states(id).contains(&"derived"))
                .flat_map(|(id, _)| context.depths.get(*id))
                .fold(0, |deep, other| deep.max(*other));
            let foot = real(here[0] + 1) * size[1] - GAUGE / 2.0;
            let x = real(here[1]) * size[0] + 3.2;
            (depth > 0).then(|| {
                item("line", "gauge")
                    .key(&format!("gauge {} {}", here[0], here[1]))
                    .place([
                        x,
                        foot,
                        x,
                        foot - (size[1] - GAUGE) * real(depth) / real(deepest),
                    ])
            })
        });
        let cut = |axis: &[usize], low: usize, high: usize| -> [usize; 2] {
            [
                axis.iter().filter(|number| **number < low).count(),
                axis.iter().filter(|number| **number <= high).count(),
            ]
        };
        let frames = lanes
            .iter()
            .chain(&boxes)
            .filter(|(id, _)| told.contains(*id))
            .flat_map(|(id, ([top, bottom, left, right], _))| {
                let ([y1, y2], [x1, x2]) = (
                    cut(&rows, *top, *bottom).map(|index| real(index) * size[1]),
                    cut(&columns, *left, *right).map(|index| real(index) * size[0]),
                );
                [
                    [x1, y1, x2, y1],
                    [x2, y1, x2, y2],
                    [x1, y2, x2, y2],
                    [x1, y1, x1, y2],
                ]
                .into_iter()
                .enumerate()
                .map(|(side, place)| {
                    item("line", &classes("frame", id))
                        .key(&format!("frame {id} {side}"))
                        .title(&titled(id))
                        .to(&focusing(id))
                        .place(place)
                })
                .collect::<Vec<Item>>()
            });
        let ruled: Vec<(&String, String)> = logged
            .iter()
            .copied()
            .filter(|id| ruling.contains(*id) && told.contains(*id))
            .chain(logged.iter().copied().filter(|id| ruling.contains(*id)))
            .take(1)
            .map(|id| (id, format!("One statement of the rule: {}", titled(id))))
            .collect();
        let aimed: Vec<(&String, String)> = goal
            .iter()
            .map(|id| (*id, format!("The goal: {}", titled(id))))
            .collect();
        let grid = |word: &str,
                    count: usize,
                    seams: &BTreeSet<usize>,
                    ends: &dyn Fn(f64) -> [f64; 4]|
         -> Vec<Item> {
            (0..=count)
                .flat_map(|index| {
                    let (kind, known): (&str, &[(&String, String)]) =
                        match (index == 0 || index == count, seams.contains(&index)) {
                            (true, _) => ("edge", &aimed),
                            (false, true) => ("seam", &ruled),
                            (false, false) => ("thin", &[]),
                        };
                    match known {
                        [(id, title), ..] => vec![
                            item("line", &classes(kind, id))
                                .key(&format!("{word} {index}"))
                                .title(title)
                                .to(&focusing(id))
                                .place(ends(real(index))),
                            item("line", "hit")
                                .key(&format!("hit {word} {index}"))
                                .title(title)
                                .to(&focusing(id))
                                .place(ends(real(index))),
                        ],
                        [] => vec![
                            item("line", "thin")
                                .key(&format!("{word} {index}"))
                                .place(ends(real(index))),
                        ],
                    }
                })
                .collect()
        };
        let wires: BTreeMap<(&String, &String), bool> = chosen
            .iter()
            .copied()
            .filter(|id| !end.claims[*id].premises.is_empty())
            .chain(
                told.iter()
                    .copied()
                    .filter(|id| figure.contains_key(*id) && !vouched.contains(*id))
                    .flat_map(|id| best(id)),
            )
            .flat_map(|step| std::iter::repeat(step).zip(&end.claims[step].conclusion))
            .filter(|(_, to)| figure.contains_key(*to))
            .flat_map(|(step, to)| {
                within(step)
                    .into_iter()
                    .filter(|from| cellular.contains(*from))
                    .map(|from| ((from, to), upheld.contains(step)))
                    .collect::<Vec<((&String, &String), bool)>>()
            })
            .collect();
        let ray = |key: &str,
                   [down, across]: [usize; 2],
                   [low, right]: [usize; 2],
                   digit: usize,
                   live: bool|
         -> Vec<Item> {
            let [x, y] = slot(size, digit);
            let (x1, y1, x2, y2) = (
                (real(across) + 0.5) * size[0],
                (real(down) + 0.5) * size[1],
                real(right) * size[0] + x,
                real(low) * size[1] + y,
            );
            let length = (x2 - x1).hypot(y2 - y1);
            if length > FROM + CLEAR {
                vec![
                    item("line", if live { "ray live" } else { "ray" })
                        .key(key)
                        .place([
                            x1 + (x2 - x1) / length * FROM,
                            y1 + (y2 - y1) / length * FROM,
                            x2 - (x2 - x1) / length * CLEAR,
                            y2 - (y2 - y1) / length * CLEAR,
                        ]),
                ]
            } else {
                Vec::new()
            }
        };
        let rays = wires
            .iter()
            .flat_map(|((from, to), live)| {
                ray(
                    &format!("{from}>{to}"),
                    spot[*from],
                    spot[*to],
                    figure[*to],
                    *live,
                )
            })
            .chain(
                told.iter()
                    .copied()
                    .filter(|id| born(id))
                    .flat_map(|id| std::iter::repeat(id).zip(ifs.get(id)))
                    .flat_map(|(id, (first, then, _))| {
                        seat(*first).into_iter().flat_map(move |from| {
                            seat(*then).into_iter().flat_map(move |to| {
                                ray(
                                    &format!("{id}>then"),
                                    from,
                                    to,
                                    then[2],
                                    read.accepted.contains(id),
                                )
                            })
                        })
                    }),
            );
        let field = item("div", "field")
            .key("field")
            .place([0.0, 0.0, WIDE, HIGH])
            .with(
                std::iter::once(
                    item("svg", "lines")
                        .key("lines")
                        .place([0.0, 0.0, WIDE, HIGH])
                        .with(
                            grid(
                                "down",
                                columns.len(),
                                &boxes
                                    .iter()
                                    .flat_map(|(_, ([_, _, left, right], _))| {
                                        cut(&columns, *left, *right)
                                    })
                                    .collect(),
                                &|mark| [mark * size[0], 0.0, mark * size[0], HIGH],
                            )
                            .into_iter()
                            .chain(grid(
                                "across",
                                rows.len(),
                                &boxes
                                    .iter()
                                    .flat_map(|(_, ([top, bottom, _, _], _))| {
                                        cut(&rows, *top, *bottom)
                                    })
                                    .collect(),
                                &|mark| [0.0, mark * size[1], WIDE, mark * size[1]],
                            ))
                            .chain(gauges)
                            .chain(frames),
                        ),
                )
                .chain(spots.iter().map(|here| cell(*here)))
                .chain([item("svg", "rays")
                    .key("rays")
                    .place([0.0, 0.0, WIDE, HIGH])
                    .with(rays)]),
            );
        let sample = digits
            .iter()
            .map(|(_, numbers)| numbers[2].to_string())
            .chain(["5".to_owned()])
            .take(1)
            .collect::<String>();
        let legend = item("div", "legend").key("legend").with(
            [
                ("digit accepted", sample.as_str(), "a digit, signed"),
                ("digit accepted derived", sample.as_str(), "a digit, forced"),
                ("digit open", sample.as_str(), "not accepted yet"),
                ("digit struck accepted", sample.as_str(), "an excluded digit"),
                ("cell subject", "", "the cell of this step"),
                ("cell premise", "", "a premise's cell"),
                ("band", "", "a premise's row, column or box"),
                ("wire", "", "what rules a digit out"),
                ("depth", "", "how long the chain is"),
            ]
            .into_iter()
            .chain(
                [
                    (
                        "digit keyed hint if",
                        sample.as_str(),
                        "the “if” of a conditional",
                    ),
                    ("digit keyed hint then", sample.as_str(), "its “then”"),
                ]
                .into_iter()
                .filter(|_| !ifs.is_empty()),
            )
            .map(|(class, text, words)| {
                item("span", "entry").key(words).with([
                    item("span", &format!("sample {class}"))
                        .key("sample")
                        .text(text),
                    item("span", "words").key("words").text(words),
                ])
            })
            .chain(
                aimed
                    .iter()
                    .map(|known| ("goal", "the goal: the outer edge", known))
                    .chain(
                        ruled
                            .iter()
                            .map(|known| ("rule", "the rule: the box lines", known)),
                    )
                    .map(|(word, words, (id, title))| {
                        item("span", "entry").key(word).with([
                            item("button", &classes("chip", id))
                                .key(id)
                                .text(word)
                                .title(title)
                                .to(&focusing(id)),
                            item("span", "words").key("words").text(words),
                        ])
                    }),
            ),
        );
        Ok(staged(
            "puzzle",
            field,
            [item("p", "step").key("step").text(&format!(
                "Step {} of {}",
                read.view.actions.len(),
                context.whole.actions.len()
            ))]
            .into_iter()
            .chain(who)
            .chain([item("div", "account").key("account").with(account)])
            .chain(chosen.iter().map(|id| {
                item(
                    "p",
                    match (
                        member("contradiction", id),
                        upheld.contains(*id),
                        &end.claims[*id].conclusion,
                    ) {
                        (true, _, _) | (false, true, None) => "means contradiction",
                        (false, true, Some(_)) | (false, false, _) => "means",
                    },
                )
                .key("means")
                .text(&meant(id))
            }))
            .chain(toll)
            .chain([
                legend,
                item("p", "hint")
                    .key("hint")
                    .text("Press a digit, a line of the board, or a sentence to read its reasons."),
            ]),
        ))
    },
};
