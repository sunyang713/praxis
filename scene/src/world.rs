use crate::state::{Order, State};
use praxis_kit::Parsed;
use praxis_log::{Action, Log, Reason, Term, Type, VOCABULARY, View, owed, query, seen, worse};
use std::cell::{OnceCell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

const KEPT: usize = 512;

const DERIVATION: &str = "(sort (topo (union (converse premise) conclusion)) *)";

const SETS: [&str; 7] = [
    "goals",
    "accepted",
    "contested",
    "contradiction",
    "needed",
    "work-left",
    "aside",
];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Choices {
    pub machines: BTreeSet<String>,
    pub keys: BTreeSet<String>,
    pub aside: BTreeSet<String>,
    pub goals: BTreeSet<String>,
    pub assigned: BTreeSet<String>,
    pub names: BTreeMap<String, String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    Machine,
    Key,
}

impl Kind {
    pub fn word(self) -> &'static str {
        match self {
            Self::Machine => "machine",
            Self::Key => "key",
        }
    }
}

fn naming(rest: &str) -> (&str, Option<&str>) {
    rest.split_once(' ').map_or((rest, None), |(id, name)| {
        (id, Some(name.trim()).filter(|name| !name.is_empty()))
    })
}

pub fn choices(file: &str) -> Result<Choices, String> {
    file.lines().try_fold(Choices::default(), |choices, line| {
        let with = |set: &BTreeSet<String>, id: &str| -> BTreeSet<String> {
            set.iter().cloned().chain([id.to_owned()]).collect()
        };
        let called = |id: &str, name: Option<&str>| -> BTreeMap<String, String> {
            choices
                .names
                .iter()
                .map(|(held, given)| (held.clone(), given.clone()))
                .chain(name.map(|given| (id.to_owned(), given.to_owned())))
                .collect()
        };
        match line.split_once(' ') {
            Some(("machine", rest)) => {
                let (id, name) = naming(rest);
                Ok(Choices {
                    machines: with(&choices.machines, id),
                    names: called(id, name),
                    ..choices
                })
            }
            Some(("key", rest)) => {
                let (id, name) = naming(rest);
                Ok(Choices {
                    keys: with(&choices.keys, id),
                    names: called(id, name),
                    ..choices
                })
            }
            Some(("aside", id)) => Ok(Choices {
                aside: with(&choices.aside, id),
                ..choices
            }),
            Some(("goal", id)) => Ok(Choices {
                goals: with(&choices.goals, id),
                ..choices
            }),
            Some(("assign", id)) => Ok(Choices {
                assigned: with(&choices.assigned, id),
                ..choices
            }),
            _ => Err(format!(
                "the view's file: {line:?} is none of `machine <hash> [<name>]`, \
                 `key <id> [<name>]`, `aside <id>`, `goal <id>`, and `assign <hash>`"
            )),
        }
    })
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Basis {
    pub order: Order,
    pub count: usize,
    pub machines: BTreeSet<String>,
    pub keys: BTreeSet<String>,
    pub aside: BTreeSet<String>,
    pub goals: BTreeSet<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Mark {
    Left,
    Entered,
    Contested,
    Resolved,
    Accepted,
    Unaccepted,
    Contradicted,
}

impl Mark {
    pub fn word(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Entered => "entered",
            Self::Contested => "became-contested",
            Self::Resolved => "left-contradiction",
            Self::Accepted => "became-accepted",
            Self::Unaccepted => "stopped-accepted",
            Self::Contradicted => "entered-contradiction",
        }
    }
}

pub type Marks = BTreeMap<String, Mark>;

pub struct Read {
    pub view: View,
    pub accepted: BTreeSet<String>,
}

impl Read {
    pub fn states(&self, id: &str) -> Vec<&'static str> {
        let within = |set: &str| {
            self.view
                .sets
                .get(set)
                .is_some_and(|members| members.contains(id))
        };
        if self.view.claims.contains_key(id) {
            [
                within("contradiction").then_some("contradiction"),
                self.view.aside.contains(id).then_some("aside"),
                within("contested").then_some("contested"),
                Some(if self.accepted.contains(id) {
                    "accepted"
                } else {
                    "open"
                }),
                (self.accepted.contains(id)
                    && !self.view.accept.iter().any(|(claim, _)| claim == id))
                .then_some("derived"),
            ]
            .into_iter()
            .flatten()
            .collect()
        } else {
            vec!["unborn"]
        }
    }
}

