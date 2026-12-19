use crate::draw::{Item, Scene, item};
use crate::hood;
use crate::state::{Order, State};
use crate::views::{Applies, Context, LIST, Surface};
use crate::world::{Basis, Mark, Marks, Read, World, glyph};
use praxis_log::{Action, Exit, Type, View, provenance};
use std::collections::BTreeSet;
use std::rc::Rc;

const CLOCK: u32 = 300;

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
        "trust" => {
            let held = rest.strip_prefix("machine:").map_or_else(
                || {
                    rest.strip_prefix("key:")
                        .is_some_and(|key| world.choices.keys.contains(key))
                },
                |machine| world.choices.machines.contains(machine),
            );
            let (add, drop) = toggled(base(held), &state.add, &state.drop, rest, &|other| {
                other == rest
            });
            State {
                add,
                drop,
                ..state.clone()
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
        (0, _) => "ran on no claim".to_owned(),
        (ran, held) if ran == held => format!("proved {}", counted(held, "claim")),
        (ran, held) => format!("proved {held} of {}", counted(ran, "claim")),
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
        0 => "signed no action".to_owned(),
        all => format!("signed {}", counted(all, "action")),
    };
    let sentence = format!(
        "it signed {} and {}",
        counted(claims, "claim action"),
        counted(signs, "sign action")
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

fn linked<'a>(relation: &'a BTreeSet<(String, String)>, id: &str) -> Vec<&'a String> {
    relation
        .iter()
        .filter(|(_, to)| to == id)
        .map(|(from, _)| from)
        .collect()
}

fn firsts<'a>(ids: impl Iterator<Item = &'a String>) -> Vec<&'a String> {
    ids.fold(Vec::new(), |seen, id| {
        if seen.contains(&id) {
            seen
        } else {
            seen.into_iter().chain([id]).collect()
        }
    })
}

