use crate::draw::{Item, Scene, item};
use crate::hood;
use crate::state::{Order, State};
use crate::views::{Applies, Context, LIST, Surface};
use crate::world::{Basis, Kind, Mark, Marks, Read, World, glyph};
use praxis_log::{Action, Exit, Type, View};
use std::collections::BTreeSet;
use std::rc::Rc;

const CLOCK: u32 = 300;

const FEW: usize = 5;

pub fn sheets() -> String {
    [
        include_str!("app.css").to_owned(),
        format!(
            ".stage .node, .stage .node * {{ font-size: {}px !important; }}\n",
            hood::TEXT
        ),
    ]
    .into_iter()
    .chain(LIST.iter().map(|surface| surface.sheet.to_owned()))
    .collect()
}

#[derive(Clone, Copy)]
enum Base {
    Holds,
    Lacks,
}

#[derive(Clone, Copy)]
enum Hood {
    Lowered,
    Lifted,
}

fn toggled(
    base: Base,
    on: &BTreeSet<String>,
    off: &BTreeSet<String>,
    member: &str,
    same: &dyn Fn(&String) -> bool,
) -> (BTreeSet<String>, BTreeSet<String>) {
    let without = |set: &BTreeSet<String>| -> BTreeSet<String> {
        set.iter().filter(|name| !same(name)).cloned().collect()
    };
    let with = |set: &BTreeSet<String>| -> BTreeSet<String> {
        without(set).into_iter().chain([member.to_owned()]).collect()
    };
    match (base, on.iter().any(same), off.iter().any(same)) {
        (Base::Holds, _, true) | (Base::Lacks, true, _) => (without(on), without(off)),
        (Base::Holds, _, false) => (without(on), with(off)),
        (Base::Lacks, false, _) => (with(on), without(off)),
    }
}

pub fn acted(world: &World, state: &State, act: &str) -> State {
    let (verb, rest) = act.split_once(' ').unwrap_or((act, ""));
    let total = world.whole.actions.len();
    let placed = |at: usize| {
        let at = at.clamp(1, total.max(1));
        (at < total).then_some(at)
    };
    let id = world.id(rest);
    let name = world.name(&id);
    let base = |holds: bool| if holds { Base::Holds } else { Base::Lacks };
    match verb {
        "store" => State {
            store: rest.to_owned(),
            ..State::default()
        },
        "view" => State {
            view: rest.to_owned(),
            hood: false,
            ..state.clone()
        },
        "hood" => State {
            hood: !state.hood,
            ..state.clone()
        },
        "order" => State {
            order: match state.order {
                Order::Log => Order::Derivation,
                Order::Derivation => Order::Log,
            },
            ..state.clone()
        },
        "at" => State {
            at: rest.parse::<usize>().ok().and_then(placed),
            ..state.clone()
        },
        "step" => State {
            at: rest.parse::<isize>().map_or(state.at, |by| {
                placed(world.basis(state).count.saturating_add_signed(by))
            }),
            ..state.clone()
        },
        "focus" => State {
            focus: if world.id(&state.focus) == id {
                String::new()
            } else {
                name
            },
            ..state.clone()
        },
        "q" => State {
            q: rest.to_owned(),
            ..state.clone()
        },
        "aside" => {
            let (aside, restore) = toggled(
                base(world.choices.aside.contains(&id)),
                &state.aside,
                &state.restore,
                &name,
                &|other| world.id(other) == id,
            );
            State {
                aside,
                restore,
                ..state.clone()
            }
        }
        "goal" => {
            let (goal, ungoal) = toggled(
                base(world.choices.goals.contains(&id)),
                &state.goal,
                &state.ungoal,
                &name,
                &|other| world.id(other) == id,
            );
            State {
                goal,
                ungoal,
                ..state.clone()
            }
        }
        "trust" => world.kind(rest).map_or_else(
            || state.clone(),
            |kind| {
                let entry = format!("{}:{rest}", kind.word());
                let held = match kind {
                    Kind::Machine => world.choices.machines.contains(rest),
                    Kind::Key => world.choices.keys.contains(rest),
                };
                let (add, drop) =
                    toggled(base(held), &state.add, &state.drop, &entry, &|other| {
                        *other == entry
                    });
                State {
                    add,
                    drop,
                    ..state.clone()
                }
            },
        ),
        _ => state.clone(),
    }
}