pub fn glyph(states: &[&str]) -> &'static str {
    [
        ("unborn", "·"),
        ("contradiction", "⊥"),
        ("aside", "⊖"),
        ("contested", "±"),
        ("accepted", "✓"),
    ]
    .iter()
    .find(|(state, _)| states.contains(state))
    .map_or("○", |(_, glyph)| glyph)
}

type Memo<K, V> = RefCell<BTreeMap<K, Rc<V>>>;

pub struct World {
    pub log: Log,
    pub choices: Choices,
    pub whole: View,
    pub depths: BTreeMap<String, usize>,
    pub readings: BTreeMap<String, String>,
    kinds: BTreeMap<String, Kind>,
    parsed: Vec<Parsed>,
    ordered: Rc<Vec<Action>>,
    derivation: OnceCell<Result<Rc<Vec<Action>>, String>>,
    reads: Memo<Basis, Read>,
    marks: Memo<(Basis, Basis), Marks>,
    hits: Memo<(Basis, String), Vec<bool>>,
}

fn first_line(statement: &[u8]) -> String {
    let text = String::from_utf8_lossy(statement);
    text.trim_end().split_once('\n').map_or_else(
        || text.trim_end().to_owned(),
        |(line, _)| format!("{line} …"),
    )
}

fn readings(whole: &View, parsed: &[Parsed]) -> BTreeMap<String, String> {
    let label = |id: &String| {
        whole
            .numbers
            .get(id)
            .map_or_else(|| format!("{id:.8}"), |number| format!("px-{number}"))
    };
    let stated: BTreeMap<&String, String> = whole
        .claims
        .iter()
        .filter(|(_, entry)| entry.premises.is_empty())
        .map(|(id, entry)| {
            (
                id,
                parsed
                    .iter()
                    .find(|(of, ..)| of == id)
                    .and_then(|(_, english, _)| english.clone())
                    .unwrap_or_else(|| first_line(&entry.statement)),
            )
        })
        .collect();
    let said = |id: &String| {
        format!(
            "{} {}",
            label(id),
            stated.get(id).cloned().unwrap_or_default()
        )
    };
    whole
        .claims
        .iter()
        .map(|(id, entry)| {
            (
                id.clone(),
                match (entry.premises.is_empty(), &entry.conclusion) {
                    (true, _) => stated.get(id).cloned().unwrap_or_default(),
                    (false, Some(conclusion)) => format!(
                        "{} premises imply {}",
                        entry.premises.len(),
                        said(conclusion)
                    ),
                    (false, None) => format!(
                        "not all true: {}",
                        entry
                            .premises
                            .iter()
                            .map(said)
                            .collect::<Vec<_>>()
                            .join("; ")
                    ),
                },
            )
        })
        .collect()
}

fn depths(whole: &View) -> BTreeMap<String, usize> {
    let step = |depths: &BTreeMap<String, usize>| -> BTreeMap<String, usize> {
        let of = |id: &String| depths.get(id).copied().unwrap_or(0);
        whole
            .claims
            .iter()
            .map(|(id, entry)| {
                let under = if entry.premises.is_empty() {
                    whole
                        .conclusion
                        .iter()
                        .filter(|(_, concluded)| concluded == id)
                        .map(|(rule, _)| of(rule) + 1)
                        .max()
                } else {
                    entry.premises.iter().map(|premise| of(premise) + 1).max()
                };
                (id.clone(), under.unwrap_or(0))
            })
            .collect()
    };
    let start: BTreeMap<String, usize> = whole.claims.keys().map(|id| (id.clone(), 0)).collect();
    std::iter::successors(Some(start), |depths| {
        let next = step(depths);
        (next != *depths).then_some(next)
    })
    .take(whole.claims.len() + 1)
    .last()
    .unwrap_or_default()
}