fn pane(world: &World, read: &Read, id: &str, to: &dyn Fn(&str) -> String) -> Item {
    let words = read
        .states(id)
        .iter()
        .map(|state| match *state {
            "unborn" => "not in the log at this position",
            "contradiction" => "in a contradiction",
            "aside" => "set aside",
            "contested" => "contested",
            "accepted" => "accepted",
            "derived" => "derived",
            _ => "not accepted",
        })
        .collect::<Vec<_>>()
        .join(", ");
    let entry = world.whole.claims.get(id);
    let full = entry.map_or_else(String::new, |entry| {
        String::from_utf8_lossy(&entry.form()).into_owned()
    });
    let listed = |heading: &str, ids: Vec<&String>| -> Vec<Item> {
        if ids.is_empty() {
            Vec::new()
        } else {
            std::iter::once(item("h3", "").text(heading))
                .chain(ids.into_iter().map(|other| row(world, read, other, to)))
                .collect()
        }
    };
    let held = provenance(&read.view, &read.accepted, id);
    let rests: Vec<&String> = world
        .whole
        .order
        .iter()
        .filter(|other| {
            *other != id
                && held
                    .rests
                    .iter()
                    .any(|(from, on)| from == *other || on == *other)
        })
        .collect();
    let signs: Vec<Item> = read
        .view
        .actions
        .iter()
        .filter_map(|action| match &action.r#type {
            Type::Sign {
                claim,
                machine,
                exit,
            } if claim == id => {
                let counts =
                    read.view.machines.contains(machine) && read.view.keys.contains(&action.key);
                let (class, mark) = match exit {
                    Exit::Proved => ("proved", "✓"),
                    Exit::NotProved => ("not-proved", "✗"),
                };
                Some(
                    item(
                        "p",
                        &format!("sign {class}{}", if counts { "" } else { " foreign" }),
                    )
                    .text(&format!(
                        "{mark} sign of exit {}, machine {machine:.8}, key {:.8}{}",
                        exit.code(),
                        action.key,
                        if counts {
                            ""
                        } else {
                            ", which does not count: the view does not trust both"
                        }
                    )),
                )
            }
            Type::Sign { .. } | Type::Claim { .. } => None,
        })
        .collect();
    item("aside", "pane").key("pane").with(
        [
            row(world, read, id, to),
            item("p", "words").text(&words),
            item("pre", "full").text(&full),
        ]
        .into_iter()
        .chain(if signs.is_empty() {
            Vec::new()
        } else {
            std::iter::once(item("h3", "").text("sign actions"))
                .chain(signs)
                .collect()
        })
        .chain(listed(
            "premises",
            entry.map_or_else(Vec::new, |entry| entry.premises.iter().collect()),
        ))
        .chain(listed(
            "conclusion",
            entry
                .and_then(|entry| entry.conclusion.as_ref())
                .into_iter()
                .collect(),
        ))
        .chain(listed("rests on, by its provenance", rests))
        .chain(listed(
            "precedents: the claims that conclude it",
            linked(&world.whole.conclusion, id),
        ))
        .chain(listed(
            "dependents: the claims it is a premise of",
            linked(&world.whole.premise, id),
        )),
    )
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
    let machines = firsts(
        world
            .whole
            .order
            .iter()
            .filter(|id| !world.whole.claims.contains_key(*id))
            .chain(&world.choices.machines),
    );
    let keys = firsts(
        world
            .whole
            .actions
            .iter()
            .map(|action| &action.key)
            .chain(&world.choices.keys),
    );
    let switch = |kind: &str,
                  short: &str,
                  index: usize,
                  id: &String,
                  on: bool,
                  (label, sentence): (String, String)|
     -> Item {
        let act = format!("trust {kind}:{id}");
        item("button", if on { "switch on" } else { "switch" })
            .key(id)
            .text(&format!(
                "{} {short}{} {label}",
                if on { "■" } else { "□" },
                index + 1
            ))
            .title(&format!(
                "the {kind} {id}: {sentence} in this store; press to {} it",
                if on { "stop trusting" } else { "trust" }
            ))
            .to(&to(&act))
            .probe(&act)
    };
    let trust = item("div", "strip trust").with(
        std::iter::once(item("span", "name").text("trust"))
            .chain(machines.iter().enumerate().map(|(index, id)| {
                switch(
                    "machine",
                    "m",
                    index,
                    id,
                    basis.machines.contains(*id),
                    proved(&world.whole, id),
                )
            }))
            .chain(keys.iter().enumerate().map(|(index, id)| {
                switch(
                    "key",
                    "k",
                    index,
                    id,
                    basis.keys.contains(*id),
                    signed(&world.whole, id),
                )
            })),
    );
    let focus = world.id(&state.focus);
    let focused = world.whole.claims.contains_key(&focus);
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
                    .text(&format!(
                        "{mark} {} {}",
                        world.label(id),
                        world.reading(id)
                    ))
                    .title("press to undo this")
                    .to(&to(&act))
                    .probe(&act)
            });
        let more = (focused && !members.contains(&focus)).then(|| {
            let act = format!("{verb} {}", world.label(&focus));
            item("button", "switch")
                .key(&format!("{verb} the focus"))
                .text(&format!(
                    "{offer} {} {}",
                    world.label(&focus),
                    world.reading(&focus)
                ))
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
    let told = |action: &Action| -> String {
        match &action.r#type {
            Type::Claim { claim } => {
                format!("claim {} {}", world.label(claim), world.reading(claim))
            }
            Type::Sign {
                claim,
                machine,
                exit,
            } => format!(
                "sign of exit {} by the machine {machine:.8} under the key {:.8} on {} {}",
                exit.code(),
                action.key,
                world.label(claim),
                world.reading(claim)
            ),
        }
    };
    let ticks = ordered.iter().enumerate().map(|(index, action)| {
        let classes = [
            Some("tick"),
            Some(match &action.r#type {
                Type::Claim { .. } => "claim",
                Type::Sign {
                    exit: Exit::Proved, ..
                } => "proved",
                Type::Sign {
                    exit: Exit::NotProved,
                    ..
                } => "not-proved",
            }),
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
        std::iter::once(surface).chain(focused.then(|| pane(world, &read, &focus, &to))),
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
