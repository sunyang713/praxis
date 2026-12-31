use crate::argument;
use crate::draw::{Item, Scene, item};
use crate::hood;
use crate::state::{Order, STEPS, State, Step};
use crate::views::{Applies, Context, LIST, Relations, Surface};
use crate::world::{Basis, Mark, Marks, Read, World, glyph};
use praxis_log::{Action, Exit, View};
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

const CLOCK: u32 = 300;

const FEW: usize = 5;

pub fn sheets(pages: &[Surface]) -> String {
    [
        include_str!("app.css").to_owned(),
        format!(
            ".stage .node, .stage .node * {{ font-size: calc({}px * var(--text, 1)) !important; \
             }}\n",
            hood::TEXT
        ),
    ]
    .into_iter()
    .chain(STEPS.iter().map(|step| {
        format!(
            ".praxis.text-{} {{ --size: {}px; --line: {}px; --measure: {}ch; }}\n",
            step.word,
            step.size,
            step.line,
            f64::from(step.measure) * step.ratio()
        )
    }))
    .chain(
        pages
            .iter()
            .chain(LIST.iter())
            .map(|surface| surface.sheet.to_owned()),
    )
    .chain([argument::PAGE.sheet.to_owned()])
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
            order: state.order,
            text: state.text,
            legend: state.legend.clone(),
            ..State::default()
        },
        "text" => State {
            text: Step::named(rest),
            ..state.clone()
        },
        "legend" => State {
            legend: match state.legend.as_str() {
                "0" => String::new(),
                _ => "0".to_owned(),
            },
            ..state.clone()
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
        "trust" => {
            if world.known.contains(rest) {
                let entry = format!("key:{rest}");
                let (add, drop) = toggled(
                    base(world.choices.keys.contains(rest)),
                    &state.add,
                    &state.drop,
                    &entry,
                    &|other| *other == entry,
                );
                State {
                    add,
                    drop,
                    ..state.clone()
                }
            } else {
                state.clone()
            }
        }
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

fn proved(whole: &View, key: &str) -> (String, String) {
    let runs: Vec<(&String, bool)> = whole
        .actions
        .iter()
        .filter(|action| action.key == key)
        .map(|action| (&action.claim, praxis_log::exit(action.exit, || true, || false)))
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
        "it signed an exit on {} and exit 0 on {}",
        counted(ran.len(), "claim"),
        held.len()
    );
    (label, sentence)
}

fn stack(
    tag: &'static str,
    class: &str,
    shown: &str,
    rooms: impl IntoIterator<Item = String>,
) -> Item {
    item(tag, &format!("{class} stack")).with(
        std::iter::once(item("span", "shown").key("shown").text(shown)).chain(
            rooms
                .into_iter()
                .enumerate()
                .map(|(at, room)| item("span", "room").key(&format!("room {at}")).text(&room)),
        ),
    )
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
    key: &'a String,
    exit: Exit,
    counts: bool,
}

fn signs<'a>(read: &'a Read, id: &str) -> Vec<Signed<'a>> {
    read.view
        .actions
        .iter()
        .filter(|action| action.claim == id)
        .map(|action| Signed {
            key: &action.key,
            exit: action.exit,
            counts: read.view.keys.contains(&action.key),
        })
        .collect()
}

