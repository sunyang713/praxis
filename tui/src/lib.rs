//! The person's interface (PD18), over `core` alone (PD9). Every view is a
//! query (PD19), drawn in one of the graph's relations: Tab picks the
//! relation, and Shift reverses a navigation; a key that writes to the log is
//! a capital, so a lowercase key never writes (PD30). A Mealy machine: `update:
//! (State, Input) → (State, [Effect])` is pure, and so is drawing a `State`
//! (`view`); the shell (`shell`, driven by `main.rs`) feeds it keys, the
//! tick, and reads of the store, and runs the effects it returns.

pub mod draw;
pub mod layer;
pub mod shell;
mod view;

use draw::{Drawing, Row};
use layer::{Layers, Toward};
use praxis_core::query::{self, Name, Rel, Set, Structure, Term};
use praxis_core::store::{Compose, Entry, Execution, Ref, Snapshot};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers, ModifierKeyCode};
use std::collections::{BTreeMap, BTreeSet};

/// What the shell reads from the store, once per tick (PD20) and after
/// every write.
#[derive(Clone, Debug)]
pub struct Read {
    /// The graph live, or as of an event in time mode.
    pub snapshot: Snapshot,
    /// Each proved claim's proof, from the CAS.
    pub proofs: BTreeMap<String, Vec<u8>>,
    /// The whole log, live: each claim's history, and time mode's steps.
    pub log: Vec<Entry>,
    /// Every execution recorded, live: each claim's work.
    pub work: Vec<Execution>,
    /// The ids in the focus file (PD21).
    pub focus: BTreeSet<String>,
}

/// The screen shows the store live, or as of an event, read-only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Time {
    Live,
    At(i64),
}

#[derive(Clone, Debug)]
pub enum Input {
    Key(KeyEvent),
    /// The tick, with the clock's time in Unix seconds.
    Tick {
        now: i64,
    },
    Read(Read),
    /// A write created this claim.
    Created(String),
    /// A read or a write failed.
    Failed(String),
    /// A drain ended, in words: how each run ended, or why it never began.
    Ran(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Effect {
    Read(Time),
    Write(Write),
    /// Put these claims on the queue, in order (PD58): live state, no event.
    Enqueue(Vec<String>),
    /// Start `praxis work`, the drain, a process of its own (PD60); what it
    /// prints comes back as `Input::Ran`.
    Drain,
    /// Page the blob this hash names: the shell reads it, and `main` hands
    /// the terminal to `less` with it.
    Page(String),
    /// Follow this claim's live trace (PD55): `main` hands the terminal to
    /// `less`, which a thread feeds as the trace arrives.
    Follow(String),
    /// The focus file's ids, replaced.
    Focus(BTreeSet<String>),
    Quit,
}

/// What the shell hands `main` to page: bytes whole, or a claim whose live
/// trace `main` follows (P47).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Page {
    Bytes(Vec<u8>),
    Follow(String),
}

/// One event, for the shell to write through `core::store`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Write {
    Claim(String),
    Compose {
        on: String,
        plan: Compose,
    },
    Revise {
        claim: String,
        request: String,
    },
    /// `started` is when the prompt opened, in Unix seconds (PD44).
    Prove {
        claim: String,
        proof: Vec<u8>,
        started: i64,
    },
    Accept(String),
    Reject(String),
}

/// Which way a relation's stored edge `(claim, other)` runs on screen:
/// `Down` draws the claim above the other (a claim above what it depends on,
/// a version above the one it replaces), `Up` below it (a part below its
/// whole).
#[derive(Clone, Copy, Debug)]
enum Way {
    Down,
    Up,
}

/// The end of a new edge that a create gives the new claim: the edge's
/// claim, or the other it points at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum End {
    Claim,
    Other,
}

/// How the TUI draws and creates in one relation of the graph.
struct Shape {
    name: &'static str,
    way: Way,
    drawing: Drawing,
    /// `(x, y)` read from x's side, and from y's.
    forward: &'static str,
    backward: &'static str,
    /// The end the new claim takes in a create (`N`), and in the converse
    /// create (`U`).
    create: Option<End>,
    converse: Option<End>,
    plan: fn(Vec<(Ref, Ref)>) -> Compose,
}

