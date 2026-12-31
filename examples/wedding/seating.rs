use praxis_log::Action;
use praxis_scene::{Applies, Item, Read, Surface, glyph, item, real, staged};
use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

const REACH: usize = 24;

const WIDE: f64 = 432.0;

const HIGH: f64 = 240.0;

const CENTRE: [f64; 2] = [130.0, 120.0];

const RADIUS: f64 = 100.0;

const RIM: usize = 72;

const PARTS: usize = 6;

const DISC: f64 = 20.0;

const LINE: f64 = 18.0;

const NAME: f64 = 48.0;

const KNOT: f64 = 10.0;

const LIST: [f64; 2] = [290.0, 48.0];

const PITCH: [f64; 2] = [70.0, 36.0];

const ROWS: usize = 5;

struct Tie<'a> {
    claim: &'a String,
    turn: usize,
    ends: [(&'a String, usize); 2],
}

fn beside<'a>(stated: &BTreeMap<String, &'a String>) -> Vec<(&'a String, usize, usize)> {
    (1..=REACH)
        .flat_map(|one| (1..=REACH).map(move |other| (one, other)))
        .flat_map(
            |(one, other)| match stated.get(&format!("Seat {one} is beside seat {other}.")) {
                Some(id) => vec![(*id, one, other)],
                None => Vec::new(),
            },
        )
        .collect()
}