pub fn probe(world: &World, state: &State, act: &str) -> Result<Rc<Marks>, String> {
    world.marks(&world.basis(state), &world.basis(&acted(world, state, act)))
}

pub fn summary(marks: &Marks) -> String {
    let told: Vec<String> = [
        (Mark::Unaccepted, "stop being accepted"),
        (Mark::Contradicted, "enter a contradiction"),
        (Mark::Accepted, "become accepted"),
        (Mark::Resolved, "leave a contradiction"),
        (Mark::Contested, "become contested"),
    ]
    .iter()
    .map(|(mark, words)| {
        (
            marks.values().filter(|other| *other == mark).count(),
            words,
        )
    })
    .filter(|(count, _)| *count > 0)
    .map(|(count, words)| format!("{count} {words}"))
    .collect();
    if told.is_empty() {
        "no claim changes".to_owned()
    } else {
        told.join(", ")
    }
}

fn counted(count: usize, noun: &str) -> String {
    format!("{count} {noun}{}", if count == 1 { "" } else { "s" })
}

fn proved(whole: &View, machine: &str) -> (String, String) {
    let runs: Vec<(&String, bool)> = whole
        .actions
        .iter()
        .filter_map(|action| match &action.r#type {
            Type::Sign {
                claim,
                machine: by,
                exit,
            } if by == machine => Some((claim, matches!(exit, Exit::Proved))),
            Type::Sign { .. } | Type::Claim { .. } => None,
        })
        .collect();
    let ran: BTreeSet<&String> = runs.iter().map(|(claim, _)| *claim).collect();
    let held: BTreeSet<&String> = runs
        .iter()
        .filter(|(_, held)| *held)
        .map(|(claim, _)| *claim)
        .collect();
    let label = match (ran.len(), held.len()) {
        (0, _) => "no claim".to_owned(),
        (ran, held) if ran == held => counted(held, "claim"),
        (ran, held) => format!("{held} of {}", counted(ran, "claim")),
    };
    let sentence = format!(
        "it ran on {} and proved {}",
        counted(ran.len(), "claim"),
        held.len()
    );
    (label, sentence)
}

fn signed(whole: &View, key: &str) -> (String, String) {
    let (claims, signs) = whole
        .actions
        .iter()
        .filter(|action| action.key == key)
        .fold((0, 0), |(claims, signs), action| match &action.r#type {
            Type::Claim { .. } => (claims + 1, signs),
            Type::Sign { .. } => (claims, signs + 1),
        });
    let label = match claims + signs {
        0 => "no action".to_owned(),
        all => counted(all, "action"),
    };
    let sentence = format!(
        "it signed {} and the results of {}",
        counted(claims, "claim"),
        counted(signs, "run")
    );
    (label, sentence)
}

fn row(world: &World, read: &Read, id: &str, to: &dyn Fn(&str) -> String) -> Item {
    let states = read.states(id);
    let label = world.label(id);
    item("button", &format!("claim {}", states.join(" ")))
        .key(id)
        .to(&to(&format!("focus {label}")))
        .with([
            item("span", "glyph").text(glyph(&states)),
            item("b", "name").text(&label),
            item("span", "said").text(&world.reading(id)),
        ])
}

fn worded(states: &[&str]) -> Vec<&'static str> {
    let has = |state: &str| states.contains(&state);
    [
        (has("unborn"), "not in the log yet"),
        (has("aside"), "set aside"),
        (has("open") && !has("aside"), "not yet accepted"),
        (has("accepted"), "accepted"),
        (has("contested"), "contested"),
        (has("contradiction"), "in a contradiction"),
    ]
    .into_iter()
    .filter_map(|(holds, words)| holds.then_some(words))
    .collect()
}

