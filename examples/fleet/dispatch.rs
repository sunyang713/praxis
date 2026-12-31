use praxis_log::{Claim, Exit, provenance};
use praxis_scene::{Applies, Context, Item, Mark, Relations, Surface, glyph, item, real, staged};
use std::collections::{BTreeMap, BTreeSet};

pub const VIEW: Surface = Surface {
    name: "dispatch",
    sheet: include_str!("dispatch.css"),
    applies: |relations| {
        if NEEDED.iter().all(|name| match relations.get(*name) {
            Some(pairs) => !pairs.is_empty(),
            None => false,
        }) {
            Applies::Yes
        } else {
            Applies::No
        }
    },
    draw: |context| match Map::new(context, &{
        let end = &context.end.view;
        let stated: BTreeMap<String, &String> = end
            .claims
            .iter()
            .map(|(id, entry)| (String::from_utf8_lossy(&entry.statement).into_owned(), id))
            .collect();
        let named: Vec<(&String, &String)> = context
            .parts
            .iter()
            .flat_map(|(word, part)| match end.claims.get_key_value(&(context.id)(part)) {
                Some((id, _)) => vec![(word, id)],
                None => Vec::new(),
            })
            .collect();
        let plan: Vec<&String> = match context.parts.get("feasible") {
            Some(part) => match end.claims.get_key_value(&(context.id)(part)) {
                Some((id, _)) => vec![id],
                None => Vec::new(),
            },
            None => Vec::new(),
        };
        let district = match context.parts.get("district") {
            Some(name) => name.as_str(),
            None => "",
        };
        let kms = || (0..=99_u32).map(|km| km.to_string());
        let kgs = || (0..=200_u32).map(|ten| (ten * 10).to_string());
        let clocks = || (0..288_u32).map(|slot| (slot * 5).to_string());
        let carries =
            |van: &str, kg: &str| format!("The van {van} carries at most {} kg.", amount(kg));
        let lies = |place: &str, km: &str, side: &str| {
            format!(
                "On the map of the {district} district, the {place} is {km} km {side} of the \
                 south-west corner."
            )
        };
        let found = |text: String, fact: Fact, value: &str, args: &[&str]| match stated.get(&text) {
            Some(id) => vec![(
                id.to_string(),
                fact,
                value.to_owned(),
                args.iter()
                    .map(|arg| (*arg).to_owned())
                    .collect::<Vec<String>>(),
            )],
            None => Vec::new(),
        };
        let vans: Vec<&String> = named
            .iter()
            .filter(|(word, id)| {
                kgs().any(|kg| stated.get(&carries(word.as_str(), &kg)) == Some(id))
            })
            .map(|(word, _)| *word)
            .collect();
        let places: Vec<&String> = named
            .iter()
            .filter(|(word, id)| {
                kms().any(|km| stated.get(&lies(word.as_str(), &km, "east")) == Some(id))
            })
            .map(|(word, _)| *word)
            .collect();
        let owned: Vec<(String, Fact, String, Vec<String>)> = vans
            .iter()
            .flat_map(|van| {
                kgs()
                    .flat_map(|kg| {
                        found(
                            carries(van.as_str(), &kg),
                            Fact::Capacity,
                            &kg,
                            &[van.as_str()],
                        )
                    })
                    .chain(clocks().flat_map(|at| {
                        found(
                            format!(
                                "The next maintenance of the van {van} falls due at {}.",
                                hhmm(&at)
                            ),
                            Fact::Due,
                            &at,
                            &[van.as_str()],
                        )
                    }))
                    .collect::<Vec<_>>()
            })
            .collect();
        let sited: Vec<(String, Fact, String, Vec<String>)> = places
            .iter()
            .flat_map(|place| {
                kms()
                    .flat_map(|km| {
                        found(
                            lies(place.as_str(), &km, "east"),
                            Fact::East,
                            &km,
                            &[place.as_str()],
                        )
                        .into_iter()
                        .chain(found(
                            lies(place.as_str(), &km, "north"),
                            Fact::North,
                            &km,
                            &[place.as_str()],
                        ))
                    })
                    .chain(kgs().flat_map(|kg| {
                        found(
                            format!("The delivery to the {place} weighs {} kg.", amount(&kg)),
                            Fact::Load,
                            &kg,
                            &[place.as_str()],
                        )
                    }))
                    .chain(clocks().flat_map(|at| {
                        found(
                            format!("The {place} takes its delivery until {}.", hhmm(&at)),
                            Fact::Closes,
                            &at,
                            &[place.as_str()],
                        )
                    }))
                    .chain(found(
                        format!("The delivery to the {place} is covered."),
                        Fact::Covered,
                        "true",
                        &[place.as_str()],
                    ))
                    .collect::<Vec<_>>()
            })
            .collect();
        let reports: Vec<(String, Fact, String, Vec<String>)> = clocks()
            .flat_map(|at| {
                vans.iter()
                    .flat_map(|van| {
                        places
                            .iter()
                            .flat_map(|place| {
                                found(
                                    format!("At {}, the van {van} is at the {place}.", hhmm(&at)),
                                    Fact::At,
                                    place.as_str(),
                                    &[van.as_str(), at.as_str()],
                                )
                            })
                            .collect::<Vec<_>>()
                    })
                    .collect::<Vec<_>>()
            })
            .collect();
        let times: BTreeSet<&String> = reports
            .iter()
            .flat_map(|(_, _, _, args)| args.get(1))
            .collect();
        let timed: Vec<(String, Fact, String, Vec<String>)> = times
            .iter()
            .flat_map(|at| {
                vans.iter()
                    .flat_map(|van| {
                        kms()
                            .flat_map(|km| {
                                found(
                                    format!(
                                        "At {}, the van {van} has {km} km of range left.",
                                        hhmm(at.as_str())
                                    ),
                                    Fact::Range,
                                    &km,
                                    &[van.as_str(), at.as_str()],
                                )
                            })
                            .chain(kgs().flat_map(|kg| {
                                found(
                                    format!(
                                        "At {}, the van {van} has {} kg aboard.",
                                        hhmm(at.as_str()),
                                        amount(&kg)
                                    ),
                                    Fact::Aboard,
                                    &kg,
                                    &[van.as_str(), at.as_str()],
                                )
                            }))
                            .chain(places.iter().flat_map(|place| {
                                found(
                                    format!(
                                        "At {}, the dispatcher sends the van {van} with the \
                                         delivery to the {place}.",
                                        hhmm(at.as_str())
                                    ),
                                    Fact::Assigned,
                                    "true",
                                    &[van.as_str(), place.as_str(), at.as_str()],
                                )
                                .into_iter()
                                .chain(found(
                                    format!(
                                        "At {}, the van {van} can reach the {place}.",
                                        hhmm(at.as_str())
                                    ),
                                    Fact::Reaches,
                                    "true",
                                    &[van.as_str(), place.as_str(), at.as_str()],
                                ))
                            }))
                            .collect::<Vec<_>>()
                    })
                    .collect::<Vec<_>>()
            })
            .collect();
        let rules: Vec<(String, String)> = named
            .iter()
            .filter(|(word, id)| {
                !vans.contains(word) && !places.contains(word) && !plan.contains(id)
            })
            .map(|(word, id)| (id.to_string(), spoken(word.as_str())))
            .collect();
        Sentences {
            facts: owned
                .into_iter()
                .chain(sited)
                .chain(timed)
                .chain(reports)
                .chain(plan.iter().map(|id| {
                    (
                        id.to_string(),
                        Fact::Feasible,
                        "true".to_owned(),
                        Vec::new(),
                    )
                }))
                .collect(),
            rules,
        }
    }) {
        Ok(map) => {
            let read = context.read;
            let claims = &context.end.view.claims;
            let focal = BTreeSet::from([map.focus.clone()]);
            let turn: BTreeSet<String> = read
                .view
                .actions
                .iter()
                .rev()
                .take(1)
                .map(|action| action.claim.clone())
                .collect();
            let chosen: Vec<&str> = [&focal, &turn]
                .into_iter()
                .flat_map(|wanted| {
                    map.ordered
                        .iter()
                        .copied()
                        .filter(move |id| wanted.contains(*id))
                })
                .take(1)
                .collect();
            let held: BTreeSet<String> = chosen.iter().map(|id| (*id).to_owned()).collect();
            let focused = chosen.iter().any(|id| focal.contains(*id));
            let basis: Vec<&str> = match map.subject {
                Some(Subject {
                    step: Some(step), ..
                }) => vec![step],
                Some(Subject { step: None, .. }) | None => Vec::new(),
            };
            let kinds = [
                (Fact::East, ["A coordinate of a place", "the coordinate"]),
                (Fact::North, ["A coordinate of a place", "the coordinate"]),
                (Fact::At, ["A report of a position", "the report"]),
                (Fact::Range, ["A report of range", "the report"]),
                (Fact::Aboard, ["A report of a load aboard", "the report"]),
                (Fact::State, ["A report of a vehicle's state", "the report"]),
                (Fact::Capacity, ["A vehicle's capacity", "the capacity"]),
                (Fact::Due, ["A time of maintenance", "the time of maintenance"]),
                (Fact::Load, ["A delivery's load", "the load"]),
                (Fact::Closes, ["A delivery's window", "the window"]),
                (Fact::Assigned, ["An assignment", "the assignment"]),
                (Fact::Reaches, ["A reach", "the reach"]),
                (Fact::Covered, ["A cover of a delivery", "the cover"]),
                (Fact::Feasible, ["The plan", "the plan"]),
            ];
            let kind = |id: &str| -> [&'static str; 2] {
                [map.fact(id)]
                    .into_iter()
                    .flatten()
                    .flat_map(|said| {
                        kinds
                            .iter()
                            .filter(move |(fact, _)| *fact == said.fact)
                            .map(|(_, words)| *words)
                    })
                    .chain(
                        [map.rules.get(id)]
                            .into_iter()
                            .flatten()
                            .map(|_| ["A rule", "the rule"]),
                    )
                    .chain([
                        match (claims[id].premises.is_empty(), &claims[id].conclusion) {
                            (true, _) => ["A statement", "the statement"],
                            (false, Some(_)) => ["A step", "the step"],
                            (false, None) => ["A NOT", "the NOT"],
                        },
                    ])
                    .next()
                    .unwrap()
            };
            let line = |id: &str| -> Item {
                map.shown("button", "line", id).with([
                    item("span", "verdict")
                        .key("verdict")
                        .text(glyph(&read.states(id))),
                    item("span", "words")
                        .key("words")
                        .text(&(context.reading)(id)),
                ])
            };
            let parts: Vec<(Vec<&str>, Vec<&str>)> = chosen
                .iter()
                .copied()
                .flat_map(
                    |id| match (claims[id].premises.is_empty(), map.conclusion_of(id)) {
                        (false, Some(conclusion)) => vec![
                            (vec!["From"], map.premises_of(id)),
                            (vec!["it follows that"], vec![conclusion]),
                        ],
                        (false, None) => {
                            vec![(vec!["These cannot all be true:"], map.premises_of(id))]
                        }
                        (true, _) => std::iter::once((Vec::new(), vec![id]))
                            .chain(basis.iter().copied().map(|step| {
                                (vec!["which a step concludes from"], map.premises_of(step))
                            }))
                            .collect(),
                    },
                )
                .collect();
            let account: Vec<Item> = parts
                .iter()
                .flat_map(|(leads, ids)| {
                    leads
                        .iter()
                        .copied()
                        .map(|text| item("p", "lead").key(text).text(text))
                        .chain(ids.iter().copied().map(|id| line(id)))
                })
                .collect();
            let provers = |id: &str| -> Vec<String> { map.sources(&read.view.accept, id) };
            let doubters = |id: &str| -> Vec<String> { map.sources(&read.view.reject, id) };
            let lacking = |id: &str| -> Vec<&str> {
                map.premises_of(id)
                    .into_iter()
                    .filter(|premise| !read.accepted.contains(*premise))
                    .collect()
            };
            let hands: Vec<String> = read
                .view
                .actions
                .iter()
                .filter(|action| {
                    held.contains(&action.claim)
                        && !read.view.keys.contains(&action.key)
                        && praxis_log::exit(action.exit, || true, || false)
                })
                .map(|action| (context.named)(&action.key))
                .collect::<BTreeSet<String>>()
                .into_iter()
                .collect();
            let upheld = read.upheld();
            let doubts = |id: &str| -> Vec<String> {
                let rests: BTreeSet<String> = provenance(&read.view, &read.accepted, id)
                    .rests
                    .into_iter()
                    .map(|(_, on)| on)
                    .collect();
                map.ordered
                    .iter()
                    .copied()
                    .filter(|other| {
                        rests.contains(*other) && read.states(other).contains(&"contradiction")
                    })
                    .map(|other| format!("“{}”", (context.reading)(other)))
                    .collect()
            };
            let shaken = |id: &str| -> String {
                let doubted = doubts(id);
                match doubted.as_slice() {
                    [] => String::new(),
                    [_] => format!(
                        " It rests on {}, which is in a conflict in this view: a proved NOT \
                         says that its sentences cannot all be true, and the view accepts every \
                         one of them.",
                        listed(&doubted)
                    ),
                    _ => format!(
                        " It rests on {}, each of which is in a conflict in this view: a proved \
                         NOT says that its sentences cannot all be true, and the view accepts \
                         every one of them.",
                        listed(&doubted)
                    ),
                }
            };
            let settled = |id: &str| -> String {
                let [_, the] = kind(id);
                match (read.accepted.contains(id), provers(id).as_slice()) {
                    (false, _) => match (
                        map.ordered.iter().copied().any(|not| {
                            read.accepted.contains(not)
                                && match (map.conclusion_of(not), lacking(not).as_slice()) {
                                    (None, [only]) => [id].contains(only),
                                    (None, _) | (Some(_), _) => false,
                                }
                        }),
                        basis.as_slice(),
                        basis.iter().any(|step| read.accepted.contains(*step)),
                        basis
                            .iter()
                            .copied()
                            .chain([id])
                            .take(1)
                            .flat_map(|on| doubters(on))
                            .collect::<Vec<String>>()
                            .as_slice(),
                    ) {
                        (true, ..) => format!(
                            "Refuted here: the view accepts every other sentence of a proved NOT \
                             over {the}, so {the} cannot be true in this view."
                        ),
                        (false, [step, ..], true, _) => format!(
                            "Not yet accepted: a proved step concludes {the}, and the view does \
                             not accept {} of the {} of that step.",
                            lacking(*step).len(),
                            counted(claims[*step].premises.len(), "premise")
                        ),
                        (false, [_, ..], false, some @ [_, ..]) => format!(
                            "Not accepted: a step concludes {the}, and {} ran on the step and \
                             did not prove it.",
                            listed(some)
                        ),
                        (false, [_, ..], false, []) => format!(
                            "Not yet accepted: a step concludes {the}, and no key that this view \
                             trusts has signed the step."
                        ),
                        (false, [], _, some @ [_, ..]) => format!(
                            "Not accepted: {} ran on {the} and did not prove it, and no key that \
                             this view trusts signed it.",
                            listed(some)
                        ),
                        (false, [], _, []) => format!(
                            "Proposed, not yet accepted: no key that this view trusts signed \
                             {the}. It has the sign of {}.",
                            listed(&hands)
                        ),
                    },
                    (true, some @ [_, ..]) => format!(
                        "Accepted: the view counts the sign of {} on {the}, so the dispatch \
                         counts {the}.",
                        listed(some)
                    ),
                    (true, []) => format!(
                        "Derived: {} proved a step that concludes {the}, and the view accepts \
                         every premise of that step, so the dispatch counts {the}.{}",
                        listed(
                            &basis
                                .iter()
                                .copied()
                                .flat_map(|step| provers(step))
                                .collect::<Vec<String>>()
                        ),
                        shaken(id)
                    ),
                }
            };
            let followed = |id: &str| -> String {
                let total = counted(claims[id].premises.len(), "premise");
                match (
                    read.accepted.contains(id),
                    lacking(id).len(),
                    [map.conclusion_of(id)]
                        .into_iter()
                        .flatten()
                        .any(|conclusion| read.accepted.contains(conclusion)),
                    doubters(id).as_slice(),
                ) {
                    (true, 0, true, _) => format!(
                        "It holds here: {} proved the step, and the view accepts the {total} \
                         of the step, so the dispatch counts the conclusion.{}",
                        listed(&provers(id)),
                        shaken(id)
                    ),
                    (true, 0, false, _) => format!(
                        "Proved by {}, and the view accepts the {total} of the step. The view \
                         does not hold the conclusion: it is set aside.",
                        listed(&provers(id))
                    ),
                    (true, lack, _, _) => format!(
                        "Proved by {}. The conclusion follows once the view accepts every \
                         premise: here it does not accept {lack} of the {total}.",
                        listed(&provers(id))
                    ),
                    (false, _, _, some @ [_, ..]) => format!(
                        "Not proved: {} ran on the step and did not prove it, so the dispatch \
                         gains nothing from the step.",
                        listed(some)
                    ),
                    (false, _, _, []) => "Proposed, not yet proved: no key that this view \
                                          trusts has signed the step."
                        .to_owned(),
                }
            };
            let barred = |id: &str| -> String {
                let total = counted(claims[id].premises.len(), "sentence");
                match (
                    read.accepted.contains(id),
                    lacking(id).as_slice(),
                    doubters(id).as_slice(),
                ) {
                    (true, [], _) => format!(
                        "A conflict: {} proved that the {total} of this NOT cannot all be true, \
                         and the view accepts every one of them. The dispatch as this view \
                         reads it is in a contradiction.",
                        listed(&provers(id))
                    ),
                    (true, [only], _) => format!(
                        "Refuted: {} proved that the {total} of this NOT cannot all be true, \
                         and the view accepts all but one, so “{}” cannot be true in this view.",
                        listed(&provers(id)),
                        (context.reading)(*only)
                    ),
                    (true, more, _) => format!(
                        "No conflict here: {} proved that the {total} of this NOT cannot all be \
                         true, and the view does not accept {} of them.",
                        listed(&provers(id)),
                        more.len()
                    ),
                    (false, _, some @ [_, ..]) => format!(
                        "Not proved: {} ran on the NOT and did not prove it.",
                        listed(some)
                    ),
                    (false, _, []) => "Claimed, not yet proved: no key that this view trusts \
                                       has signed the NOT."
                        .to_owned(),
                }
            };
            let who = chosen.iter().copied().map(|id| {
                let [a, _] = kind(id);
                let author: Vec<String> = context
                    .whole
                    .actions
                    .iter()
                    .filter(|action| held.contains(&action.claim))
                    .take(1)
                    .map(|action| (context.named)(&action.key))
                    .collect();
                let last: Vec<String> = read
                    .view
                    .actions
                    .iter()
                    .rev()
                    .take(1)
                    .map(|action| {
                        format!(
                            "{} {}",
                            praxis_log::exit(
                                action.exit,
                                || {
                                    if context.machines.contains_key(&action.key) {
                                        "proved by"
                                    } else {
                                        "signed by"
                                    }
                                },
                                || "not proved by",
                            ),
                            (context.named)(&action.key)
                        )
                    })
                    .collect();
                item("p", "who").key("who").text(&match (
                    focused,
                    read.view
                        .actions
                        .iter()
                        .filter(|action| held.contains(&action.claim))
                        .count(),
                ) {
                    (true, _) => format!("{a} in focus, written by {}:", author.join("")),
                    (false, 1) => format!("{a}, written by {}:", author.join("")),
                    (false, _) => format!(
                        "{a} that {} wrote, {}:",
                        author.join(""),
                        last.join("")
                    ),
                })
            });
            let means = chosen.iter().copied().map(|id| {
                let [_, the] = kind(id);
                let states = read.states(id);
                let has = |state: &str| -> bool { states.contains(&state) };
                item(
                    "p",
                    if has("contradiction")
                        || match map.conclusion_of(id) {
                            Some(_) => false,
                            None => upheld.contains(id),
                        }
                        || !doubts(id).is_empty()
                    {
                        "means contradiction"
                    } else {
                        "means"
                    },
                )
                .key("means")
                .text(&match (
                    has("unborn"),
                    has("aside"),
                    has("contradiction"),
                    has("contested"),
                    claims[id].premises.is_empty(),
                    map.conclusion_of(id),
                ) {
                    (true, ..) => format!("At this position the log does not hold {the} yet."),
                    (false, true, ..) => {
                        format!("Set aside: this view leaves {the} out of the dispatch.")
                    }
                    (false, false, true, ..) => format!(
                        "In a conflict: the view accepts {the} and every other sentence of a \
                         proved NOT over it, and they cannot all be true."
                    ),
                    (false, false, false, true, ..) => format!(
                        "Contested: {} signed {the}, and {} ran on it and did not prove it. The \
                         view trusts each of these keys, so the dispatch keeps {the} and marks \
                         the doubt.",
                        listed(&provers(id)),
                        listed(&doubters(id))
                    ),
                    (false, false, false, false, true, _) => settled(id),
                    (false, false, false, false, false, Some(_)) => followed(id),
                    (false, false, false, false, false, None) => barred(id),
                })
            });
            let would = chosen
                .iter()
                .copied()
                .filter(|id| focused && read.accepted.contains(*id))
                .map(|_| {
                    item("p", "lead").key("would").text(&format!(
                        "Setting it aside would stop {} being accepted; each has a notched \
                         corner on the map.",
                        counted(map.fall.len(), "other claim")
                    ))
                });
            let marks = item("div", "legend").key("legend").with(
                [
                    ["glyph accepted", "a vehicle, reported"],
                    ["glyph open", "not accepted yet"],
                    ["glyph contested", "contested"],
                    ["handle accepted", "a vehicle sent"],
                    ["pin accepted", "it can reach"],
                    ["cover accepted derived", "covered"],
                    ["conflict accepted", "cannot all be true"],
                    ["glyph accepted premise", "in this step"],
                ]
                .into_iter()
                .map(|[class, words]| {
                    item("span", "entry").key(words).with([
                        item("span", &format!("sample {class}")).key("sample"),
                        item("span", "words").key("words").text(words),
                    ])
                }),
            );
            Ok(staged(
                "dispatch",
                map.field(),
                std::iter::once(item("p", "step").key("step").text(&format!(
                    "Step {} of {}",
                    read.view.actions.len(),
                    context.whole.actions.len()
                )))
                .chain(who)
                .chain([item("div", "account").key("account").with(account)])
                .chain(means)
                .chain(would)
                .chain([
                    map.clock(),
                    map.legend(),
                    marks,
                    item("p", "hint")
                        .key("hint")
                        .text("Press a mark or a sentence to read its reasons."),
                ]),
            ))
        }
        Err(refusal) => Err(refusal),
    },
};