// The graph's three relations, in Tab's order, and their creates (SPEC, TUI:
// "Create, on the cursor's claim x").
const SHAPES: [Shape; 3] = [
    Shape {
        name: "part",
        way: Way::Up,
        drawing: Drawing::Tree,
        forward: "part of",
        backward: "has part",
        create: Some(End::Claim),
        converse: Some(End::Other),
        plan: |parts| Compose {
            parts,
            ..Compose::default()
        },
    },
    Shape {
        name: "dep",
        way: Way::Down,
        drawing: Drawing::Layers,
        forward: "depends on",
        backward: "needed by",
        create: Some(End::Other),
        converse: Some(End::Claim),
        plan: |deps| Compose {
            deps,
            ..Compose::default()
        },
    },
    Shape {
        name: "supersede",
        way: Way::Down,
        drawing: Drawing::Layers,
        forward: "replaces",
        backward: "replaced by",
        create: Some(End::Claim),
        converse: None,
        plan: |supersedes| Compose {
            supersedes,
            ..Compose::default()
        },
    },
];

/// The relations the world names, each with its shape, in Tab's order.
fn shapes(world: &Structure) -> Vec<(Name, &'static Shape)> {
    SHAPES
        .iter()
        .filter_map(|shape| {
            world
                .relations
                .keys()
                .find(|name| name.to_string() == shape.name)
                .map(|name| (name.clone(), shape))
        })
        .collect()
}

// The active relation, with its index in `shapes(world)`.
fn active(state: &State) -> Option<(usize, Name, &'static Shape)> {
    let shapes = shapes(&state.world);
    state.relation.checked_rem(shapes.len()).and_then(|index| {
        shapes
            .get(index)
            .map(|(name, shape)| (index, name.clone(), *shape))
    })
}

/// The query on screen: a base, which Enter replaces and Esc restores, the
/// terms that narrow it, and a sort. Its set is one intersection of the base
/// and the narrowing, reduced (PD29); the sort, outermost, orders it (PD31)
/// and stays through every key but a typed query.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Query {
    base: Set,
    narrow: Vec<Set>,
    sort: Option<query::Key>,
}

// The terms a set intersects: an intersect's own, none for `*` (intersect's
// identity), else the set itself.
fn terms(set: &Set) -> Vec<Set> {
    match set {
        Set::All => Vec::new(),
        Set::Intersect(terms) => terms.clone(),
        Set::Claim(_)
        | Set::Named(_)
        | Set::Union(..)
        | Set::Minus(..)
        | Set::Image(..)
        | Set::Match(_) => vec![set.clone()],
    }
}

// The intersection of `terms`, reduced: each term once and no `*`; `*` for
// none, and a lone term for one.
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

    // The query without the terms `drop` picks, from the base's terms and
    // the narrowing, and then narrowed by `add`.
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
    Create {
        on: String,
        relation: usize,
        end: End,
    },
    Revise {
        claim: String,
    },
    Prove {
        claim: String,
        /// The clock when `P` opened the prompt: the work's start (PD44).
        started: i64,
    },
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

/// Where the cursor keys move (PD56): the list's cursor, or a cursor over
/// the detail pane's rows, on the row it was put on, counted from the first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pane {
    List,
    Detail(usize),
}

/// What the help pane lists (P57): every key until the terminal reports
/// Shift or a release, which only the kitty keyboard protocol does; then
/// the keys typed with Shift while it is held, and the rest while it is not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shift {
    Unreported,
    Released,
    Held,
}

#[derive(Clone, Debug)]
pub struct State {
    read: Read,
    /// The open store's folder as the bar shows it (PD53).
    store: String,
    /// The name the focus set takes in the world.
    focus: Name,
    /// The structure queries evaluate in: the graph's names and `focus`.
    world: Structure,
    query: Query,
    /// The bases Esc returns to, last on top: each the base an Enter
    /// replaced.
    crumbs: Vec<Set>,
    /// The active relation, an index into `shapes(world)`.
    relation: usize,
    cursor: Option<String>,
    pane: Pane,
    help: bool,
    shift: Shift,
    time: Time,
    mode: Mode,
    message: Option<String>,
    tick: usize,
    now: i64,
}