fn sentence(words: &[&str]) -> String {
    match words {
        [] => "It is not in the log yet.".to_owned(),
        [only] => format!("It is {only}."),
        [first, second] => format!("It is {first} and {second}."),
        [rest @ .., last] => format!("It is {}, and {last}.", rest.join(", ")),
    }
}

fn these(count: usize) -> String {
    if count == 1 {
        "this premise".to_owned()
    } else {
        format!("these {count} premises")
    }
}

fn line(world: &World, read: &Read, id: &str, to: &dyn Fn(&str) -> String) -> Item {
    let states = read.states(id);
    item("button", &format!("claim {}", states.join(" ")))
        .key(id)
        .to(&to(&format!("focus {}", world.label(id))))
        .with([
            item("span", "glyph").text(glyph(&states)),
            item("span", "said").text(&world.said(id)),
            item("span", "state").text(&worded(&states).join(", ")),
        ])
}

struct Signed<'a> {
    machine: &'a String,
    key: &'a String,
    exit: Exit,
    counts: bool,
}

fn signs<'a>(read: &'a Read, id: &str) -> Vec<Signed<'a>> {
    read.view
        .actions
        .iter()
        .filter_map(|action| match &action.r#type {
            Type::Sign {
                claim,
                machine,
                exit,
            } if claim == id => Some(Signed {
                machine,
                key: &action.key,
                exit: *exit,
                counts: read.view.machines.contains(machine)
                    && read.view.keys.contains(&action.key),
            }),
            Type::Sign { .. } | Type::Claim { .. } => None,
        })
        .collect()
}

fn vouched(world: &World, read: &Read, sign: &Signed<'_>) -> Item {
    let (machine, key) = (
        world.called(Kind::Machine, sign.machine),
        world.called(Kind::Key, sign.key),
    );
    let (class, mark, verb) = match sign.exit {
        Exit::Proved => ("proved", "✓", "proved"),
        Exit::NotProved => ("not-proved", "✗", "not proved"),
        Exit::Declined => ("declined", "–", "declined"),
    };
    let doubt = match (
        read.view.machines.contains(sign.machine),
        read.view.keys.contains(sign.key),
    ) {
        (true, true) => String::new(),
        (false, true) => {
            format!(", which this view does not count: it does not trust {machine}")
        }
        (true, false) => format!(", which this view does not count: it does not trust {key}"),
        (false, false) => ", which this view does not count: it trusts neither".to_owned(),
    };
    item(
        "p",
        &format!("sign {class}{}", if sign.counts { "" } else { " foreign" }),
    )
    .text(&format!("{mark} {verb} by {machine}, signed by {key}{doubt}"))
}

fn earliest(
    accepted: &dyn Fn(usize) -> Result<bool, String>,
    total: usize,
) -> Result<usize, String> {
    (0..usize::BITS)
        .try_fold((1, total), |(low, high), _| {
            if low >= high {
                Ok((low, high))
            } else {
                let middle = low + (high - low) / 2;
                accepted(middle).map(|held| {
                    if held {
                        (low, middle)
                    } else {
                        (middle + 1, high)
                    }
                })
            }
        })
        .map(|(low, _)| low)
}

