use praxis_scene::{Applies, Item, Surface, glyph, item, real, staged};
use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::{FRAC_PI_2, TAU};

const REACH: usize = 9;

const WIDE: f64 = 480.0;

const HIGH: f64 = 240.0;

const CENTRE: [f64; 2] = [92.0, 120.0];

const RADIUS: f64 = 80.0;

const RIM: usize = 72;

pub const VIEW: Surface = Surface {
    name: "elimination",
    sheet: include_str!("elimination.css"),
    applies: |_| Applies::No,
    draw: |context| {
        let (end, read) = (&context.end.view, context.read);
        let logged: Vec<&String> = end
            .order
            .iter()
            .flat_map(|id| match end.claims.get_key_value(id) {
                Some((key, _)) => vec![key],
                None => Vec::new(),
            })
            .collect();
        let index: BTreeMap<&String, usize> = logged.iter().copied().zip(0..).collect();
        let find = |id: &String| -> Vec<usize> {
            match index.get(id) {
                Some(at) => vec![*at],
                None => Vec::new(),
            }
        };
        let premises: Vec<Vec<usize>> = logged
            .iter()
            .map(|id| {
                end.claims[*id]
                    .premises
                    .iter()
                    .flat_map(|premise| find(premise))
                    .collect::<BTreeSet<usize>>()
                    .into_iter()
                    .collect()
            })
            .collect();
        let conclusion: Vec<Vec<usize>> = logged
            .iter()
            .map(|id| match &end.claims[*id].conclusion {
                Some(concluded) => find(concluded),
                None => Vec::new(),
            })
            .collect();
        let part = |word: &String| -> Vec<usize> {
            match context.parts.get(word) {
                Some(named) => find(&(context.id)(named)),
                None => Vec::new(),
            }
        };
        let bodies: Vec<(usize, usize)> = (1..=REACH)
            .flat_map(|number| {
                part(&format!("hypothesis-{number}"))
                    .into_iter()
                    .map(move |cause| (number, cause))
            })
            .collect();
        let causes: Vec<usize> = bodies.iter().map(|(_, cause)| *cause).collect();
        let predicted: Vec<(usize, usize, usize)> = bodies
            .iter()
            .enumerate()
            .flat_map(|(at, (number, _))| {
                (1..=REACH)
                    .flat_map(|turn| part(&format!("prediction-{number}-{turn}")))
                    .enumerate()
                    .map(|(slot, held)| (at, slot, held))
                    .collect::<Vec<(usize, usize, usize)>>()
            })
            .collect();
        let slotted: BTreeSet<usize> = predicted.iter().map(|(_, _, held)| *held).collect();
        let roots: Vec<usize> = part(&"alternatives".to_owned());
        let rules: Vec<usize> = (0..logged.len())
            .filter(|claim| !premises[*claim].is_empty())
            .collect();
        let steps = |claim: usize| -> Vec<usize> {
            rules
                .iter()
                .copied()
                .filter(|step| conclusion[*step].contains(&claim))
                .collect()
        };
        let denials: Vec<Vec<usize>> = causes
            .iter()
            .map(|cause| {
                rules
                    .iter()
                    .copied()
                    .filter(|not| {
                        conclusion[*not].is_empty()
                            && premises[*not].len() == 2
                            && premises[*not].contains(cause)
                    })
                    .flat_map(|not| premises[not].clone())
                    .filter(|other| other != cause)
                    .take(1)
                    .collect()
            })
            .collect();
        let denied: BTreeSet<usize> = denials.iter().flatten().copied().collect();
        let items: Vec<usize> = (0..logged.len())
            .filter(|claim| {
                premises[*claim].is_empty()
                    && !causes.contains(claim)
                    && !roots.contains(claim)
                    && !slotted.contains(claim)
                    && steps(*claim).is_empty()
            })
            .collect();
        let offs: Vec<(usize, usize)> = rules
            .iter()
            .copied()
            .flat_map(
                |step| match (premises[step].as_slice(), conclusion[step].as_slice()) {
                    ([from], [to]) => vec![(*from, *to)],
                    _ => Vec::new(),
                },
            )
            .filter(|(from, _)| items.contains(from))
            .collect();
        let rails: BTreeMap<usize, BTreeSet<usize>> = causes.iter().fold(
            roots
                .iter()
                .map(|root| (*root, (0..causes.len()).collect::<BTreeSet<usize>>()))
                .collect::<BTreeMap<usize, BTreeSet<usize>>>(),
            |held, _| {
                let grown: BTreeMap<usize, BTreeSet<usize>> = held
                    .iter()
                    .map(|(rail, members)| (*rail, members.clone()))
                    .chain(rules.iter().copied().flat_map(|step| {
                        held.iter()
                            .filter(|(rail, _)| premises[step].contains(*rail))
                            .flat_map(|(_, members)| {
                                members
                                    .iter()
                                    .copied()
                                    .filter(|at| {
                                        denials[*at]
                                            .iter()
                                            .any(|denial| premises[step].contains(denial))
                                    })
                                    .flat_map(|at| {
                                        conclusion[step]
                                            .iter()
                                            .copied()
                                            .filter(|next| {
                                                !causes.contains(next) && !held.contains_key(next)
                                            })
                                            .map(|next| {
                                                (
                                                    next,
                                                    members
                                                        .iter()
                                                        .copied()
                                                        .filter(|other| *other != at)
                                                        .collect::<BTreeSet<usize>>(),
                                                )
                                            })
                                            .collect::<Vec<(usize, BTreeSet<usize>)>>()
                                    })
                                    .collect::<Vec<(usize, BTreeSet<usize>)>>()
                            })
                            .collect::<Vec<(usize, BTreeSet<usize>)>>()
                    }))
                    .collect();
                grown
            },
        );
        let pitch = (200.0 / real(causes.len().max(1))).min(40.0);
        let row = |at: usize| -> f64 {
            HIGH / 2.0 + (real(at) - (real(causes.len()) - 1.0) / 2.0) * pitch
        };
        let point = |turn: f64, radius: f64| -> [f64; 2] {
            [
                CENTRE[0] + radius * turn.cos(),
                CENTRE[1] + radius * turn.sin(),
            ]
        };
        let angle = |place: usize| -> f64 {
            real(place) * TAU / real(items.len().max(1)) - FRAC_PI_2
        };
        let column = |rail: usize| -> f64 {
            434.0 + 7.0 * real(rails.keys().filter(|other| **other < rail).count())
        };
        let places: BTreeMap<usize, [f64; 2]> = items
            .iter()
            .enumerate()
            .map(|(place, held)| (*held, point(angle(place), RADIUS)))
            .chain(offs.iter().enumerate().flat_map(|(turn, (from, to))| {
                let depth = offs
                    .iter()
                    .take(turn)
                    .filter(|(other, _)| other == from)
                    .count();
                items
                    .iter()
                    .enumerate()
                    .filter(|(_, held)| *held == from)
                    .map(|(place, _)| (*to, point(angle(place), RADIUS - 14.0 * real(depth + 1))))
                    .collect::<Vec<(usize, [f64; 2])>>()
            }))
            .chain(
                predicted
                    .iter()
                    .map(|(at, slot, held)| (*held, [190.0 + 10.0 * real(*slot), row(*at)])),
            )
            .collect();
        let upheld = read.upheld();
        let born = |claim: usize| -> bool { read.view.claims.contains_key(logged[claim]) };
        let held = |claim: usize| -> bool { read.accepted.contains(logged[claim]) };
        let live = |claim: usize| -> bool { upheld.contains(logged[claim]) };
        let member = |set: &str, claim: usize| -> bool {
            match read.view.sets.get(set) {
                Some(members) => members.contains(logged[claim]),
                None => false,
            }
        };
        let vouched: BTreeSet<&String> =
            read.view.accept.iter().map(|(claim, _)| claim).collect();
        let basis = |claim: usize| -> Vec<usize> {
            let concluding = steps(claim);
            let found: Vec<usize> = concluding
                .iter()
                .copied()
                .filter(|step| live(*step))
                .chain(concluding.iter().copied().filter(|step| held(*step)))
                .chain(concluding.iter().copied())
                .filter(|_| premises[claim].is_empty() && !vouched.contains(logged[claim]))
                .take(1)
                .collect();
            found
        };
        let focused: Vec<usize> = find(&(context.id)(&context.state.focus));
        let current: Vec<usize> = match read.view.actions.last() {
            Some(action) => find(&action.claim),
            None => Vec::new(),
        };
        let chosen: Vec<usize> = focused.iter().chain(&current).copied().take(1).collect();
        let grounds: Vec<usize> = chosen.iter().flat_map(|claim| basis(*claim)).collect();
        let lit: BTreeSet<usize> = chosen
            .iter()
            .chain(&grounds)
            .flat_map(|claim| premises[*claim].iter().copied())
            .chain(grounds.iter().copied())
            .collect();
        let ended: BTreeSet<usize> = chosen
            .iter()
            .flat_map(|claim| conclusion[*claim].iter().copied())
            .collect();
        let flags = |claim: usize| -> Vec<&'static str> {
            [
                lit.contains(&claim).then_some("premise"),
                ended.contains(&claim).then_some("concluded"),
                focused.contains(&claim).then_some("focus"),
                current.contains(&claim).then_some("now"),
            ]
            .into_iter()
            .flatten()
            .collect()
        };
        let classes = |base: &str, claim: usize| -> String {
            std::iter::once(base)
                .chain(read.states(logged[claim]))
                .chain(flags(claim))
                .collect::<Vec<&str>>()
                .join(" ")
        };
        let wired = |base: &'static str, claim: usize| -> String {
            std::iter::once(base)
                .chain(live(claim).then_some("live"))
                .chain(read.states(logged[claim]))
                .chain(flags(claim))
                .collect::<Vec<&str>>()
                .join(" ")
        };
        let listed = |words: &[String]| -> String {
            match words {
                [] => String::new(),
                [only] => only.clone(),
                [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
            }
        };
        let quoted = |claim: usize| -> String {
            format!("“{}”", (context.reading)(logged[claim]))
        };
        let said = |claim: usize| -> String {
            let from: Vec<String> = premises[claim].iter().map(|premise| quoted(*premise)).collect();
            match (from.as_slice(), conclusion[claim].as_slice()) {
                ([], _) => (context.reading)(logged[claim]),
                (some, [so]) => format!("A step from {} to {}", listed(some), quoted(*so)),
                (some, _) => format!("A NOT: {} cannot all be true", listed(some)),
            }
        };
        let titled = |claim: usize| -> String {
            format!(
                "{} — {}",
                said(claim),
                read.states(logged[claim])
                    .into_iter()
                    .flat_map(|state| {
                        [
                            ("unborn", "outside the log at this position"),
                            ("contradiction", "in a contradiction"),
                            ("aside", "set aside"),
                            ("contested", "contested"),
                            ("derived", "concluded by a step"),
                            ("accepted", "accepted"),
                            ("open", "not accepted"),
                        ]
                        .into_iter()
                        .filter(move |(known, _)| [*known].contains(&state))
                        .map(|(_, words)| words)
                    })
                    .collect::<Vec<&str>>()
                    .join(", ")
            )
        };
        let focusing = |claim: usize| -> String {
            (context.to)(&format!("focus {}", (context.label)(logged[claim])))
        };
        let shown = |tag: &'static str, base: &str, claim: usize| -> Item {
            item(tag, &classes(base, claim))
                .key(logged[claim])
                .title(&titled(claim))
                .to(&focusing(claim))
        };
        let kinds: BTreeMap<usize, [&'static str; 2]> = offs
            .iter()
            .map(|(_, to)| (*to, ["What one observation rules out", "the sentence"]))
            .chain(
                rails
                    .keys()
                    .map(|rail| (*rail, ["The alternatives that are left", "the alternatives"])),
            )
            .chain(roots.iter().map(|root| (*root, ["The alternatives", "the alternatives"])))
            .chain(items.iter().map(|held| (*held, ["An observation", "the observation"])))
            .chain(
                slotted
                    .iter()
                    .map(|held| (*held, ["A conditional sentence", "the conditional sentence"])),
            )
            .chain(denied.iter().map(|no| (*no, ["The denial of a hypothesis", "the denial"])))
            .chain(causes.iter().map(|cause| (*cause, ["A hypothesis", "the hypothesis"])))
            .collect();
        let noun = |claim: usize| -> [&'static str; 2] {
            match (
                kinds.get(&claim),
                premises[claim].as_slice(),
                conclusion[claim].as_slice(),
            ) {
                (Some(known), _, _) => *known,
                (None, [], _) => ["A statement", "the statement"],
                (None, _, []) => ["A NOT", "the NOT"],
                (None, _, _) => ["A step", "the step"],
            }
        };
        let proved = |exit: u8| -> bool { praxis_log::exit(exit, || true, || false) };
        let backers = |claim: usize| -> Vec<String> {
            read.view
                .actions
                .iter()
                .filter(|action| [logged[claim]].contains(&&action.claim) && proved(action.exit))
                .map(|action| (context.named)(&action.key))
                .collect::<BTreeSet<String>>()
                .into_iter()
                .collect()
        };
        let doubters = |claim: usize| -> Vec<String> {
            read.view
                .actions
                .iter()
                .filter(|action| !proved(action.exit) && [logged[claim]].contains(&&action.claim))
                .map(|action| (context.named)(&action.key))
                .collect::<BTreeSet<String>>()
                .into_iter()
                .collect()
        };
        let trusted = |claim: usize| -> Vec<String> {
            read.view
                .accept
                .iter()
                .filter(|(signed, _)| [logged[claim]].contains(&signed))
                .map(|(_, key)| (context.named)(key))
                .collect::<BTreeSet<String>>()
                .into_iter()
                .collect()
        };
        let lacking = |claim: usize| -> Vec<usize> {
            premises[claim]
                .iter()
                .copied()
                .filter(|premise| !held(*premise))
                .collect()
        };
        let nots = |claim: usize| -> Vec<usize> {
            rules
                .iter()
                .copied()
                .filter(|not| {
                    conclusion[*not].is_empty() && premises[*not].contains(&claim) && born(*not)
                })
                .collect()
        };
        let others = |not: usize, claim: usize| -> String {
            listed(
                &premises[not]
                    .iter()
                    .copied()
                    .filter(|other| *other != claim)
                    .map(|other| quoted(other))
                    .collect::<Vec<String>>(),
            )
        };
        let both = |count: usize, word: &str| -> String {
            match count {
                1 => format!("the one {word}"),
                2 => format!("both {word}s"),
                more => format!("all {more} {word}s"),
            }
        };
        let meant = |claim: usize| -> String {
            let [_, the] = noun(claim);
            let total = premises[claim].len();
            let missing = lacking(claim);
            match (
                born(claim),
                read.view.aside.contains(logged[claim]),
                premises[claim].is_empty(),
                conclusion[claim].is_empty(),
                held(claim),
            ) {
                (false, _, _, _, _) => {
                    format!("The log does not hold {the} at this position.")
                }
                (true, true, _, _, _) => format!(
                    "Set aside: this view leaves {the} out, so no step concludes anything from \
                     it here."
                ),
                (true, false, true, _, true) => match (
                    nots(claim)
                        .into_iter()
                        .filter(|not| live(*not))
                        .collect::<Vec<usize>>()
                        .as_slice(),
                    member("contested", claim),
                    basis(claim).as_slice(),
                ) {
                    ([not, ..], _, _) => format!(
                        "A contradiction: the view accepts {the} and {}, and a proved NOT says \
                         that they cannot all be true.",
                        others(*not, claim)
                    ),
                    ([], true, _) => format!(
                        "Contested, and still accepted: {} signed {the}, and {} judged it not \
                         proved.",
                        listed(&backers(claim)),
                        listed(&doubters(claim))
                    ),
                    ([], false, [step, ..]) => format!(
                        "Concluded: {} proved a step to {the}, and the view accepts {} of that \
                         step.",
                        listed(&trusted(*step)),
                        both(premises[*step].len(), "premise")
                    ),
                    ([], false, []) => format!(
                        "Accepted: this view trusts {}, who signed {the}.",
                        listed(&trusted(claim))
                    ),
                },
                (true, false, true, _, false) => match (
                    nots(claim)
                        .into_iter()
                        .filter(|not| held(*not) && lacking(*not).len() == 1)
                        .collect::<Vec<usize>>()
                        .as_slice(),
                    basis(claim).as_slice(),
                    backers(claim).as_slice(),
                ) {
                    ([not, ..], _, _) => format!(
                        "Refuted: the view accepts {}, and a proved NOT says that {the} cannot \
                         be true with it.",
                        others(*not, claim)
                    ),
                    ([], [step, ..], _) => {
                        if held(*step) {
                            format!(
                                "Not concluded here: a proved step concludes {the}, and the view \
                                 does not accept {} of its {} premises.",
                                lacking(*step).len(),
                                premises[*step].len()
                            )
                        } else {
                            format!(
                                "Not concluded here: no key that this view trusts has proved the \
                                 step that concludes {the}."
                            )
                        }
                    }
                    ([], [], []) => format!("Not accepted: no key has signed {the}."),
                    ([], [], some) => format!(
                        "Supposed, not accepted: this view does not trust {}, who signed {the}.",
                        listed(some)
                    ),
                },
                (true, false, false, false, true) => match missing.len() {
                    0 => format!(
                        "In force: the view accepts {}, so it accepts the conclusion.",
                        both(total, "premise")
                    ),
                    lack => format!(
                        "Proved, and not in force here: the view does not accept {lack} of the \
                         {total} premises, so the step concludes nothing here."
                    ),
                },
                (true, false, false, true, true) => match missing.as_slice() {
                    [] => format!(
                        "A contradiction: the view accepts {}, and they cannot all be true.",
                        both(total, "sentence")
                    ),
                    [only] => format!(
                        "Refuted: the view accepts {}, so {} {} cannot be true here.",
                        others(claim, *only),
                        noun(*only)[1],
                        quoted(*only)
                    ),
                    more => format!(
                        "No contradiction here: the view does not accept {} of the {total} \
                         sentences.",
                        more.len()
                    ),
                },
                (true, false, false, _, false) => format!(
                    "Written, not yet proved: no key that this view trusts has signed {the}."
                ),
            }
        };
        let line = |claim: usize| -> Item {
            shown("button", "line", claim).with([
                item("span", "glyph")
                    .key("glyph")
                    .text(glyph(&read.states(logged[claim]))),
                item("span", "words")
                    .key("words")
                    .text(&(context.reading)(logged[claim])),
            ])
        };
        let lead = |key: &str, text: &str| -> Item { item("p", "lead").key(key).text(text) };
        let account: Vec<Item> = chosen
            .iter()
            .copied()
            .flat_map(
                |claim| match (premises[claim].as_slice(), conclusion[claim].as_slice()) {
                    ([], _) => std::iter::once(line(claim))
                        .chain(basis(claim).into_iter().flat_map(|step| {
                            std::iter::once(lead("by", "which a step concludes from"))
                                .chain(premises[step].iter().map(|premise| line(*premise)))
                                .collect::<Vec<Item>>()
                        }))
                        .collect::<Vec<Item>>(),
                    (from, [so]) => std::iter::once(lead("from", "From"))
                        .chain(from.iter().map(|premise| line(*premise)))
                        .chain([lead("so", "it follows that"), line(*so)])
                        .collect::<Vec<Item>>(),
                    (from, _) => std::iter::once(lead("not", "These cannot all be true:"))
                        .chain(from.iter().map(|premise| line(*premise)))
                        .collect::<Vec<Item>>(),
                },
            )
            .collect();
        let wrote: BTreeSet<&String> = context
            .whole
            .actions
            .iter()
            .rev()
            .map(|action| (&action.claim, &action.id))
            .collect::<BTreeMap<&String, &String>>()
            .into_values()
            .collect();
        let heading: Vec<Item> = chosen
            .iter()
            .map(|claim| {
                let [a, _] = noun(*claim);
                item("p", "who").key("who").text(
                    &match (focused.contains(claim), read.view.actions.last()) {
                        (false, Some(action)) => format!(
                            "{a}, {} {}:",
                            match (
                                wrote.contains(&action.id),
                                proved(action.exit),
                                context.machines.contains_key(&action.key),
                            ) {
                                (true, _, _) => "written by",
                                (false, true, true) => "proved by",
                                (false, true, false) => "signed by",
                                (false, false, true) => "run and not proved by",
                                (false, false, false) => "judged not proved by",
                            },
                            (context.named)(&action.key)
                        ),
                        (true, _) | (false, None) => format!("{a} in focus:"),
                    },
                )
            })
            .collect();
        let ring: Vec<[f64; 2]> = (0..=RIM)
            .map(|part| point(real(part) * TAU / real(RIM), RADIUS))
            .collect();
        let rim = ring.iter().zip(ring.iter().skip(1)).enumerate().map(
            |(part, ([x1, y1], [x2, y2]))| {
                item("line", "rim")
                    .key(&format!("rim {part}"))
                    .place([*x1, *y1, *x2, *y2])
            },
        );
        let wires: Vec<Item> = rules
            .iter()
            .copied()
            .filter(|step| !conclusion[*step].is_empty())
            .flat_map(|step| {
                premises[step]
                    .iter()
                    .flat_map(|from| {
                        premises[step]
                            .iter()
                            .filter(|to| slotted.contains(*to) && !slotted.contains(from))
                            .chain(conclusion[step].iter().filter(|_| premises[step].len() == 1))
                            .flat_map(|to| match (places.get(from), places.get(to)) {
                                (Some([x1, y1]), Some([x2, y2])) => {
                                    vec![
                                        item("line", &wired("wire", step))
                                            .key(logged[step])
                                            .place([*x1, *y1, *x2, *y2]),
                                    ]
                                }
                                _ => Vec::new(),
                            })
                            .collect::<Vec<Item>>()
                    })
                    .collect::<Vec<Item>>()
            })
            .collect();
        let clashes: Vec<(usize, Vec<[f64; 2]>)> = rules
            .iter()
            .copied()
            .filter(|not| conclusion[*not].is_empty())
            .map(|not| {
                (
                    not,
                    premises[not]
                        .iter()
                        .flat_map(|premise| match places.get(premise) {
                            Some(place) => vec![*place],
                            None => Vec::new(),
                        })
                        .collect::<Vec<[f64; 2]>>(),
                )
            })
            .collect();
        let chords: Vec<Item> = clashes
            .iter()
            .flat_map(|(not, ends)| match ends.as_slice() {
                [[x1, y1], [x2, y2]] => vec![
                    item("line", &wired("chord", *not))
                        .key(logged[*not])
                        .place([*x1, *y1, *x2, *y2]),
                ],
                _ => Vec::new(),
            })
            .collect();
        let signs: Vec<Item> = clashes
            .iter()
            .flat_map(|(not, ends)| {
                let at: Vec<[f64; 2]> = match ends.as_slice() {
                    [[x1, y1], [x2, y2]] => vec![[(x1 + x2) / 2.0, (y1 + y2) / 2.0]],
                    _ => causes
                        .iter()
                        .enumerate()
                        .filter(|(_, cause)| premises[*not].contains(*cause))
                        .map(|(body, _)| [256.0, row(body)])
                        .take(1)
                        .collect(),
                };
                at.into_iter()
                    .map(|[x, y]| {
                        shown("button", "mark sign", *not)
                            .text("⊥")
                            .place([x - 8.0, y - 8.0, 16.0, 16.0])
                    })
                    .collect::<Vec<Item>>()
            })
            .collect();
        let tracks = rails.iter().map(|(rail, members)| {
            item("line", &wired("track", *rail))
                .key(&format!("track {}", logged[*rail]))
                .place([
                    column(*rail),
                    14.0,
                    column(*rail),
                    members.iter().map(|at| row(*at)).fold(14.0, f64::max),
                ])
        });
        let dots = rails.iter().flat_map(|(rail, members)| {
            members
                .iter()
                .map(|at| {
                    item("span", &classes("dot", *rail))
                        .key(&format!("dot {} {at}", logged[*rail]))
                        .place([column(*rail) - 3.0, row(*at) - 3.0, 6.0, 6.0])
                })
                .collect::<Vec<Item>>()
        });
        let heads = rails.iter().map(|(rail, members)| {
            shown("button", "mark rail", *rail)
                .text(&members.len().to_string())
                .place([column(*rail) - 7.0, 7.0, 14.0, 14.0])
        });
        let discs = items.iter().enumerate().map(|(place, held)| {
            let [x, y] = point(angle(place), RADIUS);
            shown("button", "mark item", *held)
                .text(&(place + 1).to_string())
                .place([x - 10.0, y - 10.0, 20.0, 20.0])
        });
        let reads = offs
            .iter()
            .map(|(_, to)| *to)
            .collect::<BTreeSet<usize>>()
            .into_iter()
            .flat_map(|to| match places.get(&to) {
                Some([x, y]) => vec![
                    shown("button", "mark read", to).place([x - 5.0, y - 5.0, 10.0, 10.0]),
                ],
                None => Vec::new(),
            });
        let squares = predicted.iter().map(|(at, slot, held)| {
            shown("button", "mark slot", *held).place([
                185.5 + 10.0 * real(*slot),
                row(*at) - 4.5,
                9.0,
                9.0,
            ])
        });
        let nays = denials.iter().enumerate().flat_map(|(at, held)| {
            held.iter()
                .map(|denial| {
                    shown("button", "mark denial", *denial)
                        .text("¬")
                        .place([234.0, row(at) - 8.0, 16.0, 16.0])
                })
                .collect::<Vec<Item>>()
        });
        let names = causes.iter().enumerate().map(|(at, cause)| {
            shown(
                "button",
                if denials[at].iter().any(|denial| held(*denial)) {
                    "cause fallen"
                } else {
                    "cause"
                },
                *cause,
            )
            .text(&(context.reading)(logged[*cause]))
            .place([268.0, row(at) - 24.0, 230.0, 48.0])
        });
        let field = item("div", "field")
            .key("field")
            .place([0.0, 0.0, WIDE, HIGH])
            .with(
                std::iter::once(
                    item("svg", "lines")
                        .key("lines")
                        .place([0.0, 0.0, WIDE, HIGH])
                        .with(rim.chain(wires).chain(chords).chain(tracks)),
                )
                .chain(dots)
                .chain(heads)
                .chain(discs)
                .chain(reads)
                .chain(squares)
                .chain(nays)
                .chain(signs)
                .chain(names),
            );
        let legend = item("div", "legend").key("legend").with(
            [
                ("mark item accepted", "1", "an observation, numbered by arrival"),
                ("mark read accepted", "", "what a reading rules out"),
                ("mark slot accepted", "", "a conditional sentence"),
                ("mark denial accepted", "¬", "a hypothesis denied"),
                ("mark sign accepted", "⊥", "cannot both be true"),
                ("mark rail accepted", "3", "alternatives left"),
                ("cause fallen open", "hypothesis", "denied"),
                ("mark item accepted premise", "1", "in this step"),
            ]
            .into_iter()
            .map(|(class, text, words)| {
                item("span", "entry").key(words).with([
                    item("span", &format!("sample {class}"))
                        .key("sample")
                        .text(text),
                    item("span", "words").key("words").text(words),
                ])
            }),
        );
        let position = item("p", "step").key("step").text(&format!(
            "Step {} of {}",
            read.view.actions.len(),
            context.whole.actions.len()
        ));
        let verdict: Vec<Item> = chosen
            .iter()
            .map(|claim| {
                item(
                    "p",
                    if live(*claim) || member("contradiction", *claim) {
                        "means contradiction"
                    } else {
                        "means"
                    },
                )
                .key("means")
                .text(&meant(*claim))
            })
            .collect();
        let notes: Vec<Item> = std::iter::once(position)
            .chain(heading)
            .chain(std::iter::once(
                item("div", "account").key("account").with(account),
            ))
            .chain(verdict)
            .chain([
                legend,
                item("p", "hint")
                    .key("hint")
                    .text("Press a mark or a sentence to read its reasons."),
            ])
            .collect();
        Ok(staged("elimination", field, notes))
    },
};