const NEEDED: [&str; 4] = ["east-1", "north-1", "at-2", "range-2"];

const WIDE: f64 = 360.0;

const HIGH: f64 = 220.0;

const ROOM: (f64, f64) = (780.0, 500.0);

const EDGE: f64 = 40.0;

const GLYPH: f64 = 14.0;

const DOT: f64 = 6.0;

const FRAME: f64 = 26.0;

const CROSS: f64 = 18.0;

const HANDLE: f64 = 12.0;

const PIN: f64 = 10.0;

const REACH: f64 = 24.0;

const RING: f64 = 22.0;

const STEP: f64 = 7.0;

const LINE: f64 = 14.0;

const LETTER: f64 = 6.7;

const SCALE: f64 = 10.0;

const SLOTS: [[f64; 2]; 4] = [[1.0, -1.0], [1.0, 1.0], [-1.0, -1.0], [-1.0, 1.0]];

const ASIDE: f64 = FRAME / 2.0 + 4.0;

const CLEAR: f64 = REACH + PIN / 2.0 + 1.0;

const LEAD: f64 = 5.0;

const SPARE: f64 = 2.0;

const FOOT: f64 = LINE + 4.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Fact {
    East,
    North,
    At,
    Range,
    Aboard,
    State,
    Capacity,
    Due,
    Load,
    Closes,
    Assigned,
    Reaches,
    Covered,
    Feasible,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Bearer {
    Vehicle,
    Place,
    Plan,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Truth {
    Holds,
    Fails,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ring {
    Current,
    Recalled,
}

const FACTS: [(&str, Fact); 14] = [
    ("east", Fact::East),
    ("north", Fact::North),
    ("at", Fact::At),
    ("range", Fact::Range),
    ("aboard", Fact::Aboard),
    ("state", Fact::State),
    ("capacity", Fact::Capacity),
    ("due", Fact::Due),
    ("load", Fact::Load),
    ("closes", Fact::Closes),
    ("assigned", Fact::Assigned),
    ("reaches", Fact::Reaches),
    ("covered", Fact::Covered),
    ("feasible", Fact::Feasible),
];

const RULES: [(&[&str], &str); 8] = [
    (&["feasible"], "plan"),
    (&["covered"], "cover"),
    (&["reaches", "range"], "reach"),
    (&["assigned", "reaches"], "range"),
    (&["assigned", "capacity"], "capacity"),
    (&["assigned", "due"], "maintenance"),
    (&["assigned", "closes"], "window"),
    (&["assigned"], "one vehicle a job"),
];

impl Fact {
    fn when(self) -> Option<usize> {
        match self {
            Self::At | Self::Range | Self::Aboard | Self::State => Some(1),
            Self::Assigned | Self::Reaches => Some(2),
            Self::East
            | Self::North
            | Self::Capacity
            | Self::Due
            | Self::Load
            | Self::Closes
            | Self::Covered
            | Self::Feasible => None,
        }
    }

    fn bearer(self) -> Bearer {
        match self {
            Self::At
            | Self::Range
            | Self::Aboard
            | Self::State
            | Self::Capacity
            | Self::Due
            | Self::Assigned
            | Self::Reaches => Bearer::Vehicle,
            Self::East | Self::North | Self::Load | Self::Closes | Self::Covered => Bearer::Place,
            Self::Feasible => Bearer::Plan,
        }
    }
}

struct Said<'a> {
    fact: Fact,
    value: &'a str,
    args: Vec<&'a str>,
}

impl<'a> Said<'a> {
    fn arg(&self, at: usize) -> &'a str {
        self.args.get(at).copied().unwrap_or_default()
    }

    fn time(&self) -> Option<i64> {
        self.fact
            .when()
            .and_then(|at| self.args.get(at))
            .and_then(|text| text.parse().ok())
    }

    fn number(&self) -> Option<f64> {
        self.value.parse().ok()
    }

    fn truth(&self) -> Truth {
        if self.value == "true" {
            Truth::Holds
        } else {
            Truth::Fails
        }
    }
}

#[derive(Clone, Copy)]
struct Subject<'a> {
    claim: &'a str,
    step: Option<&'a str>,
}

