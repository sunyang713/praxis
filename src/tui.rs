pub mod layer;
mod main;
pub mod rails;
pub mod shell;
mod widget;

use layer::{Layers, Toward};
pub use main::main;
use praxis_core::{Name, Relation, Set, Term, View, query};
use rails::Row;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers, ModifierKeyCode};
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

fn images(view: &View, order: &[String], relation: &Relation) -> BTreeMap<String, Vec<String>> {
    std::iter::successors(
        Some((BTreeMap::new(), order.to_vec())),
        |(images, frontier): &(BTreeMap<String, Vec<String>>, Vec<String>)| {
            (!frontier.is_empty()).then(|| {
                let found: BTreeMap<String, Vec<String>> = frontier
                    .iter()
                    .filter(|member| !images.contains_key(*member))
                    .map(|member| {
                        (
                            member.clone(),
                            query(
                                view,
                                &Term::Set(Set::Image(
                                    relation.clone(),
                                    Box::new(Set::Literal(member.clone())),
                                )),
                            )
                            .unwrap_or_default(),
                        )
                    })
                    .collect();
                let next: Vec<String> = found
                    .values()
                    .flatten()
                    .filter(|to| !images.contains_key(*to) && !found.contains_key(*to))
                    .cloned()
                    .collect::<BTreeSet<_>>()
                    .into_iter()
                    .collect();
                (images.clone().into_iter().chain(found).collect(), next)
            })
        },
    )
    .last()
    .map(|(images, _)| images)
    .unwrap_or_default()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Basis {
    pub at: BTreeSet<String>,
    pub leased: BTreeSet<(String, String)>,
    pub trusted: crate::Trusted,
    pub named_views: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct Read {
    pub view: View,
    pub wide: View,
    pub person: Option<String>,
    pub basis: Basis,
}

fn stated(view: &View, claim: &str) -> String {
    view.claims.get(claim).map_or_else(String::new, |entry| {
        let premises = view
            .order
            .iter()
            .filter(|id| entry.premises.contains(*id))
            .map(|id| crate::label(view, id))
            .collect::<Vec<_>>()
            .join(" ∧ ");
        match (entry.premises.is_empty(), &entry.conclusion) {
            (true, _) => String::from_utf8_lossy(&entry.statement).into_owned(),
            (false, Some(conclusion)) => {
                format!("{premises} → {}", crate::label(view, conclusion))
            }
            (false, None) => format!("{premises} → ⊥"),
        }
    })
}

const CARD: usize = 22;

const CARD_LINES: usize = 3;

fn card(view: &View, member: &str) -> Vec<String> {
    match view.claims.get(member) {
        Some(entry) if !entry.premises.is_empty() => vec![
            if entry.conclusion.is_some() {
                "⇒"
            } else {
                "⊥"
            }
            .to_owned(),
        ],
        Some(entry) => layer::card(
            &format!(
                "{} {}",
                crate::label(view, member),
                String::from_utf8_lossy(&entry.statement)
            ),
            CARD,
            CARD_LINES,
        ),
        None => vec![crate::label(view, member)],
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Time {
    Live,
    At(String),
}

#[derive(Clone, Debug)]
pub enum Input {
    Key(KeyEvent),
    Tick,
    Read(Box<Read>),
    Created(String),
    Told(String),
    Machine(String, String),
    Failed(String),
    Started(Vec<String>),
    Trace(String),
    Worked(Result<String, String>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Effect {
    Read(Time),
    Write(Write),
    Assign(Vec<String>, String),
    Work(Vec<String>),
    Trust(Vec<String>),
    Distrust(String),
    Prove(String),
    Answer(String),
    Quit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Run {
    Idle,
    Working,
    Asking,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Write {
    Claim(String),
    Revise { of: String, revision: String },
}

#[derive(Debug)]
struct Shape {
    name: &'static str,
    term: &'static str,
    from: &'static [&'static str],
    to: &'static [&'static str],
}

struct Rendering {
    name: &'static str,
    caption: (&'static str, &'static str),
    places: &'static [fn(Relation) -> Relation],
    draw: fn(&View, &[String], &[Pairs], &Relation) -> Drawn,
}

type Pairs = BTreeSet<(String, String)>;

const FORWARD: &[fn(Relation) -> Relation] = &[std::convert::identity];

const RENDERINGS: [Rendering; 8] = [
    Rendering {
        name: "flat",
        caption: ("in the query's order", "in the query's order"),
        places: &[],
        draw: |_, order, _, _| {
            Drawn::Rows(
                rails::rows(order, &BTreeSet::new(), &|_: &str, _: &str| '─'),
                BTreeSet::new(),
            )
        },
    },
    Rendering {
        name: "outline",
        caption: (
            "under each, its {}; ↑ marks a row drawn above",
            "under each, what it is {} of; ↑ marks a row drawn above",
        ),
        places: FORWARD,
        draw: |view, order, placed, _| {
            let edges: Pairs = placed.iter().flatten().cloned().collect();
            let drawn: BTreeSet<&str> = order.iter().map(String::as_str).collect();
            let concludes = |clause: &str, conclusion: &str| {
                view.claims.get(clause).is_some_and(|entry| {
                    !entry.premises.is_empty() && entry.conclusion.as_deref() == Some(conclusion)
                })
            };
            let joins = |clause: &str, premise: &str| {
                view.claims.get(clause).is_some_and(|entry| {
                    entry.premises.len() > 1 && entry.premises.contains(premise)
                })
            };
            let linked = |from: &String, to: &String| {
                drawn.contains(from.as_str())
                    && drawn.contains(to.as_str())
                    && (edges.contains(&(from.clone(), to.clone()))
                        || edges.contains(&(to.clone(), from.clone())))
            };
            Drawn::Rows(
                rails::rows(order, &edges, &|above: &str, below: &str| {
                    [
                        (concludes(below, above), '←'),
                        (concludes(above, below), '→'),
                        (joins(above, below) || joins(below, above), '∧'),
                    ]
                    .into_iter()
                    .find(|(held, _)| *held)
                    .map_or('─', |(_, wire)| wire)
                }),
                order
                    .iter()
                    .filter(|member| {
                        view.claims.get(*member).is_some_and(|entry| {
                            !entry.premises.is_empty()
                                && entry.premises.iter().all(|premise| linked(member, premise))
                                && entry.conclusion.as_ref().map_or_else(
                                    || {
                                        edges.iter().any(|(from, to)| {
                                            concludes(from, to) || concludes(to, from)
                                        })
                                    },
                                    |conclusion| linked(member, conclusion),
                                )
                        })
                    })
                    .cloned()
                    .collect(),
            )
        },
    },
    Rendering {
        name: "layered",
        caption: ("below each, its {}", "below each, what it is {} of"),
        places: FORWARD,
        draw: |view, order, placed, _| {
            Drawn::Layers(layer::layout(
                order,
                &placed.iter().flatten().cloned().collect(),
                &|member: &str| {
                    let lines = card(view, member);
                    (
                        lines
                            .iter()
                            .map(|line| line.chars().count())
                            .max()
                            .unwrap_or(1)
                            + 2,
                        lines.len(),
                    )
                },
            ))
        },
    },
    Rendering {
        name: "matrix",
        caption: (
            "a dot where the row's {} is the column",
            "a dot where the row is {} of the column",
        ),
        places: FORWARD,
        draw: |_, order, placed, _| {
            Drawn::Matrix(order.to_vec(), placed.iter().flatten().cloned().collect())
        },
    },
    Rendering {
        name: "columns",
        caption: ("{} of · the set · {}", "{} · the set · {} of"),
        places: &[std::convert::identity, |relation| {
            Relation::Converse(Box::new(relation))
        }],
        draw: |_, order, placed, _| {
            let pairs = |at: usize| placed.get(at).cloned().unwrap_or_default();
            Drawn::Columns(order.to_vec(), pairs(0), pairs(1))
        },
    },
    Rendering {
        name: "sentence",
        caption: ("in words", "in words"),
        places: &[],
        draw: |_, order, _, _| Drawn::Said(order.to_vec()),
    },
    Rendering {
        name: "formula",
        caption: ("each from its {}", "each to what it is {} of"),
        places: &[],
        draw: |view, order, _, relation| {
            Drawn::Formula(order.to_vec(), images(view, order, relation))
        },
    },
    Rendering {
        name: "rails",
        caption: ("each above its {}", "each above what it is {} of"),
        places: FORWARD,
        draw: |_, order, placed, _| {
            Drawn::Rows(
                rails::rails(order, &placed.iter().flatten().cloned().collect()),
                BTreeSet::new(),
            )
        },
    },
];

const CLAIMS: &str = "claims";
const MACHINES: &str = "machines";
const JOIN: &str = "(union assignment (union accept (union reject lease)))";

const CONCLUSION: Shape = Shape {
    name: "conclusion",
    term: "conclusion",
    from: &[CLAIMS],
    to: &[CLAIMS],
};
const PREMISE: Shape = Shape {
    name: "premise",
    term: "premise",
    from: &[CLAIMS],
    to: &[CLAIMS],
};
const REVISION: Shape = Shape {
    name: "revision",
    term: "(converse revises)",
    from: &[CLAIMS, MACHINES],
    to: &[CLAIMS, MACHINES],
};
const ASSIGNMENT: Shape = Shape {
    name: "assignment",
    term: JOIN,
    from: &[CLAIMS],
    to: &[MACHINES],
};

const SHAPES: [Shape; 4] = [
    Shape {
        name: "derivation",
        term: "(union (converse conclusion) premise)",
        from: &[CLAIMS],
        to: &[CLAIMS],
    },
    CONCLUSION,
    PREMISE,
    ASSIGNMENT,
];

const REVISED: [Shape; 2] = [REVISION, ASSIGNMENT];

const FIELDS: [Shape; 4] = [PREMISE, CONCLUSION, REVISION, ASSIGNMENT];

fn shapes(shapes: &'static [Shape], view: &View) -> Vec<(Relation, &'static Shape)> {
    shapes
        .iter()
        .filter_map(|shape| {
            format!("(image {} *)", shape.term)
                .parse::<Set>()
                .ok()
                .filter(|set| query(view, &Term::Set(set.clone())).is_ok())
                .and_then(|set| {
                    if let Set::Image(relation, _) = set {
                        Some((relation, shape))
                    } else {
                        None
                    }
                })
        })
        .collect()
}

fn active(state: &State) -> Option<(usize, Relation, &'static Shape)> {
    let shapes = shapes(state.here.shapes, (state.here.read)(&state.read));
    state
        .here
        .relation
        .checked_rem(shapes.len())
        .and_then(|index| {
            shapes
                .get(index)
                .map(|(relation, shape)| (index, relation.clone(), *shape))
        })
}

fn directed(side: &Side, relation: Relation) -> Relation {
    if side.of {
        Relation::Converse(Box::new(relation))
    } else {
        relation
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Query {
    base: Set,
    narrow: Vec<Set>,
    sort: Option<praxis_core::Order>,
}

fn terms(set: &Set) -> Vec<Set> {
    match set {
        Set::All => Vec::new(),
        Set::Intersect(terms) => terms.clone(),
        Set::Literal(_)
        | Set::Named(_)
        | Set::Union(..)
        | Set::Minus(..)
        | Set::Image(..)
        | Set::Accepted(_)
        | Set::Match(_) => vec![set.clone()],
    }
}

fn meet(terms: Vec<Set>) -> Set {
    let once = terms.into_iter().fold(Vec::new(), |kept: Vec<Set>, term| {
        if term == Set::All || kept.contains(&term) {
            kept
        } else {
            kept.into_iter().chain([term]).collect()
        }
    });
    match <[Set; 1]>::try_from(once) {
        Ok([one]) => one,
        Err(none) if none.is_empty() => Set::All,
        Err(many) => Set::Intersect(many),
    }
}

impl Query {
    fn set(&self) -> Set {
        meet(
            terms(&self.base)
                .into_iter()
                .chain(self.narrow.iter().cloned())
                .collect(),
        )
    }

    fn term(&self) -> Term {
        self.sort.as_ref().map_or_else(
            || Term::Set(self.set()),
            |key| Term::Sort(key.clone(), self.set()),
        )
    }

    fn edited(&self, drop: impl Fn(&Set) -> bool, add: Option<Set>) -> Self {
        Self {
            base: if terms(&self.base).iter().any(&drop) {
                meet(
                    terms(&self.base)
                        .into_iter()
                        .filter(|term| !drop(term))
                        .collect(),
                )
            } else {
                self.base.clone()
            },
            narrow: self
                .narrow
                .iter()
                .filter(|term| !drop(term))
                .cloned()
                .chain(add)
                .collect(),
            sort: self.sort.clone(),
        }
    }
}

#[derive(Clone, Debug)]
enum Purpose {
    Query,
    Search,
    Narrow,
    Claim,
    Revise { claim: String },
    Trust,
    Assign,
}

#[derive(Clone, Debug)]
struct Prompt {
    purpose: Purpose,
    text: String,
    error: Option<String>,
}

#[derive(Clone, Debug)]
enum Mode {
    Normal,
    Prompt(Prompt),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pane {
    List,
    Detail(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shift {
    Unreported,
    Released,
    Held,
}

#[derive(Clone, Debug)]
struct Side {
    name: &'static str,
    read: fn(&Read) -> &View,
    shapes: &'static [Shape],
    query: Query,
    crumbs: Vec<Set>,
    relation: usize,
    of: bool,
    rendering: usize,
    cursor: Option<String>,
    row: usize,
    column: Option<String>,
}

#[derive(Clone, Debug)]
pub struct State {
    read: Rc<Read>,
    drawings: Vec<Rc<Drawing>>,
    store: String,
    focus: Name,
    focused: BTreeSet<String>,
    last: Option<String>,
    named_view: String,
    actions: Vec<String>,
    here: Side,
    there: Side,
    assigning: Vec<String>,
    pane: Pane,
    help: bool,
    whole: bool,
    shift: Shift,
    time: Time,
    mode: Mode,
    message: Option<Result<String, String>>,
    trace: String,
    running: bool,
}

fn current(view: &View, ids: &BTreeSet<String>) -> BTreeSet<String> {
    view.sets
        .get("current")
        .map_or_else(BTreeSet::new, |current| current & ids)
}

fn machines(read: &Read) -> Vec<String> {
    read.wide
        .order
        .iter()
        .filter(|id| !read.wide.claims.contains_key(*id))
        .chain(
            read.wide
                .machines
                .iter()
                .filter(|machine| !read.wide.order.contains(machine)),
        )
        .cloned()
        .collect()
}

fn side(read: &Read, member: &str) -> &'static str {
    if machines(read).iter().any(|machine| machine == member) {
        MACHINES
    } else {
        CLAIMS
    }
}

fn literal(read: &Read, member: &str) -> Set {
    Set::Literal(
        read.view
            .numbers
            .get(member)
            .map_or_else(|| member.to_owned(), |number| format!("px-{number}")),
    )
}

fn focused(read: Read, focus: &Name, focused: &BTreeSet<String>) -> Read {
    let listed = machines(&read);
    let members: BTreeSet<String> = listed.iter().cloned().collect();
    let order: Vec<String> = read
        .wide
        .order
        .iter()
        .filter(|id| read.wide.claims.contains_key(*id))
        .cloned()
        .chain(listed)
        .collect();
    let added = |view: View, sets: Vec<(String, BTreeSet<String>)>| View {
        sets: view.sets.clone().into_iter().chain(sets).collect(),
        ..view
    };
    let chosen = current(&read.view, focused);
    let trusted = &members & &read.view.machines;
    Read {
        view: added(read.view, vec![(focus.to_string(), chosen)]),
        wide: View {
            order,
            ..added(
                read.wide,
                vec![
                    (focus.to_string(), &members & focused),
                    ("trusted".to_owned(), trusted),
                    (MACHINES.to_owned(), members),
                ],
            )
        },
        ..read
    }
}

impl State {
    pub fn new(read: Read, focus: Name, store: String, named_view: String) -> Self {
        let outline = RENDERINGS
            .iter()
            .position(|rendering| rendering.name == "outline")
            .unwrap_or(0);
        let state = Self {
            last: read.view.actions.last().map(|action| action.id.clone()),
            named_view,
            actions: read
                .view
                .actions
                .iter()
                .map(|action| action.id.clone())
                .collect(),
            message: None,
            read: Rc::new(focused(read, &focus, &BTreeSet::new())),
            drawings: Vec::new(),
            store,
            focus,
            focused: BTreeSet::new(),
            here: Side {
                name: CLAIMS,
                read: |read| &read.view,
                shapes: &SHAPES,
                query: Query {
                    base: "current".parse().unwrap_or(Set::All),
                    narrow: Vec::new(),
                    sort: None,
                },
                crumbs: Vec::new(),
                relation: 0,
                of: false,
                rendering: outline,
                cursor: None,
                row: 0,
                column: None,
            },
            there: Side {
                name: MACHINES,
                read: |read| &read.wide,
                shapes: &REVISED,
                query: Query {
                    base: MACHINES.parse().unwrap_or(Set::All),
                    narrow: Vec::new(),
                    sort: None,
                },
                crumbs: Vec::new(),
                relation: 0,
                of: true,
                rendering: outline,
                cursor: None,
                row: 0,
                column: None,
            },
            assigning: Vec::new(),
            pane: Pane::List,
            help: false,
            whole: false,
            shift: Shift::Unreported,
            time: Time::Live,
            mode: Mode::Normal,
            trace: String::new(),
            running: false,
        };
        let drawings = kept(&state);
        Self { drawings, ..state }
    }

    pub fn run(&self) -> Run {
        match (self.running, self.trace.ends_with("? ")) {
            (false, _) => Run::Idle,
            (true, false) => Run::Working,
            (true, true) => Run::Asking,
        }
    }

    pub fn last(&self) -> Option<&str> {
        self.last.as_deref()
    }

    pub fn named_view(&self) -> &str {
        &self.named_view
    }

    pub fn view(&self) -> &View {
        &self.read.view
    }

    fn told(self, message: impl Into<String>) -> (Self, Vec<Effect>) {
        (
            Self {
                message: Some(Ok(message.into())),
                ..self
            },
            Vec::new(),
        )
    }

    fn queried(self, query: Query) -> (Self, Vec<Effect>) {
        (
            Self {
                here: Side { query, ..self.here },
                ..self
            },
            Vec::new(),
        )
    }

    fn prompted(self, purpose: Purpose, text: String) -> (Self, Vec<Effect>) {
        (
            Self {
                mode: Mode::Prompt(Prompt {
                    purpose,
                    text,
                    error: None,
                }),
                ..self
            },
            Vec::new(),
        )
    }

    fn rowed(self, pick: fn(&[usize], usize) -> Option<usize>) -> (Self, Vec<Effect>) {
        let rows = screen(&self)
            .member()
            .map_or_else(Vec::new, |member| widget::detail(&self, &member));
        let stops: Vec<usize> = rows
            .iter()
            .enumerate()
            .filter(|(_, row)| !matches!(row.content, widget::Content::Gap))
            .map(|(at, _)| at)
            .collect();
        let pane = match self.pane {
            Pane::Detail(row) => widget::stop(&rows, row).map_or(Pane::Detail(row), |here| {
                Pane::Detail(pick(&stops, here).unwrap_or(here))
            }),
            Pane::List => Pane::List,
        };
        (Self { pane, ..self }, Vec::new())
    }

    fn pointed(self, pick: fn(&Screen) -> Option<(usize, usize)>) -> (Self, Vec<Effect>) {
        let screen = screen(&self);
        let picked = pick(&screen);
        let (row, cursor) = picked
            .and_then(|(at, _)| screen.drawing.nodes.get(at).cloned())
            .map_or_else(
                || (self.here.row, self.here.cursor.clone()),
                |(at, member)| (at, Some(member)),
            );
        let column = picked
            .and_then(|(_, at)| screen.drawing.columns.get(at).cloned())
            .or_else(|| self.here.column.clone());
        (
            Self {
                here: Side {
                    cursor,
                    row,
                    column,
                    ..self.here
                },
                ..self
            },
            Vec::new(),
        )
    }

    fn rendered(self, step: fn(usize, usize) -> usize) -> (Self, Vec<Effect>) {
        let cursor = screen(&self).member().or_else(|| self.here.cursor.clone());
        (
            Self {
                here: Side {
                    rendering: step(self.here.rendering, RENDERINGS.len())
                        .checked_rem(RENDERINGS.len())
                        .unwrap_or(0),
                    cursor,
                    ..self.here
                },
                ..self
            },
            Vec::new(),
        )
    }

    fn under(&self) -> Option<String> {
        let listed = screen(self).member();
        match self.pane {
            Pane::List => listed,
            Pane::Detail(row) => listed.map(|member| {
                let rows = widget::detail(self, &member);
                widget::stop(&rows, row)
                    .and_then(|at| rows.into_iter().nth(at))
                    .map_or(member.clone(), |row| match row.content {
                        widget::Content::Head(referred) | widget::Content::Member(referred) => {
                            referred
                        }
                        widget::Content::Gap | widget::Content::Text | widget::Content::Action => {
                            member
                        }
                    })
            }),
        }
    }

    fn on(
        self,
        name: &'static str,
        then: impl FnOnce(Self, String) -> (Self, Vec<Effect>),
    ) -> (Self, Vec<Effect>) {
        match self
            .under()
            .filter(|member| side(&self.read, member) == name)
        {
            Some(member) => then(self, member),
            None => self.told(format!("the cursor is on none of the {name}")),
        }
    }

    fn sided(self, name: &str, change: impl FnOnce(Side) -> Side) -> Self {
        if self.here.name == name {
            Self {
                here: change(self.here),
                ..self
            }
        } else {
            Self {
                there: change(self.there),
                ..self
            }
        }
    }

    fn facing(self, name: &str) -> Self {
        if self.here.name == name {
            self
        } else {
            Self {
                here: self.there,
                there: self.here,
                pane: Pane::List,
                ..self
            }
        }
    }

    fn crumbed(self, base: Set, cursor: Option<String>) -> Self {
        Self {
            pane: Pane::List,
            here: Side {
                crumbs: self
                    .here
                    .crumbs
                    .iter()
                    .cloned()
                    .chain([self.here.query.base.clone()])
                    .collect(),
                query: Query {
                    base,
                    ..self.here.query.clone()
                },
                cursor: cursor.or_else(|| self.here.cursor.clone()),
                ..self.here
            },
            ..self
        }
    }

    fn gone(self, toward: fn(Relation) -> Relation) -> (Self, Vec<Effect>) {
        match self.under() {
            None => self.told("nothing under the cursor"),
            Some(member) => {
                let name = side(&self.read, &member);
                let state = self.facing(name);
                match active(&state) {
                    Some((_, relation, _)) => {
                        let x = literal(&state.read, &member);
                        let base = Set::Union(
                            Box::new(x.clone()),
                            Box::new(Set::Image(
                                Relation::Closure(Box::new(toward(directed(
                                    &state.here,
                                    relation,
                                )))),
                                Box::new(x),
                            )),
                        );
                        (state.crumbed(base, Some(member)), Vec::new())
                    }
                    None => state.told("no relation to go in by"),
                }
            }
        }
    }

    fn live(self, then: impl FnOnce(Self) -> (Self, Vec<Effect>)) -> (Self, Vec<Effect>) {
        match self.time {
            Time::Live => then(self),
            Time::At(_) => self.told("time mode is read-only; ] steps toward live"),
        }
    }

    fn failed(self, message: String) -> (Self, Vec<Effect>) {
        (
            Self {
                message: Some(Err(message)),
                ..self
            },
            Vec::new(),
        )
    }

    fn toggled(self, text: &str) -> (Self, Vec<Effect>) {
        match text
            .parse::<Set>()
            .map_err(|error| error.to_string())
            .and_then(|term| {
                query((self.here.read)(&self.read), &Term::Set(term.clone()))
                    .map(|_| term)
                    .map_err(|unknown| unknown.to_string())
            }) {
            Ok(term) => {
                let query = if terms(&self.here.query.set()).contains(&term) {
                    self.here.query.edited(|kept| *kept == term, None)
                } else {
                    self.here.query.edited(|_| false, Some(term))
                };
                self.queried(query)
            }
            Err(error) => self.failed(error),
        }
    }

    fn switched(self, step: fn(usize, usize) -> usize) -> (Self, Vec<Effect>) {
        let named_views = &self.read.basis.named_views;
        let next = named_views
            .iter()
            .position(|named_view| *named_view == self.named_view)
            .map_or(0, |at| step(at, named_views.len()))
            .checked_rem(named_views.len())
            .and_then(|at| named_views.get(at))
            .cloned();
        match next {
            Some(named_view) => {
                let time = self.time.clone();
                (
                    Self {
                        message: Some(Ok(format!("named view {named_view}"))),
                        named_view,
                        ..self
                    },
                    vec![Effect::Read(time)],
                )
            }
            None => self.told("no named view"),
        }
    }

    fn turned(self, step: fn(usize, usize) -> usize) -> (Self, Vec<Effect>) {
        let count = shapes(self.here.shapes, (self.here.read)(&self.read)).len();
        let cursor = screen(&self).member().or_else(|| self.here.cursor.clone());
        (
            Self {
                here: Side {
                    relation: step(self.here.relation, count)
                        .checked_rem(count)
                        .unwrap_or(0),
                    cursor,
                    ..self.here
                },
                ..self
            },
            Vec::new(),
        )
    }

    fn chosen(&self) -> Vec<String> {
        let chosen = current(&self.read.view, &self.focused);
        let focused: Vec<String> = self
            .read
            .view
            .order
            .iter()
            .filter(|id| chosen.contains(*id))
            .cloned()
            .collect();
        if focused.is_empty() {
            self.under()
                .into_iter()
                .filter(|member| side(&self.read, member) == CLAIMS)
                .collect()
        } else {
            focused
        }
    }
}

#[derive(Debug)]
enum Drawn {
    Rows(Vec<Row>, BTreeSet<String>),
    Layers(Layers),
    Matrix(Vec<String>, Pairs),
    Columns(Vec<String>, Pairs, Pairs),
    Said(Vec<String>),
    Formula(Vec<String>, BTreeMap<String, Vec<String>>),
    Failed(String),
}

#[derive(Debug)]
struct Drawing {
    read: Rc<Read>,
    side: &'static str,
    query: Query,
    relation: usize,
    of: bool,
    rendering: usize,
    drawn: Drawn,
    placed: Pairs,
    nodes: Vec<(usize, String)>,
    columns: Vec<String>,
}

struct Screen {
    drawing: Rc<Drawing>,
    selected: Option<usize>,
    column: usize,
}

impl Screen {
    fn member(&self) -> Option<String> {
        self.selected
            .and_then(|index| self.drawing.nodes.get(index))
            .map(|(_, member)| member.clone())
    }

    fn toward(&self, toward: Toward) -> Option<(usize, usize)> {
        let stepped = |by: isize| {
            self.selected.map(|index| {
                (
                    index
                        .saturating_add_signed(by)
                        .min(self.drawing.nodes.len().saturating_sub(1)),
                    self.column,
                )
            })
        };
        let reached = |pairs: &BTreeSet<(String, String)>| {
            self.member().and_then(|member| {
                self.drawing
                    .nodes
                    .iter()
                    .position(|(_, node)| pairs.contains(&(member.clone(), node.clone())))
                    .map(|at| (at, self.column))
            })
        };
        match (&self.drawing.drawn, toward) {
            (Drawn::Layers(layers), toward) => self
                .member()
                .and_then(|member| layer::step(layers, &member, toward))
                .and_then(|member| {
                    self.drawing
                        .nodes
                        .iter()
                        .position(|(_, node)| *node == member)
                })
                .map(|at| (at, self.column)),
            (Drawn::Columns(_, below, _), Toward::Right) => reached(below),
            (Drawn::Columns(_, _, above), Toward::Left) => reached(above),
            (Drawn::Matrix(..), Toward::Right) => self.selected.zip(
                self.column
                    .checked_add(1)
                    .filter(|column| *column < self.drawing.columns.len()),
            ),
            (Drawn::Matrix(..), Toward::Left) => self.selected.zip(self.column.checked_sub(1)),
            (
                Drawn::Rows(..)
                | Drawn::Matrix(..)
                | Drawn::Columns(..)
                | Drawn::Said(_)
                | Drawn::Formula(..)
                | Drawn::Failed(_),
                Toward::Down,
            ) => stepped(1),
            (
                Drawn::Rows(..)
                | Drawn::Matrix(..)
                | Drawn::Columns(..)
                | Drawn::Said(_)
                | Drawn::Formula(..)
                | Drawn::Failed(_),
                Toward::Up,
            ) => stepped(-1),
            (
                Drawn::Rows(..) | Drawn::Said(_) | Drawn::Formula(..) | Drawn::Failed(_),
                Toward::Left | Toward::Right,
            ) => None,
        }
    }
}

fn draw(state: &State) -> Drawing {
    let view = (state.here.read)(&state.read);
    let (drawn, placed) = query(view, &state.here.query.term())
        .map_err(|unknown| unknown.to_string())
        .and_then(|order| {
            active(state)
                .zip(RENDERINGS.get(state.here.rendering))
                .ok_or_else(|| "no relation to draw".to_owned())
                .and_then(|((_, relation, _), rendering)| {
                    rendering
                        .places
                        .iter()
                        .map(|turn| {
                            let turned = turn(directed(&state.here, relation.clone()));
                            order
                                .iter()
                                .map(|member| {
                                    query(
                                        view,
                                        &Term::Set(Set::Image(
                                            turned.clone(),
                                            Box::new(Set::Literal(member.clone())),
                                        )),
                                    )
                                    .map(|reached| {
                                        reached
                                            .into_iter()
                                            .map(|to| (member.clone(), to))
                                            .collect::<Vec<_>>()
                                    })
                                })
                                .collect::<Result<Vec<_>, _>>()
                                .map(|pairs| pairs.into_iter().flatten().collect::<Pairs>())
                                .map_err(|unknown| unknown.to_string())
                        })
                        .collect::<Result<Vec<_>, _>>()
                        .map(|placed| {
                            (
                                (rendering.draw)(
                                    view,
                                    &order,
                                    &placed,
                                    &directed(&state.here, relation.clone()),
                                ),
                                placed.into_iter().flatten().collect(),
                            )
                        })
                })
        })
        .unwrap_or_else(|failed| (Drawn::Failed(failed), BTreeSet::new()));
    let nodes: Vec<(usize, String)> = match &drawn {
        Drawn::Rows(rows, _) => rows.iter().map(|row| row.claim.clone()).collect::<Vec<_>>(),
        Drawn::Layers(layers) => layers
            .placed
            .iter()
            .map(|placed| placed.claim.clone())
            .collect(),
        Drawn::Matrix(members, _)
        | Drawn::Columns(members, _, _)
        | Drawn::Said(members)
        | Drawn::Formula(members, _) => members.clone(),
        Drawn::Failed(_) => Vec::new(),
    }
    .into_iter()
    .enumerate()
    .collect();
    let columns: Vec<String> = match &drawn {
        Drawn::Matrix(_, pairs) => {
            let far: BTreeSet<&String> = pairs.iter().map(|(_, to)| to).collect();
            state
                .read
                .wide
                .order
                .iter()
                .filter(|id| far.contains(id))
                .cloned()
                .collect()
        }
        Drawn::Rows(..)
        | Drawn::Layers(_)
        | Drawn::Columns(..)
        | Drawn::Said(_)
        | Drawn::Formula(..)
        | Drawn::Failed(_) => Vec::new(),
    };
    Drawing {
        read: Rc::clone(&state.read),
        side: state.here.name,
        query: state.here.query.clone(),
        relation: state.here.relation,
        of: state.here.of,
        rendering: state.here.rendering,
        drawn,
        placed,
        nodes,
        columns,
    }
}

fn drew(state: &State) -> Rc<Drawing> {
    state
        .drawings
        .iter()
        .find(|drawing| {
            Rc::ptr_eq(&drawing.read, &state.read)
                && drawing.side == state.here.name
                && drawing.query == state.here.query
                && drawing.relation == state.here.relation
                && drawing.of == state.here.of
                && drawing.rendering == state.here.rendering
        })
        .map_or_else(|| Rc::new(draw(state)), Rc::clone)
}

const KEPT: usize = 16;

fn kept(state: &State) -> Vec<Rc<Drawing>> {
    let current = drew(state);
    std::iter::once(Rc::clone(&current))
        .chain(
            state
                .drawings
                .iter()
                .filter(|drawing| {
                    !Rc::ptr_eq(drawing, &current) && Rc::ptr_eq(&drawing.read, &state.read)
                })
                .cloned(),
        )
        .take(KEPT)
        .collect()
}

fn screen(state: &State) -> Screen {
    let drawing = drew(state);
    let nodes = &drawing.nodes;
    let pointed = |(_, member): &(usize, String)| Some(member) == state.here.cursor.as_ref();
    let selected = nodes
        .get(state.here.row)
        .filter(|node| pointed(node))
        .map(|(at, _)| *at)
        .or_else(|| nodes.iter().position(pointed))
        .or_else(|| (!nodes.is_empty()).then_some(0));
    let column = drawing
        .columns
        .iter()
        .position(|id| Some(id) == state.here.column.as_ref())
        .unwrap_or(0);
    Screen {
        drawing,
        selected,
        column,
    }
}

fn write(write: Write) -> Vec<Effect> {
    vec![Effect::Write(write), Effect::Read(Time::Live)]
}

struct Binding {
    codes: &'static [KeyCode],
    control: bool,
    shift: bool,
    label: &'static str,
    group: &'static str,
    help: &'static str,
    transition: fn(State) -> (State, Vec<Effect>),
}

const KEYS: &[Binding] = &[
    Binding {
        codes: &[KeyCode::Char('j'), KeyCode::Down],
        control: false,
        shift: false,
        label: "j ↓",
        group: "move",
        help: "next claim, row, or machine",
        transition: |state| match state.pane {
            Pane::List => state.pointed(|screen| screen.toward(Toward::Down)),
            Pane::Detail(_) => {
                state.rowed(|stops, here| stops.iter().copied().find(|at| *at > here))
            }
        },
    },
    Binding {
        codes: &[KeyCode::Char('k'), KeyCode::Up],
        control: false,
        shift: false,
        label: "k ↑",
        group: "move",
        help: "previous claim, row, or machine",
        transition: |state| match state.pane {
            Pane::List => state.pointed(|screen| screen.toward(Toward::Up)),
            Pane::Detail(_) => {
                state.rowed(|stops, here| stops.iter().copied().rev().find(|at| *at < here))
            }
        },
    },
    Binding {
        codes: &[KeyCode::Char('h'), KeyCode::Left],
        control: false,
        shift: false,
        label: "h ←",
        group: "move",
        help: "left in a rendering; out of the detail",
        transition: |state| match state.pane {
            Pane::List => state.pointed(|screen| screen.toward(Toward::Left)),
            Pane::Detail(_) => (
                State {
                    pane: Pane::List,
                    ..state
                },
                Vec::new(),
            ),
        },
    },
    Binding {
        codes: &[KeyCode::Char('l'), KeyCode::Right],
        control: false,
        shift: false,
        label: "l →",
        group: "move",
        help: "right there, else into the detail pane",
        transition: |state| match (state.pane, screen(&state).toward(Toward::Right)) {
            (Pane::List, Some(_)) => state.pointed(|screen| screen.toward(Toward::Right)),
            (Pane::List, None) => (
                State {
                    pane: Pane::Detail(0),
                    whole: false,
                    ..state
                },
                Vec::new(),
            ),
            (Pane::Detail(_), _) => (state, Vec::new()),
        },
    },
    Binding {
        codes: &[KeyCode::Char('g'), KeyCode::Home],
        control: false,
        shift: false,
        label: "g Home",
        group: "move",
        help: "first claim, row, or machine",
        transition: |state| match state.pane {
            Pane::List => state.pointed(|screen| {
                screen
                    .drawing
                    .nodes
                    .first()
                    .map(|(at, _)| (*at, screen.column))
            }),
            Pane::Detail(_) => state.rowed(|stops, _| stops.first().copied()),
        },
    },
    Binding {
        codes: &[KeyCode::Char('G'), KeyCode::End],
        control: false,
        shift: false,
        label: "G End",
        group: "move",
        help: "last claim, row, or machine",
        transition: |state| match state.pane {
            Pane::List => state.pointed(|screen| {
                screen
                    .drawing
                    .nodes
                    .last()
                    .map(|(at, _)| (*at, screen.column))
            }),
            Pane::Detail(_) => state.rowed(|stops, _| stops.last().copied()),
        },
    },
    Binding {
        codes: &[KeyCode::Enter],
        control: false,
        shift: true,
        label: "Shift-Enter",
        group: "go",
        help: "in by the other direction: what reaches it",
        transition: |state| {
            state.gone(|relation| match relation {
                Relation::Converse(inner) => *inner,
                Relation::Named(_)
                | Relation::Closure(_)
                | Relation::Union(..)
                | Relation::Intersect(_)
                | Relation::Minus(..) => Relation::Converse(Box::new(relation)),
            })
        },
    },
    Binding {
        codes: &[KeyCode::Enter],
        control: false,
        shift: false,
        label: "Enter",
        group: "go",
        help: "in: it and what it reaches; or assign to it",
        transition: |state| {
            if state.assigning.is_empty() {
                state.gone(std::convert::identity)
            } else {
                state.live(|state| {
                    state.on(MACHINES, |state, machine| {
                        let claims = state.assigning.clone();
                        (
                            State {
                                assigning: Vec::new(),
                                ..state
                            }
                            .facing(CLAIMS),
                            vec![Effect::Assign(claims, machine)],
                        )
                    })
                })
            }
        },
    },
    Binding {
        codes: &[KeyCode::Esc],
        control: false,
        shift: false,
        label: "Esc",
        group: "go",
        help: "out: of the pane, the assigning, the last in",
        transition: |state| match (
            state.pane,
            state.assigning.is_empty(),
            state.here.crumbs.split_last(),
        ) {
            (Pane::Detail(_), _, _) => (
                State {
                    pane: Pane::List,
                    ..state
                },
                Vec::new(),
            ),
            (Pane::List, false, _) => (
                State {
                    assigning: Vec::new(),
                    ..state
                }
                .facing(CLAIMS),
                Vec::new(),
            ),
            (Pane::List, true, Some((last, rest))) => {
                let (base, crumbs) = (last.clone(), rest.to_vec());
                (
                    State {
                        here: Side {
                            query: Query {
                                base,
                                ..state.here.query.clone()
                            },
                            crumbs,
                            ..state.here
                        },
                        ..state
                    },
                    Vec::new(),
                )
            }
            (Pane::List, true, None) => (state, Vec::new()),
        },
    },
    Binding {
        codes: &[KeyCode::Tab, KeyCode::BackTab],
        control: false,
        shift: false,
        label: "Tab",
        group: "dimensions",
        help: "the other side, as it was left",
        transition: |state| {
            let name = state.there.name;
            (state.facing(name), Vec::new())
        },
    },
    Binding {
        codes: &[KeyCode::Char('r')],
        control: false,
        shift: false,
        label: "r",
        group: "dimensions",
        help: "next relation",
        transition: |state| state.turned(|at, _| at + 1),
    },
    Binding {
        codes: &[KeyCode::Char('R')],
        control: false,
        shift: false,
        label: "R",
        group: "dimensions",
        help: "previous relation",
        transition: |state| state.turned(|at, count| at + count.saturating_sub(1)),
    },
    Binding {
        codes: &[KeyCode::Char('o')],
        control: false,
        shift: false,
        label: "o",
        group: "dimensions",
        help: "turn the relation: R, or R of",
        transition: |state| {
            let cursor = screen(&state)
                .member()
                .or_else(|| state.here.cursor.clone());
            (
                State {
                    here: Side {
                        of: !state.here.of,
                        cursor,
                        ..state.here
                    },
                    ..state
                },
                Vec::new(),
            )
        },
    },
    Binding {
        codes: &[KeyCode::Char('v')],
        control: false,
        shift: false,
        label: "v",
        group: "dimensions",
        help: "next rendering",
        transition: |state| state.rendered(|at, _| at + 1),
    },
    Binding {
        codes: &[KeyCode::Char('V')],
        control: false,
        shift: false,
        label: "V",
        group: "dimensions",
        help: "previous rendering",
        transition: |state| state.rendered(|at, count| at + count.saturating_sub(1)),
    },
    Binding {
        codes: &[KeyCode::Char('n')],
        control: false,
        shift: false,
        label: "n",
        group: "dimensions",
        help: "narrow to a named set or widen; empty clears",
        transition: |state| state.prompted(Purpose::Narrow, String::new()),
    },
    Binding {
        codes: &[KeyCode::Char(',')],
        control: false,
        shift: false,
        label: ",",
        group: "dimensions",
        help: "previous named view: other machines and keys",
        transition: |state| state.switched(|at, count| at + count.saturating_sub(1)),
    },
    Binding {
        codes: &[KeyCode::Char('.')],
        control: false,
        shift: false,
        label: ".",
        group: "dimensions",
        help: "next named view: other machines and keys",
        transition: |state| state.switched(|at, _| at + 1),
    },
    Binding {
        codes: &[KeyCode::Char('[')],
        control: false,
        shift: false,
        label: "[",
        group: "dimensions",
        help: "time: one action earlier",
        transition: |state| {
            let here = match &state.time {
                Time::Live => state.actions.len().checked_sub(1),
                Time::At(action) => state.actions.iter().position(|id| id == action),
            };
            match here
                .and_then(|at| at.checked_sub(1))
                .and_then(|at| state.actions.get(at))
            {
                Some(action) => {
                    let time = Time::At(action.clone());
                    (
                        State {
                            time: time.clone(),
                            ..state
                        },
                        vec![Effect::Read(time)],
                    )
                }
                None if state.actions.is_empty() => state.told("the log is empty"),
                None => state.told("the first action"),
            }
        },
    },
    Binding {
        codes: &[KeyCode::Char(']')],
        control: false,
        shift: false,
        label: "]",
        group: "dimensions",
        help: "time: one action later, up to live",
        transition: |state| match &state.time {
            Time::Live => state.told("live"),
            Time::At(action) => {
                let next = state
                    .actions
                    .iter()
                    .position(|id| id == action)
                    .and_then(|at| state.actions.get(at + 1))
                    .filter(|later| Some(*later) != state.actions.last())
                    .map_or(Time::Live, |later| Time::At(later.clone()));
                (
                    State {
                        time: next.clone(),
                        ..state
                    },
                    vec![Effect::Read(next)],
                )
            }
        },
    },
    Binding {
        codes: &[KeyCode::Char(':')],
        control: false,
        shift: false,
        label: ":",
        group: "query",
        help: "type a query",
        transition: |state| {
            let text = state.here.query.term().to_string();
            state.prompted(Purpose::Query, text)
        },
    },
    Binding {
        codes: &[KeyCode::Char('/')],
        control: false,
        shift: false,
        label: "/",
        group: "query",
        help: "search: (match \"text\"); empty clears",
        transition: |state| {
            let text = terms(&state.here.query.set())
                .into_iter()
                .find_map(|term| {
                    if let Set::Match(text) = term {
                        Some(text)
                    } else {
                        None
                    }
                })
                .unwrap_or_default();
            state.prompted(Purpose::Search, text)
        },
    },
    Binding {
        codes: &[KeyCode::Char(' ')],
        control: false,
        shift: false,
        label: "Space",
        group: "focus",
        help: "focus or unfocus the claim or machine",
        transition: |state| match state.under() {
            Some(x) => {
                let focused = &state.focused ^ &BTreeSet::from([x]);
                (
                    State {
                        read: Rc::new(self::focused(
                            Rc::unwrap_or_clone(state.read),
                            &state.focus,
                            &focused,
                        )),
                        focused,
                        ..state
                    },
                    Vec::new(),
                )
            }
            None => state.told("nothing under the cursor"),
        },
    },
    Binding {
        codes: &[KeyCode::Char('C')],
        control: false,
        shift: false,
        label: "C",
        group: "write",
        help: "new claim, on its own",
        transition: |state| state.live(|state| state.prompted(Purpose::Claim, String::new())),
    },
    Binding {
        codes: &[KeyCode::Char('E')],
        control: false,
        shift: false,
        label: "E",
        group: "write",
        help: "revise this claim with a claim in the store",
        transition: |state| {
            state.live(|state| {
                state.on(CLAIMS, |state, x| {
                    state.prompted(Purpose::Revise { claim: x }, String::new())
                })
            })
        },
    },
    Binding {
        codes: &[KeyCode::Char('M')],
        control: false,
        shift: false,
        label: "M",
        group: "write",
        help: "assign the focused claims, else this one",
        transition: |state| {
            state.live(|state| {
                let assigning = state.chosen();
                if assigning.is_empty() {
                    state.told("the cursor is on none of the claims")
                } else {
                    (State { assigning, ..state }.facing(MACHINES), Vec::new())
                }
            })
        },
    },
    Binding {
        codes: &[KeyCode::Char('A')],
        control: false,
        shift: false,
        label: "A",
        group: "write",
        help: "prove the claim yourself",
        transition: |state| {
            state.live(|state| {
                state.on(CLAIMS, |state, x| match state.run() {
                    Run::Idle => (state, vec![Effect::Prove(x)]),
                    Run::Working | Run::Asking => state.told("a run is working already"),
                })
            })
        },
    },
    Binding {
        codes: &[KeyCode::Char('W')],
        control: false,
        shift: false,
        label: "W",
        group: "write",
        help: "work the claims on screen",
        transition: |state| {
            state.live(|state| {
                match query((state.here.read)(&state.read), &state.here.query.term()).map(
                    |members| {
                        members
                            .into_iter()
                            .filter(|member| side(&state.read, member) == CLAIMS)
                            .collect::<Vec<_>>()
                    },
                ) {
                    Ok(_) if state.run() != Run::Idle => state.told("a run is working already"),
                    Ok(claims) if claims.is_empty() => state.told("no claims on screen"),
                    Ok(claims) => (state, vec![Effect::Work(claims)]),
                    Err(unknown) => state.failed(unknown.to_string()),
                }
            })
        },
    },
    Binding {
        codes: &[KeyCode::Char('T')],
        control: false,
        shift: false,
        label: "T",
        group: "write",
        help: "trust the machine in the named view, or distrust it",
        transition: |state| {
            state.live(|state| {
                state.on(MACHINES, |state, machine| {
                    let effect = if state.read.view.machines.contains(&machine) {
                        Effect::Distrust(machine)
                    } else {
                        Effect::Trust(vec![machine])
                    };
                    (state, vec![effect])
                })
            })
        },
    },
    Binding {
        codes: &[KeyCode::Char('P')],
        control: false,
        shift: false,
        label: "P",
        group: "write",
        help: "a machine's file by path: assign, else trust",
        transition: |state| {
            state.live(
                |state| match (state.here.name == MACHINES, state.assigning.is_empty()) {
                    (true, false) => state.prompted(Purpose::Assign, String::new()),
                    (true, true) => state.prompted(Purpose::Trust, String::new()),
                    (false, _) => state
                        .told("P takes a machine's file among the machines: Shift-Tab goes there"),
                },
            )
        },
    },
    Binding {
        codes: &[KeyCode::Char('z')],
        control: false,
        shift: false,
        label: "z",
        group: "screen",
        help: "the rendering across the whole width, or beside the detail",
        transition: |state| {
            (
                State {
                    whole: !state.whole,
                    pane: Pane::List,
                    ..state
                },
                Vec::new(),
            )
        },
    },
    Binding {
        codes: &[KeyCode::Char('?')],
        control: false,
        shift: false,
        label: "?",
        group: "screen",
        help: "the keys, or the screen without them",
        transition: |state| {
            (
                State {
                    help: !state.help,
                    ..state
                },
                Vec::new(),
            )
        },
    },
    Binding {
        codes: &[KeyCode::Char('q')],
        control: false,
        shift: false,
        label: "q",
        group: "screen",
        help: "quit",
        transition: |state| (state, vec![Effect::Quit]),
    },
    Binding {
        codes: &[KeyCode::Char('c')],
        control: true,
        shift: false,
        label: "Ctrl-C",
        group: "screen",
        help: "quit",
        transition: |state| (state, vec![Effect::Quit]),
    },
];

pub fn update(state: State, input: Input) -> (State, Vec<Effect>) {
    let (state, effects) = match input {
        Input::Tick => {
            let time = state.time.clone();
            (state, vec![Effect::Read(time)])
        }
        Input::Read(read) => {
            let live = state.time == Time::Live;
            (
                State {
                    last: if live {
                        read.view.actions.last().map(|action| action.id.clone())
                    } else {
                        state.last.clone()
                    },
                    actions: if live {
                        read.view
                            .actions
                            .iter()
                            .map(|action| action.id.clone())
                            .collect()
                    } else {
                        state.actions.clone()
                    },
                    read: Rc::new(focused(*read, &state.focus, &state.focused)),
                    ..state
                },
                Vec::new(),
            )
        }
        Input::Created(claim) => (
            state
                .sided(CLAIMS, |side| Side {
                    cursor: Some(claim),
                    ..side
                })
                .facing(CLAIMS),
            Vec::new(),
        ),
        Input::Told(message) => (
            State {
                message: Some(Ok(message)),
                ..state
            },
            vec![Effect::Read(Time::Live)],
        ),
        Input::Machine(machine, message) => (
            State {
                message: Some(Ok(message)),
                ..state
            }
            .sided(MACHINES, |side| Side {
                cursor: Some(machine),
                ..side
            }),
            vec![Effect::Read(Time::Live)],
        ),
        Input::Failed(message) => state.failed(message),
        Input::Started(claims) => (
            State {
                trace: format!(
                    "{}work {}\n",
                    state.trace,
                    claims
                        .iter()
                        .map(|claim| crate::label(&state.read.view, claim))
                        .collect::<Vec<_>>()
                        .join(" ")
                ),
                running: true,
                message: Some(Ok("working".to_owned())),
                ..state
            },
            Vec::new(),
        ),
        Input::Trace(text) => (
            State {
                trace: state
                    .trace
                    .chars()
                    .chain(text.chars().filter(|c| *c == '\n' || !c.is_control()))
                    .collect(),
                ..state
            },
            Vec::new(),
        ),
        Input::Worked(ended) => (
            State {
                trace: format!("{}\n", state.trace.trim_end()),
                running: false,
                message: Some(ended),
                ..state
            },
            vec![Effect::Read(Time::Live)],
        ),
        Input::Key(key) => {
            let state = State {
                shift: match (
                    matches!(
                        key.code,
                        KeyCode::Modifier(ModifierKeyCode::LeftShift | ModifierKeyCode::RightShift)
                    ),
                    key.kind,
                    state.shift,
                ) {
                    (true, KeyEventKind::Press | KeyEventKind::Repeat, _) => Shift::Held,
                    (true, KeyEventKind::Release, _)
                    | (false, KeyEventKind::Release, Shift::Unreported) => Shift::Released,
                    (_, _, shift) => shift,
                },
                ..state
            };
            let control = key.modifiers.contains(KeyModifiers::CONTROL);
            match (key.kind, state.mode.clone()) {
                (KeyEventKind::Release, _) => (state, Vec::new()),
                (KeyEventKind::Press | KeyEventKind::Repeat, Mode::Normal)
                    if state.run() == Run::Asking =>
                {
                    let answer = match key.code {
                        KeyCode::Char('y') => vec![Effect::Answer("yes".to_owned())],
                        KeyCode::Char('n') => vec![Effect::Answer("no".to_owned())],
                        KeyCode::Esc => vec![Effect::Answer(String::new())],
                        _other => Vec::new(),
                    };
                    (state, answer)
                }
                (KeyEventKind::Press | KeyEventKind::Repeat, Mode::Normal) => {
                    match KEYS.iter().find(|entry| {
                        entry.control == control
                            && entry.codes.contains(&key.code)
                            && (!entry.shift || key.modifiers.contains(KeyModifiers::SHIFT))
                    }) {
                        Some(entry) => (entry.transition)(State {
                            message: None,
                            ..state
                        }),
                        None => (state, Vec::new()),
                    }
                }
                (KeyEventKind::Press | KeyEventKind::Repeat, Mode::Prompt(prompt)) => {
                    let edited = |state: State, text: String| {
                        (
                            State {
                                mode: Mode::Prompt(Prompt {
                                    text,
                                    error: None,
                                    ..prompt.clone()
                                }),
                                ..state
                            },
                            Vec::new(),
                        )
                    };
                    let normal = State {
                        mode: Mode::Normal,
                        ..state.clone()
                    };
                    let text = prompt.text.trim().to_owned();
                    let searched = |state: State, text: Option<String>| {
                        let query = state
                            .here
                            .query
                            .edited(|term| matches!(term, Set::Match(_)), text.map(Set::Match));
                        state.queried(query)
                    };
                    match (key.code, control, text.is_empty(), prompt.purpose.clone()) {
                        (KeyCode::Enter, _, true, Purpose::Search) => searched(normal, None),
                        (KeyCode::Enter, _, true, Purpose::Narrow) => {
                            let query = Query {
                                narrow: Vec::new(),
                                ..normal.here.query.clone()
                            };
                            normal.queried(query)
                        }
                        (KeyCode::Esc, _, _, _)
                        | (KeyCode::Char('c'), true, _, _)
                        | (KeyCode::Enter, _, true, _) => (normal, Vec::new()),
                        (KeyCode::Backspace, _, _, _) => {
                            let kept = prompt.text.chars().count().saturating_sub(1);
                            edited(state, prompt.text.chars().take(kept).collect())
                        }
                        (KeyCode::Char('u'), true, _, _) => edited(state, String::new()),
                        (KeyCode::Char(c), false, _, _) => {
                            edited(state, format!("{}{c}", prompt.text))
                        }
                        (KeyCode::Enter, _, false, Purpose::Query) => match text
                            .parse::<Term>()
                            .map_err(|error| error.to_string())
                            .and_then(|term| {
                                query((normal.here.read)(&normal.read), &term)
                                    .map(|_| term)
                                    .map_err(|unknown| unknown.to_string())
                            }) {
                            Ok(term) => {
                                let (base, sort) = match term {
                                    Term::Set(set) => (set, None),
                                    Term::Sort(key, set) => (set, Some(key)),
                                };
                                normal.queried(Query {
                                    base,
                                    narrow: Vec::new(),
                                    sort,
                                })
                            }
                            Err(error) => (
                                State {
                                    mode: Mode::Prompt(Prompt {
                                        error: Some(error),
                                        ..prompt
                                    }),
                                    ..state
                                },
                                Vec::new(),
                            ),
                        },
                        (KeyCode::Enter, _, false, Purpose::Search) => searched(normal, Some(text)),
                        (KeyCode::Enter, _, false, Purpose::Narrow) => {
                            let named: Vec<String> = (normal.here.read)(&normal.read)
                                .sets
                                .keys()
                                .filter(|name| name.starts_with(&text))
                                .cloned()
                                .collect();
                            match <[String; 1]>::try_from(named) {
                                Ok([name]) => normal.toggled(&name),
                                Err(_) => normal.toggled(&text),
                            }
                        }
                        (KeyCode::Enter, _, false, Purpose::Claim) => {
                            (normal, write(Write::Claim(text)))
                        }
                        (KeyCode::Enter, _, false, Purpose::Revise { claim }) => (
                            normal,
                            write(Write::Revise {
                                of: claim,
                                revision: text,
                            }),
                        ),
                        (KeyCode::Enter, _, false, Purpose::Assign) => {
                            let claims = normal.assigning.clone();
                            (
                                State {
                                    assigning: Vec::new(),
                                    ..normal
                                }
                                .facing(CLAIMS),
                                vec![Effect::Assign(claims, text)],
                            )
                        }
                        (KeyCode::Enter, _, false, Purpose::Trust) => (
                            normal,
                            vec![Effect::Trust(
                                text.split_whitespace().map(str::to_owned).collect(),
                            )],
                        ),
                        (_other, _, _, _) => (state, Vec::new()),
                    }
                }
            }
        }
    };
    let drawings = kept(&state);
    (State { drawings, ..state }, effects)
}