fn pane(
    world: &World,
    state: &State,
    read: &Read,
    id: &str,
    hood: Hood,
    to: &dyn Fn(&str) -> String,
    told: &dyn Fn(&Action) -> String,
) -> Result<Item, String> {
    let basis = world.basis(state);
    let states = read.states(id);
    let accepted = read.accepted.contains(id);
    let entry = world.whole.claims.get(id);
    let lines = |ids: Vec<&String>| -> Vec<Item> {
        ids.into_iter()
            .map(|other| line(world, read, other, to))
            .collect()
    };
    let said = |text: &str| item("p", "why").text(text);
    let head = |text: &str| item("h3", "").text(text);
    let on = signs(read, id);
    let vouching = |counts: bool, exit: Exit| -> Vec<Item> {
        on.iter()
            .filter(|sign| sign.counts == counts && sign.exit == exit)
            .map(|sign| vouched(world, read, sign))
            .collect()
    };
    let proofs = vouching(true, Exit::Proved);
    let doubts = vouching(true, Exit::NotProved);
    let foreign = vouching(false, Exit::Proved);
    let proved = !proofs.is_empty();
    let stepped = |rule: &str| -> String {
        signs(read, rule)
            .iter()
            .filter(|sign| sign.counts && sign.exit == Exit::Proved)
            .map(|sign| {
                format!(
                    "{} proved and {} signed",
                    world.called(Kind::Machine, sign.machine),
                    world.called(Kind::Key, sign.key)
                )
            })
            .collect::<Vec<_>>()
            .join(" and that ")
    };
    let how = |rule: &str| -> String {
        match (
            read.accepted.contains(rule),
            read.view.aside.contains(rule),
        ) {
            (true, _) => format!("a step that {}", stepped(rule)),
            (false, true) => "a step that this view sets aside".to_owned(),
            (false, false) => "a step that no trusted machine has proved".to_owned(),
        }
    };
    let rules = world.numbered(
        read.view
            .conclusion
            .iter()
            .filter(|(_, concluded)| concluded == id)
            .map(|(rule, _)| rule),
    );
    let reading: Vec<Item> = entry.map_or_else(Vec::new, |entry| {
        let premises = world.premises(id);
        match (premises.len(), &entry.conclusion) {
            (0, _) => vec![item("p", "reading").text(&world.reading(id))],
            (count, Some(conclusion)) => std::iter::once(said(&match count {
                1 => "Whenever this is true:".to_owned(),
                _ => format!("Whenever these {count} are all true:"),
            }))
            .chain(lines(premises))
            .chain([said("this is true too:"), line(world, read, conclusion, to)])
            .collect(),
            (count, None) => std::iter::once(said(&match count {
                1 => "This is not true:".to_owned(),
                _ => format!("These {count} are not all true:"),
            }))
            .chain(lines(premises))
            .collect(),
        }
    });
    let contradiction = entry
        .filter(|entry| accepted && entry.conclusion.is_none() && !entry.premises.is_empty())
        .map(|entry| {
            if entry
                .premises
                .iter()
                .all(|premise| read.accepted.contains(premise))
            {
                said("Its statements are all accepted here, so they are in a contradiction.")
            } else {
                said("Not all of its statements are accepted here, so they are in no contradiction.")
            }
        });
    let why: Vec<Item> = match (states.contains(&"unborn"), accepted) {
        (true, _) => Vec::new(),
        (false, true) => std::iter::once(head("Why it is accepted"))
            .chain(if proved {
                proofs
            } else {
                rules
                    .iter()
                    .filter(|rule| {
                        read.accepted.contains(**rule)
                            && world
                                .premises(rule)
                                .iter()
                                .all(|premise| read.accepted.contains(*premise))
                    })
                    .flat_map(|rule| {
                        let premises = world.premises(rule);
                        std::iter::once(said(&format!(
                            "It follows from {}, by {}:",
                            these(premises.len()),
                            how(rule)
                        )))
                        .chain(lines(premises))
                    })
                    .collect()
            })
            .chain(doubts)
            .chain(contradiction)
            .collect(),
        (false, false) => std::iter::once(head("Why it is not accepted"))
            .chain(
                states
                    .contains(&"aside")
                    .then(|| said("This view sets it aside.")),
            )
            .chain(proofs)
            .chain(doubts)
            .chain(foreign)
            .chain((!proved).then(|| said("No trusted machine has proved it.")))
            .chain(rules.iter().flat_map(|rule| {
                let premises = world.premises(rule);
                let missing: Vec<&String> = premises
                    .iter()
                    .copied()
                    .filter(|premise| !read.accepted.contains(*premise))
                    .collect();
                let (text, shown) = match (read.accepted.contains(*rule), missing.len()) {
                    (true, 1) => (
                        format!(
                            "It would follow from {}, by {}, but one of them is not accepted:",
                            these(premises.len()),
                            how(rule)
                        ),
                        missing,
                    ),
                    (true, count) if count > 1 => (
                        format!(
                            "It would follow from {}, by {}, but {count} of them are not \
                             accepted:",
                            these(premises.len()),
                            how(rule)
                        ),
                        missing,
                    ),
                    _ => (
                        format!(
                            "It would follow from {}, by {}:",
                            these(premises.len()),
                            how(rule)
                        ),
                        premises,
                    ),
                };
                std::iter::once(said(&text)).chain(lines(shown))
            }))
            .collect(),
    };
    let against: Vec<Item> = world
        .numbered(
            read.view
                .premise
                .iter()
                .filter(|(_, premise)| premise == id)
                .map(|(not, _)| not),
        )
        .into_iter()
        .filter(|not| {
            read.accepted.contains(*not)
                && read
                    .view
                    .claims
                    .get(*not)
                    .is_some_and(|entry| entry.conclusion.is_none())
        })
        .map(|not| {
            world
                .premises(not)
                .into_iter()
                .filter(|other| *other != id)
                .collect::<Vec<&String>>()
        })
        .filter(|others| others.iter().all(|other| read.accepted.contains(*other)))
        .flat_map(|others| {
            std::iter::once(said(match (others.is_empty(), accepted) {
                (true, _) => "A trusted machine proved that it cannot be true.",
                (false, true) => "It cannot be true together with:",
                (false, false) => "If it were accepted, it could not be true together with:",
            }))
            .chain(lines(others))
        })
        .collect();
    let against: Vec<Item> = if against.is_empty() {
        against
    } else {
        std::iter::once(head("What contradicts it"))
            .chain(against)
            .collect()
    };
    let rests: Vec<Item> = if accepted {
        let marks = probe(world, state, &format!("aside {}", world.name(id)))?;
        let lost: Vec<&String> = world
            .whole
            .order
            .iter()
            .filter(|other| *other != id && marks.get(*other) == Some(&Mark::Unaccepted))
            .collect();
        let count = lost.len();
        std::iter::once(head("What rests on it"))
            .chain([said(&match count {
                0 => "No other claim would stop being accepted if it were set aside.".to_owned(),
                1 => "One other claim would stop being accepted if it were set aside:".to_owned(),
                _ if count <= FEW => {
                    format!("{count} other claims would stop being accepted if it were set aside:")
                }
                _ => format!(
                    "{count} other claims would stop being accepted if it were set aside; the \
                     first {FEW}:"
                ),
            })])
            .chain(lines(lost.into_iter().take(FEW).collect()))
            .collect()
    } else {
        Vec::new()
    };
    let total = world.whole.actions.len();
    let held = |count: usize| -> Result<bool, String> {
        world
            .read(&Basis {
                count,
                ..basis.clone()
            })
            .map(|seen| seen.accepted.contains(id))
    };
    let ordered = world.actions(state.order)?;
    let moment: Vec<Item> = if total > 0 && held(total)? {
        let at = earliest(&held, total)?;
        ordered
            .get(at.saturating_sub(1))
            .map_or_else(Vec::new, |action| {
                vec![
                    head(if at <= basis.count {
                        "When it became accepted"
                    } else {
                        "When it becomes accepted"
                    }),
                    item("button", "moment")
                        .key("moment")
                        .text(&format!("At action {at} of {total}: {}", told(action)))
                        .to(&to(&format!("at {at}"))),
                ]
            })
    } else {
        Vec::new()
    };
    let follows = world.numbered(
        read.view
            .premise
            .iter()
            .filter(|(_, premise)| premise == id)
            .filter_map(|(rule, _)| {
                read.view
                    .claims
                    .get(rule)
                    .and_then(|entry| entry.conclusion.as_ref())
            }),
    );
    let back: Vec<Item> = if follows.is_empty() {
        Vec::new()
    } else {
        std::iter::once(head("What follows from it"))
            .chain(lines(follows))
            .collect()
    };
    let under: Vec<Item> = match hood {
        Hood::Lowered => Vec::new(),
        Hood::Lifted => vec![
            item("div", "under").key("under").with(
                [
                    head("Under the hood"),
                    item("p", "ids").text(&format!("{} · {id}", world.label(id))),
                    item("pre", "full").text(&entry.map_or_else(String::new, |entry| {
                        String::from_utf8_lossy(&entry.form()).into_owned()
                    })),
                ]
                .into_iter()
                .chain(on.iter().map(|sign| {
                    let (class, mark) = match sign.exit {
                        Exit::Proved => ("proved", "✓"),
                        Exit::NotProved => ("not-proved", "✗"),
                        Exit::Declined => ("declined", "–"),
                    };
                    item(
                        "p",
                        &format!("sign {class}{}", if sign.counts { "" } else { " foreign" }),
                    )
                    .text(&format!(
                        "{mark} sign of exit {}: the machine {}, {}; the key {}, {}{}",
                        sign.exit.code(),
                        sign.machine,
                        world.called(Kind::Machine, sign.machine),
                        sign.key,
                        world.called(Kind::Key, sign.key),
                        if sign.counts {
                            ""
                        } else {
                            "; it does not count in this view"
                        }
                    ))
                })),
            ),
        ],
    };
    Ok(item("aside", "pane").key("pane").with(
        reading
            .into_iter()
            .chain([item("p", "state").text(&sentence(&worded(&states)))])
            .chain(why)
            .chain(against)
            .chain(rests)
            .chain(moment)
            .chain(back)
            .chain(under),
    ))
}