fn world(read: &Read, focus: &Name) -> Structure {
    let graph = query::structure(&read.snapshot, &read.proofs);
    Structure {
        sets: graph
            .sets
            .clone()
            .into_iter()
            .chain([(
                focus.clone(),
                read.focus
                    .iter()
                    .filter(|id| graph.claims.contains(id))
                    .cloned()
                    .collect(),
            )])
            .collect(),
        ..graph
    }
}

impl State {
    /// Home: `*` in `part` (SPEC, TUI), live.
    pub fn new(read: Read, focus: Name, store: String, now: i64) -> Self {
        Self {
            world: world(&read, &focus),
            read,
            store,
            focus,
            query: Query {
                base: Set::All,
                narrow: Vec::new(),
                sort: None,
            },
            crumbs: Vec::new(),
            relation: 0,
            cursor: None,
            pane: Pane::List,
            help: false,
            shift: Shift::Unreported,
            time: Time::Live,
            mode: Mode::Normal,
            message: None,
            tick: 0,
            now,
        }
    }

    fn told(self, message: impl Into<String>) -> (Self, Vec<Effect>) {
        (
            Self {
                message: Some(message.into()),
                ..self
            },
            Vec::new(),
        )
    }

    fn queried(self, query: Query) -> (Self, Vec<Effect>) {
        (Self { query, ..self }, Vec::new())
    }

    // `claims` onto the queue (PD58), then a read, which shows them queued.
    fn enqueued(self, claims: Vec<String>) -> (Self, Vec<Effect>) {
        (
            Self {
                message: Some(format!("queued {}", claims.join(" "))),
                ..self
            },
            vec![Effect::Enqueue(claims), Effect::Read(Time::Live)],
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

    // The detail pane's cursor moved to the row `pick` chooses among the rows
    // it stops at (no gaps), from the one it stands on (P48).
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
        };
        (Self { pane, ..self }, Vec::new())
    }

    fn pointed(self, pick: fn(&Screen) -> Option<String>) -> (Self, Vec<Effect>) {
        let cursor = pick(&screen(&self)).or_else(|| self.cursor.clone());
        (Self { cursor, ..self }, Vec::new())
    }

    // `then` on the cursor's claim, if one is on screen.
    fn on_claim(
        self,
        then: impl FnOnce(Self, String) -> (Self, Vec<Effect>),
    ) -> (Self, Vec<Effect>) {
        match screen(&self).claim() {
            Some(claim) => then(self, claim),
            None => self.told("no claim under the cursor"),
        }
    }

    // `then`, unless the screen is in time mode, which is read-only.
    fn live(self, then: impl FnOnce(Self) -> (Self, Vec<Effect>)) -> (Self, Vec<Effect>) {
        match self.time {
            Time::Live => then(self),
            Time::At(_) => self.told("time mode is read-only; ] steps toward live"),
        }
    }

    // The set `text` writes: on if the printed term lacks it, else off,
    // wherever it stands; refused when the world lacks a name in it.
    fn toggled(self, text: &str) -> (Self, Vec<Effect>) {
        match text
            .parse::<Set>()
            .map_err(|error| error.to_string())
            .and_then(|term| {
                query::eval(&term, &self.world)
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
            Err(error) => (
                Self {
                    message: Some(error),
                    ..self
                },
                Vec::new(),
            ),
        }
    }

    // A new claim joined to the cursor's claim in the active relation; with
    // no claim on screen, a claim on its own.
    fn created(self, hand: Hand) -> (Self, Vec<Effect>) {
        self.live(|state| match (screen(&state).claim(), active(&state)) {
            (None, _) => state.prompted(Purpose::Claim, String::new()),
            (Some(_), None) => state.told("no relation to create in"),
            (Some(x), Some((relation, _, shape))) => match match hand {
                Hand::Create => shape.create,
                Hand::Converse => shape.converse,
            } {
                Some(end) => state.prompted(
                    Purpose::Create {
                        on: x,
                        relation,
                        end,
                    },
                    String::new(),
                ),
                None => state.told(format!("{} has no converse create", shape.name)),
            },
        })
    }
}

#[derive(Clone, Copy, Debug)]
enum Hand {
    Create,
    Converse,
}

/// The query's sequence drawn in the active relation: a tree's rows, or
/// layers; or why it could not be drawn, which the screen shows.
enum Drawn {
    Rows(Vec<Row>),
    Layers(Layers),
    Failed(String),
}

/// The query's value laid out in the active relation, and where the cursor
/// stands in it.
struct Screen {
    drawn: Drawn,
    /// Each claim on screen, top to bottom, with its index in the tree's
    /// rows or among the layers' boxes.
    nodes: Vec<(usize, String)>,
    /// The cursor's index in `nodes`: the cursor's claim if it is on
    /// screen, else the first.
    selected: Option<usize>,
}

impl Screen {
    fn claim(&self) -> Option<String> {
        self.selected
            .and_then(|index| self.nodes.get(index))
            .map(|(_, claim)| claim.clone())
    }