pub fn world(stream: &[u8], file: &str) -> Result<World, String> {
    let read = praxis_log::read(stream).map_err(|e| e.to_string())?;
    let log = Log {
        actions: read
            .actions
            .iter()
            .map(|action| Action {
                signature: String::new(),
                ..action.clone()
            })
            .collect(),
        ..read
    };
    let none = BTreeSet::new();
    let whole = praxis_log::view(&log, &praxis_log::last(&log.actions), &none, &none, &none)
        .map_err(|e| e.to_string())?;
    let parsed = praxis_kit::statements(&log.claims);
    let chosen = choices(file)?;
    Ok(World {
        kinds: whole
            .actions
            .iter()
            .flat_map(|action| {
                let machine = match &action.r#type {
                    Type::Sign { machine, .. } => Some((machine.clone(), Kind::Machine)),
                    Type::Claim { .. } => None,
                };
                machine
                    .into_iter()
                    .chain([(action.key.clone(), Kind::Key)])
            })
            .chain(
                chosen
                    .machines
                    .iter()
                    .map(|id| (id.clone(), Kind::Machine)),
            )
            .chain(chosen.keys.iter().map(|id| (id.clone(), Kind::Key)))
            .collect(),
        choices: chosen,
        depths: depths(&whole),
        readings: readings(&whole, &parsed),
        ordered: Rc::new(whole.actions.clone()),
        whole,
        parsed,
        log,
        derivation: OnceCell::new(),
        reads: RefCell::default(),
        marks: RefCell::default(),
        hits: RefCell::default(),
    })
}

fn kept<K: Ord + Clone, V>(
    memo: &Memo<K, V>,
    key: &K,
    make: impl FnOnce() -> Result<V, String>,
) -> Result<Rc<V>, String> {
    let known = memo.borrow().get(key).cloned();
    match known {
        Some(value) => Ok(value),
        None => {
            let made = Rc::new(make()?);
            let full = memo.borrow().len() >= KEPT;
            if full {
                memo.borrow_mut().clear();
            }
            memo.borrow_mut().insert(key.clone(), Rc::clone(&made));
            Ok(made)
        }
    }
}

fn named(read: View, (name, text): &(&str, &str)) -> Result<View, String> {
    let term = text
        .parse::<Term>()
        .map_err(|e| format!("{text}: {e}"))?;
    let members: BTreeSet<String> = query(&read, &term)
        .map_err(|e| e.to_string())?
        .into_iter()
        .collect();
    Ok(View {
        sets: read
            .sets
            .clone()
            .into_iter()
            .chain([((*name).to_owned(), members)])
            .collect(),
        ..read
    })
}

fn claimed(action: &Action) -> &String {
    match &action.r#type {
        Type::Claim { claim } | Type::Sign { claim, .. } => claim,
    }
}

impl World {
    pub fn label(&self, id: &str) -> String {
        self.log
            .numbers
            .get(id)
            .map_or_else(|| format!("{id:.8}"), |number| format!("px-{number}"))
    }

    pub fn name(&self, id: &str) -> String {
        self.log
            .numbers
            .get(id)
            .map_or_else(|| id.to_owned(), |number| format!("px-{number}"))
    }

    pub fn id(&self, name: &str) -> String {
        name.strip_prefix("px-")
            .and_then(|number| number.parse::<usize>().ok())
            .and_then(|number| {
                self.log
                    .numbers
                    .iter()
                    .find(|(_, numbered)| **numbered == number)
                    .map(|(id, _)| id.clone())
            })
            .unwrap_or_else(|| name.to_owned())
    }

    pub fn reading(&self, id: &str) -> String {
        self.readings.get(id).cloned().unwrap_or_default()
    }

    pub fn kind(&self, id: &str) -> Option<Kind> {
        self.kinds.get(id).copied()
    }

    pub fn called(&self, kind: Kind, id: &str) -> String {
        self.choices
            .names
            .get(id)
            .cloned()
            .unwrap_or_else(|| format!("an unnamed {}", kind.word()))
    }

    pub fn members(&self, kind: Kind) -> Vec<String> {
        let (logged, chosen): (Vec<&String>, &BTreeSet<String>) = match kind {
            Kind::Machine => (
                self.whole
                    .order
                    .iter()
                    .filter(|id| self.kind(id) == Some(Kind::Machine))
                    .collect(),
                &self.choices.machines,
            ),
            Kind::Key => (
                self.whole.actions.iter().map(|action| &action.key).collect(),
                &self.choices.keys,
            ),
        };
        logged
            .into_iter()
            .chain(chosen)
            .fold(Vec::new(), |seen: Vec<String>, id| {
                if seen.contains(id) {
                    seen
                } else {
                    seen.into_iter().chain([id.clone()]).collect()
                }
            })
    }