fn vouched(world: &World, sign: &Signed<'_>) -> Item {
    let key = world.called(sign.key);
    let (class, mark, verb) = praxis_log::exit(
        sign.exit,
        || ("proved", "✓", "proved"),
        || ("not-proved", "✗", "not proved"),
    );
    let doubt = if sign.counts {
        String::new()
    } else {
        format!(", which this view does not count: it does not trust {key}")
    };
    item(
        "p",
        &format!("sign {class}{}", if sign.counts { "" } else { " foreign" }),
    )
    .text(&format!("{mark} {verb} by {key}{doubt}"))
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
    let vouching = |counts: bool, chosen: &dyn Fn(Exit) -> bool| -> Vec<Item> {
        on.iter()
            .filter(|sign| sign.counts == counts && chosen(sign.exit))
            .map(|sign| vouched(world, sign))
            .collect()
    };
    let proofs = vouching(true, &|byte| praxis_log::exit(byte, || true, || false));
    let doubts = vouching(true, &|byte| praxis_log::exit(byte, || false, || true));
    let foreign = vouching(false, &|byte| praxis_log::exit(byte, || true, || false));
    let proved = !proofs.is_empty();
    let stepped = |rule: &str| -> String {
        signs(read, rule)
            .iter()
            .filter(|sign| {
                sign.counts && praxis_log::exit(sign.exit, || true, || false)
            })
            .map(|sign| format!("{} proved", world.called(sign.key)))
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
                    item("pre", "full").text(&match entry {
                        Some(entry) => {
                            if entry.premises.is_empty() {
                                format!("{}", String::from_utf8_lossy(&entry.statement))
                            } else {
                                praxis_log::hex(&entry.form())
                            }
                        }
                        None => String::new(),
                    }),
                ]
                .into_iter()
                .chain(on.iter().map(|sign| {
                    let (class, mark) = praxis_log::exit(
                        sign.exit,
                        || ("proved", "✓"),
                        || ("not-proved", "✗"),
                    );
                    item(
                        "p",
                        &format!("sign {class}{}", if sign.counts { "" } else { " foreign" }),
                    )
                    .text(&format!(
                        "{mark} sign of exit {}: the key {}, {}{}",
                        sign.exit,
                        sign.key,
                        world.called(sign.key),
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
        std::iter::once(
            item("button", "close")
                .key("close")
                .text("close")
                .title("close the pane; the claim leaves the focus")
                .to(&to(&format!("focus {}", world.label(id)))),
        )
        .chain(reading)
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
    marks: &Marks,
    pages: &[Surface],
) -> Result<Scene, String> {
    let basis = world.basis(state);
    let total = world.whole.actions.len();
    let read = world.read(&basis)?;
    let end = world.read(&Basis {
        count: total,
        ..basis.clone()
    })?;
    let base = world.read(&world.basis(&State::default()))?;
    let stated: Relations = base
        .view
        .relations
        .clone()
        .into_iter()
        .chain([(
            "statement".to_owned(),
            base.view
                .claims
                .iter()
                .filter(|(_, entry)| entry.premises.is_empty())
                .map(|(id, entry)| {
                    (
                        id.clone(),
                        String::from_utf8_lossy(&entry.statement).into_owned(),
                    )
                })
                .collect(),
        )])
        .collect();
    let first: Vec<&Surface> = match pages
        .iter()
        .chain(LIST.iter())
        .map(|surface| (surface.name.to_owned(), surface))
        .collect::<BTreeMap<String, &Surface>>()
        .get(&state.render.page)
    {
        Some(page) => vec![*page],
        None => Vec::new(),
    };
    let offered: Vec<&Surface> = first
        .iter()
        .copied()
        .chain(pages.iter().chain(LIST.iter()).filter(|surface| {
            !first.iter().any(|page| std::ptr::eq(*page, *surface))
                && matches!((surface.applies)(&stated), Applies::Yes)
        }))
        .chain((!world.choices.goals.is_empty()).then_some(&argument::PAGE))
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
    let named = |id: &str| world.called(id);
    let context = Context {
        state,
        read: &read,
        end: &end,
        whole: &world.whole,
        depths: &world.depths,
        marks,
        parts: &state.render.parts,
        query: &ask,
        probe: &look,
        to: &to,
        id: &id,
        label: &label,
        reading: &reading,
        named: &named,
        machines: &world.choices.machines,
    };
    let canvas = |children: Vec<Item>| -> Vec<Item> {
        let legends: Vec<Item> = children
            .iter()
            .flat_map(|child| match child.key.as_str() {
                "notes" => child
                    .children
                    .iter()
                    .filter(|note| match note.key.as_str() {
                        "legend" => true,
                        _ => false,
                    })
                    .cloned()
                    .collect::<Vec<Item>>(),
                _ => Vec::new(),
            })
            .collect();
        let (class, fold, title, shown) = match state.legend.as_str() {
            "0" => (
                "guide folded",
                "▸ legend",
                "show the legend of this drawing",
                Vec::new(),
            ),
            _ => (
                "guide",
                "▾ legend",
                "fold the legend of this drawing away",
                legends.clone(),
            ),
        };
        children
            .into_iter()
            .flat_map(|child| match child.key.as_str() {
                "notes" => vec![Item {
                    children: child
                        .children
                        .into_iter()
                        .filter(|note| match note.key.as_str() {
                            "legend" => false,
                            _ => true,
                        })
                        .collect(),
                    ..child
                }],
                "stage" => std::iter::once(child)
                    .chain([item("div", "tools").key("tools").with(
                        [
                            item("button", "fit")
                                .key("canvas-fit")
                                .text("fit")
                                .title(
                                    "fit the whole drawing to the canvas again, as the page \
                                     opens it; a double click on the canvas does the same",
                                ),
                            item("button", "actual")
                                .key("canvas-actual")
                                .text("100%")
                                .title(
                                    "set the scale of the drawing to 1, about the centre of the \
                                     canvas",
                                ),
                            item("span", "about").text("text"),
                        ]
                        .into_iter()
                        .chain(STEPS.iter().map(|step| {
                            stack(
                                "button",
                                if step.size == state.text.size {
                                    "size on"
                                } else {
                                    "size"
                                },
                                step.word,
                                [step.word.to_owned()],
                            )
                            .key(step.word)
                            .title(&format!(
                                "set the text to the step {}: {} px on lines of {} px, in a \
                                 column {} characters wide; the drawing keeps its scale",
                                step.word, step.size, step.line, step.measure
                            ))
                            .to(&to(&format!("text {}", step.word)))
                        })),
                    )])
                    .chain((!legends.is_empty()).then(|| {
                        item("div", class).key("guide").with(
                            std::iter::once(
                                stack(
                                    "button",
                                    "fold",
                                    fold,
                                    ["▸ legend".to_owned(), "▾ legend".to_owned()],
                                )
                                .key("fold")
                                .title(title)
                                .to(&to("legend")),
                            )
                            .chain(shown.clone()),
                        )
                    }))
                    .collect(),
                _ => vec![child],
            })
            .collect()
    };
    let surface = match (lifted, own) {
        (false, Some(own)) => {
            let drawn = (own.draw)(&context)?;
            item(
                "section",
                &format!("surface own {} {}", own.name, drawn.class),
            )
            .key(own.name)
            .with(canvas(drawn.children))
        }
        _ => item("section", "surface hood")
            .key("hood")
            .with(canvas(vec![hood::draw(&context)?])),
    };
    let current = if state.store.is_empty() {
        stores.first().cloned().unwrap_or_default()
    } else {
        state.store.clone()
    };
    let lift = match own {
        Some(_) => stack(
            "button",
            if lifted { "lift on" } else { "lift" },
            if lifted {
                "lower the hood"
            } else {
                "lift the hood"
            },
            ["lift the hood".to_owned(), "lower the hood".to_owned()],
        )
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
                    stack(
                        "button",
                        if own.is_some_and(|own| own.name == surface.name) && !lifted {
                            "pick on"
                        } else {
                            "pick"
                        },
                        surface.name,
                        [surface.name.to_owned()],
                    )
                    .key(surface.name)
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
    let switch = |id: &String, (deed, sentence): (String, String)| -> Item {
        let on = basis.keys.contains(id);
        let act = format!("trust {id}");
        let name = world.called(id);
        let machine = world.choices.machines.contains_key(id);
        item(
            "button",
            &format!(
                "switch key{}{}",
                if machine { " machine" } else { "" },
                if on { " on" } else { "" }
            ),
        )
        .key(id)
        .with(
            [item("span", "held").text(if on { "■" } else { "□" })]
                .into_iter()
                .chain(machine.then(|| item("span", "kind").text("machine")))
                .chain([item("span", "words").with([
                    item("span", "called").text(&name),
                    item("span", "deed").text(&deed),
                ])]),
        )
        .title(&format!(
            "{name}, {}{deed}: {sentence} in this store{}; press to {} it",
            if machine { "a machine, " } else { "" },
            if lifted {
                format!("; under the hood, the key {id}")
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
                    .whole
                    .actions
                    .iter()
                    .map(|action| &action.key)
                    .chain(&world.choices.keys)
                    .fold(Vec::new(), |seen: Vec<&String>, id| {
                        if seen.contains(&id) {
                            seen
                        } else {
                            seen.into_iter().chain([id]).collect()
                        }
                    })
                    .into_iter()
                    .map(|id| switch(id, proved(&world.whole, id))),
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
    let deed = |action: &Action| -> String {
        format!(
            "{} {}:",
            world.called(&action.key),
            praxis_log::exit(
                action.exit,
                || match world.written.contains(&action.id) {
                    true => "wrote",
                    false => "proved",
                },
                || "did not prove",
            )
        )
    };
    let plain = |action: &Action| -> String {
        format!("{} {}", deed(action), world.said(&action.claim))
    };
    let told = |action: &Action| -> String {
        if lifted {
            format!("{} · {}", world.label(&action.claim), plain(action))
        } else {
            plain(action)
        }
    };
    let ticks = ordered.iter().enumerate().map(|(index, action)| {
        let classes = [
            Some("tick"),
            praxis_log::exit(
                action.exit,
                || match world.written.contains(&action.id) {
                    true => Some("claim"),
                    false => Some("proved"),
                },
                || Some("not-proved"),
            ),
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
    let (number, by, said) = match ordered.get(basis.count.wrapping_sub(1)) {
        Some(action) => (
            world.label(&action.claim),
            deed(action),
            world.said(&action.claim),
        ),
        None => (String::new(), "no action".to_owned(), String::new()),
    };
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
            stack(
                "button",
                "sequence",
                &format!("order: {}", state.order.word()),
                [Order::Log, Order::Derivation].map(|order| format!("order: {}", order.word())),
            )
            .key("order")
            .title(
                "the order of the actions: the log's, in which the store took them in, or by \
                 derivation, each premise before the claims that rest on it and each conclusion \
                 before the step that concludes it; press for the other",
            )
            .to(&to("order")),
            item("span", "count").with([
                stack("span", "at", &basis.count.to_string(), [total.to_string()]),
                item("span", "of").text(&format!("of {total}")),
            ]),
        ]),
        item("p", "where").with(
            std::iter::empty()
                .chain(lifted.then(|| {
                    stack(
                        "span",
                        "number",
                        &number,
                        [format!("px-{}", world.log.numbers.len())],
                    )
                }))
                .chain([
                    stack(
                        "span",
                        "by",
                        &by,
                        ordered.iter().map(&deed).collect::<BTreeSet<String>>(),
                    ),
                    item("span", "said").text(&said),
                ]),
        ),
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
        root: item(
            "div",
            &format!(
                "praxis{} text-{}",
                if lifted { " lifted" } else { "" },
                state.text.word
            ),
        )
        .with(
            std::iter::once(header)
                .chain(answer)
                .chain([controls, middle, timeline]),
        ),
    })
}
