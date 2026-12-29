use crate::draw::{Item, item, real};
use crate::state::State;
use crate::world::{Read, glyph};
use praxis_log::View;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) struct Doors<'a> {
    pub(crate) state: &'a State,
    pub(crate) read: &'a Read,
    pub(crate) whole: &'a View,
    pub(crate) parts: &'a BTreeMap<String, String>,
    pub(crate) to: &'a dyn Fn(&str) -> String,
    pub(crate) id: &'a dyn Fn(&str) -> String,
    pub(crate) label: &'a dyn Fn(&str) -> String,
    pub(crate) reading: &'a dyn Fn(&str) -> String,
    pub(crate) named: &'a dyn Fn(&str) -> String,
}

const WIDE: f64 = 1240.0;

const HIGH: f64 = 560.0;

const TOP: f64 = 100.0;

const DOOR: [f64; 2] = [180.0, 340.0];

const LEFT: f64 = 200.0;

const RIGHT: f64 = 860.0;

const MIDDLE: [f64; 2] = [450.0, 340.0];

const GUARDS: [(&str, f64, f64); 2] = [("left guard", 75.0, -1.0), ("right guard", 1115.0, 1.0)];

impl From<Doors<'_>> for Item {
    fn from(page: Doors<'_>) -> Self {
        let (read, whole) = (page.read, page.whole);
        let view = &read.view;
        let part = |word: &str| -> String {
            match page.parts.get(word) {
                Some(name) => (page.id)(name),
                None => String::new(),
            }
        };
        let (left, right) = (part("left-door"), part("right-door"));
        let brought: Vec<(&str, String, [f64; 4])> = [
            ("exactly-one", 100.0, 64.0),
            ("left-answer", 176.0, 104.0),
            ("right-answer", 292.0, 104.0),
            ("rule", 408.0, 128.0),
        ]
        .into_iter()
        .map(|(word, y, high)| (word, part(word), [MIDDLE[0], y, MIDDLE[1], high]))
        .collect();
        let places: BTreeMap<&String, [f64; 4]> = brought
            .iter()
            .map(|(_, id, place)| (id, *place))
            .collect();
        let number = |id: &String| match whole.numbers.get(id) {
            Some(number) => *number,
            None => usize::MAX,
        };
        let upheld = read.upheld();
        let focus = BTreeSet::from([(page.id)(&page.state.focus)]);
        let pressed = |id: &String| (page.to)(&format!("focus {}", (page.label)(id)));
        let coded = |id: &String,
                     [held, lacks, absent]: [&'static str; 3]|
         -> (String, &'static str, &'static str) {
            let states = read.states(id);
            let (born, accepted, contradiction) = (
                !states.contains(&"unborn"),
                states.contains(&"accepted"),
                states.contains(&"contradiction"),
            );
            (
                format!(
                    "{}{}{}",
                    match (born, accepted) {
                        (false, _) => absent,
                        (true, true) => held,
                        (true, false) => lacks,
                    },
                    if contradiction { " barred" } else { "" },
                    if focus.contains(id) { " sought" } else { "" }
                ),
                match (born, contradiction, accepted) {
                    (false, ..) => "not in the log yet",
                    (true, true, _) => "in a contradiction",
                    (true, false, true) => "accepted",
                    (true, false, false) => "not accepted",
                },
                glyph(&states),
            )
        };
        let lived = |claim: &String, told: [(&'static str, &'static str); 4]| {
            let [unmade, holds, lacks, unheard] = told;
            match (
                view.claims.contains_key(claim),
                upheld.contains(claim),
                read.accepted.contains(claim),
            ) {
                (false, ..) => unmade,
                (true, true, _) => holds,
                (true, false, true) => lacks,
                (true, false, false) => unheard,
            }
        };
        let speakers = |id: &String| -> Item {
            let said = BTreeSet::from([id]);
            item("div", "speakers").key("speakers").with(
                view.actions
                    .iter()
                    .filter(|action| said.contains(&action.claim))
                    .map(|action| {
                        let by = (page.named)(&action.key);
                        let act = format!("trust {}", action.key);
                        let (class, words, verb) = praxis_log::exit(
                            action.exit,
                            || ("speaker vouches", by.clone(), "signed this as true"),
                            || {
                                (
                                    "speaker denies",
                                    format!("not proved by {by}"),
                                    "signed this as not proved",
                                )
                            },
                        );
                        let (mark, taken, yours, press) = if view.keys.contains(&action.key) {
                            ("■", " trusted", "You take", "stop taking")
                        } else {
                            ("□", "", "You do not take", "take")
                        };
                        item("button", &format!("{class}{taken}"))
                            .key(&action.key)
                            .text(&format!("{mark} {words}"))
                            .title(&format!(
                                "{by} {verb}. {mark} {yours} the word of {by}: press to {press} \
                                 it."
                            ))
                            .to(&(page.to)(&act))
                            .probe(&act)
                    }),
            )
        };
        let utterance = |word: &str, id: &String, role: &str, place: [f64; 4]| -> Item {
            let (class, words, mark) = coded(id, ["believed", "unbelieved", "unwritten"]);
            let reading = (page.reading)(id);
            item("div", &format!("utterance {role}"))
                .key(word)
                .place(place)
                .with([
                    item("button", &format!("uttered {class}"))
                        .key(id)
                        .title(&format!("{reading} It is {words}."))
                        .to(&pressed(id))
                        .with([
                            item("span", "sigil").text(mark),
                            item("span", "speech").text(&reading),
                        ]),
                    speakers(id),
                ])
        };
        let portal = |id: &String, x: f64| -> Item {
            let (class, words, mark) = coded(id, ["swung", "shut", "shut"]);
            item("button", &format!("portal {class}"))
                .key(id)
                .place([x, TOP, DOOR[0], DOOR[1]])
                .title(&format!("{} It is {words}.", (page.reading)(id)))
                .to(&pressed(id))
                .with([
                    item("span", "panel").with([item("span", "knob")]),
                    item("span", "plaque").text(&format!("{mark} {words}")),
                ])
        };
        let feet = TOP + DOOR[1];
        let limbs = GUARDS.iter().flat_map(|&(name, x, away)| {
            [
                ("breath", [x + 25.0, feet - 203.0, x + 25.0, feet - 192.0]),
                ("torso", [x + 25.0, feet - 166.0, x + 25.0, feet - 80.0]),
                ("arms", [x + 5.0, feet - 140.0, x + 45.0, feet - 140.0]),
                ("near leg", [x + 25.0, feet - 80.0, x + 8.0, feet]),
                ("far leg", [x + 25.0, feet - 80.0, x + 42.0, feet]),
                (
                    "pike",
                    [
                        x + 25.0 + 20.0 * away,
                        feet - 200.0,
                        x + 25.0 + 20.0 * away,
                        feet,
                    ],
                ),
            ]
            .map(|(limb, ends)| {
                item("line", "limb")
                    .key(&format!("{name} {limb}"))
                    .place(ends)
            })
        });
        let doors = BTreeSet::from([&left, &right]);
        let concluders: BTreeSet<&String> = whole.conclusion.iter().map(|(rule, _)| rule).collect();
        let nots: BTreeSet<(usize, &String)> = whole
            .premise
            .iter()
            .filter(|(rule, premise)| doors.contains(premise) && !concluders.contains(rule))
            .map(|(rule, _)| (number(rule), rule))
            .collect();
        let denied = nots.iter().enumerate().map(|(index, (_, not))| {
            let (state, title) = lived(
                not,
                [
                    (
                        " unmade",
                        "The log does not hold this claim at this position.",
                    ),
                    (
                        " met",
                        "A key whose word you take says that these cannot all be true, and each \
                         of them is accepted here, so they are in a contradiction.",
                    ),
                    (
                        "",
                        "A key whose word you take says that these cannot all be true, and one \
                         of them is not accepted here.",
                    ),
                    (
                        "",
                        "The key that signed this says that these cannot all be true, and you \
                         do not take that word.",
                    ),
                ],
            );
            item("button", &format!("impossible{state}"))
                .key(not)
                .place([MIDDLE[0], 64.0 + 24.0 * real(index), MIDDLE[1], 22.0])
                .text("⊥ These cannot all be true.")
                .title(&format!("{} {title}", (page.reading)(not)))
                .to(&pressed(not))
        });
        let (threads, bars): (Vec<Vec<Item>>, Vec<Item>) = [
            (&left, LEFT + DOOR[0], MIDDLE[0]),
            (&right, RIGHT, MIDDLE[0] + MIDDLE[1]),
        ]
        .into_iter()
        .flat_map(|(door, edge, side)| {
            let own = BTreeSet::from([door]);
            let steps: BTreeSet<(usize, &String)> = whole
                .conclusion
                .iter()
                .filter(|(_, concluded)| own.contains(concluded))
                .map(|(rule, _)| (number(rule), rule))
                .collect();
            let count = steps.len();
            let x = (edge + side) / 2.0;
            steps
                .into_iter()
                .enumerate()
                .map(|(index, (_, rule))| {
                    let y = TOP + DOOR[1] * real(index + 1) / real(count + 1);
                    let (state, title) = lived(
                        rule,
                        [
                            (
                                " unmade",
                                "The log does not hold this step at this position.",
                            ),
                            (
                                " taut",
                                "This step holds here: a key whose word you take proved it, and \
                                 each statement that a line joins to this bar is accepted, so \
                                 the door that the bar leads to is open.",
                            ),
                            (
                                " slack",
                                "A key whose word you take proved this step, and a statement \
                                 that a line joins to this bar is not accepted.",
                            ),
                            (
                                "",
                                "This step rests on the word of the key that signed it, and you \
                                 do not take that word.",
                            ),
                        ],
                    );
                    let of = BTreeSet::from([rule]);
                    (
                        whole
                            .premise
                            .iter()
                            .filter(|(step, _)| of.contains(step))
                            .flat_map(|(_, premise)| match places.get(premise) {
                                Some([_, top, _, high]) => {
                                    vec![
                                        item("line", &format!("thread{state}"))
                                            .key(&format!("{premise}>{rule}"))
                                            .place([side, top + high / 2.0, x, y]),
                                    ]
                                }
                                None => Vec::new(),
                            })
                            .chain([item("line", &format!("thread{state}"))
                                .key(&format!("{rule}>{door}"))
                                .place([x, y, edge, y])])
                            .collect::<Vec<Item>>(),
                        item("button", &format!("crossbar{state}"))
                            .key(rule)
                            .place([x - 6.0, y - 20.0, 12.0, 40.0])
                            .title(title)
                            .to(&pressed(rule))
                            .with([item("span", "rod")]),
                    )
                })
                .collect::<Vec<_>>()
        })
        .unzip();
        item("div", "doorway").with([item("div", "stage").key("stage").with([item(
            "div",
            "threshold plane",
        )
        .key("plane")
        .place([0.0, 0.0, WIDE, HIGH])
        .with(
            std::iter::once(
                item("svg", "tracery")
                    .key("tracery")
                    .place([0.0, 0.0, WIDE, HIGH])
                    .with(limbs.chain(threads.into_iter().flatten())),
            )
            .chain([item("p", "asking")
                .key("asking")
                .place([0.0, 12.0, WIDE, 40.0])
                .text("Which door is safe?")])
            .chain(denied)
            .chain([portal(&left, LEFT), portal(&right, RIGHT)])
            .chain(GUARDS.iter().map(|&(name, x, _)| {
                item("div", "sentry")
                    .key(name)
                    .place([x + 13.0, feet - 190.0, 24.0, 24.0])
            }))
            .chain([
                utterance("left-door", &left, "boast", [10.0, 140.0, 180.0, 96.0]),
                utterance("right-door", &right, "boast", [1050.0, 140.0, 180.0, 96.0]),
            ])
            .chain(
                brought
                    .iter()
                    .map(|(word, id, place)| utterance(word, id, "brought", *place)),
            )
            .chain(bars),
        )])])
    }
}
