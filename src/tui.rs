pub mod draw;
pub mod layer;
mod main;
pub mod shell;
mod view;

use draw::{Drawing, Row};
use layer::{Layers, Toward};
pub use main::main;
use praxis_core::{Name, Reconciliation, Relation, Set, Term, query};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers, ModifierKeyCode};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug)]
pub struct Read {
    pub reconciliation: Reconciliation,
    pub tags: Vec<String>,
    pub wide: Reconciliation,
    pub person: Option<String>,
}

fn stated(reconciliation: &Reconciliation, claim: &str) -> String {
    reconciliation
        .claims
        .get(claim)
        .map_or_else(String::new, |entry| {
            let premises = reconciliation
                .order
                .iter()
                .filter(|id| entry.premises.contains(*id))
                .map(|id| crate::label(reconciliation, id))
                .collect::<Vec<_>>()
                .join(", ");
            match (entry.premises.is_empty(), &entry.conclusion) {
                (true, _) => String::from_utf8_lossy(&entry.statement).into_owned(),
                (false, Some(conclusion)) => {
                    format!(
                        "{{{premises}}} ⇒ {}",
                        crate::label(reconciliation, conclusion)
                    )
                }
                (false, None) => format!("{{{premises}}}, no conclusion"),
            }
        })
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
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Effect {
    Read(Time),
    Write(Write),
    Assign(Vec<String>, String),
    Work(Vec<String>),
    Trust(Vec<String>),
    Distrust(String),
    Judge(String),
    Quit,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Write {
    Claim(String),
    Revise { of: String, statement: String },
}

#[derive(Clone, Copy, Debug)]
enum Way {
    Down,
    Up,
}

struct Shape {
    name: &'static str,
    way: Way,
    drawing: Drawing,
    forward: &'static str,
    backward: &'static str,
}

const SHAPES: [Shape; 2] = [
    Shape {
        name: "conclusion",
        way: Way::Up,
        drawing: Drawing::Tree,
        forward: "conclusion",
        backward: "concluded by",
    },
    Shape {
        name: "premise",
        way: Way::Down,
        drawing: Drawing::Layers,
        forward: "premises",
        backward: "premise of",
    },
];

fn shapes(reconciliation: &Reconciliation) -> Vec<(Name, &'static Shape)> {
    SHAPES
        .iter()
        .filter(|shape| reconciliation.relation(shape.name).is_some())
        .filter_map(|shape| shape.name.parse::<Name>().ok().map(|name| (name, shape)))
        .collect()
}

fn active(state: &State) -> Option<(usize, Name, &'static Shape)> {
    let shapes = shapes(&state.read.reconciliation);
    state.relation.checked_rem(shapes.len()).and_then(|index| {
        shapes
            .get(index)
            .map(|(name, shape)| (index, name.clone(), *shape))
    })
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
    Machines,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shift {
    Unreported,
    Released,
    Held,
}

#[derive(Clone, Debug)]
pub struct State {
    read: Read,
    store: String,
    focus: Name,
    focused: BTreeSet<String>,
    last: Option<String>,
    tag: String,
    actions: Vec<String>,
    query: Query,
    crumbs: Vec<Set>,
    relation: usize,
    cursor: Option<String>,
    machine: Option<String>,
    assigning: Vec<String>,
    pane: Pane,
    help: bool,
    shift: Shift,
    time: Time,
    mode: Mode,
    message: Option<Result<String, String>>,
    tick: usize,
}

fn current(reconciliation: &Reconciliation, ids: &BTreeSet<String>) -> BTreeSet<String> {
    reconciliation
        .sets
        .get("current")
        .map_or_else(BTreeSet::new, |current| current & ids)
}

fn focused(read: Read, focus: &Name, focused: &BTreeSet<String>) -> Read {
    Read {
        reconciliation: Reconciliation {
            sets: read
                .reconciliation
                .sets
                .clone()
                .into_iter()
                .chain([(focus.to_string(), current(&read.reconciliation, focused))])
                .collect(),
            ..read.reconciliation
        },
        ..read
    }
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

fn machine_under(state: &State) -> Option<(usize, String)> {
    let machines = machines(&state.read);
    state
        .machine
        .as_ref()
        .and_then(|machine| machines.iter().position(|id| id == machine))
        .or_else(|| (!machines.is_empty()).then_some(0))
        .and_then(|at| machines.get(at).map(|machine| (at, machine.clone())))
}

impl State {
    pub fn new(read: Read, focus: Name, store: String, tag: String) -> Self {
        Self {
            last: read
                .reconciliation
                .actions
                .last()
                .map(|action| action.id.clone()),
            tag,
            actions: read
                .reconciliation
                .actions
                .iter()
                .map(|action| action.id.clone())
                .collect(),
            message: None,
            read: focused(read, &focus, &BTreeSet::new()),
            store,
            focus,
            focused: BTreeSet::new(),
            query: Query {
                base: "current".parse().unwrap_or(Set::All),
                narrow: Vec::new(),
                sort: None,
            },
            crumbs: Vec::new(),
            relation: 0,
            cursor: None,
            machine: None,
            assigning: Vec::new(),
            pane: Pane::List,
            help: false,
            shift: Shift::Unreported,
            time: Time::Live,
            mode: Mode::Normal,
            tick: 0,
        }
    }

    pub fn last(&self) -> Option<&str> {
        self.last.as_deref()
    }

    pub fn tag(&self) -> &str {
        &self.tag
    }

    pub fn reconciliation(&self) -> &Reconciliation {
        &self.read.reconciliation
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
        (Self { query, ..self }, Vec::new())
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
            .claim()
            .map_or_else(Vec::new, |claim| view::detail(&self, &claim));
        let stops: Vec<usize> = rows
            .iter()
            .enumerate()
            .filter(|(_, row)| !matches!(row.kind, view::Kind::Gap))
            .map(|(at, _)| at)
            .collect();
        let pane = match self.pane {
            Pane::Detail(row) => view::stop(&rows, row).map_or(Pane::Detail(row), |here| {
                Pane::Detail(pick(&stops, here).unwrap_or(here))
            }),
            Pane::List => Pane::List,
            Pane::Machines => Pane::Machines,
        };
        (Self { pane, ..self }, Vec::new())
    }

    fn pointed(self, pick: fn(&Screen) -> Option<String>) -> (Self, Vec<Effect>) {
        let cursor = pick(&screen(&self)).or_else(|| self.cursor.clone());
        (Self { cursor, ..self }, Vec::new())
    }

    fn on_claim(
        self,
        then: impl FnOnce(Self, String) -> (Self, Vec<Effect>),
    ) -> (Self, Vec<Effect>) {
        match screen(&self).claim() {
            Some(claim) => then(self, claim),
            None => self.told("no claim under the cursor"),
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
                query(&self.read.reconciliation, &Term::Set(term.clone()))
                    .map(|_| term)
                    .map_err(|unknown| unknown.to_string())
            }) {
            Ok(term) => {
                let query = if terms(&self.query.set()).contains(&term) {
                    self.query.edited(|kept| *kept == term, None)
                } else {
                    self.query.edited(|_| false, Some(term))
                };
                self.queried(query)
            }
            Err(error) => self.failed(error),
        }
    }

    fn stepped(self, pick: fn(usize, usize) -> usize) -> (Self, Vec<Effect>) {
        let machines = machines(&self.read);
        let here = machine_under(&self).map_or(0, |(at, _)| at);
        let machine = machines
            .get(pick(here, machines.len()))
            .cloned()
            .or_else(|| self.machine.clone());
        (Self { machine, ..self }, Vec::new())
    }

    fn chosen(&self) -> Vec<String> {
        let chosen = current(&self.read.reconciliation, &self.focused);
        let focused: Vec<String> = self
            .read
            .reconciliation
            .order
            .iter()
            .filter(|id| chosen.contains(*id))
            .cloned()
            .collect();
        if focused.is_empty() {
            screen(self).claim().into_iter().collect()
        } else {
            focused
        }
    }
}

enum Drawn {
    Rows(Vec<Row>),
    Layers(Layers),
    Failed(String),
}

struct Screen {
    drawn: Drawn,
    nodes: Vec<(usize, String)>,
    selected: Option<usize>,
}

impl Screen {
    fn claim(&self) -> Option<String> {
        self.selected
            .and_then(|index| self.nodes.get(index))
            .map(|(_, claim)| claim.clone())
    }

    fn toward(&self, toward: Toward) -> Option<String> {
        match &self.drawn {
            Drawn::Layers(layers) => self
                .claim()
                .and_then(|claim| layer::step(layers, &claim, toward)),
            Drawn::Rows(_) | Drawn::Failed(_) => match toward {
                Toward::Down => Some(1),
                Toward::Up => Some(-1),
                Toward::Left | Toward::Right => None,
            }
            .zip(self.selected)
            .map(|(by, index)| {
                index
                    .saturating_add_signed(by)
                    .min(self.nodes.len().saturating_sub(1))
            })
            .and_then(|index| self.nodes.get(index))
            .map(|(_, claim)| claim.clone()),
        }
    }
}

fn screen(state: &State) -> Screen {
    let drawn = query(&state.read.reconciliation, &state.query.term())
        .map_err(|unknown| unknown.to_string())
        .and_then(|order| {
            active(state)
                .ok_or_else(|| "no relation to draw".to_owned())
                .map(|(_, name, shape)| {
                    let pairs = state
                        .read
                        .reconciliation
                        .relation(&name.to_string())
                        .cloned()
                        .unwrap_or_default();
                    let edges = match shape.way {
                        Way::Down => pairs,
                        Way::Up => pairs.into_iter().map(|(a, b)| (b, a)).collect(),
                    };
                    match shape.drawing {
                        Drawing::Tree => Drawn::Rows(draw::rows(&order, &edges)),
                        Drawing::Layers => {
                            let reconciliation = &state.read.reconciliation;
                            let ids: BTreeMap<String, &String> = order
                                .iter()
                                .map(|claim| (crate::label(reconciliation, claim), claim))
                                .collect();
                            let labels: Vec<String> = order
                                .iter()
                                .map(|claim| crate::label(reconciliation, claim))
                                .collect();
                            let layers = layer::layout(
                                &labels,
                                &edges
                                    .iter()
                                    .map(|(a, b)| {
                                        (
                                            crate::label(reconciliation, a),
                                            crate::label(reconciliation, b),
                                        )
                                    })
                                    .collect(),
                            );
                            Drawn::Layers(Layers {
                                placed: layers
                                    .placed
                                    .into_iter()
                                    .map(|placed| layer::Placed {
                                        claim: ids.get(&placed.claim).map_or_else(
                                            || placed.claim.clone(),
                                            |id| (*id).clone(),
                                        ),
                                        ..placed
                                    })
                                    .collect(),
                                lines: layers.lines,
                            })
                        }
                    }
                })
        })
        .unwrap_or_else(Drawn::Failed);
    let nodes: Vec<(usize, String)> = match &drawn {
        Drawn::Rows(rows) => rows.iter().map(|row| row.claim.clone()).collect::<Vec<_>>(),
        Drawn::Layers(layers) => layers
            .placed
            .iter()
            .map(|placed| placed.claim.clone())
            .collect(),
        Drawn::Failed(_) => Vec::new(),
    }
    .into_iter()
    .enumerate()
    .collect();
    let selected = nodes
        .iter()
        .position(|(_, claim)| Some(claim) == state.cursor.as_ref())
        .or_else(|| (!nodes.is_empty()).then_some(0));
    Screen {
        drawn,
        nodes,
        selected,
    }
}

fn write(write: Write) -> Vec<Effect> {
    vec![Effect::Write(write), Effect::Read(Time::Live)]
}

struct Binding {
    codes: &'static [KeyCode],
    control: bool,
    label: &'static str,
    help: &'static str,
    act: fn(State) -> (State, Vec<Effect>),
}

const KEYS: &[Binding] = &[
    Binding {
        codes: &[KeyCode::Char('j'), KeyCode::Down],
        control: false,
        label: "j ↓",
        help: "next claim, row, or machine; in layers, level down",
        act: |state| match state.pane {
            Pane::List => state.pointed(|screen| screen.toward(Toward::Down)),
            Pane::Detail(_) => {
                state.rowed(|stops, here| stops.iter().copied().find(|at| *at > here))
            }
            Pane::Machines => state.stepped(|here, count| (here + 1).min(count.saturating_sub(1))),
        },
    },
    Binding {
        codes: &[KeyCode::Char('k'), KeyCode::Up],
        control: false,
        label: "k ↑",
        help: "previous claim, row, or machine; in layers, level up",
        act: |state| match state.pane {
            Pane::List => state.pointed(|screen| screen.toward(Toward::Up)),
            Pane::Detail(_) => {
                state.rowed(|stops, here| stops.iter().copied().rev().find(|at| *at < here))
            }
            Pane::Machines => state.stepped(|here, _| here.saturating_sub(1)),
        },
    },
    Binding {
        codes: &[KeyCode::Char('h'), KeyCode::Left],
        control: false,
        label: "h ←",
        help: "in layers, left in the level",
        act: |state| state.pointed(|screen| screen.toward(Toward::Left)),
    },
    Binding {
        codes: &[KeyCode::Char('l'), KeyCode::Right],
        control: false,
        label: "l →",
        help: "in layers, right in the level",
        act: |state| state.pointed(|screen| screen.toward(Toward::Right)),
    },
    Binding {
        codes: &[KeyCode::Char('g'), KeyCode::Home],
        control: false,
        label: "g Home",
        help: "first claim, row, or machine",
        act: |state| match state.pane {
            Pane::List => state.pointed(|screen| screen.nodes.first().map(|(_, c)| c.clone())),
            Pane::Detail(_) => state.rowed(|stops, _| stops.first().copied()),
            Pane::Machines => state.stepped(|_, _| 0),
        },
    },
    Binding {
        codes: &[KeyCode::Char('G'), KeyCode::End],
        control: false,
        label: "G End",
        help: "last claim, row, or machine",
        act: |state| match state.pane {
            Pane::List => state.pointed(|screen| screen.nodes.last().map(|(_, c)| c.clone())),
            Pane::Detail(_) => state.rowed(|stops, _| stops.last().copied()),
            Pane::Machines => state.stepped(|_, count| count.saturating_sub(1)),
        },
    },
    Binding {
        codes: &[KeyCode::Tab],
        control: false,
        label: "Tab",
        help: "next relation",
        act: |state| {
            let count = shapes(&state.read.reconciliation).len();
            (
                State {
                    relation: (state.relation + 1).checked_rem(count).unwrap_or(0),
                    ..state
                },
                Vec::new(),
            )
        },
    },
    Binding {
        codes: &[KeyCode::BackTab],
        control: false,
        label: "Shift-Tab",
        help: "previous relation",
        act: |state| {
            let count = shapes(&state.read.reconciliation).len();
            (
                State {
                    relation: (state.relation + count.saturating_sub(1))
                        .checked_rem(count)
                        .unwrap_or(0),
                    ..state
                },
                Vec::new(),
            )
        },
    },
    Binding {
        codes: &[KeyCode::Enter],
        control: false,
        label: "Enter",
        help: "into the detail pane's rows; in the machines, assign to the machine",
        act: |state| match state.pane {
            Pane::Machines => {
                state.live(
                    |state| match (machine_under(&state), state.assigning.is_empty()) {
                        (None, _) => state.told("no machine under the cursor"),
                        (Some(_), true) => {
                            state.told("no claim to assign: M on a claim picks here")
                        }
                        (Some((_, machine)), false) => {
                            let claims = state.assigning.clone();
                            (
                                State {
                                    pane: Pane::List,
                                    assigning: Vec::new(),
                                    machine: Some(machine.clone()),
                                    ..state
                                },
                                vec![Effect::Assign(claims, machine)],
                            )
                        }
                    },
                )
            }
            Pane::List | Pane::Detail(_) => state.on_claim(|state, _| {
                (
                    State {
                        pane: match state.pane {
                            Pane::Detail(row) => Pane::Detail(row),
                            Pane::List | Pane::Machines => Pane::Detail(0),
                        },
                        ..state
                    },
                    Vec::new(),
                )
            }),
        },
    },
    Binding {
        codes: &[KeyCode::Char('>')],
        control: false,
        label: ">",
        help: "in: the claim and everything below it",
        act: |state| {
            state.on_claim(|state, x| match active(&state) {
                Some((_, name, shape)) => {
                    let named = Relation::Named(name);
                    let down = match shape.way {
                        Way::Down => named,
                        Way::Up => Relation::Converse(Box::new(named)),
                    };
                    let x = crate::label(&state.read.reconciliation, &x);
                    let base = Set::Union(
                        Box::new(Set::Literal(x.clone())),
                        Box::new(Set::Image(
                            Relation::Closure(Box::new(down)),
                            Box::new(Set::Literal(x)),
                        )),
                    );
                    (
                        State {
                            crumbs: state
                                .crumbs
                                .iter()
                                .cloned()
                                .chain([state.query.base.clone()])
                                .collect(),
                            query: Query {
                                base,
                                ..state.query.clone()
                            },
                            ..state
                        },
                        Vec::new(),
                    )
                }
                None => state.told("no relation to go in by"),
            })
        },
    },
    Binding {
        codes: &[KeyCode::Esc],
        control: false,
        label: "Esc",
        help: "out of the pane, else of the last >",
        act: |state| match (state.pane, state.crumbs.split_last()) {
            (Pane::Detail(_) | Pane::Machines, _) => (
                State {
                    pane: Pane::List,
                    assigning: Vec::new(),
                    ..state
                },
                Vec::new(),
            ),
            (Pane::List, Some((last, rest))) => (
                State {
                    query: Query {
                        base: last.clone(),
                        ..state.query.clone()
                    },
                    crumbs: rest.to_vec(),
                    ..state
                },
                Vec::new(),
            ),
            (Pane::List, None) => (state, Vec::new()),
        },
    },
    Binding {
        codes: &[KeyCode::Char(' ')],
        control: false,
        label: "Space",
        help: "focus or unfocus the claim",
        act: |state| {
            state.on_claim(|state, x| {
                let focused = &state.focused ^ &BTreeSet::from([x]);
                (
                    State {
                        read: self::focused(state.read, &state.focus, &focused),
                        focused,
                        ..state
                    },
                    Vec::new(),
                )
            })
        },
    },
    Binding {
        codes: &[KeyCode::Char(':')],
        control: false,
        label: ":",
        help: "type a query",
        act: |state| {
            let text = state.query.term().to_string();
            state.prompted(Purpose::Query, text)
        },
    },
    Binding {
        codes: &[KeyCode::Char('/')],
        control: false,
        label: "/",
        help: "search: (match \"text\"); empty clears",
        act: |state| {
            let text = terms(&state.query.set())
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
        codes: &[KeyCode::Char('t')],
        control: false,
        label: "t",
        help: "only claims not yet accepted, or all",
        act: |state| state.toggled("(minus * accepted)"),
    },
    Binding {
        codes: &[KeyCode::Char('p')],
        control: false,
        label: "p",
        help: "only claims with an unsigned assignment, or all",
        act: |state| state.toggled("unsigned"),
    },
    Binding {
        codes: &[KeyCode::Char('i')],
        control: false,
        label: "i",
        help: "only leased claims, or all",
        act: |state| state.toggled("leased"),
    },
    Binding {
        codes: &[KeyCode::Char('f')],
        control: false,
        label: "f",
        help: "only focused claims, or all",
        act: |state| state.toggled("focus"),
    },
    Binding {
        codes: &[KeyCode::Char('e')],
        control: false,
        label: "e",
        help: "next tag: another set of machines and keys",
        act: |state| {
            let tags = &state.read.tags;
            let next = tags
                .iter()
                .position(|tag| *tag == state.tag)
                .map_or(0, |at| at + 1)
                .checked_rem(tags.len())
                .and_then(|at| tags.get(at))
                .cloned();
            match next {
                Some(tag) => {
                    let time = state.time.clone();
                    (
                        State {
                            message: Some(Ok(format!("tag {tag}"))),
                            tag,
                            ..state
                        },
                        vec![Effect::Read(time)],
                    )
                }
                None => state.told("no tag"),
            }
        },
    },
    Binding {
        codes: &[KeyCode::Char('C')],
        control: false,
        label: "C",
        help: "new claim, on its own",
        act: |state| state.live(|state| state.prompted(Purpose::Claim, String::new())),
    },
    Binding {
        codes: &[KeyCode::Char('E')],
        control: false,
        label: "E",
        help: "revise the statement",
        act: |state| {
            state.live(|state| {
                state.on_claim(|state, x| {
                    let premised = state
                        .read
                        .reconciliation
                        .claims
                        .get(&x)
                        .is_some_and(|entry| !entry.premises.is_empty());
                    if premised {
                        state.told("a claim with premises has no statement to revise")
                    } else {
                        let text = stated(&state.read.reconciliation, &x);
                        state.prompted(Purpose::Revise { claim: x }, text)
                    }
                })
            })
        },
    },
    Binding {
        codes: &[KeyCode::Char('m')],
        control: false,
        label: "m",
        help: "the machines, or back to the claims",
        act: |state| {
            (
                State {
                    pane: if state.pane == Pane::Machines {
                        Pane::List
                    } else {
                        Pane::Machines
                    },
                    assigning: Vec::new(),
                    ..state
                },
                Vec::new(),
            )
        },
    },
    Binding {
        codes: &[KeyCode::Char('M')],
        control: false,
        label: "M",
        help: "assign the focused claims, else this one: pick the machine",
        act: |state| {
            state.live(|state| {
                let assigning = state.chosen();
                if assigning.is_empty() {
                    state.told("no claim under the cursor")
                } else {
                    (
                        State {
                            pane: Pane::Machines,
                            assigning,
                            ..state
                        },
                        Vec::new(),
                    )
                }
            })
        },
    },
    Binding {
        codes: &[KeyCode::Char('T')],
        control: false,
        label: "T",
        help: "in the machines: trust the machine in the tag, or distrust it",
        act: |state| {
            state.live(|state| match (state.pane, machine_under(&state)) {
                (Pane::Machines, Some((_, machine))) => {
                    let effect = if state.read.reconciliation.machines.contains(&machine) {
                        Effect::Distrust(machine)
                    } else {
                        Effect::Trust(vec![machine])
                    };
                    (state, vec![effect])
                }
                (Pane::Machines, None) => state.told("no machine under the cursor"),
                (Pane::List | Pane::Detail(_), _) => {
                    state.told("T trusts a machine in the machines: m opens them")
                }
            })
        },
    },
    Binding {
        codes: &[KeyCode::Char('P')],
        control: false,
        label: "P",
        help: "in the machines: a machine's file by its path, to assign, else to trust",
        act: |state| {
            state.live(|state| match (state.pane, state.assigning.is_empty()) {
                (Pane::Machines, false) => state.prompted(Purpose::Assign, String::new()),
                (Pane::Machines, true) => state.prompted(Purpose::Trust, String::new()),
                (Pane::List | Pane::Detail(_), _) => {
                    state.told("P takes a machine's file in the machines: m opens them")
                }
            })
        },
    },
    Binding {
        codes: &[KeyCode::Char('W')],
        control: false,
        label: "W",
        help: "work the claims on screen: run their machines and sign the verdicts",
        act: |state| {
            state.live(
                |state| match query(&state.read.reconciliation, &state.query.term()) {
                    Ok(claims) if claims.is_empty() => state.told("no claims on screen"),
                    Ok(claims) => (
                        State {
                            message: Some(Ok("working".to_owned())),
                            ..state
                        },
                        vec![Effect::Work(claims)],
                    ),
                    Err(unknown) => state.failed(unknown.to_string()),
                },
            )
        },
    },
    Binding {
        codes: &[KeyCode::Char('A')],
        control: false,
        label: "A",
        help: "judge the claim yourself: your machine asks you, and your key signs",
        act: |state| state.live(|state| state.on_claim(|state, x| (state, vec![Effect::Judge(x)]))),
    },
    Binding {
        codes: &[KeyCode::Char('[')],
        control: false,
        label: "[",
        help: "time: one action earlier",
        act: |state| {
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
        label: "]",
        help: "time: one action later, up to live",
        act: |state| match &state.time {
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
        codes: &[KeyCode::Char('?')],
        control: false,
        label: "?",
        help: "this pane",
        act: |state| {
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
        label: "q",
        help: "quit",
        act: |state| (state, vec![Effect::Quit]),
    },
    Binding {
        codes: &[KeyCode::Char('c')],
        control: true,
        label: "Ctrl-C",
        help: "quit",
        act: |state| (state, vec![Effect::Quit]),
    },
];

pub fn update(state: State, input: Input) -> (State, Vec<Effect>) {
    match input {
        Input::Tick => {
            let time = state.time.clone();
            (
                State {
                    tick: state.tick.wrapping_add(1),
                    ..state
                },
                vec![Effect::Read(time)],
            )
        }
        Input::Read(read) => {
            let live = state.time == Time::Live;
            (
                State {
                    last: if live {
                        read.reconciliation
                            .actions
                            .last()
                            .map(|action| action.id.clone())
                    } else {
                        state.last.clone()
                    },
                    actions: if live {
                        read.reconciliation
                            .actions
                            .iter()
                            .map(|action| action.id.clone())
                            .collect()
                    } else {
                        state.actions.clone()
                    },
                    read: focused(*read, &state.focus, &state.focused),
                    ..state
                },
                Vec::new(),
            )
        }
        Input::Created(claim) => (
            State {
                cursor: Some(claim),
                ..state
            },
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
                machine: Some(machine),
                message: Some(Ok(message)),
                ..state
            },
            vec![Effect::Read(Time::Live)],
        ),
        Input::Failed(message) => state.failed(message),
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
                (KeyEventKind::Press | KeyEventKind::Repeat, Mode::Normal) => match KEYS
                    .iter()
                    .find(|entry| entry.control == control && entry.codes.contains(&key.code))
                {
                    Some(entry) => (entry.act)(State {
                        message: None,
                        ..state
                    }),
                    None => (state, Vec::new()),
                },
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
                            .query
                            .edited(|term| matches!(term, Set::Match(_)), text.map(Set::Match));
                        state.queried(query)
                    };
                    match (key.code, control, text.is_empty(), prompt.purpose.clone()) {
                        (KeyCode::Enter, _, true, Purpose::Search) => searched(normal, None),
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
                                query(&normal.read.reconciliation, &term)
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
                        (KeyCode::Enter, _, false, Purpose::Claim) => {
                            (normal, write(Write::Claim(text)))
                        }
                        (KeyCode::Enter, _, false, Purpose::Revise { claim }) => (
                            normal,
                            write(Write::Revise {
                                of: claim,
                                statement: text,
                            }),
                        ),
                        (KeyCode::Enter, _, false, Purpose::Assign) => {
                            let claims = normal.assigning.clone();
                            (
                                State {
                                    pane: Pane::List,
                                    assigning: Vec::new(),
                                    ..normal
                                },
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
    }
}
