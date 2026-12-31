use praxis_scene::{Applies, Item, Surface, item, real, staged};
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
        let upheld = read.upheld();
        let logged: Vec<&String> = end
            .order
            .iter()
            .filter(|id| end.claims.contains_key(*id))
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
                premises.contains(id).then_some("premise"),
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
                        .map(|(_, signs)| 18.0 * real(signs.len()))
                        .fold(0.0, f64::max);
                let high = LINE * real(rows.len());
                let (across, down) = (turn.cos(), turn.sin());
                let far = 14.0 + across.abs() * wide / 2.0 + down.abs() * high / 2.0;
                let (left, top) = (far * across - wide / 2.0, far * down - high / 2.0);
                let number = match facts.iter().find(|(_, one, _)| one == seat) {
                    Some((fact, _, _)) => shown("button", "number", fact).text(&seat.to_string()),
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
                                        shown("button", "name", id).text(guests[here[*id]].1),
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
                shown("button", "guest", id).text(name).place([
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
                    .text("no seat accepted")
                    .place([
                        LIST[0],
                        LIST[1] - PITCH[1] * 0.75 - LINE / 2.0,
                        2.0 * PITCH[0],
                        LINE,
                    ])
            });
        let met: Vec<Tie<'_>> = ties(&wishes, &settled)
            .into_iter()
            .filter(|tie| {
                read.accepted.contains(tie.claim)
                    && facts.iter().any(|(fact, one, other)| {
                        read.accepted.contains(*fact)
                            && [[*one, *other], [*other, *one]]
                                .contains(&[tie.ends[0].1, tie.ends[1].1])
                    })
            })
            .collect();
        let feuding: Vec<Tie<'_>> = ties(&feuds, &seated)
            .into_iter()
            .filter(|tie| read.accepted.contains(tie.claim))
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
        let drawn = |base: &'static str, tie: &Tie<'_>| -> String {
            std::iter::once(base)
                .chain(
                    match (
                        over(tie, &|not| upheld.contains(not)),
                        over(tie, &|not| read.accepted.contains(not)),
                    ) {
                        (true, _) => vec!["contradiction"],
                        (false, true) => vec!["refuting"],
                        (false, false) => Vec::new(),
                    },
                )
                .chain(flags(tie.claim))
                .collect::<Vec<&str>>()
                .join(" ")
        };
        let joined = |tie: &Tie<'_>| -> String {
            format!("{} {} {}", tie.claim, tie.ends[0].1, tie.ends[1].1)
        };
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
        let arcs = met.iter().flat_map(|tie| {
            (0..PARTS).map(|part| {
                let [x1, y1] = along(tie, 0.25 + 0.5 * real(part) / real(PARTS));
                let [x2, y2] = along(tie, 0.25 + 0.5 * real(part + 1) / real(PARTS));
                item("line", &classes("arc", tie.claim))
                    .key(&format!("{} {part}", joined(tie)))
                    .place([x1, y1, x2, y2])
            })
        });
        let field = item("div", "field")
            .key("field")
            .place([0.0, 0.0, WIDE, HIGH])
            .with(
                std::iter::once(
                    item("svg", "lines")
                        .key("lines")
                        .place([0.0, 0.0, WIDE, HIGH])
                        .with(rim.chain(chords).chain(arcs)),
                )
                .chain(knots(&|tie| drawn("knot feud", tie), &feuding, &|tie| {
                    across(tie, real(tie.turn + 1) / real(feuds.len() + 1))
                }))
                .chain(knots(
                    &|tie| classes("knot wish", tie.claim),
                    &met,
                    &|tie| along(tie, 0.5),
                ))
                .chain(discs)
                .chain(label)
                .chain(waiting),
            );
        Ok(staged("seating", field, [
            item("p", "caption").key("caption").text(
                &chosen
                    .iter()
                    .map(|id| titled(id))
                    .collect::<Vec<String>>()
                    .join(" "),
            ),
            item("p", "legend").key("legend").text(
                "The table is seen from above. A numbered disc on the circle is a seat, and it \
                 is the mark of a fact of the table. A name at a seat is an accepted placing, \
                 and a name at the right is a guest with no accepted placing. A hollow name is \
                 a claim that is not accepted: a hollow name at a seat is a placing that the \
                 claim in focus, or the claim of the current action, is or rests on, and the \
                 sign ⊥ beside it is a NOT over it. An arc outside the circle is an accepted \
                 wish that two accepted placings meet in seats that an accepted fact puts side \
                 by side. A line across the table is an accepted feud between the seats of its \
                 two guests: heavy where a proved NOT is over the feud and the two placings, \
                 and red where all of them are accepted. Pressing a mark puts its claim in \
                 focus.",
            ),
        ]))
    },
};