    pub fn numbered<'a>(&self, ids: impl IntoIterator<Item = &'a String>) -> Vec<&'a String> {
        ids.into_iter()
            .map(|id| (self.log.numbers.get(id).copied().unwrap_or(usize::MAX), id))
            .collect::<BTreeSet<(usize, &String)>>()
            .into_iter()
            .map(|(_, id)| id)
            .collect()
    }

    pub fn premises(&self, id: &str) -> Vec<&String> {
        self.whole
            .claims
            .get(id)
            .map_or_else(Vec::new, |entry| self.numbered(&entry.premises))
    }

    pub fn said(&self, id: &str) -> String {
        let quoted = |id: &String| format!("“{}”", self.reading(id));
        self.whole.claims.get(id).map_or_else(String::new, |entry| {
            match (entry.premises.len(), &entry.conclusion) {
                (0, _) => self.reading(id),
                (1, Some(conclusion)) => format!("1 premise implies {}", quoted(conclusion)),
                (count, Some(conclusion)) => {
                    format!("{count} premises imply {}", quoted(conclusion))
                }
                (_, None) => format!(
                    "not all true: {}",
                    self.premises(id)
                        .into_iter()
                        .map(quoted)
                        .collect::<Vec<_>>()
                        .join("; ")
                ),
            }
        })
    }

    fn derived(&self) -> Result<Rc<Vec<Action>>, String> {
        let term = DERIVATION.parse::<Term>().map_err(|e| e.to_string())?;
        let ranks: BTreeMap<String, usize> = query(&self.whole, &term)
            .map_err(|e| e.to_string())?
            .into_iter()
            .enumerate()
            .map(|(rank, id)| (id, rank))
            .collect();
        Ok(Rc::new(
            self.ordered
                .iter()
                .enumerate()
                .map(|(index, action)| {
                    (
                        (
                            ranks.get(claimed(action)).copied().unwrap_or(usize::MAX),
                            index,
                        ),
                        action.clone(),
                    )
                })
                .collect::<BTreeMap<(usize, usize), Action>>()
                .into_values()
                .collect(),
        ))
    }

    pub fn actions(&self, order: Order) -> Result<Rc<Vec<Action>>, String> {
        match order {
            Order::Log => Ok(Rc::clone(&self.ordered)),
            Order::Derivation => self.derivation.get_or_init(|| self.derived()).clone(),
        }
    }

    pub fn basis(&self, state: &State) -> Basis {
        let total = self.ordered.len();
        let trusted = |prefix: &str, base: &BTreeSet<String>| -> BTreeSet<String> {
            let members = |set: &BTreeSet<String>| -> BTreeSet<String> {
                set.iter()
                    .filter_map(|entry| entry.strip_prefix(prefix))
                    .map(str::to_owned)
                    .collect()
            };
            &(base - &members(&state.drop)) | &members(&state.add)
        };
        let claims = |base: &BTreeSet<String>,
                      off: &BTreeSet<String>,
                      on: &BTreeSet<String>|
         -> BTreeSet<String> {
            let ids = |set: &BTreeSet<String>| -> BTreeSet<String> {
                set.iter().map(|name| self.id(name)).collect()
            };
            &(base - &ids(off)) | &ids(on)
        };
        Basis {
            order: state.order,
            count: state
                .at
                .map_or(total, |at| at.clamp(1, total.max(1)))
                .min(total),
            machines: trusted("machine:", &self.choices.machines),
            keys: trusted("key:", &self.choices.keys),
            aside: claims(&self.choices.aside, &state.restore, &state.aside),
            goals: claims(&self.choices.goals, &state.ungoal, &state.goal),
        }
    }

    pub fn read(&self, basis: &Basis) -> Result<Rc<Read>, String> {
        kept(&self.reads, basis, || {
            let ordered = self.actions(basis.order)?;
            let actions = ordered
                .get(..basis.count.min(ordered.len()))
                .unwrap_or_default()
                .to_vec();
            let seen = seen(
                &self.log,
                actions,
                &basis.machines,
                &basis.keys,
                &basis.aside,
            );
            let view = VOCABULARY.iter().take(3).try_fold(
                praxis_kit::within(
                    &self.parsed,
                    View {
                        sets: [("goals".to_owned(), basis.goals.clone())].into(),
                        ..seen
                    },
                ),
                named,
            )?;
            Ok(Read {
                accepted: view.sets.get("accepted").cloned().unwrap_or_default(),
                view,
            })
        })
    }

    pub fn marks(&self, from: &Basis, to: &Basis) -> Result<Rc<Marks>, String> {
        kept(&self.marks, &(from.clone(), to.clone()), || {
            let (first, second) = (self.read(from)?, self.read(to)?);
            let present = |read: &Read| -> BTreeSet<String> {
                read.view
                    .order
                    .iter()
                    .chain(read.view.actions.iter().map(|action| &action.key))
                    .cloned()
                    .collect()
            };
            let contested =
                |read: &Read| read.view.sets.get("contested").cloned().unwrap_or_default();
            let (was, is) = (present(&first), present(&second));
            let (fought, fights) = (contested(&first), contested(&second));
            let by = |changes: Vec<(String, Reason)>, plain: Mark, not: Mark| {
                changes
                    .into_iter()
                    .map(|(claim, reason)| {
                        (
                            match reason {
                                Reason::NoLongerAccepted => plain,
                                Reason::Contradiction { .. } => not,
                            },
                            claim,
                        )
                    })
                    .collect::<Vec<(Mark, String)>>()
            };
            Ok(was
                .difference(&is)
                .map(|id| (Mark::Left, id.clone()))
                .chain(is.difference(&was).map(|id| (Mark::Entered, id.clone())))
                .chain(
                    fights
                        .difference(&fought)
                        .map(|id| (Mark::Contested, id.clone())),
                )
                .chain(by(
                    worse(&second.view, &second.accepted, &first.view, &first.accepted),
                    Mark::Accepted,
                    Mark::Resolved,
                ))
                .chain(by(
                    worse(&first.view, &first.accepted, &second.view, &second.accepted),
                    Mark::Unaccepted,
                    Mark::Contradicted,
                ))
                .collect::<BTreeSet<(Mark, String)>>()
                .into_iter()
                .map(|(mark, id)| (id, mark))
                .collect())
        })
    }

    pub fn answer(&self, basis: &Basis, q: &str) -> Result<Vec<String>, String> {
        let read = self.read(basis)?;
        let asked = q.trim();
        let text = if asked.starts_with(['(', '"', '*']) || SETS.contains(&asked) {
            asked.to_owned()
        } else {
            format!(
                "(match \"{}\")",
                asked.replace('\\', "\\\\").replace('"', "\\\"")
            )
        };
        let term = text.parse::<Term>().map_err(|e| e.to_string())?;
        if ["needed", "work-left"].iter().any(|name| text.contains(name)) {
            let wide = VOCABULARY
                .iter()
                .skip(3)
                .try_fold(read.view.clone(), named)?;
            let owing: BTreeSet<String> = owed(
                &wide,
                &wide.sets.get("needed").cloned().unwrap_or_default(),
                &self.choices.assigned.iter().cloned().collect::<Vec<_>>(),
                None,
            )
            .into_iter()
            .map(|(claim, _)| claim)
            .collect();
            query(
                &View {
                    sets: wide
                        .sets
                        .clone()
                        .into_iter()
                        .chain([("work-left".to_owned(), owing)])
                        .collect(),
                    ..wide
                },
                &term,
            )
        } else {
            query(&read.view, &term)
        }
        .map_err(|e| e.to_string())
    }

    pub fn hits(&self, basis: &Basis, q: &str) -> Result<Rc<Vec<bool>>, String> {
        let every = Basis {
            count: 0,
            ..basis.clone()
        };
        kept(&self.hits, &(every, q.to_owned()), || {
            Ok((1..=self.ordered.len())
                .map(|count| {
                    self.answer(
                        &Basis {
                            count,
                            ..basis.clone()
                        },
                        q,
                    )
                    .is_ok_and(|answer| !answer.is_empty())
                })
                .collect())
        })
    }
}