struct Chart {
    scale: f64,
    wide: f64,
    high: f64,
    left: f64,
    top: f64,
    open: f64,
    head: f64,
}

impl Chart {
    fn point(&self, [east, north]: [f64; 2]) -> [f64; 2] {
        [
            (east - self.left) * self.scale,
            (self.top - north) * self.scale,
        ]
    }
}

struct Berth<'a> {
    vehicle: &'a str,
    report: &'a str,
    rank: usize,
    point: [f64; 2],
    wide: f64,
    rows: Vec<Item>,
}

struct Map<'a> {
    context: &'a Context<'a>,
    facts: BTreeMap<&'a str, Said<'a>>,
    ordered: Vec<&'a str>,
    vehicles: Vec<&'a str>,
    places: Vec<&'a str>,
    spots: BTreeMap<&'a str, [f64; 2]>,
    chart: Chart,
    rules: BTreeMap<&'a str, &'a str>,
    subject: Option<Subject<'a>>,
    premises: BTreeSet<&'a str>,
    fall: BTreeSet<String>,
    focus: String,
    now: Option<&'a str>,
    sited: Vec<(&'a str, [f64; 2])>,
    berths: BTreeMap<(i64, &'a str), [f64; 4]>,
}

fn capitalised(text: &str) -> String {
    text.chars().next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(text.chars().skip(1)).collect()
    })
}

fn spoken(symbol: &str) -> String {
    symbol.replace('-', " ")
}

fn called(symbol: &str) -> String {
    capitalised(&spoken(symbol))
}

fn the(symbol: &str) -> String {
    format!("the {}", spoken(symbol))
}

fn hhmm(minutes: &str) -> String {
    minutes.parse::<u32>().map_or_else(
        |_| minutes.to_owned(),
        |minutes| format!("{:02}:{:02}", minutes / 60 % 24, minutes % 60),
    )
}

fn amount(value: &str) -> String {
    value.parse::<u64>().map_or_else(
        |_| value.to_owned(),
        |number| {
            number
                .to_string()
                .chars()
                .rev()
                .enumerate()
                .fold(String::new(), |held, (at, digit)| {
                    if at > 0 && at % 3 == 0 {
                        format!("{digit},{held}")
                    } else {
                        format!("{digit}{held}")
                    }
                })
        },
    )
}

fn listed(words: &[String]) -> String {
    match words {
        [] => String::new(),
        [only] => only.clone(),
        [first, second] => format!("{first} and {second}"),
        [rest @ .., last] => format!("{}, and {last}", rest.join(", ")),
    }
}

fn counted(count: usize, noun: &str) -> String {
    format!("{count} {noun}{}", if count == 1 { "" } else { "s" })
}

fn standing(states: &[&str]) -> String {
    let has = |state: &str| states.contains(&state);
    [
        (has("contradiction"), "In a conflict."),
        (has("aside"), "Set aside."),
        (has("contested"), "Contested."),
        (has("derived"), "Derived."),
        (has("accepted") && !has("derived"), "Accepted."),
    ]
    .into_iter()
    .filter_map(|(holds, words)| holds.then_some(words))
    .collect::<Vec<&str>>()
    .join(" ")
}

fn stated(said: &Said<'_>) -> String {
    let (one, two, three) = (said.arg(0), said.arg(1), said.arg(2));
    match said.fact {
        Fact::East => format!("{} lies {} km east", the(one), said.value),
        Fact::North => format!("{} lies {} km north", the(one), said.value),
        Fact::At => format!("{} is at {} at {}", called(one), the(said.value), hhmm(two)),
        Fact::Range => format!(
            "{} has {} km of range at {}",
            called(one),
            amount(said.value),
            hhmm(two)
        ),
        Fact::Aboard => format!(
            "{} has {} kg aboard at {}",
            called(one),
            amount(said.value),
            hhmm(two)
        ),
        Fact::State => format!("{} at {}: {}", called(one), hhmm(two), spoken(said.value)),
        Fact::Capacity => format!("{} carries up to {} kg", called(one), amount(said.value)),
        Fact::Due => format!(
            "{} falls due for maintenance at {}",
            called(one),
            hhmm(said.value)
        ),
        Fact::Load => format!(
            "the delivery to {} weighs {} kg",
            the(one),
            amount(said.value)
        ),
        Fact::Closes => format!("{} takes its delivery until {}", the(one), hhmm(said.value)),
        Fact::Assigned => format!(
            "the dispatcher {} {} to {} at {}",
            match said.truth() {
                Truth::Holds => "sends",
                Truth::Fails => "does not send",
            },
            called(one),
            the(two),
            hhmm(three)
        ),
        Fact::Reaches => format!(
            "{} {} {} from where it is at {}",
            called(one),
            match said.truth() {
                Truth::Holds => "can reach",
                Truth::Fails => "cannot reach",
            },
            the(two),
            hhmm(three)
        ),
        Fact::Covered => format!(
            "the delivery to {} is {}",
            the(one),
            match said.truth() {
                Truth::Holds => "covered",
                Truth::Fails => "not covered",
            }
        ),
        Fact::Feasible => format!(
            "the plan is {}",
            match said.truth() {
                Truth::Holds => "feasible",
                Truth::Fails => "not feasible",
            }
        ),
    }
}