    // The claim a motion reaches: in a tree, the next row down or up; in
    // layers, a level or a slot away (`layer::step`).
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
    let drawn = query::sequence(&state.query.term(), &state.world)
        .map_err(|unknown| unknown.to_string())
        .and_then(|order| {
            active(state)
                .ok_or_else(|| "no relation to draw".to_owned())
                .map(|(_, name, shape)| {
                    let pairs = state
                        .world
                        .relations
                        .get(&name)
                        .cloned()
                        .unwrap_or_default();
                    let edges = match shape.way {
                        Way::Down => pairs,
                        Way::Up => pairs.into_iter().map(|(a, b)| (b, a)).collect(),
                    };
                    match shape.drawing {
                        Drawing::Tree => Drawn::Rows(draw::rows(&order, &edges)),
                        Drawing::Layers => Drawn::Layers(layer::layout(&order, &edges)),
                    }
                })
        })
        .unwrap_or_else(Drawn::Failed);
    // The nodes of what was drawn; a failed drawing has none.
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

struct Key {
    codes: &'static [KeyCode],
    control: bool,
    label: &'static str,
    help: &'static str,
    act: fn(State) -> (State, Vec<Effect>),
}

// The key table: what `update` dispatches on, and what the help pane lists.
// Candidates, judged on screen (user, 2026-11-09: "we can work on the keys
// later. I just need to see it first.").
const KEYS: &[Key] = &[
    Key {
        codes: &[KeyCode::Char('j'), KeyCode::Down],
        control: false,
        label: "j ↓",
        help: "next claim or row; in layers, level down",
        act: |state| match state.pane {
            Pane::List => state.pointed(|screen| screen.toward(Toward::Down)),
            Pane::Detail(_) => {
                state.rowed(|stops, here| stops.iter().copied().find(|at| *at > here))
            }
        },
    },
    Key {
        codes: &[KeyCode::Char('k'), KeyCode::Up],
        control: false,
        label: "k ↑",
        help: "previous claim or row; in layers, level up",
        act: |state| match state.pane {
            Pane::List => state.pointed(|screen| screen.toward(Toward::Up)),
            Pane::Detail(_) => {
                state.rowed(|stops, here| stops.iter().copied().rev().find(|at| *at < here))
            }
        },
    },
    Key {
        codes: &[KeyCode::Char('h'), KeyCode::Left],
        control: false,
        label: "h ←",
        help: "in layers, left in the level",
        act: |state| state.pointed(|screen| screen.toward(Toward::Left)),
    },
    Key {
        codes: &[KeyCode::Char('l'), KeyCode::Right],
        control: false,
        label: "l →",
        help: "in layers, right in the level",
        act: |state| state.pointed(|screen| screen.toward(Toward::Right)),
    },
    Key {
        codes: &[KeyCode::Char('g'), KeyCode::Home],
        control: false,
        label: "g Home",
        help: "first claim or row",
        act: |state| match state.pane {
            Pane::List => state.pointed(|screen| screen.nodes.first().map(|(_, c)| c.clone())),
            Pane::Detail(_) => state.rowed(|stops, _| stops.first().copied()),
        },
    },
    Key {
        codes: &[KeyCode::Char('G'), KeyCode::End],
        control: false,
        label: "G End",
        help: "last claim or row",
        act: |state| match state.pane {
            Pane::List => state.pointed(|screen| screen.nodes.last().map(|(_, c)| c.clone())),
            Pane::Detail(_) => state.rowed(|stops, _| stops.last().copied()),
        },
    },
    Key {
        codes: &[KeyCode::Tab],
        control: false,
        label: "Tab",
        help: "next relation",
        act: |state| {
            let count = shapes(&state.world).len();
            (
                State {
                    relation: (state.relation + 1).checked_rem(count).unwrap_or(0),
                    ..state
                },
                Vec::new(),
            )
        },
    },
    Key {
        codes: &[KeyCode::BackTab],
        control: false,
        label: "Shift-Tab",
        help: "previous relation",
        act: |state| {
            let count = shapes(&state.world).len();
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
    // Enter moves the cursor into the detail pane, onto its first row; Esc
    // moves it back (PD56).
    Key {
        codes: &[KeyCode::Enter],
        control: false,
        label: "Enter",
        help: "into the detail pane's rows",
        act: |state| {
            state.on_claim(|state, _| {
                (
                    State {
                        pane: match state.pane {
                            Pane::List => Pane::Detail(0),
                            Pane::Detail(row) => Pane::Detail(row),
                        },
                        ..state
                    },
                    Vec::new(),
                )
            })
        },
    },
    Key {
        codes: &[KeyCode::Char('>')],
        control: false,
        label: ">",
        help: "in: the claim and everything below it",
        act: |state| {
            state.on_claim(|state, x| match active(&state) {
                Some((_, name, shape)) => {
                    let named = Rel::Named(name);
                    let down = match shape.way {
                        Way::Down => named,
                        Way::Up => Rel::Converse(Box::new(named)),
                    };
                    let base = Set::Union(
                        Box::new(Set::Claim(x.clone())),
                        Box::new(Set::Image(
                            Rel::Closure(Box::new(down)),
                            Box::new(Set::Claim(x)),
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
    Key {
        codes: &[KeyCode::Esc],
        control: false,
        label: "Esc",
        help: "out of the pane, else of the last >",
        act: |state| match (state.pane, state.crumbs.split_last()) {
            (Pane::Detail(_), _) => (
                State {
                    pane: Pane::List,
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
    // The focus file, not the log, so no capital (PD30); the selector of
    // many claims, as `M` reads it (PD59).
    Key {
        codes: &[KeyCode::Char(' ')],
        control: false,
        label: "Space",
        help: "focus or unfocus the claim",
        act: |state| {
            state.on_claim(|state, x| {
                let effects = vec![
                    Effect::Focus(&state.read.focus ^ &BTreeSet::from([x])),
                    Effect::Read(state.time),
                ];
                (state, effects)
            })
        },
    },
    Key {
        codes: &[KeyCode::Char(':')],
        control: false,
        label: ":",
        help: "type a query",
        act: |state| {
            let text = state.query.term().to_string();
            state.prompted(Purpose::Query, text)
        },
    },
    Key {
        codes: &[KeyCode::Char('/')],
        control: false,
        label: "/",
        help: "search: (match \"text\"); empty clears",
        // The prompt opens on the search the term holds.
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
    Key {
        codes: &[KeyCode::Char('t')],
        control: false,
        label: "t",
        help: "only claims not yet accepted, or all",
        act: |state| state.toggled("(minus * true)"),
    },
    Key {
        codes: &[KeyCode::Char('i')],
        control: false,
        label: "i",
        help: "only claims in flight, or all",
        act: |state| state.toggled("leased"),
    },
    Key {
        codes: &[KeyCode::Char('f')],
        control: false,
        label: "f",
        help: "only focused claims, or all",
        act: |state| state.toggled("focus"),
    },
    // A read, so lowercase (PD30): the trace of the work row the detail
    // pane's cursor stands on; else, for a claim in flight, its run's trace,
    // followed as it arrives (P47); else the proof's, in time mode as of N,
    // where no lease is live.
    Key {
        codes: &[KeyCode::Char('w')],
        control: false,
        label: "w",
        help: "page a trace, following a live one",
        act: |state| {
            state.on_claim(|state, x| {
                let rows = view::detail(&state, &x);
                let run = match state.pane {
                    Pane::Detail(row) => view::stop(&rows, row)
                        .and_then(|at| rows.get(at))
                        .and_then(|row| match &row.kind {
                            view::Kind::Work(trace) => Some(trace.clone()),
                            view::Kind::Gap | view::Kind::Text => None,
                        }),
                    Pane::List => None,
                };
                match run
                    .map(Effect::Page)
                    .or_else(|| {
                        state
                            .read
                            .snapshot
                            .leased
                            .contains(&x)
                            .then(|| Effect::Follow(x.clone()))
                    })
                    .or_else(|| {
                        state
                            .read
                            .snapshot
                            .proof
                            .get(&x)
                            .map(|work| Effect::Page(work.trace.clone()))
                    }) {
                    Some(page) => (state, vec![page]),
                    None => state.told(format!("{x} has no proof")),
                }
            })
        },
    },
    // The writes, each a capital (PD30).
    Key {
        codes: &[KeyCode::Char('C')],
        control: false,
        label: "C",
        help: "new claim, on its own",
        act: |state| state.live(|state| state.prompted(Purpose::Claim, String::new())),
    },
    Key {
        codes: &[KeyCode::Char('N')],
        control: false,
        label: "N",
        help: "new claim below this one, in the relation",
        act: |state| state.created(Hand::Create),
    },
    Key {
        codes: &[KeyCode::Char('U')],
        control: false,
        label: "U",
        help: "new claim above this one, in the relation",
        act: |state| state.created(Hand::Converse),
    },
    Key {
        codes: &[KeyCode::Char('E')],
        control: false,
        label: "E",
        help: "revise the request",
        act: |state| {
            state.live(|state| {
                state.on_claim(|state, x| {
                    let text = view::request(&state, &x).to_owned();
                    state.prompted(Purpose::Revise { claim: x }, text)
                })
            })
        },
    },
    Key {
        codes: &[KeyCode::Char('P')],
        control: false,
        label: "P",
        help: "prove with typed text",
        act: |state| {
            state.live(|state| {
                state.on_claim(|state, x| {
                    let text = state
                        .read
                        .proofs
                        .get(&x)
                        .map(|bytes| String::from_utf8_lossy(bytes).into_owned())
                        .unwrap_or_default();
                    let started = state.now;
                    state.prompted(Purpose::Prove { claim: x, started }, text)
                })
            })
        },
    },
    // The focus set, in creation order, when it holds a claim; else the
    // cursor's claim. The focus stays (PD59).
    Key {
        codes: &[KeyCode::Char('M')],
        control: false,
        label: "M",
        help: "queue the focused claims, else this one",
        act: |state| {
            state.live(|state| {
                let focused: Vec<String> =
                    state
                        .world
                        .sets
                        .get(&state.focus)
                        .map_or_else(Vec::new, |focus| {
                            state
                                .read
                                .snapshot
                                .claims
                                .iter()
                                .map(|claim| claim.id.clone())
                                .filter(|id| focus.contains(id))
                                .collect()
                        });
                if focused.is_empty() {
                    state.on_claim(|state, x| state.enqueued(vec![x]))
                } else {
                    state.enqueued(focused)
                }
            })
        },
    },
    Key {
        codes: &[KeyCode::Char('W')],
        control: false,
        label: "W",
        help: "drain the queue, accepting each answer",
        act: |state| {
            state.live(|state| {
                (
                    State {
                        message: Some("draining the queue".to_owned()),
                        ..state
                    },
                    vec![Effect::Drain],
                )
            })
        },
    },
    Key {
        codes: &[KeyCode::Char('A')],
        control: false,
        label: "A",
        help: "accept",
        act: |state| {
            state.live(|state| state.on_claim(|state, x| (state, write(Write::Accept(x)))))
        },
    },
    Key {
        codes: &[KeyCode::Char('R')],
        control: false,
        label: "R",
        help: "reject",
        act: |state| {
            state.live(|state| state.on_claim(|state, x| (state, write(Write::Reject(x)))))
        },
    },
    Key {
        codes: &[KeyCode::Char('[')],
        control: false,
        label: "[",
        help: "time: one event earlier",
        // The log's seqs are the steps; 0 is the empty store before the
        // first event.
        act: |state| {
            let before = |seq: i64| {
                state
                    .read
                    .log
                    .iter()
                    .map(|entry| entry.seq)
                    .filter(|earlier| *earlier < seq)
                    .last()
                    .unwrap_or(0)
            };
            let back = |state: State, seq: i64| {
                (
                    State {
                        time: Time::At(seq),
                        ..state
                    },
                    vec![Effect::Read(Time::At(seq))],
                )
            };
            match (state.time, state.read.log.last().map(|entry| entry.seq)) {
                (Time::Live, Some(head)) => {
                    let seq = before(head);
                    back(state, seq)
                }
                (Time::Live, None) => state.told("the log is empty"),
                (Time::At(0), _) => state.told("before the first event"),
                (Time::At(seq), _) => {
                    let seq = before(seq);
                    back(state, seq)
                }
            }
        },
    },
    Key {
        codes: &[KeyCode::Char(']')],
        control: false,
        label: "]",
        help: "time: one event later, up to live",
        act: |state| match state.time {
            Time::Live => state.told("live"),
            Time::At(seq) => {
                let head = state.read.log.last().map(|entry| entry.seq);
                let next = state
                    .read
                    .log
                    .iter()
                    .map(|entry| entry.seq)
                    .find(|later| *later > seq)
                    .filter(|later| Some(*later) != head)
                    .map_or(Time::Live, Time::At);
                (
                    State {
                        time: next,
                        ..state
                    },
                    vec![Effect::Read(next)],
                )
            }
        },
    },
    Key {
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
    Key {
        codes: &[KeyCode::Char('q')],
        control: false,
        label: "q",
        help: "quit",
        act: |state| (state, vec![Effect::Quit]),
    },
    Key {
        codes: &[KeyCode::Char('c')],
        control: true,
        label: "Ctrl-C",
        help: "quit",
        act: |state| (state, vec![Effect::Quit]),
    },
];

pub fn update(state: State, input: Input) -> (State, Vec<Effect>) {
    match input {
        Input::Tick { now } => {
            let time = state.time;
            (
                State {
                    tick: state.tick.wrapping_add(1),
                    now,
                    ..state
                },
                vec![Effect::Read(time)],
            )
        }
        Input::Read(read) => (
            State {
                world: world(&read, &state.focus),
                read,
                ..state
            },
            Vec::new(),
        ),
        Input::Created(claim) => (
            State {
                cursor: Some(claim),
                ..state
            },
            Vec::new(),
        ),
        Input::Failed(message) => state.told(message),
        // The run wrote its work and, if it answered, its proof: read them.
        Input::Ran(message) => {
            let time = state.time;
            (
                State {
                    message: Some(message),
                    ..state
                },
                vec![Effect::Read(time)],
            )
        }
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
            // A release moves Shift alone; a repeat acts as its press does.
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
                // A key while a prompt is open edits its line.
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
                    // A search replaces the term's last one; an empty one
                    // only clears it.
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
                        // A typed query is the base, with no narrowing, and
                        // its own sort or none.
                        (KeyCode::Enter, _, false, Purpose::Query) => match text
                            .parse::<Term>()
                            .map_err(|error| error.to_string())
                            .and_then(|term| {
                                query::sequence(&term, &normal.world)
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
                        (KeyCode::Enter, _, false, Purpose::Create { on, relation, end }) => {
                            match shapes(&normal.world).get(relation) {
                                Some((_, shape)) => {
                                    let edge = match end {
                                        End::Claim => (Ref::New(0), Ref::Existing(on.clone())),
                                        End::Other => (Ref::Existing(on.clone()), Ref::New(0)),
                                    };
                                    let plan = Compose {
                                        claims: vec![text],
                                        ..(shape.plan)(vec![edge])
                                    };
                                    (normal, write(Write::Compose { on, plan }))
                                }
                                None => normal.told("the relation is gone"),
                            }
                        }
                        (KeyCode::Enter, _, false, Purpose::Revise { claim }) => (
                            normal,
                            write(Write::Revise {
                                claim,
                                request: text,
                            }),
                        ),
                        (KeyCode::Enter, _, false, Purpose::Prove { claim, started }) => (
                            normal,
                            write(Write::Prove {
                                claim,
                                proof: text.into_bytes(),
                                started,
                            }),
                        ),
                        (_other, _, _, _) => (state, Vec::new()),
                    }
                }
            }
        }
    }
}
