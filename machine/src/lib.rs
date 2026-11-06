//! Strategy: the machine notation, the parser, the interpreter, the static
//! analyzer. "Machines do not know the graph" (`praxis-complete-spec.md:875`).
//!
//! A machine is `M = (S, s₀, F, Σ, δ, V)` (automata-spec `:7-20`), and pure
//! topology: "The machine contains no function, no oracle, no delegate, no
//! prompt" (`:24`). States are indices in declaration order (`:122`).

use std::collections::BTreeSet;
use std::fmt;

/// One element of S. A step has `δ(s, done)` and `δ(s, fail)`, each
/// defined or not (δ is partial, `:19`), and `V(s)`. Σ is fixed and binary
/// (`:18`), so a step has exactly two transition slots. A final state has
/// none: δ is undefined on F. It has no visibility either: β covers only
/// S \ F (`:52`), so a final state runs nothing and receives no context.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    Step {
        done: Option<usize>,
        fail: Option<usize>,
        see: BTreeSet<usize>,
    },
    Final,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Invalid {
    /// s₀ is not an index of S, so S is empty or s₀ is out of range.
    NoInitial(usize),
    /// `s₀ ∉ F` (`:17`).
    InitialIsFinal,
    /// F is non-empty (`:17`).
    NoFinal,
    /// A transition or visibility target that is not in S.
    Dangling { state: usize, target: usize },
}

impl fmt::Display for Invalid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoInitial(initial) => write!(f, "initial state {initial} is not a state"),
            Self::InitialIsFinal => write!(f, "the initial state is final"),
            Self::NoFinal => write!(f, "no final state"),
            Self::Dangling { state, target } => {
                write!(f, "state {state} names {target}, which is not a state")
            }
        }
    }
}

impl std::error::Error for Invalid {}

/// A tuple that meets every constraint of `:13-20`. The fields are private,
/// so `new` is the only way to make one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Machine {
    initial: usize,
    states: Vec<State>,
}

impl Machine {
    pub fn new(initial: usize, states: Vec<State>) -> Result<Self, Invalid> {
        let dangling = states.iter().enumerate().find_map(|(state, declared)| {
            let targets: Vec<usize> = match declared {
                State::Step { done, fail, see } => {
                    done.iter().chain(fail).chain(see).copied().collect()
                }
                State::Final => Vec::new(),
            };
            targets
                .into_iter()
                .find(|target| *target >= states.len())
                .map(|target| Invalid::Dangling { state, target })
        });
        match (states.get(initial), dangling) {
            (None, _) => Err(Invalid::NoInitial(initial)),
            (Some(State::Final), _) => Err(Invalid::InitialIsFinal),
            (Some(State::Step { .. }), Some(dangling)) => Err(dangling),
            (Some(State::Step { .. }), None) => states
                .contains(&State::Final)
                .then_some(Self { initial, states })
                .ok_or(Invalid::NoFinal),
        }
    }

    pub fn initial(&self) -> usize {
        self.initial
    }

    pub fn states(&self) -> &[State] {
        &self.states
    }
}