pub fn scene(
    world: &World,
    stores: &[String],
    state: &State,
    from: Option<&State>,
) -> Result<Scene, String> {
    let basis = world.basis(state);
    let total = world.whole.actions.len();
    let read = world.read(&basis)?;
    let end = world.read(&Basis {
        count: total,
        ..basis.clone()
    })?;
    let base = world.read(&world.basis(&State::default()))?;
    let marks = from.map_or_else(
        || Ok(Rc::new(Marks::new())),
        |before| world.marks(&world.basis(before), &basis),
    )?;
    let offered: Vec<&Surface> = LIST
        .iter()
        .filter(|surface| matches!((surface.applies)(&base.view.relations), Applies::Yes))
        .collect();
    let own = offered
        .iter()
        .find(|surface| surface.name == state.view)
        .or(offered.first())
        .copied();
    let lifted = state.hood || own.is_none();
    let to = |act: &str| acted(world, state, act).to_string();
    let ask = |q: &str| world.answer(&basis, q);
    let look = |act: &str| probe(world, state, act);
    let id = |name: &str| world.id(name);
    let label = |id: &str| world.label(id);
    let reading = |id: &str| world.reading(id);
    let named = |kind: Kind, id: &str| world.called(kind, id);
    let context = Context {
        state,
        read: &read,
        end: &end,
        whole: &world.whole,
        depths: &world.depths,
        marks: &marks,
        query: &ask,
        probe: &look,
        to: &to,
        id: &id,
        label: &label,
        reading: &reading,
        named: &named,
    };
    let surface = match (lifted, own) {
        (false, Some(own)) => item("section", &format!("surface own {}", own.name))
            .key(own.name)
            .with([(own.draw)(&context)?]),
        _ => item("section", "surface hood")
            .key("hood")
            .with([hood::draw(&context)?]),
    };
    let current = if state.store.is_empty() {
        stores.first().cloned().unwrap_or_default()
    } else {
        state.store.clone()
    };
    let lift = match own {
        Some(_) => item("button", if lifted { "lift on" } else { "lift" })
            .text(if lifted {
                "lower the hood"
            } else {
                "lift the hood"
            })
            .title("the hood is the graph of the store's claims and sign actions")
            .to(&to("hood")),
        None => item("button", "lift on")
            .text("the hood")
            .title("this store has no view of its own, so it opens on the hood"),
    };
    let header = item("header", "top").key("top").with(
        [
            item("span", "wordmark").text("Praxis"),
            item("select", "stores")
                .key("store")
                .title("the store")
                .with(stores.iter().map(|name| {
                    item("option", if *name == current { "on" } else { "" })
                        .text(name)
                        .to(&to(&format!("store {name}")))
                })),
            lift.key("lift"),
        ]
        .into_iter()
        .chain(
            offered
                .iter()
                .filter(|_| offered.len() > 1)
                .map(|surface| {
                    item(
                        "button",
                        if own.is_some_and(|own| own.name == surface.name) && !lifted {
                            "pick on"
                        } else {
                            "pick"
                        },
                    )
                    .key(surface.name)
                    .text(surface.name)
                    .to(&to(&format!("view {}", surface.name)))
                }),
        )
        .chain([item("input", "ask")
            .key("q")
            .text(&state.q)
            .title("Search the claims, or write a query")]),
    );
    let answer = (!state.q.trim().is_empty()).then(|| match ask(&state.q) {
        Err(e) => item("div", "answer failed")
            .key("answer")
            .with([item("p", "error").text(&e)]),
        Ok(members) => item("div", "answer").key("answer").with(
            std::iter::once(item("p", "count").text(&format!(
                "{} in the answer at this position",
                members.len()
            )))
            .chain(members.iter().map(|member| {
                if world.whole.claims.contains_key(member) {
                    row(world, &read, member, &to)
                } else {
                    item("span", "value").key(member).text(member)
                }
            })),
        ),
    });
    let switch = |kind: Kind, id: &String, (deed, sentence): (String, String)| -> Item {
        let on = match kind {
            Kind::Machine => basis.machines.contains(id),
            Kind::Key => basis.keys.contains(id),
        };
        let act = format!("trust {id}");
        let name = world.called(kind, id);
        item(
            "button",
            &format!("switch {}{}", kind.word(), if on { " on" } else { "" }),
        )
        .key(id)
        .with([
            item("span", "held").text(if on { "■" } else { "□" }),
            item("span", "words").with([
                item("span", "called").text(&name),
                item("span", "deed").text(&deed),
            ]),
        ])
        .title(&format!(
            "{name}, {deed}: {sentence} in this store{}; press to {} it",
            if lifted {
                format!("; under the hood, the {} {id}", kind.word())
            } else {
                String::new()
            },
            if on { "stop trusting" } else { "trust" }
        ))
        .to(&to(&act))
        .probe(&act)
    };
    let trust = item("div", "strip trust").with(
        std::iter::once(item("span", "name").text("trust"))
            .chain(
                world
                    .members(Kind::Machine)
                    .iter()
                    .map(|id| switch(Kind::Machine, id, proved(&world.whole, id))),
            )
            .chain(
                world
                    .members(Kind::Key)
                    .iter()
                    .map(|id| switch(Kind::Key, id, signed(&world.whole, id))),
            ),
    );
    let focus = world.id(&state.focus);
    let focused = world.whole.claims.contains_key(&focus);
    let called = |id: &str| -> String {
        if lifted {
            format!("{} {}", world.label(id), world.reading(id))
        } else {
            world.said(id)
        }
    };
    let held = |name: &str, verb: &str, members: &BTreeSet<String>, mark: &str, offer: &str| {
        let rows = world
            .whole
            .order
            .iter()
            .filter(|id| members.contains(*id))
            .map(|id| {
                let act = format!("{verb} {}", world.label(id));
                item("button", "switch on")
                    .key(id)
                    .text(&format!("{mark} {}", called(id)))
                    .title("press to undo this")
                    .to(&to(&act))
                    .probe(&act)
            });
        let more = (focused && !members.contains(&focus)).then(|| {
            let act = format!("{verb} {}", world.label(&focus));
            item("button", "switch")
                .key(&format!("{verb} the focus"))
                .text(&format!("{offer} {}", called(&focus)))
                .to(&to(&act))
                .probe(&act)
        });
        item("div", &format!("strip {verb}")).with(
            std::iter::once(item("span", "name").text(name))
                .chain(rows)
                .chain(more)
                .chain((members.is_empty() && !focused).then(|| {
                    item("span", "none").text("none; a claim in focus can be added here")
                })),
        )
    };
    let controls = item("div", "rows").key("rows").with([
        trust,
        held("set aside", "aside", &basis.aside, "⊖", "set aside"),
        held("goals", "goal", &basis.goals, "◎", "make a goal of"),
        item("p", "readout").key("readout"),
    ]);
    let ordered = world.actions(state.order)?;
    let hits = if state.q.trim().is_empty() {
        Rc::new(Vec::new())
    } else {
        world.hits(&basis, &state.q)?
    };
    let plain = |action: &Action| -> String {
        match &action.r#type {
            Type::Claim { claim } => format!(
                "{} wrote: {}",
                world.called(Kind::Key, &action.key),
                world.said(claim)
            ),
            Type::Sign {
                claim,
                machine,
                exit,
            } => format!(
                "{} {}, signed by {}: {}",
                world.called(Kind::Machine, machine),
                match exit {
                    Exit::Proved => "proved",
                    Exit::NotProved => "did not prove",
                    Exit::Declined => "declined",
                },
                world.called(Kind::Key, &action.key),
                world.said(claim)
            ),
        }
    };
    let told = |action: &Action| -> String {
        let claim = match &action.r#type {
            Type::Claim { claim } | Type::Sign { claim, .. } => claim,
        };
        if lifted {
            format!("{} · {}", world.label(claim), plain(action))
        } else {
            plain(action)
        }
    };
    let ticks = ordered.iter().enumerate().map(|(index, action)| {
        let classes = [
            Some("tick"),
            match &action.r#type {
                Type::Claim { .. } => Some("claim"),
                Type::Sign {
                    exit: Exit::Proved, ..
                } => Some("proved"),
                Type::Sign {
                    exit: Exit::NotProved,
                    ..
                } => Some("not-proved"),
                Type::Sign {
                    exit: Exit::Declined,
                    ..
                } => None,
            },
            (index < basis.count).then_some("past"),
            (index + 1 == basis.count).then_some("now"),
            hits.get(index).copied().unwrap_or(false).then_some("hit"),
        ];
        item(
            "button",
            &classes.into_iter().flatten().collect::<Vec<_>>().join(" "),
        )
        .key(&action.id)
        .title(&format!("{}: {}", index + 1, told(action)))
        .to(&to(&format!("at {}", index + 1)))
    });
    let now = basis
        .count
        .checked_sub(1)
        .and_then(|index| ordered.get(index))
        .map_or_else(|| "no action".to_owned(), &told);
    let timeline = item("footer", "timeline").key("timeline").with([
        item("div", "keys").with([
            item("button", "step back")
                .key("back")
                .text("←")
                .title("one action back")
                .to(&to("step -1")),
            item("button", "play")
                .key("play")
                .title("play the log from this position, or pause")
                .with([
                    item("span", "off").text("play"),
                    item("span", "on").text("pause"),
                ]),
            item("button", "step forward")
                .key("forward")
                .text("→")
                .title("one action forward")
                .to(&to("step 1")),
            item("button", "sequence")
                .key("order")
                .text(&format!("order: {}", state.order.word()))
                .title(
                    "the order of the actions: the log's, or by derivation, each premise \
                     before the claims that rest on it",
                )
                .to(&to("order")),
            item("span", "count").text(&format!("{} of {total}", basis.count)),
        ]),
        item("p", "where").text(&now),
        item("div", "ticks").key("ticks").with(ticks),
    ]);
    let middle = item("div", "middle").key("middle").with(
        std::iter::once(surface).chain(
            focused
                .then(|| {
                    pane(
                        world,
                        state,
                        &read,
                        &focus,
                        if lifted { Hood::Lifted } else { Hood::Lowered },
                        &to,
                        &plain,
                    )
                })
                .transpose()?,
        ),
    );
    Ok(Scene {
        address: state.to_string(),
        title: format!(
            "{current} · {}",
            match (lifted, own) {
                (false, Some(own)) => own.name,
                _ => "hood",
            }
        ),
        clock: CLOCK,
        marks: marks
            .iter()
            .map(|(key, mark)| (key.clone(), mark.word()))
            .collect(),
        root: item("div", if lifted { "praxis lifted" } else { "praxis" }).with(
            std::iter::once(header)
                .chain(answer)
                .chain([controls, middle, timeline]),
        ),
    })
}