fn ties<'a>(
    claims: &[(&'a String, [usize; 2])],
    sat: &[(&'a String, [usize; 2])],
) -> Vec<Tie<'a>> {
    claims
        .iter()
        .enumerate()
        .flat_map(|(turn, (claim, [one, other]))| {
            sat.iter()
                .filter(move |(_, [who, _])| who == one)
                .flat_map(move |(first, [_, here])| {
                    sat.iter()
                        .filter(move |(_, [who, there])| who == other && there != here)
                        .map(move |(second, [_, there])| Tie {
                            claim: *claim,
                            turn,
                            ends: [(*first, *here), (*second, *there)],
                        })
                })
        })
        .collect()
}

fn listed(words: &[String], last: &str) -> String {
    match words {
        [] => String::new(),
        [only] => only.clone(),
        [first, second] => format!("{first} {last} {second}"),
        [rest @ .., end] => format!("{}, {last} {end}", rest.join(", ")),
    }
}

pub const VIEW: Surface = Surface {
    name: "seating",
    sheet: include_str!("seating.css"),
    applies: |relations| match relations.get("statement") {
        Some(pairs) => {
            match beside(&pairs.iter().map(|(id, text)| (text.clone(), id)).collect()).as_slice() {
                [] => Applies::No,
                _ => Applies::Yes,
            }
        }
        None => Applies::No,
    },
    draw: |context| {
        let (end, read) = (&context.end.view, context.read);
        let stated: BTreeMap<String, &String> = end
            .claims
            .iter()
            .filter(|(_, entry)| entry.premises.is_empty())
            .map(|(id, entry)| (String::from_utf8_lossy(&entry.statement).into_owned(), id))
            .collect();
        let pick = |id: &String| -> Vec<&String> {
            match end.claims.get_key_value(id) {
                Some((key, _)) => vec![key],
                None => Vec::new(),
            }
        };
        let facts = beside(&stated);
        let seats: Vec<usize> = facts
            .iter()
            .flat_map(|(_, one, other)| [*one, *other])
            .collect::<BTreeSet<usize>>()
            .into_iter()
            .collect();
        let guests: Vec<(&String, &String)> = context
            .parts
            .iter()
            .flat_map(|(name, part)| {
                pick(&(context.id)(part))
                    .into_iter()
                    .map(move |id| (id, name))
            })
            .collect();
        let paired = |sentence: &dyn Fn(&String, &String) -> String| -> Vec<(&String, [usize; 2])> {
            guests
                .iter()
                .enumerate()
                .flat_map(|(one, (_, first))| {
                    guests
                        .iter()
                        .enumerate()
                        .map(move |(other, (_, second))| (one, *first, other, *second))
                })
                .flat_map(
                    |(one, first, other, second)| match stated.get(&sentence(first, second)) {
                        Some(id) => vec![(*id, [one, other])],
                        None => Vec::new(),
                    },
                )
                .collect()
        };
        let wishes = paired(&|first, second| format!("{first} is to sit beside {second}."));
        let feuds = paired(&|first, second| {
            format!("{first} and {second} are not to sit side by side.")
        });
        let placings: Vec<(&String, [usize; 2])> = guests
            .iter()
            .enumerate()
            .flat_map(|(guest, (_, name))| seats.iter().map(move |seat| (guest, *name, *seat)))
            .flat_map(
                |(guest, name, seat)| match stated.get(&format!("{name} sits in seat {seat}.")) {
                    Some(id) => vec![(*id, [guest, seat])],
                    None => Vec::new(),
                },
            )
            .collect();
        let focused: BTreeSet<&String> = pick(&(context.id)(&context.state.focus))
            .into_iter()
            .collect();
        let current: BTreeSet<&String> = match read.view.actions.last() {
            Some(action) => pick(&action.claim).into_iter().collect(),
            None => BTreeSet::new(),
        };
        let chosen: Vec<&String> = focused.iter().chain(&current).copied().take(1).collect();
        let premises: BTreeSet<&String> = chosen
            .iter()
            .flat_map(|id| &end.claims[*id].premises)
            .collect();
        let tried: BTreeSet<&String> = chosen
            .iter()
            .copied()
            .chain(premises.iter().copied())
            .chain(chosen.iter().flat_map(|id| &end.claims[*id].conclusion))
            .collect();
        let concluded: BTreeSet<&String> = chosen
            .iter()
            .flat_map(|id| &end.claims[*id].conclusion)
            .collect();
        let kinds: BTreeMap<&String, [&'static str; 2]> = facts
            .iter()
            .map(|(id, _, _)| (*id, ["A fact of the table", "the fact"]))
            .chain(
                guests
                    .iter()
                    .map(|(id, _)| (*id, ["A guest of the list", "the guest"])),
            )
            .chain(wishes.iter().map(|(id, _)| (*id, ["A wish", "the wish"])))
            .chain(feuds.iter().map(|(id, _)| (*id, ["A feud", "the feud"])))
            .chain(
                placings
                    .iter()
                    .map(|(id, _)| (*id, ["A placing", "the placing"])),
            )
            .collect();
        let noun = |id: &String| -> [&'static str; 2] {
            let entry = &end.claims[id];
            match (kinds.get(id), entry.premises.is_empty(), &entry.conclusion) {
                (Some(known), _, _) => *known,
                (None, true, _) => ["A statement", "the statement"],
                (None, false, Some(_)) => ["A step", "the step"],
                (None, false, None) => ["A NOT", "the NOT"],
            }
        };
        let upheld = read.upheld();
        let logged: Vec<&String> = end
            .order
            .iter()
            .filter(|id| end.claims.contains_key(*id))
            .collect();
        let vouched: BTreeSet<&String> =
            read.view.accept.iter().map(|(claim, _)| claim).collect();
        let steps = |id: &String| -> Vec<&String> {
            logged
                .iter()
                .copied()
                .filter(|step| {
                    read.view
                        .conclusion
                        .contains(&((**step).clone(), id.clone()))
                })
                .collect()
        };
        let grounds: BTreeSet<&String> = chosen
            .iter()
            .copied()
            .chain(premises.iter().copied())
            .filter(|id| !vouched.contains(*id))
            .flat_map(|id| steps(id))
            .flat_map(|step| &end.claims[step].premises)
            .collect();
        let tried: BTreeSet<&String> = tried.iter().chain(&grounds).copied().collect();
        let party: BTreeSet<usize> = wishes
            .iter()
            .chain(&feuds)
            .filter(|(id, _)| tried.contains(*id))
            .flat_map(|(_, pair)| *pair)
            .collect();
        let seated: Vec<(&String, [usize; 2])> = placings
            .iter()
            .filter(|(id, _)| {
                read.view.claims.contains_key(*id)
                    && (read.accepted.contains(*id) || tried.contains(*id))
            })
            .copied()
            .collect();
        let settled: Vec<(&String, [usize; 2])> = seated
            .iter()
            .filter(|(id, _)| read.accepted.contains(*id))
            .copied()
            .collect();
        let denies = |not: &String, id: &String| -> bool {
            read.view.claims.contains_key(not)
                && match (
                    &end.claims[not].conclusion,
                    end.claims[not].premises.contains(id),
                ) {
                    (None, true) => true,
                    (Some(_), _) | (None, false) => false,
                }
        };
        let clash = |id: &String| -> Vec<&String> {
            chosen
                .iter()
                .chain(&logged)
                .copied()
                .filter(|not| denies(not, id) && upheld.contains(*not))
                .take(1)
                .collect()
        };
        let angle = |seat: usize| -> f64 {
            real(seats.iter().position(|other| *other == seat).unwrap()) * TAU
                / real(seats.len())
                - FRAC_PI_2
        };
        let point = |turn: f64, radius: f64| -> [f64; 2] {
            [
                CENTRE[0] + radius * turn.cos(),
                CENTRE[1] + radius * turn.sin(),
            ]
        };
        let said = |id: &String| -> String {
            let entry = &end.claims[id];
            match (entry.premises.is_empty(), &entry.conclusion) {
                (true, _) => (context.reading)(id),
                (false, Some(conclusion)) => format!(
                    "A step from its premises to “{}”",
                    (context.reading)(conclusion)
                ),
                (false, None) => format!(
                    "A NOT: {} cannot all be true.",
                    logged
                        .iter()
                        .filter(|premise| entry.premises.contains(**premise))
                        .map(|premise| format!("“{}”", (context.reading)(premise)))
                        .collect::<Vec<String>>()
                        .join(", ")
                ),
            }
        };
        let titled = |id: &String| -> String {
            format!(
                "{} Here it is {}.",
                said(id),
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
        let flags = |id: &String| -> Vec<&'static str> {
            [
                (premises.contains(id) || grounds.contains(id)).then_some("premise"),
                concluded.contains(id).then_some("concluded"),
                focused.contains(id).then_some("focus"),
                current.contains(id).then_some("now"),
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
        let focusing =
            |id: &String| -> String { (context.to)(&format!("focus {}", (context.label)(id))) };
        let shown = |tag: &'static str, base: &str, id: &String| -> Item {
            item(tag, &classes(base, id))
                .key(id)
                .title(&titled(id))
                .to(&focusing(id))
        };
        let within = |id: &String| -> Vec<&String> {
            logged
                .iter()
                .copied()
                .filter(|premise| end.claims[id].premises.contains(*premise))
                .collect()
        };
        let lacking = |seen: &Read, id: &String| -> Vec<&String> {
            within(id)
                .into_iter()
                .filter(|premise| !seen.accepted.contains(*premise))
                .collect()
        };
        let member = |set: &str, id: &String| -> bool {
            match read.view.sets.get(set) {
                Some(members) => members.contains(id),
                None => false,
            }
        };
        let proved = |exit: u8| -> bool { praxis_log::exit(exit, || true, || false) };
        let acts: BTreeMap<&String, Vec<&Action>> = read.view.actions.iter().fold(
            BTreeMap::new(),
            |held: BTreeMap<&String, Vec<&Action>>, action| {
                let on: Vec<&Action> = match held.get(&action.claim) {
                    Some(before) => before.iter().copied().chain([action]).collect(),
                    None => vec![action],
                };
                held.into_iter().chain([(&action.claim, on)]).collect()
            },
        );
        let signers = |id: &String, wanted: &dyn Fn(&Action) -> bool| -> Vec<String> {
            match acts.get(id) {
                Some(on) => on
                    .iter()
                    .copied()
                    .filter(|action| wanted(action))
                    .fold(Vec::new(), |held: Vec<String>, action| {
                        let name = (context.named)(&action.key);
                        if held.contains(&name) {
                            held
                        } else {
                            held.into_iter().chain([name]).collect()
                        }
                    }),
                None => Vec::new(),
            }
        };
        let signed =
            |id: &String| -> Vec<String> { signers(id, &|action| proved(action.exit)) };
        let trusted = |id: &String| -> Vec<String> {
            signers(id, &|action| {
                proved(action.exit)
                    && read
                        .view
                        .accept
                        .contains(&(action.claim.clone(), action.key.clone()))
            })
        };
        let refused = |id: &String| -> Vec<String> {
            signers(id, &|action| {
                !proved(action.exit)
                    && read
                        .view
                        .reject
                        .contains(&(action.claim.clone(), action.key.clone()))
            })
        };
        let quoted = |id: &String| -> String { format!("“{}”", (context.reading)(id)) };
        let sentences = |count: usize| -> String {
            match count {
                1 => "1 sentence".to_owned(),
                more => format!("{more} sentences"),
            }
        };
        let traced = |id: &String| -> String {
            steps(id)
                .into_iter()
                .filter(|step| read.accepted.contains(*step))
                .take(1)
                .map(|step| {
                    match (
                        lacking(read, step).as_slice(),
                        end.claims[step].premises.len(),
                    ) {
                        ([only], 1) => {
                            format!(" A proved step concludes it from {}.", quoted(only))
                        }
                        ([only], all) => format!(
                            " A proved step concludes it from {} and {} that the view accepts.",
                            quoted(only),
                            sentences(all - 1)
                        ),
                        ([], _) | ([_, _, ..], _) => String::new(),
                    }
                })
                .collect()
        };
        let balked = |id: &String| -> String {
            match refused(id).as_slice() {
                [] => String::new(),
                some => format!(" It was run and not proved by {}.", listed(some, "and")),
            }
        };
        let ended = |id: &String| -> String {
            match (
                context.end.accepted.contains(id),
                lacking(context.end, id).as_slice(),
            ) {
                (true, []) => " At the end of the log it accepts all of them, which is a \
                               contradiction."
                    .to_owned(),
                (true, [only]) => format!(
                    " At the end of the log it accepts all but {}, which is then refuted.",
                    quoted(only)
                ),
                (true, [_, _, ..]) | (false, _) => String::new(),
            }
        };
        let forcing = |id: &String| -> String {
            match steps(id)
                .into_iter()
                .filter(|step| upheld.contains(*step))
                .flat_map(|step| trusted(step))
                .collect::<Vec<String>>()
                .as_slice()
            {
                [] => "a trusted key".to_owned(),
                some => listed(some, "and"),
            }
        };
        let pending = |id: &String| -> String {
            let [_, the] = noun(id);
            let concluding = steps(id);
            match (
                logged.iter().copied().any(|not| {
                    denies(not, id)
                        && read.accepted.contains(not)
                        && lacking(read, not).len() == 1
                }),
                concluding
                    .iter()
                    .copied()
                    .filter(|step| read.accepted.contains(*step))
                    .collect::<Vec<&String>>()
                    .as_slice(),
                concluding.as_slice(),
                signed(id).as_slice(),
            ) {
                (true, _, _, _) => format!(
                    "Refuted: the view accepts every other sentence of a proved NOT over \
                     {the}, so {the} cannot be true here."
                ),
                (false, [step, ..], _, _) => format!(
                    "Not yet accepted: a proved step concludes {the}, and the view does not \
                     accept {} of the step's {} premises.",
                    lacking(read, step).len(),
                    end.claims[*step].premises.len()
                ),
                (false, [], [_, ..], _) => format!(
                    "Not yet accepted: a step concludes {the}, and no key that this view \
                     trusts has proved the step."
                ),
                (false, [], [], []) => format!("Not accepted: no key has signed {the}."),
                (false, [], [], some) => format!(
                    "Proposed, not yet accepted: this view does not trust {}, who signed {the}.",
                    listed(some, "and")
                ),
            }
        };
        let meant = |id: &String| -> String {
            let entry = &end.claims[id];
            let [_, the] = noun(id);
            let total = entry.premises.len();
            let missing = lacking(read, id);
            match (
                read.view.claims.contains_key(id),
                read.view.aside.contains(id),
                member("contested", id),
                entry.premises.is_empty(),
                &entry.conclusion,
                read.accepted.contains(id),
            ) {
                (false, ..) => format!("At this position the log does not hold {the} yet."),
                (true, true, ..) => format!("Set aside: this view leaves {the} out."),
                (true, false, true, ..) => format!(
                    "Contested: one key that this view trusts signed {the}, and another did \
                     not prove it."
                ),
                (true, false, false, true, _, true) => {
                    match (member("contradiction", id), vouched.contains(id)) {
                        (true, _) => match (
                            clash(id).as_slice(),
                            clash(id)
                                .into_iter()
                                .flat_map(|not| within(not))
                                .filter(|other| ![id].contains(other))
                                .map(|other| quoted(other))
                                .collect::<Vec<String>>()
                                .as_slice(),
                        ) {
                            ([], _) => format!(
                                "In a contradiction: the view accepts {the} and every other \
                                 sentence of a proved NOT over it."
                            ),
                            ([_, ..], []) => format!(
                                "A contradiction: the view accepts {the}, and a proved NOT says \
                                 that it is not true."
                            ),
                            ([_, ..], [only]) => format!(
                                "A contradiction: the view accepts {the} and {only}, and a \
                                 proved NOT says that the two sentences cannot both be true."
                            ),
                            ([_, ..], more) => format!(
                                "A contradiction: the view accepts {the} with {}, and a proved \
                                 NOT says that these sentences cannot all be true.",
                                listed(more, "and")
                            ),
                        },
                        (false, false) => format!(
                            "Forced: the view accepts every premise of a step that {} proved, \
                             and the step concludes {the}.",
                            forcing(id)
                        ),
                        (false, true) => format!(
                            "Accepted: this view trusts {}, who signed {the}.",
                            listed(&trusted(id), "and")
                        ),
                    }
                }
                (true, false, false, true, _, false) => pending(id),
                (true, false, false, false, Some(conclusion), true) => match (
                    missing.len(),
                    read.accepted.contains(conclusion),
                    read.view.claims.contains_key(conclusion),
                ) {
                    (0, true, _) => format!(
                        "Forced: the view accepts all {total} premises, so it accepts the \
                         conclusion."
                    ),
                    (0, false, true) => format!(
                        "The view accepts all {total} premises, and it sets the conclusion \
                         aside."
                    ),
                    (0, false, false) => format!(
                        "The view accepts all {total} premises, so the conclusion follows. At \
                         this position the log does not hold the conclusion's sentence yet."
                    ),
                    (lack, _, _) => format!(
                        "Proved. The conclusion follows once the view accepts every premise: \
                         here it does not accept {lack} of the {total}."
                    ),
                },
                (true, false, false, false, None, true) => match (missing.as_slice(), total) {
                    ([], _) => format!(
                        "A contradiction: the view accepts all {total} sentences, and they \
                         cannot all be true."
                    ),
                    ([only], 1) => format!(
                        "Refuted: a proved NOT says that {} {} is not true.{}",
                        noun(only)[1],
                        quoted(only),
                        traced(only)
                    ),
                    ([only], 2) => format!(
                        "Refuted: the view accepts the other sentence, so {} {} cannot be \
                         true here.{}",
                        noun(only)[1],
                        quoted(only),
                        traced(only)
                    ),
                    ([only], all) => format!(
                        "Refuted: the view accepts the other {}, so {} {} cannot be true \
                         here.{}",
                        sentences(all - 1),
                        noun(only)[1],
                        quoted(only),
                        traced(only)
                    ),
                    (more, _) => format!(
                        "No contradiction here: the view does not accept {} of the {total} \
                         sentences.{}",
                        more.len(),
                        ended(id)
                    ),
                },
                (true, false, false, false, Some(_), false) => format!(
                    "Proposed, not yet proved: no key that this view trusts has signed the \
                     step.{}",
                    balked(id)
                ),
                (true, false, false, false, None, false) => format!(
                    "Claimed, not yet proved: no key that this view trusts has signed the \
                     NOT.{}",
                    balked(id)
                ),
            }
        };
        let line = |id: &String| -> Item {
            let states = read.states(id);
            item(
                "button",
                &std::iter::once("line")
                    .chain(states.iter().copied())
                    .chain(focused.contains(id).then_some("focus"))
                    .collect::<Vec<&str>>()
                    .join(" "),
            )
            .key(id)
            .title(&titled(id))
            .to(&focusing(id))
            .with([
                item("span", "glyph").key("glyph").text(glyph(&states)),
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
                match (entry.premises.is_empty(), &entry.conclusion) {
                    (true, _) => {
                        let concluding = steps(id);
                        let best: Vec<&String> = concluding
                            .iter()
                            .copied()
                            .filter(|step| upheld.contains(*step))
                            .chain(
                                concluding
                                    .iter()
                                    .copied()
                                    .filter(|step| read.accepted.contains(*step)),
                            )
                            .chain(concluding.iter().copied())
                            .filter(|_| !vouched.contains(*id))
                            .take(1)
                            .collect();
                        std::iter::once(line(id))
                            .chain(best.iter().flat_map(|step| {
                                std::iter::once(lead("by", "which a step concludes from"))
                                    .chain(within(step).into_iter().map(|premise| line(premise)))
                                    .collect::<Vec<Item>>()
                            }))
                            .collect::<Vec<Item>>()
                    }
                    (false, Some(conclusion)) => std::iter::once(lead("from", "From"))
                        .chain(within(id).into_iter().map(|premise| line(premise)))
                        .chain([lead("so", "it follows that")])
                        .chain(pick(conclusion).into_iter().map(|held| line(held)))
                        .collect(),
                    (false, None) => {
                        std::iter::once(lead("not", "These cannot all be true:"))
                            .chain(within(id).into_iter().map(|premise| line(premise)))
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
        let written: BTreeSet<&String> = firsts.values().map(|action| &action.id).collect();
        let acted = |id: &String, action: &Action| -> String {
            let [a, _] = noun(id);
            let by = (context.named)(&action.key);
            let wrote = match firsts.get(&action.claim) {
                Some(first) => format!(" that {} wrote", (context.named)(&first.key)),
                None => String::new(),
            };
            match (
                written.contains(&action.id),
                proved(action.exit),
                context.machines.contains_key(&action.key),
            ) {
                (true, _, _) => format!("{a}, written by {by}:"),
                (false, true, true) => format!("{a}{wrote}, proved by {by}:"),
                (false, true, false) => format!("{a}{wrote}, signed by {by}:"),
                (false, false, _) => format!("{a}{wrote}, not proved by {by}:"),
            }
        };
        let inspected = |id: &String| -> String {
            match signed(id).as_slice() {
                [] => format!("{} in focus:", noun(id)[0]),
                some => format!(
                    "{} in focus, signed by {}:",
                    noun(id)[0],
                    listed(some, "and")
                ),
            }
        };
        let who: Vec<Item> = chosen
            .iter()
            .map(|id| {
                item("p", "who").key("who").text(
                    &match (focused.contains(*id), read.view.actions.last()) {
                        (false, Some(action)) => acted(id, action),
                        (true, _) | (false, None) => inspected(id),
                    },
                )
            })
            .collect();
        let discs: Vec<Item> = seats
            .iter()
            .map(|seat| {
                let turn = angle(*seat);
                let [x, y] = point(turn, RADIUS);
                let here: BTreeMap<&String, usize> = seated
                    .iter()
                    .filter(|(_, [_, at])| at == seat)
                    .map(|(id, [guest, _])| (*id, *guest))
                    .collect();
                let rows: Vec<(&String, Vec<&String>)> = logged
                    .iter()
                    .copied()
                    .filter(|id| here.contains_key(*id))
                    .map(|id| {
                        (
                            id,
                            if read.accepted.contains(id) {
                                Vec::new()
                            } else {
                                chosen
                                    .iter()
                                    .chain(&logged)
                                    .copied()
                                    .filter(|not| denies(not, id))
                                    .take(1)
                                    .collect()
                            },
                        )
                    })
                    .collect();
                let wide = NAME
                    + rows
                        .iter()
                        .map(|(_, signs)| 22.0 * real(signs.len()))
                        .fold(0.0, f64::max);
                let high = LINE * real(rows.len());
                let (across, down) = (turn.cos(), turn.sin());
                let far = 14.0 + across.abs() * wide / 2.0 + down.abs() * high / 2.0;
                let (left, top) = (far * across - wide / 2.0, far * down - high / 2.0);
                let number = match facts.iter().find(|(_, one, _)| one == seat) {
                    Some((fact, _, _)) => shown(
                        "button",
                        if settled.iter().any(|(_, [_, at])| at == seat) {
                            "number taken"
                        } else {
                            "number"
                        },
                        fact,
                    )
                    .text(&seat.to_string()),
                    None => item("span", "number bare")
                        .key("number")
                        .text(&seat.to_string())
                        .title(&format!("Seat {seat}")),
                }
                .place([0.0 - DISC / 2.0, 0.0 - DISC / 2.0, DISC, DISC]);
                item("div", "seat")
                    .key(&format!("seat {seat}"))
                    .place([x, y, 0.0, 0.0])
                    .with(std::iter::once(number).chain(rows.iter().enumerate().map(
                        |(row, (id, signs))| {
                            item("div", "row")
                                .key(&format!("row {id}"))
                                .place([left, top + LINE * real(row), wide, LINE])
                                .with(
                                    std::iter::once(
                                        shown(
                                            "button",
                                            if party.contains(&here[*id]) {
                                                "name party"
                                            } else {
                                                "name"
                                            },
                                            id,
                                        )
                                        .text(guests[here[*id]].1),
                                    )
                                    .chain(signs.iter().map(|not| {
                                        item(
                                            "button",
                                            &classes(
                                                if upheld.contains(*not) {
                                                    "sign contradiction"
                                                } else {
                                                    "sign"
                                                },
                                                not,
                                            ),
                                        )
                                        .key(&format!("{not} at {id}"))
                                        .text("⊥")
                                        .title(&titled(not))
                                        .to(&focusing(not))
                                    })),
                                )
                        },
                    )))
            })
            .collect();
        let placed: BTreeSet<usize> = settled.iter().map(|(_, [guest, _])| *guest).collect();
        let waiting: Vec<Item> = guests
            .iter()
            .enumerate()
            .filter(|(guest, _)| !placed.contains(guest))
            .map(|(guest, (id, name))| {
                shown(
                    "button",
                    if party.contains(&guest) {
                        "guest party"
                    } else {
                        "guest"
                    },
                    id,
                )
                .text(name)
                .place([
                    LIST[0] + PITCH[0] * real(guest / ROWS),
                    LIST[1] + PITCH[1] * real(guest % ROWS) - LINE / 2.0,
                    NAME,
                    LINE,
                ])
            })
            .collect();
        let label = guests
            .iter()
            .enumerate()
            .any(|(guest, (id, _))| read.view.claims.contains_key(*id) && !placed.contains(&guest))
            .then(|| {
                item("span", "label")
                    .key("label")
                    .text("no seat yet")
                    .place([
                        LIST[0],
                        LIST[1] - PITCH[1] * 0.75 - LINE / 2.0,
                        2.0 * PITCH[0],
                        LINE,
                    ])
            });
        let adjacent = |tie: &Tie<'_>, held: &dyn Fn(&String) -> bool| -> bool {
            facts.iter().any(|(fact, one, other)| {
                held(fact)
                    && [[*one, *other], [*other, *one]].contains(&[tie.ends[0].1, tie.ends[1].1])
            })
        };
        let stepped = |tie: &Tie<'_>| -> bool {
            read.view.claims.contains_key(tie.claim)
                && (read.accepted.contains(tie.claim) || tried.contains(tie.claim))
        };
        let wished: Vec<Tie<'_>> = ties(&wishes, &seated)
            .into_iter()
            .filter(|tie| {
                stepped(tie) && adjacent(tie, &|fact| read.view.claims.contains_key(fact))
            })
            .collect();
        let met = |tie: &Tie<'_>| -> bool {
            read.accepted.contains(tie.claim)
                && tie
                    .ends
                    .iter()
                    .all(|(placing, _)| read.accepted.contains(*placing))
                && adjacent(tie, &|fact| read.accepted.contains(fact))
        };
        let hung = |base: &str, tie: &Tie<'_>| -> String {
            if met(tie) {
                classes(base, tie.claim)
            } else {
                std::iter::once(base)
                    .chain(["open"])
                    .chain(flags(tie.claim))
                    .collect::<Vec<&str>>()
                    .join(" ")
            }
        };
        let feuding: Vec<Tie<'_>> = ties(&feuds, &seated)
            .into_iter()
            .filter(|tie| stepped(tie))
            .collect();
        let along = |tie: &Tie<'_>, share: f64| -> [f64; 2] {
            let from = angle(tie.ends[0].1);
            let sweep = (angle(tie.ends[1].1) - from + PI).rem_euclid(TAU) - PI;
            point(from + sweep * share, RADIUS + 6.0)
        };
        let across = |tie: &Tie<'_>, share: f64| -> [f64; 2] {
            let [x1, y1] = point(angle(tie.ends[0].1), RADIUS);
            let [x2, y2] = point(angle(tie.ends[1].1), RADIUS);
            [x1 + (x2 - x1) * share, y1 + (y2 - y1) * share]
        };
        let over = |tie: &Tie<'_>, test: &dyn Fn(&String) -> bool| -> bool {
            logged.iter().any(|not| {
                test(not)
                    && denies(not, tie.claim)
                    && denies(not, tie.ends[0].0)
                    && denies(not, tie.ends[1].0)
            })
        };
        let toned = |base: &'static str, claim: &String, tone: Vec<&'static str>| -> String {
            std::iter::once(base)
                .chain(tone)
                .chain((!read.accepted.contains(claim)).then_some("open"))
                .chain(flags(claim))
                .collect::<Vec<&str>>()
                .join(" ")
        };
        let drawn = |base: &'static str, tie: &Tie<'_>| -> String {
            toned(
                base,
                tie.claim,
                match (
                    member("contradiction", tie.claim) || over(tie, &|not| upheld.contains(not)),
                    over(tie, &|not| read.accepted.contains(not)),
                ) {
                    (true, _) => vec!["contradiction"],
                    (false, true) => vec!["refuting"],
                    (false, false) => Vec::new(),
                },
            )
        };
        let joined = |tie: &Tie<'_>| -> String {
            format!("{} {} {}", tie.claim, tie.ends[0].1, tie.ends[1].1)
        };
        let share = |turn: usize| -> f64 { real(turn + 1) / real(feuds.len() + 1) };
        let spot = |guest: usize| -> Vec<[f64; 2]> {
            seated
                .iter()
                .filter(|(_, [who, _])| *who == guest)
                .map(|(_, [_, seat])| point(angle(*seat), RADIUS))
                .chain(
                    (!placed.contains(&guest) && read.view.claims.contains_key(guests[guest].0))
                        .then(|| {
                            [
                                LIST[0] + PITCH[0] * real(guest / ROWS),
                                LIST[1] + PITCH[1] * real(guest % ROWS),
                            ]
                        }),
                )
                .take(1)
                .collect()
        };
        let loose: Vec<(&String, usize, [[f64; 2]; 2])> = feuds
            .iter()
            .enumerate()
            .filter(|(turn, (claim, _))| {
                member("contradiction", claim) && !feuding.iter().any(|tie| tie.turn == *turn)
            })
            .flat_map(|(turn, (claim, [one, other]))| {
                spot(*one)
                    .into_iter()
                    .zip(spot(*other))
                    .map(|(from, to)| (*claim, turn, [from, to]))
                    .collect::<Vec<(&String, usize, [[f64; 2]; 2])>>()
            })
            .collect();
        let warned = |claim: &String,
                      key: &str,
                      [[x1, y1], [x2, y2]]: [[f64; 2]; 2],
                      part: f64|
         -> Vec<Item> {
            clash(claim)
                .into_iter()
                .filter(|_| member("contradiction", claim))
                .map(|not| {
                    let (dx, dy) = (x2 - x1, y2 - y1);
                    let long = dx.hypot(dy).max(1.0);
                    let (x, y) = (x1 + dx * part, y1 + dy * part);
                    let side = if (CENTRE[1] - y) * dx - (CENTRE[0] - x) * dy < 0.0 {
                        0.0 - 16.0
                    } else {
                        16.0
                    };
                    item("div", "at")
                        .key(&format!("sign {key}"))
                        .place([x, y, 0.0, 0.0])
                        .with([item("button", &classes("sign contradiction", not))
                            .key(not)
                            .text("⊥")
                            .title(&titled(not))
                            .to(&focusing(not))
                            .place([
                                0.0 - side * dy / long - 8.0,
                                side * dx / long - 8.0,
                                16.0,
                                16.0,
                            ])])
                })
                .collect()
        };
        let signs: Vec<Item> = feuding
            .iter()
            .flat_map(|tie| {
                warned(
                    tie.claim,
                    &joined(tie),
                    [across(tie, 0.0), across(tie, 1.0)],
                    share(tie.turn),
                )
            })
            .chain(loose.iter().flat_map(|(claim, turn, ends)| {
                warned(claim, &format!("{claim} loose"), *ends, share(*turn))
            }))
            .collect();
        let strays = loose.iter().map(|(claim, _, [[x1, y1], [x2, y2]])| {
            item("line", &toned("chord", claim, vec!["contradiction"]))
                .key(&format!("{claim} loose"))
                .place([*x1, *y1, *x2, *y2])
        });
        let stones = loose.iter().map(|(claim, turn, [[x1, y1], [x2, y2]])| {
            item("button", &toned("knot feud", claim, vec!["contradiction"]))
                .key(claim)
                .title(&titled(claim))
                .to(&focusing(claim))
                .place([
                    x1 + (x2 - x1) * share(*turn) - KNOT / 2.0,
                    y1 + (y2 - y1) * share(*turn) - KNOT / 2.0,
                    KNOT,
                    KNOT,
                ])
        });
        let knots = |class: &dyn Fn(&Tie<'_>) -> String,
                     among: &[Tie<'_>],
                     at: &dyn Fn(&Tie<'_>) -> [f64; 2]|
         -> Vec<Item> {
            among
                .iter()
                .enumerate()
                .map(|(index, tie)| {
                    let [x, y] = at(tie);
                    item("button", &class(tie))
                        .key(
                            &if among
                                .iter()
                                .position(|other| other.turn == tie.turn)
                                .unwrap()
                                == index
                            {
                                tie.claim.clone()
                            } else {
                                joined(tie)
                            },
                        )
                        .title(&titled(tie.claim))
                        .to(&focusing(tie.claim))
                        .place([x - KNOT / 2.0, y - KNOT / 2.0, KNOT, KNOT])
                })
                .collect()
        };
        let rim = (0..RIM).map(|part| {
            let [x1, y1] = point(real(part) * TAU / real(RIM), RADIUS);
            let [x2, y2] = point(real(part + 1) * TAU / real(RIM), RADIUS);
            item("line", "rim")
                .key(&format!("rim {part}"))
                .place([x1, y1, x2, y2])
        });
        let chords = feuding.iter().map(|tie| {
            let ([x1, y1], [x2, y2]) = (across(tie, 0.0), across(tie, 1.0));
            item("line", &drawn("chord", tie))
                .key(&joined(tie))
                .place([x1, y1, x2, y2])
        });
        let bow = |ends: [usize; 2], radius: f64, span: [f64; 2], class: &str, key: &str| -> Vec<Item> {
            let from = angle(ends[0]);
            let sweep = (angle(ends[1]) - from + PI).rem_euclid(TAU) - PI;
            let at = |part: usize| -> [f64; 2] {
                point(
                    from + sweep * (span[0] + (span[1] - span[0]) * real(part) / real(PARTS)),
                    radius,
                )
            };
            (0..PARTS)
                .map(|part| {
                    let ([x1, y1], [x2, y2]) = (at(part), at(part + 1));
                    item("line", class)
                        .key(&format!("{key} {part}"))
                        .place([x1, y1, x2, y2])
                })
                .collect()
        };
        let edges = facts
            .iter()
            .filter(|(fact, _, _)| tried.contains(*fact) && read.view.claims.contains_key(*fact))
            .flat_map(|(fact, one, other)| {
                bow(
                    [*one, *other],
                    RADIUS,
                    [0.0, 1.0],
                    &classes("edge", fact),
                    &format!("edge {fact}"),
                )
            });
        let arcs = wished.iter().flat_map(|tie| {
            bow(
                [tie.ends[0].1, tie.ends[1].1],
                RADIUS + 6.0,
                [0.25, 0.75],
                &hung("arc", tie),
                &joined(tie),
            )
        });
        let persons: Vec<&String> = context
            .whole
            .actions
            .iter()
            .map(|action| &action.key)
            .filter(|key| !context.machines.contains_key(*key))
            .fold(Vec::new(), |held: Vec<&String>, key| {
                if held.contains(&key) {
                    held
                } else {
                    held.into_iter().chain([key]).collect()
                }
            });
        let basis: BTreeSet<&String> = facts
            .iter()
            .map(|(id, _, _)| *id)
            .chain(guests.iter().map(|(id, _)| *id))
            .chain(wishes.iter().chain(&feuds).map(|(id, _)| *id))
            .collect();
        let vouching: BTreeSet<&String> = context
            .whole
            .actions
            .iter()
            .filter(|action| proved(action.exit) && basis.contains(&action.claim))
            .map(|action| &action.key)
            .collect();
        let nobody = (settled.is_empty()
            && !persons.iter().any(|key| read.view.keys.contains(*key)))
        .then(|| {
            item("p", "nobody")
                .key("nobody")
                .text(
                    &match persons
                        .iter()
                        .copied()
                        .filter(|key| vouching.contains(*key))
                        .map(|key| (context.named)(key))
                        .collect::<Vec<String>>()
                        .as_slice()
                    {
                        [] => "The table is empty: no one's word is trusted yet.".to_owned(),
                        some => format!(
                            "The table is empty: no one's word is trusted yet. In the trust \
                             row, press {}.",
                            listed(some, "or")
                        ),
                    },
                )
                .place([0.0, 0.0, 0.0, LINE])
        });
        let field = item("div", "field")
            .key("field")
            .place([0.0, 0.0, WIDE, HIGH])
            .with(
                std::iter::once(
                    item("svg", "lines")
                        .key("lines")
                        .place([0.0, 0.0, WIDE, HIGH])
                        .with(rim.chain(edges).chain(chords).chain(strays).chain(arcs)),
                )
                .chain(knots(&|tie| drawn("knot feud", tie), &feuding, &|tie| {
                    across(tie, share(tie.turn))
                }))
                .chain(knots(
                    &|tie| hung("knot wish", tie),
                    &wished,
                    &|tie| along(tie, 0.5),
                ))
                .chain(stones)
                .chain(signs)
                .chain(discs)
                .chain(nobody)
                .chain(label)
                .chain(waiting),
            );
        let number = seats
            .iter()
            .map(|seat| seat.to_string())
            .chain(["1".to_owned()])
            .take(1)
            .collect::<String>();
        let guest = guests
            .iter()
            .map(|(_, name)| (*name).clone())
            .chain(["Guest".to_owned()])
            .take(1)
            .collect::<String>();
        let legend = item("div", "legend").key("legend").with(
            [
                ("number accepted", number.as_str(), "an empty seat"),
                ("number accepted taken", number.as_str(), "a taken seat"),
                ("name accepted", guest.as_str(), "seated, signed"),
                ("name accepted derived", guest.as_str(), "seated, forced"),
                ("name open", guest.as_str(), "not accepted yet"),
                ("name accepted premise", guest.as_str(), "in this step"),
                ("sign accepted", "⊥", "cannot all hold"),
                ("knot wish", "", "a wish"),
                ("knot feud", "", "a feud"),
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
        Ok(staged(
            "seating",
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
                    if upheld.contains(*id) || member("contradiction", id) {
                        "means contradiction"
                    } else {
                        "means"
                    },
                )
                .key("means")
                .text(&meant(id))
            }))
            .chain([
                legend,
                item("p", "hint")
                    .key("hint")
                    .text("Press a mark or a sentence to read its reasons."),
            ]),
        ))
    },
};