fn token(said: &Said<'_>) -> String {
    match said.fact {
        Fact::Range => format!("{} km", amount(said.value)),
        Fact::Aboard => amount(said.value),
        Fact::Capacity | Fact::Load => format!("{} kg", amount(said.value)),
        Fact::Due => format!("due {}", hhmm(said.value)),
        Fact::Closes => format!("by {}", hhmm(said.value)),
        Fact::State => spoken(said.value),
        Fact::East
        | Fact::North
        | Fact::At
        | Fact::Assigned
        | Fact::Reaches
        | Fact::Covered
        | Fact::Feasible => said.value.to_owned(),
    }
}

fn keys(item: &Item) -> Vec<String> {
    std::iter::once(item.key.clone())
        .chain(item.children.iter().flat_map(keys))
        .collect()
}

fn width(texts: &[String]) -> f64 {
    real(
        texts
            .iter()
            .map(|text| text.chars().count() + 1)
            .sum::<usize>(),
    ) * LETTER
        + 6.0
}

fn firsts<'a>(symbols: impl Iterator<Item = &'a str>) -> Vec<&'a str> {
    symbols.fold(Vec::new(), |seen, symbol| {
        if seen.contains(&symbol) {
            seen
        } else {
            seen.into_iter().chain([symbol]).collect()
        }
    })
}

fn joined([west, north, east, south]: [f64; 4], [left, top, wide, high]: [f64; 4]) -> [f64; 4] {
    [
        west.min(left),
        north.min(top),
        east.max(left + wide),
        south.max(top + high),
    ]
}

fn scaled(
    [west, north, east, south]: [f64; 4],
    rate: f64,
    [across, down]: [f64; 2],
    head: f64,
) -> f64 {
    ((ROOM.0 - 2.0 * EDGE - (east - west - across * rate)) / across)
        .min((ROOM.1 - 2.0 * EDGE - head - FOOT - (south - north - down * rate)) / down)
        .max(1.0)
}

fn word(used: &BTreeSet<&str>, vehicles: &[&str]) -> &'static str {
    RULES
        .iter()
        .find(|(needed, _)| needed.iter().all(|name| used.contains(name)))
        .map_or_else(
            || {
                if !used.is_empty() && used.iter().all(|symbol| vehicles.contains(symbol)) {
                    "fleet"
                } else {
                    "rule"
                }
            },
            |(_, word)| *word,
        )
}

fn column<'a>(relations: &'a Relations, name: &str) -> BTreeMap<&'a str, &'a str> {
    relations
        .get(name)
        .into_iter()
        .flatten()
        .map(|(id, value)| (id.as_str(), value.as_str()))
        .collect()
}

fn facts(relations: &Relations) -> BTreeMap<&str, Said<'_>> {
    FACTS
        .iter()
        .rev()
        .flat_map(|(name, fact)| {
            let args: Vec<BTreeMap<&str, &str>> = (1..=3)
                .map(|at| column(relations, &format!("{name}-{at}")))
                .collect();
            column(relations, name)
                .into_iter()
                .map(|(id, value)| {
                    (
                        id,
                        Said {
                            fact: *fact,
                            value,
                            args: args
                                .iter()
                                .map_while(|arg| arg.get(id).copied())
                                .collect(),
                        },
                    )
                })
                .collect::<Vec<(&str, Said<'_>)>>()
        })
        .collect()
}

struct Sentences {
    facts: Vec<(String, Fact, String, Vec<String>)>,
    rules: Vec<(String, String)>,
}

impl<'a> Map<'a> {
    fn new(context: &'a Context<'a>, sentences: &'a Sentences) -> Result<Self, String> {
        let end = &context.end.view;
        let read = context.read;
        let facts: BTreeMap<&'a str, Said<'a>> = facts(&end.relations)
            .into_iter()
            .chain(sentences.facts.iter().map(|(id, fact, value, args)| {
                (
                    id.as_str(),
                    Said {
                        fact: *fact,
                        value: value.as_str(),
                        args: args.iter().map(String::as_str).collect(),
                    },
                )
            }))
            .collect();
        let ordered: Vec<&'a str> = end
            .order
            .iter()
            .filter(|id| end.claims.contains_key(*id))
            .map(String::as_str)
            .collect();
        let index: BTreeMap<&'a str, usize> = ordered
            .iter()
            .enumerate()
            .map(|(at, id)| (*id, at))
            .collect();
        let stated: Vec<&Said<'a>> = ordered.iter().filter_map(|id| facts.get(id)).collect();
        let vehicles = firsts(
            stated
                .iter()
                .filter(|said| said.fact.bearer() == Bearer::Vehicle)
                .map(|said| said.arg(0)),
        );
        let places = firsts(
            stated
                .iter()
                .filter(|said| matches!(said.fact, Fact::East | Fact::North))
                .map(|said| said.arg(0)),
        );
        let coordinate = |fact: Fact, site: &str| -> Option<f64> {
            stated
                .iter()
                .filter(|said| said.fact == fact && said.arg(0) == site)
                .find_map(|said| said.number())
        };
        let located: Vec<(&'a str, [f64; 2])> = places
            .iter()
            .filter_map(|site| {
                Some((
                    *site,
                    [
                        coordinate(Fact::East, site)?,
                        coordinate(Fact::North, site)?,
                    ],
                ))
            })
            .collect();
        let easts = || located.iter().map(|(_, [east, _])| *east);
        let norths = || located.iter().map(|(_, [_, north])| *north);
        let (east, north) = (easts().fold(0.0, f64::max), norths().fold(0.0, f64::max));
        let (across, down) = (
            (east - easts().fold(east, f64::min)).max(1.0),
            (north - norths().fold(north, f64::min)).max(1.0),
        );
        let sited: Vec<(&'a str, [f64; 2])> = located
            .iter()
            .map(|(site, [x, y])| (*site, [x - (east - across), north - y]))
            .collect();
        let uses = end.relations.get("uses");
        let declared: BTreeSet<&str> = end
            .relations
            .get("declares")
            .into_iter()
            .flatten()
            .map(|(id, _)| id.as_str())
            .collect();
        let rules: BTreeMap<&'a str, &'a str> = ordered
            .iter()
            .copied()
            .filter(|id| {
                !facts.contains_key(id)
                    && declared.contains(id)
                    && end
                        .claims
                        .get(*id)
                        .is_some_and(|entry| entry.premises.is_empty())
            })
            .map(|id| -> (&'a str, &'a str) {
                let used: BTreeSet<&str> = uses
                    .into_iter()
                    .flatten()
                    .filter(|(of, _)| [id].contains(&of.as_str()))
                    .map(|(_, symbol)| symbol.as_str())
                    .collect();
                (id, word(&used, &vehicles))
            })
            .chain(
                sentences
                    .rules
                    .iter()
                    .map(|(id, word)| (id.as_str(), word.as_str())),
            )
            .collect();
        let pick = |id: &str| -> Option<&'a str> {
            end.claims.get_key_value(id).map(|(key, _)| key.as_str())
        };
        let acted: Option<&'a str> =
            read.view
                .actions
                .last()
                .and_then(|action| pick(&action.claim));
        let focus = (context.id)(&context.state.focus);
        let subject = match [pick(&focus), acted].into_iter().flatten().next() {
            None => None,
            Some(id) => Some(match end
                .claims
                .get(id)
                .map(|entry| (entry.premises.is_empty(), entry.conclusion.as_deref()))
            {
                Some((false, Some(conclusion))) => Subject {
                    claim: conclusion,
                    step: Some(id),
                },
                Some((false, None)) => Subject {
                    claim: id,
                    step: Some(id),
                },
                Some((true, _)) | None => {
                    let supporting: BTreeSet<String> =
                        provenance(&read.view, &read.accepted, id)
                            .rests
                            .into_iter()
                            .filter(|(from, _)| [id].contains(&from.as_str()))
                            .map(|(_, to)| to)
                            .collect();
                    Subject {
                        claim: id,
                        step: end
                            .conclusion
                            .iter()
                            .filter(|(_, concluded)| [id].contains(&concluded.as_str()))
                            .map(|(step, _)| step.as_str())
                            .filter(|step| read.view.claims.contains_key(*step))
                            .min_by_key(|step| {
                                (
                                    !supporting.contains(*step),
                                    index.get(step).copied().unwrap_or(usize::MAX),
                                )
                            }),
                    }
                }
            }),
        };
        let premises: BTreeSet<&'a str> = subject
            .and_then(|subject| subject.step)
            .and_then(|step| end.claims.get(step))
            .map_or_else(BTreeSet::new, |entry| {
                entry.premises.iter().map(String::as_str).collect()
            });
        let now = acted.map(|id| {
            end.claims
                .get(id)
                .filter(|entry| !entry.premises.is_empty())
                .and_then(|entry| entry.conclusion.as_deref())
                .unwrap_or(id)
        });
        let fall: BTreeSet<String> = if read.accepted.contains(&focus) {
            (context.probe)(&format!("aside {}", (context.label)(&focus)))?
                .iter()
                .filter(|(id, mark)| **mark == Mark::Unaccepted && **id != focus)
                .map(|(id, _)| id.clone())
                .collect()
        } else {
            BTreeSet::new()
        };
        let draft = Self {
            context,
            facts,
            ordered,
            vehicles,
            places,
            spots: sited.iter().copied().collect(),
            chart: Chart {
                scale: 1.0,
                wide: 0.0,
                high: 0.0,
                left: 0.0,
                top: 0.0,
                open: 1.0,
                head: 0.0,
            },
            rules,
            subject,
            premises,
            fall,
            focus,
            now,
            sited,
            berths: BTreeMap::new(),
        };
        let span = [across, down];
        let (plan, nots, reaches) = (draft.plan(), draft.nots(), draft.steps(Fact::Reaches));
        let head = real(
            draft
                .ordered
                .iter()
                .copied()
                .map(|step| {
                    draft
                        .premises_of(step)
                        .into_iter()
                        .chain(draft.conclusion_of(step))
                        .filter(|id| match draft.fact(id) {
                            Some(said) => match said.fact {
                                Fact::Aboard | Fact::State => {
                                    [said.time()].into_iter().flatten().any(|mine| {
                                        draft
                                            .of(said.fact, said.arg(0))
                                            .into_iter()
                                            .flat_map(|other| draft.time(other))
                                            .any(|theirs| theirs > mine)
                                    })
                                }
                                Fact::Assigned => said.truth() == Truth::Fails,
                                Fact::Feasible => !plan.contains(id),
                                Fact::East
                                | Fact::North
                                | Fact::At
                                | Fact::Range
                                | Fact::Capacity
                                | Fact::Due
                                | Fact::Load
                                | Fact::Closes
                                | Fact::Reaches
                                | Fact::Covered => false,
                            },
                            None => {
                                !draft.rules.contains_key(id)
                                    && !reaches.contains(id)
                                    && !nots.contains(id)
                            }
                        })
                        .count()
                })
                .fold(0, usize::max),
        ) * FOOT;
        let rate = std::iter::successors(
            Some(((ROOM.0 - 2.0 * EDGE) / across).min((ROOM.1 - 2.0 * EDGE) / down)),
            |rate| Some(scaled(draft.laid(*rate, span, head).0, *rate, span, head)),
        )
        .skip(3)
        .take(2)
        .fold(f64::MAX, f64::min);
        let ([left, top, right, bottom], berths) = draft.laid(rate, span, head);
        let (wide, high) = ((right - left) / rate, (bottom - top + head + FOOT) / rate);
        let scale = (WIDE / wide).min(HIGH / high);
        let chart = Chart {
            scale,
            wide: wide * scale,
            high: high * scale,
            left: east - across + left / rate,
            top: north + (head - top) / rate,
            open: rate / scale,
            head,
        };
        let spots: BTreeMap<&'a str, [f64; 2]> = located
            .iter()
            .map(|(site, km)| (*site, chart.point(*km)))
            .collect();
        Ok(Self {
            spots,
            chart,
            berths,
            ..draft
        })
    }

    fn timed(&self) -> Vec<&'a str> {
        self.ordered
            .iter()
            .copied()
            .filter(|id| {
                [self.fact(id)].into_iter().flatten().any(|said| {
                    matches!(
                        said.fact,
                        Fact::At | Fact::Range | Fact::Aboard | Fact::State
                    )
                })
            })
            .collect()
    }

    fn plan(&self) -> Vec<&'a str> {
        self.ordered
            .iter()
            .copied()
            .filter(|id| {
                [self.fact(id)]
                    .into_iter()
                    .flatten()
                    .any(|said| said.fact == Fact::Feasible)
            })
            .take(1)
            .collect()
    }

    fn nots(&self) -> Vec<&'a str> {
        self.ordered
            .iter()
            .copied()
            .filter(|id| {
                !self.premises_of(id).is_empty()
                    && [self.conclusion_of(id)].into_iter().flatten().count() == 0
            })
            .collect()
    }

    fn laid(
        &self,
        rate: f64,
        span: [f64; 2],
        head: f64,
    ) -> ([f64; 4], BTreeMap<(i64, &'a str), [f64; 4]>) {
        let [across, down] = span;
        let rings: Vec<&'a str> = self
            .nots()
            .into_iter()
            .flat_map(|not| {
                self.premises_of(not)
                    .into_iter()
                    .flat_map(|premise| self.where_of(premise))
                    .take(1)
            })
            .collect();
        let far = CLEAR
            .max(12.0 * (1.0 + real(self.vehicles.len().saturating_sub(1) / SLOTS.len())) + DOT);
        let spot = |site: &str| -> Vec<[f64; 2]> {
            self.sited
                .iter()
                .filter(|(name, _)| [site].contains(name))
                .map(|(_, [x, y])| [x * rate, y * rate])
                .collect()
        };
        let size = |vehicle: &str, report: &str, rank: usize, many: usize| -> [f64; 2] {
            let widest = |fact: Fact| -> Vec<String> {
                let ids = self.of(fact, vehicle);
                ids.iter()
                    .map(|id| self.time(id))
                    .collect::<BTreeSet<Option<i64>>>()
                    .into_iter()
                    .map(|time| {
                        ids.iter()
                            .filter(|id| self.time(id) == time)
                            .flat_map(|id| self.fact(id))
                            .map(token)
                            .collect::<Vec<String>>()
                    })
                    .fold(Vec::new(), |best, texts| {
                        if width(&texts) > width(&best) {
                            texts
                        } else {
                            best
                        }
                    })
            };
            let aboard = widest(Fact::Aboard);
            let lines: Vec<f64> = match rank {
                0 => [
                    std::iter::once(called(vehicle))
                        .chain(widest(Fact::State))
                        .collect::<Vec<String>>(),
                    aboard
                        .iter()
                        .cloned()
                        .chain(aboard.iter().take(1).map(|_| "/".to_owned()))
                        .chain(widest(Fact::Capacity))
                        .collect(),
                    widest(Fact::Range)
                        .into_iter()
                        .chain(widest(Fact::Due))
                        .collect(),
                ]
                .into_iter()
                .filter(|line| !line.is_empty())
                .map(|line| width(&line))
                .collect(),
                _ => vec![width(&[called(vehicle)])],
            }
            .into_iter()
            .chain(
                firsts(
                    self.context
                        .whole
                        .actions
                        .iter()
                        .filter(|action| many > 1 && [report].contains(&action.claim.as_str()))
                        .map(|action| action.key.as_str()),
                )
                .into_iter()
                .map(|key| width(&[format!("✓ {}", (self.context.named)(key))])),
            )
            .collect();
            [
                lines.iter().copied().fold(0.0, f64::max) + GLYPH + LEAD,
                real(lines.len()) * LINE,
            ]
        };
        let fixed: Vec<[f64; 4]> = self
            .sited
            .iter()
            .flat_map(|(site, [x, y])| {
                let (x, y) = (x * rate, y * rate);
                let (_, wide) = self.orders(site);
                [
                    [x - FRAME / 2.0, y - FRAME / 2.0, FRAME, FRAME],
                    [x + ASIDE, y - 8.0, width(&[spoken(site)]), 16.0],
                    [x - ASIDE - wide, y - 8.0, wide, 16.0],
                ]
            })
            .collect();
        let start = self
            .sited
            .iter()
            .map(|(site, [x, y])| {
                let reach = far.max(
                    RING + STEP * real(rings.iter().filter(|at| [*site].contains(*at)).count())
                        + 1.0,
                );
                [
                    x * rate - reach,
                    y * rate - reach,
                    2.0 * reach,
                    2.0 * reach,
                ]
            })
            .chain(fixed.iter().copied())
            .fold([0.0, 0.0, across * rate, down * rate], joined);
        self.timed()
            .into_iter()
            .flat_map(|id| self.time(id))
            .collect::<BTreeSet<i64>>()
            .into_iter()
            .fold((start, BTreeMap::new()), |(bounds, berths), time| {
                let (bounds, placed) = self
                    .vehicles
                    .iter()
                    .copied()
                    .enumerate()
                    .flat_map(|(turn, vehicle)| {
                        let reports: Vec<&'a str> = self
                            .of(Fact::At, vehicle)
                            .into_iter()
                            .filter(|id| {
                                [self.time(id)]
                                    .into_iter()
                                    .flatten()
                                    .any(|at| at <= time)
                            })
                            .collect();
                        let last = reports.iter().flat_map(|id| self.time(id)).max();
                        let group: Vec<&'a str> = reports
                            .into_iter()
                            .filter(|id| self.time(id) == last)
                            .collect();
                        let many = group.len();
                        group
                            .into_iter()
                            .enumerate()
                            .flat_map(|(rank, report)| {
                                [self.fact(report)]
                                    .into_iter()
                                    .flatten()
                                    .flat_map(|said| spot(said.value))
                                    .map(|point| {
                                        (turn, report, point, size(vehicle, report, rank, many))
                                    })
                                    .collect::<Vec<(usize, &'a str, [f64; 2], [f64; 2])>>()
                            })
                            .collect::<Vec<(usize, &'a str, [f64; 2], [f64; 2])>>()
                    })
                    .fold(
                        (bounds, Vec::new()),
                        |(bounds, placed): ([f64; 4], Vec<(&'a str, [f64; 2], usize, [f64; 4])>),
                         (turn, report, [x, y], [wide, high])| {
                            let offered: Vec<(usize, [f64; 4])> = SLOTS
                                .iter()
                                .enumerate()
                                .cycle()
                                .skip(turn % SLOTS.len())
                                .take(SLOTS.len())
                                .map(|(slot, [east, south])| {
                                    let taken: f64 = placed
                                        .iter()
                                        .filter(|(_, point, held, _)| {
                                            *point == [x, y] && *held == slot
                                        })
                                        .map(|(_, _, _, [_, _, _, tall])| tall + 2.0 * LEAD)
                                        .sum();
                                    (
                                        slot,
                                        [
                                            x + if *east > 0.0 {
                                                ASIDE
                                            } else {
                                                0.0 - ASIDE - wide
                                            },
                                            y + if *south > 0.0 {
                                                CLEAR + taken
                                            } else {
                                                0.0 - CLEAR - taken - high
                                            },
                                            wide,
                                            high,
                                        ],
                                    )
                                })
                                .collect();
                            let free: Vec<(usize, [f64; 4])> = offered
                                .iter()
                                .copied()
                                .filter(|(_, [left, top, _, _])| {
                                    fixed
                                        .iter()
                                        .chain(placed.iter().map(|(_, _, _, rect)| rect))
                                        .all(|[from, under, wider, taller]| {
                                            *left >= from + wider + SPARE
                                                || *from >= left + wide + SPARE
                                                || *top >= under + taller + SPARE
                                                || *under >= top + high + SPARE
                                        })
                                })
                                .collect();
                            let best: Vec<(usize, [f64; 4])> =
                                if free.is_empty() { offered } else { free }
                                    .into_iter()
                                    .fold(Vec::new(), |best, (slot, rect)| {
                                        if best.iter().all(|(_, held)| {
                                            scaled(joined(bounds, rect), rate, span, head)
                                                > scaled(joined(bounds, *held), rate, span, head)
                                        }) {
                                            vec![(slot, rect)]
                                        } else {
                                            best
                                        }
                                    });
                            best.into_iter().fold(
                                (bounds, placed),
                                |(bounds, placed), (slot, rect)| {
                                    (
                                        joined(bounds, rect),
                                        placed
                                            .into_iter()
                                            .chain([(report, [x, y], slot, rect)])
                                            .collect(),
                                    )
                                },
                            )
                        },
                    );
                (
                    bounds,
                    berths
                        .into_iter()
                        .chain(placed.into_iter().map(
                            |(report, [x, y], _, [left, top, wide, high])| {
                                ((time, report), [left - x, top - y, wide, high])
                            },
                        ))
                        .collect(),
                )
            })
    }

    fn logged(&self, id: &str) -> Option<&'a Claim> {
        self.context.read.view.claims.get(id)
    }

    fn fact(&self, id: &str) -> Option<&Said<'a>> {
        self.facts.get(id)
    }

    fn time(&self, id: &str) -> Option<i64> {
        self.fact(id).and_then(Said::time)
    }

    fn of(&self, fact: Fact, subject: &str) -> Vec<&'a str> {
        self.ordered
            .iter()
            .copied()
            .filter(|id| {
                self.fact(id)
                    .is_some_and(|said| said.fact == fact && said.arg(0) == subject)
            })
            .collect()
    }

    fn latest(&self, fact: Fact, vehicle: &str) -> Vec<&'a str> {
        let present: Vec<&'a str> = self
            .of(fact, vehicle)
            .into_iter()
            .filter(|id| self.logged(id).is_some())
            .collect();
        let last = present.iter().filter_map(|id| self.time(id)).max();
        present
            .into_iter()
            .filter(|id| self.time(id) == last)
            .collect()
    }

    fn groups(&self, vehicle: &str) -> Vec<Vec<&'a str>> {
        let present: Vec<&'a str> = self
            .of(Fact::At, vehicle)
            .into_iter()
            .filter(|id| self.logged(id).is_some())
            .collect();
        present
            .iter()
            .filter_map(|id| self.time(id))
            .collect::<BTreeSet<i64>>()
            .into_iter()
            .map(|time| {
                present
                    .iter()
                    .copied()
                    .filter(|id| self.time(id) == Some(time))
                    .collect()
            })
            .collect()
    }

    fn site(&self, report: &str) -> Option<[f64; 2]> {
        self.fact(report)
            .and_then(|said| self.spots.get(said.value))
            .copied()
    }

    fn premises_of(&self, id: &str) -> Vec<&'a str> {
        self.context
            .end
            .view
            .claims
            .get(id)
            .map_or_else(Vec::new, |entry| {
                self.ordered
                    .iter()
                    .copied()
                    .filter(|other| entry.premises.contains(*other))
                    .collect()
            })
    }

    fn conclusion_of(&self, id: &str) -> Option<&'a str> {
        self.context
            .end
            .view
            .claims
            .get(id)
            .filter(|entry| !entry.premises.is_empty())
            .and_then(|entry| entry.conclusion.as_deref())
    }

    fn said(&self, id: &str) -> String {
        let states = self.context.read.states(id);
        let lead = match (states.contains(&"unborn"), states.contains(&"open")) {
            (true, _) => "not in the log at this position: ",
            (false, true) => "not yet proved: ",
            (false, false) => "",
        };
        capitalised(&match self.rules.get(id) {
            Some(word) => format!("{lead}the rule of {word}: {}", (self.context.reading)(id)),
            None => format!("{lead}{}.", self.phrase(id)),
        })
    }

    fn sources(&self, pairs: &BTreeSet<(String, String)>, id: &str) -> Vec<String> {
        pairs
            .iter()
            .filter(|(of, _)| of == id)
            .map(|(_, machine)| (self.context.named)(machine))
            .collect()
    }

    fn classes(&self, base: &str, id: &str) -> String {
        std::iter::once(base)
            .chain(self.context.read.states(id))
            .chain(
                [
                    self.premises.contains(id).then_some("premise"),
                    self.subject
                        .is_some_and(|subject| subject.claim == id)
                        .then_some("subject"),
                    (self.focus == id).then_some("focus"),
                    self.fall.contains(id).then_some("fall"),
                    (self.now == Some(id)).then_some("now"),
                ]
                .into_iter()
                .flatten(),
            )
            .collect::<Vec<&str>>()
            .join(" ")
    }

    fn focusing(&self, id: &str) -> String {
        (self.context.to)(&format!("focus {}", (self.context.label)(id)))
    }

    fn shown(&self, tag: &'static str, base: &str, id: &str) -> Item {
        item(tag, &self.classes(base, id))
            .key(id)
            .title(&self.titled(id))
            .to(&self.focusing(id))
    }

    fn phrase(&self, id: &str) -> String {
        match (
            self.fact(id),
            self.rules.get(id),
            self.context
                .end
                .view
                .claims
                .get(id)
                .filter(|entry| !entry.premises.is_empty()),
        ) {
            (Some(said), _, _) => stated(said),
            (None, Some(word), _) => format!("the rule of {word}"),
            (None, None, Some(entry)) => match entry.conclusion.as_deref() {
                Some(conclusion) => format!("a derivation that {}", self.phrase(conclusion)),
                None => format!(
                    "{} cannot all be true",
                    listed(
                        &self
                            .premises_of(id)
                            .iter()
                            .map(|premise| self.phrase(premise))
                            .collect::<Vec<String>>()
                    )
                ),
            },
            (None, None, None) => (self.context.reading)(id),
        }
    }

    fn titled(&self, id: &str) -> String {
        let standing = standing(&self.context.read.states(id));
        match standing.as_str() {
            "" => self.said(id),
            _ => format!("{} {standing}", self.said(id)),
        }
    }

    fn clock(&self) -> Item {
        let timed: Vec<&'a str> = self.timed();
        let times: BTreeSet<i64> = timed.iter().filter_map(|id| self.time(id)).collect();
        let reached = timed
            .iter()
            .filter(|id| self.logged(id).is_some())
            .filter_map(|id| self.time(id))
            .max();
        item("div", "clock")
            .key("clock")
            .title("The time of the latest report at this position, and the times of the reports")
            .with(
                std::iter::once(item("b", "time").key("time").text(
                    &reached.map_or_else(|| "--:--".to_owned(), |time| hhmm(&time.to_string())),
                ))
                .chain(times.into_iter().map(|time| {
                    let class = [
                        "hour",
                        if reached.is_some_and(|now| time <= now) {
                            " past"
                        } else {
                            ""
                        },
                        if reached == Some(time) {
                            " current"
                        } else {
                            ""
                        },
                    ]
                    .concat();
                    item("span", &class)
                        .key(&format!("hour {time}"))
                        .text(&hhmm(&time.to_string()))
                })),
            )
    }

    fn field(&self) -> Item {
        let layers: Vec<Item> = [
            self.conflicts(),
            vec![self.paths()],
            self.drops(),
            self.sites(),
            self.markers(),
            self.vans(),
        ]
        .into_iter()
        .flatten()
        .collect();
        let rings = self.rings();
        let shown: BTreeSet<String> = layers
            .iter()
            .chain(&rings)
            .flat_map(keys)
            .collect();
        let (circles, tokens) = self.recalled(&shown);
        item("div", "field")
            .key("field")
            .place([0.0, 0.0, self.chart.wide, self.chart.high])
            .with(rings.into_iter().chain(circles).chain(layers).chain([
                item("div", "recalls")
                    .key("recalls")
                    .place([0.0, 0.0, 0.0, 0.0])
                    .with(tokens),
                self.scale(),
            ]))
    }

    fn scale(&self) -> Item {
        let km = if SCALE * self.chart.scale > self.chart.wide / 3.0 {
            SCALE / 2.0
        } else {
            SCALE
        };
        item("div", "scale")
            .key("scale")
            .place([
                0.0,
                self.chart.high - FOOT / self.chart.open,
                km * self.chart.scale,
                0.0,
            ])
            .with([item("span", "measure").text(&format!("{km} km"))])
    }

    fn rings(&self) -> Vec<Item> {
        self.vehicles
            .iter()
            .flat_map(|vehicle| {
                self.latest(Fact::Range, vehicle)
                    .into_iter()
                    .flat_map(|range| self.circles(vehicle, range, Ring::Current))
                    .collect::<Vec<Item>>()
            })
            .collect()
    }

    fn circles(&self, vehicle: &str, range: &str, ring: Ring) -> Vec<Item> {
        let radius = self
            .fact(range)
            .and_then(Said::number)
            .unwrap_or(0.0)
            .max(0.0)
            * self.chart.scale;
        let time = self.time(range);
        self.of(Fact::At, vehicle)
            .into_iter()
            .filter(|at| {
                self.time(at) == time
                    && match ring {
                        Ring::Recalled => true,
                        Ring::Current => self.logged(at).is_some(),
                    }
            })
            .filter_map(|at| Some((at, self.site(at)?)))
            .enumerate()
            .map(|(rank, (at, [x, y]))| {
                let key = match (ring, rank) {
                    (Ring::Recalled, _) => format!("premise ring {range} {rank}"),
                    (Ring::Current, 0) => format!("ring {vehicle}"),
                    (Ring::Current, _) => format!("ring of {at}"),
                };
                item("div", "ring")
                    .key(&key)
                    .place([x - radius, y - radius, 2.0 * radius, 2.0 * radius])
                    .with([self.shown("span", "reach", range)])
            })
            .collect()
    }

    fn recalled(&self, shown: &BTreeSet<String>) -> (Vec<Item>, Vec<Item>) {
        let wanted: BTreeSet<&'a str> = self
            .premises
            .iter()
            .copied()
            .chain(match self.subject {
                Some(subject) => vec![subject.claim],
                None => Vec::new(),
            })
            .collect();
        let missing: Vec<(&'a str, Vec<Item>)> = self
            .ordered
            .iter()
            .copied()
            .filter(|id| {
                wanted.contains(id)
                    && !shown.contains(*id)
                    && !self.rules.contains_key(id)
                    && !self.plan().contains(id)
            })
            .map(|id| {
                (
                    id,
                    self.fact(id)
                        .filter(|said| said.fact == Fact::Range)
                        .map_or_else(Vec::new, |said| {
                            self.circles(said.arg(0), id, Ring::Recalled)
                        }),
                )
            })
            .collect();
        let plain: Vec<&'a str> = missing
            .iter()
            .filter(|(_, drawn)| drawn.is_empty())
            .map(|(id, _)| *id)
            .collect();
        let tokens: Vec<Item> = plain
            .iter()
            .enumerate()
            .map(|(row, id)| {
                let text = capitalised(&self.phrase(id));
                self.shown("button", "token recalled", id)
                    .text(&text)
                    .place([
                        0.0,
                        self.chart.head - real(plain.len() - row) * FOOT,
                        width(std::slice::from_ref(&text)),
                        LINE + 2.0,
                    ])
            })
            .collect();
        (
            missing.into_iter().flat_map(|(_, drawn)| drawn).collect(),
            tokens,
        )
    }

    fn where_of(&self, id: &str) -> Option<&'a str> {
        self.fact(id)
            .and_then(|said| match said.fact {
                Fact::Assigned | Fact::Reaches => Some(said.arg(1)),
                Fact::At => Some(said.value),
                Fact::East | Fact::North | Fact::Load | Fact::Closes | Fact::Covered => {
                    Some(said.arg(0))
                }
                Fact::Range
                | Fact::Aboard
                | Fact::State
                | Fact::Capacity
                | Fact::Due
                | Fact::Feasible => None,
            })
            .filter(|site| self.spots.contains_key(site))
    }

    fn conflicts(&self) -> Vec<Item> {
        let located: Vec<(&'a str, Option<&'a str>)> = self
            .ordered
            .iter()
            .copied()
            .filter(|id| {
                self.context
                    .end
                    .view
                    .claims
                    .get(*id)
                    .is_some_and(|entry| !entry.premises.is_empty() && entry.conclusion.is_none())
            })
            .map(|not| {
                (
                    not,
                    self.premises_of(not)
                        .into_iter()
                        .find_map(|premise| self.where_of(premise)),
                )
            })
            .collect();
        let upheld = self.context.read.upheld();
        located
            .iter()
            .enumerate()
            .map(|(index, (not, site))| {
                let rank = located
                    .iter()
                    .take(index)
                    .filter(|(_, other)| other == site)
                    .count();
                let radius = RING + STEP * real(rank);
                let [x, y] = site
                    .and_then(|site| self.spots.get(site).copied())
                    .unwrap_or([RING, RING]);
                let base = if upheld.contains(*not) {
                    "conflict contradiction"
                } else {
                    "conflict"
                };
                self.shown("button", base, not)
                    .place([x - radius, y - radius, 2.0 * radius, 2.0 * radius])
                    .with([item("span", "bottom").text("⊥")])
            })
            .collect()
    }

    fn paths(&self) -> Item {
        item("svg", "lines")
            .key("lines")
            .place([0.0, 0.0, self.chart.wide, self.chart.high])
            .with(
                self.trails()
                    .into_iter()
                    .chain(self.splits())
                    .chain(self.proofs())
                    .chain(self.routes()),
            )
    }

    fn trails(&self) -> Vec<Item> {
        self.vehicles
            .iter()
            .flat_map(|vehicle| {
                self.groups(vehicle)
                    .windows(2)
                    .flat_map(|pair| match pair {
                        [before, after] => before
                            .iter()
                            .flat_map(|from| {
                                after.iter().flat_map(move |to| match self.site(from) {
                                    Some([x1, y1]) => match self.site(to) {
                                        Some([x2, y2]) => vec![
                                            item("line", "trail")
                                                .key(&format!("{from}>{to}"))
                                                .place([x1, y1, x2, y2]),
                                        ],
                                        None => Vec::new(),
                                    },
                                    None => Vec::new(),
                                })
                            })
                            .collect::<Vec<Item>>(),
                        _ => Vec::new(),
                    })
                    .collect::<Vec<Item>>()
            })
            .collect()
    }

    fn splits(&self) -> Vec<Item> {
        self.vehicles
            .iter()
            .flat_map(|vehicle| {
                self.groups(vehicle)
                    .into_iter()
                    .flat_map(|group| match group.split_first() {
                        Some((first, others)) => others
                            .iter()
                            .flat_map(|other| match self.site(first) {
                                Some([x1, y1]) => match self.site(other) {
                                    Some([x2, y2]) => {
                                        let states: Vec<&str> = [first, other]
                                            .iter()
                                            .flat_map(|id| self.context.read.states(id))
                                            .collect();
                                        let class = ["contradiction", "contested"]
                                            .into_iter()
                                            .find(|state| states.contains(state))
                                            .map_or_else(
                                                || "split".to_owned(),
                                                |state| format!("split {state}"),
                                            );
                                        vec![
                                            item("line", &class)
                                                .key(&format!("split {first}>{other}"))
                                                .place([x1, y1, x2, y2]),
                                        ]
                                    }
                                    None => Vec::new(),
                                },
                                None => Vec::new(),
                            })
                            .collect::<Vec<Item>>(),
                        None => Vec::new(),
                    })
                    .collect::<Vec<Item>>()
            })
            .collect()
    }

    fn steps(&self, fact: Fact) -> Vec<&'a str> {
        self.ordered
            .iter()
            .copied()
            .filter(|id| {
                self.conclusion_of(id)
                    .and_then(|conclusion| self.fact(conclusion))
                    .is_some_and(|said| said.fact == fact)
            })
            .collect()
    }

    fn origin(&self, step: &str) -> Option<[f64; 2]> {
        self.premises_of(step)
            .into_iter()
            .find(|premise| {
                self.fact(premise)
                    .is_some_and(|said| said.fact == Fact::At)
            })
            .and_then(|premise| self.site(premise))
    }

    fn proofs(&self) -> Vec<Item> {
        let upheld = self.context.read.upheld();
        self.steps(Fact::Reaches)
            .into_iter()
            .filter(|step| self.logged(step).is_some())
            .filter_map(|step| {
                let [x2, y2] = self
                    .conclusion_of(step)
                    .and_then(|reach| self.fact(reach))
                    .and_then(|said| self.spots.get(said.arg(1)).copied())?;
                let [x1, y1] = self.origin(step)?;
                let class = [
                    "proof",
                    if upheld.contains(step) { " live" } else { "" },
                    if self
                        .subject
                        .is_some_and(|subject| subject.step == Some(step))
                    {
                        " chosen"
                    } else {
                        ""
                    },
                ]
                .concat();
                Some(self.shown("line", &class, step).place([x1, y1, x2, y2]))
            })
            .collect()
    }

    fn assignments(&self) -> Vec<&'a str> {
        self.ordered
            .iter()
            .copied()
            .filter(|id| {
                self.logged(id).is_some()
                    && self.fact(id).is_some_and(|said| {
                        said.fact == Fact::Assigned && said.truth() == Truth::Holds
                    })
            })
            .collect()
    }

    fn origins(&self, assigned: &str) -> Vec<&'a str> {
        self.fact(assigned).map_or_else(Vec::new, |said| {
            self.of(Fact::At, said.arg(0))
                .into_iter()
                .filter(|at| self.logged(at).is_some() && self.time(at) == said.time())
                .collect()
        })
    }

    fn routes(&self) -> Vec<Item> {
        self.assignments()
            .into_iter()
            .flat_map(|assigned| {
                let target = self
                    .fact(assigned)
                    .and_then(|said| self.spots.get(said.arg(1)).copied());
                self.origins(assigned)
                    .into_iter()
                    .enumerate()
                    .filter_map(|(rank, origin)| {
                        let [x1, y1] = self.site(origin)?;
                        let [x2, y2] = target?;
                        Some(
                            match rank {
                                0 => self.shown("line", "route", assigned),
                                _ => item(
                                    "line",
                                    &format!(
                                        "route ghostly {}",
                                        self.context.read.states(assigned).join(" ")
                                    ),
                                )
                                .key(&format!("{assigned} from {origin}")),
                            }
                            .place([x1, y1, x2, y2]),
                        )
                    })
                    .collect::<Vec<Item>>()
            })
            .collect()
    }

    fn drops(&self) -> Vec<Item> {
        let jobs: BTreeSet<&'a str> = self
            .ordered
            .iter()
            .filter_map(|id| self.fact(id))
            .filter(|said| matches!(said.fact, Fact::Load | Fact::Closes | Fact::Covered))
            .map(|said| said.arg(0))
            .collect();
        self.places
            .iter()
            .copied()
            .filter(|site| jobs.contains(site))
            .filter_map(|site| {
                let [x, y] = self.spots.get(site).copied()?;
                let square = [x - FRAME / 2.0, y - FRAME / 2.0, FRAME, FRAME];
                let ordered = [Fact::Load, Fact::Closes]
                    .into_iter()
                    .flat_map(|fact| self.of(fact, site))
                    .any(|id| self.logged(id).is_some());
                Some(
                    std::iter::once(
                        item("span", if ordered { "drop" } else { "drop unborn" })
                            .key(&format!("drop {site}"))
                            .place(square),
                    )
                    .chain(
                        self.of(Fact::Covered, site)
                            .into_iter()
                            .map(|covered| self.shown("button", "cover", covered).place(square)),
                    )
                    .collect::<Vec<Item>>(),
                )
            })
            .flatten()
            .collect()
    }

    fn orders(&self, site: &str) -> (Vec<(&'a str, String)>, f64) {
        let orders: Vec<(&'a str, String)> = self
            .of(Fact::Load, site)
            .into_iter()
            .chain(self.of(Fact::Closes, site))
            .flat_map(|id| match self.fact(id) {
                Some(said) => vec![(id, token(said))],
                None => Vec::new(),
            })
            .collect();
        let wide = width(
            &orders
                .iter()
                .map(|(_, text)| text.clone())
                .collect::<Vec<String>>(),
        );
        (orders, wide)
    }

    fn sites(&self) -> Vec<Item> {
        self.places
            .iter()
            .copied()
            .filter_map(|site| {
                let [x, y] = self.spots.get(site).copied()?;
                let (easts, norths) = (self.of(Fact::East, site), self.of(Fact::North, site));
                let hidden = if easts
                    .iter()
                    .chain(&norths)
                    .any(|id| self.logged(id).is_some())
                {
                    ""
                } else {
                    " unborn"
                };
                let crossed: Vec<Item> = easts
                    .iter()
                    .map(|id| {
                        self.shown("button", "stroke east", id)
                            .place([CROSS / 2.0 - 3.0, 0.0, 6.0, CROSS])
                    })
                    .chain(norths.iter().map(|id| {
                        self.shown("button", "stroke north", id)
                            .place([0.0, CROSS / 2.0 - 3.0, CROSS, 6.0])
                    }))
                    .collect();
                let name = spoken(site);
                let (orders, wide) = self.orders(site);
                Some(
                    [
                        item("div", &format!("site{hidden}"))
                            .key(&format!("site {site}"))
                            .place([x - CROSS / 2.0, y - CROSS / 2.0, CROSS, CROSS])
                            .with(crossed),
                        item("span", &format!("named{hidden}"))
                            .key(&format!("named {site}"))
                            .text(&name)
                            .place([
                                x + ASIDE,
                                y - 8.0,
                                width(std::slice::from_ref(&name)),
                                16.0,
                            ]),
                    ]
                    .into_iter()
                    .chain((!orders.is_empty()).then(|| {
                        item("div", &format!("order{hidden}"))
                            .key(&format!("order {site}"))
                            .place([x - ASIDE - wide, y - 8.0, wide, 16.0])
                            .with(
                                orders
                                    .iter()
                                    .map(|(id, text)| self.shown("button", "token", id).text(text)),
                            )
                    }))
                    .collect::<Vec<Item>>(),
                )
            })
            .flatten()
            .collect()
    }

    fn markers(&self) -> Vec<Item> {
        let handles = self.assignments().into_iter().filter_map(|assigned| {
            let [tx, ty] = self
                .fact(assigned)
                .and_then(|said| self.spots.get(said.arg(1)).copied())?;
            let [x, y] = self
                .origins(assigned)
                .first()
                .and_then(|origin| self.site(origin))
                .map_or([tx - REACH, ty - REACH], |[ox, oy]| {
                    [(ox + tx) / 2.0, (oy + ty) / 2.0]
                });
            Some(self.shown("button", "handle", assigned).place([
                x - HANDLE / 2.0,
                y - HANDLE / 2.0,
                HANDLE,
                HANDLE,
            ]))
        });
        let pins = self
            .ordered
            .iter()
            .copied()
            .filter(|id| {
                self.logged(id).is_some()
                    && self
                        .fact(id)
                        .is_some_and(|said| said.fact == Fact::Reaches)
            })
            .filter_map(|reach| {
                let [tx, ty] = self
                    .fact(reach)
                    .and_then(|said| self.spots.get(said.arg(1)).copied())?;
                let [x, y] = self
                    .ordered
                    .iter()
                    .copied()
                    .filter(|step| {
                        self.logged(step).is_some() && self.conclusion_of(step) == Some(reach)
                    })
                    .find_map(|step| self.origin(step))
                    .map(|[ox, oy]| [ox - tx, oy - ty])
                    .filter(|[across, down]| across.hypot(*down) > REACH)
                    .map_or([tx + REACH * 0.7, ty - REACH * 0.7], |[across, down]| {
                        let length = across.hypot(down);
                        [tx + across * REACH / length, ty + down * REACH / length]
                    });
                Some(
                    item("div", "near")
                        .key(&format!("near {reach}"))
                        .place([tx, ty, 0.0, 0.0])
                        .with([self.shown("button", "pin", reach).place([
                            x - tx - PIN / 2.0,
                            y - ty - PIN / 2.0,
                            PIN,
                            PIN,
                        ])]),
                )
            });
        handles.chain(pins).collect()
    }

    fn chips(&self, report: &str) -> Vec<Item> {
        let read = self.context.read;
        let signs: Vec<(&'a str, Exit)> = read
            .view
            .actions
            .iter()
            .filter_map(|action| match (&action.claim, &action.key) {
                (claim, machine) if claim == report => Some((machine.as_str(), action.exit)),
                _ => None,
            })
            .collect();
        firsts(signs.iter().map(|(machine, _)| *machine))
            .into_iter()
            .map(|machine| {
                let proved = signs
                    .iter()
                    .any(|(by, exit)| {
                        *by == machine && praxis_log::exit(*exit, || true, || false)
                    });
                let trusted = read.view.keys.contains(machine);
                let name = (self.context.named)(machine);
                let act = format!("trust {machine}");
                item(
                    "button",
                    &format!(
                        "chip {}{}",
                        if proved { "proved" } else { "not-proved" },
                        if trusted { "" } else { " foreign" }
                    ),
                )
                .key(machine)
                .text(&format!("{} {name}", if proved { "✓" } else { "✗" }))
                .title(&format!(
                    "{} {} this report; press to {} it",
                    capitalised(&name),
                    if proved { "proved" } else { "did not prove" },
                    if trusted { "stop trusting" } else { "trust" }
                ))
                .to(&(self.context.to)(&act))
                .probe(&act)
            })
            .collect()
    }

    fn entries(&self, vehicle: &str) -> Vec<Vec<(&'static str, String, Option<&'a str>)>> {
        let tokens = |fact: Fact| -> Vec<(&'static str, String, Option<&'a str>)> {
            self.latest(fact, vehicle)
                .into_iter()
                .filter_map(|id| Some(("token", token(self.fact(id)?), Some(id))))
                .collect()
        };
        let aboard = tokens(Fact::Aboard);
        let slash = (!aboard.is_empty()).then(|| ("plain", "/".to_owned(), None));
        vec![
            std::iter::once(("callsign", called(vehicle), None))
                .chain(tokens(Fact::State))
                .collect(),
            aboard
                .into_iter()
                .chain(slash)
                .chain(tokens(Fact::Capacity))
                .collect(),
            tokens(Fact::Range)
                .into_iter()
                .chain(tokens(Fact::Due))
                .collect(),
        ]
    }

    fn vans(&self) -> Vec<Item> {
        let seen: BTreeSet<i64> = self
            .timed()
            .into_iter()
            .filter(|id| self.context.read.view.claims.contains_key(*id))
            .flat_map(|id| self.time(id))
            .collect();
        let dots = self
            .vehicles
            .iter()
            .copied()
            .enumerate()
            .flat_map(|(turn, vehicle)| {
                let far = 12.0 * (1.0 + real(turn / SLOTS.len()));
                let history = match self.groups(vehicle).split_last() {
                    Some((_, history)) => history.concat(),
                    None => Vec::new(),
                };
                SLOTS
                    .iter()
                    .skip(turn % SLOTS.len())
                    .take(1)
                    .flat_map(|[across, down]| {
                        history
                            .iter()
                            .flat_map(|report| match self.site(report) {
                                Some([x, y]) => vec![
                                    item("div", "past")
                                        .key(&format!("past {report}"))
                                        .place([x, y, 0.0, 0.0])
                                        .with([self.shown("button", "dot", report).place([
                                            across * far - DOT / 2.0,
                                            down * far - DOT / 2.0,
                                            DOT,
                                            DOT,
                                        ])]),
                                ],
                                None => Vec::new(),
                            })
                            .collect::<Vec<Item>>()
                    })
                    .collect::<Vec<Item>>()
            });
        let placed = self
            .vehicles
            .iter()
            .copied()
            .flat_map(|vehicle| match self.groups(vehicle).split_last() {
                Some((latest, _)) => latest
                    .iter()
                    .copied()
                    .enumerate()
                    .flat_map(|(rank, report)| match self.site(report) {
                        Some(point) => {
                            let chips = if latest.len() > 1 {
                                self.chips(report)
                            } else {
                                Vec::new()
                            };
                            let lines: Vec<(f64, Item)> = match rank {
                                0 => self
                                    .entries(vehicle)
                                    .into_iter()
                                    .filter(|line| !line.is_empty())
                                    .map(|line| {
                                        (
                                            width(
                                                &line
                                                    .iter()
                                                    .map(|(_, text, _)| text.clone())
                                                    .collect::<Vec<String>>(),
                                            ),
                                            item("div", "row").with(line.into_iter().map(
                                                |(class, text, id)| match id {
                                                    Some(id) => {
                                                        self.shown("button", class, id).text(&text)
                                                    }
                                                    None => item("span", class).text(&text),
                                                },
                                            )),
                                        )
                                    })
                                    .collect(),
                                _ => vec![(
                                    width(std::slice::from_ref(&called(vehicle))),
                                    item("div", "row")
                                        .with([item("span", "callsign").text(&called(vehicle))]),
                                )],
                            }
                            .into_iter()
                            .chain(chips.into_iter().map(|chip| {
                                (
                                    width(std::slice::from_ref(&chip.text)),
                                    item("div", "row").with([chip]),
                                )
                            }))
                            .collect();
                            vec![Berth {
                                vehicle,
                                report,
                                rank,
                                point,
                                wide: lines.iter().map(|(wide, _)| *wide).fold(0.0, f64::max)
                                    + GLYPH
                                    + LEAD,
                                rows: lines.into_iter().map(|(_, row)| row).collect(),
                            }]
                        }
                        None => Vec::new(),
                    })
                    .collect::<Vec<Berth<'a>>>(),
                None => Vec::new(),
            })
            .map(|berth| {
                let (wide, high) = (berth.wide, real(berth.rows.len()) * LINE);
                let planned: Vec<[f64; 4]> = self
                    .berths
                    .iter()
                    .filter(|((time, report), _)| {
                        seen.contains(time) && [berth.report].contains(report)
                    })
                    .map(|(_, rect)| *rect)
                    .rev()
                    .take(1)
                    .collect();
                let [from, under, across, down] = match planned.as_slice() {
                    [rect] => *rect,
                    _ => [ASIDE, 0.0 - CLEAR - high, wide, high],
                };
                (
                    berth,
                    [
                        if from > 0.0 {
                            from
                        } else {
                            from + across - wide
                        },
                        if under > 0.0 {
                            under
                        } else {
                            under + down - high
                        },
                        wide,
                        high,
                    ],
                )
            });
        dots.chain(
            placed
                .map(|(berth, [left, top, wide, high])| {
                    let [x, y] = berth.point;
                    match berth.rank {
                        0 => item("div", "van").key(&format!("van {}", berth.vehicle)),
                        _ => item("div", "van ghost").key(&format!("ghost {}", berth.report)),
                    }
                    .place([x, y, 0.0, 0.0])
                    .with([
                        self.shown("button", "glyph", berth.report).place([
                            if left > 0.0 {
                                left
                            } else {
                                left + wide - GLYPH
                            },
                            top,
                            GLYPH,
                            GLYPH,
                        ]),
                        item("div", if left > 0.0 { "card" } else { "card west" })
                            .key("card")
                            .place([
                                if left > 0.0 {
                                    left + GLYPH + LEAD
                                } else {
                                    left
                                },
                                top,
                                wide - GLYPH - LEAD,
                                high,
                            ])
                            .with(berth.rows),
                    ])
                }),
        )
        .collect()
    }

    fn legend(&self) -> Item {
        let sized = |base: &str, text: &str| -> String {
            format!(
                "{base} w{}",
                ((width(&[text.to_owned()]) - 6.0) / LETTER)
                    .round()
                    .min(25.0)
            )
        };
        item("div", "rules").key("rules").with(
            self.plan()
                .into_iter()
                .flat_map(|id| match self.fact(id) {
                    Some(said) => {
                        let text = match said.truth() {
                            Truth::Holds => "feasible",
                            Truth::Fails => "not feasible",
                        };
                        vec![self.shown("button", &sized("plan", text), id).text(text)]
                    }
                    None => Vec::new(),
                })
                .chain(self.ordered.iter().flat_map(|id| match self.rules.get(id) {
                    Some(word) => {
                        vec![self.shown("button", &sized("rule", word), id).text(word)]
                    }
                    None => Vec::new(),
                })),
        )
    }
}
