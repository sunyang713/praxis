//! Strategy: the machine notation, the parser, the interpreter, the static
//! analyzer. "Machines do not know the graph" (`praxis-complete-spec.md:875`).
//!
//! A machine is `M = (S, s₀, F, Σ, δ, V)` (automata-spec `:7-20`). S is held
//! as its two disjoint parts, the steps S \ F and the finals F, each indexed
//! in declaration order (`:122`), so a target names which part it is in. The
//! steps are a non-empty list whose first element is s₀, so s₀ is never final
//! and the run always has somewhere to start.
//!
//! `Machine<()>` is the automaton alone: "The machine contains no function,
//! no oracle, no delegate, no prompt" (`:24`). `bind` zips a binding β into
//! the steps (`:49-72`), giving a `Machine<B>` whose every step carries what
//! runs it, with the topology unchanged.

use std::collections::BTreeSet;
use std::fmt;

pub mod notation;

/// Σ = {done, fail}: "Fixed, binary, not extensible" (`:18`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Symbol {
    Done,
    Fail,
}

/// An element of S: a step, or a final state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Step(usize),
    Final(usize),
}

/// An element of S \ F: its two transition slots, each defined or not (δ is
/// partial, `:19`); V(s), the steps whose outputs it reads; and what runs it.
/// Only a step has a V: β covers only S \ F (`:52`), so a final state runs
/// nothing, reads nothing, and has no output for another state to see.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step<B> {
    pub done: Option<Target>,
    pub fail: Option<Target>,
    pub see: BTreeSet<usize>,
    pub bind: B,
}

impl<B> Step<B> {
    /// δ(s, σ).
    pub fn on(&self, symbol: Symbol) -> Option<Target> {
        match symbol {
            Symbol::Done => self.done,
            Symbol::Fail => self.fail,
        }
    }
}

/// A final state's acceptance policy (complete-spec `:151`: "`(auto-accept)`
/// declared on the machine's final state"). Under PD6 it is the only accept
/// path; `Hold` leaves the claim proven and unresolved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Accept {
    Auto,
    Hold,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Invalid {
    /// F is non-empty (`:17`).
    NoFinal,
    /// A transition or visibility target that is not in S.
    Dangling { step: usize, target: Target },
}

impl fmt::Display for Invalid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoFinal => write!(f, "no final state"),
            Self::Dangling { step, target } => {
                write!(f, "step {step} names {target:?}, which is not a state")
            }
        }
    }
}

impl std::error::Error for Invalid {}

/// β has one binding per step (`:212`: "The list length must equal the
/// machine's arity").
#[derive(Debug, PartialEq, Eq)]
pub struct Arity {
    pub steps: usize,
    pub bindings: usize,
}

impl fmt::Display for Arity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} bindings for {} steps", self.bindings, self.steps)
    }
}

impl std::error::Error for Arity {}

/// A step of a machine with its index: where a run is.
#[derive(Debug)]
pub struct At<'m, B> {
    pub index: usize,
    pub step: &'m Step<B>,
}

/// Where a transition leads.
#[derive(Debug)]
pub enum Next<'m, B> {
    Step(At<'m, B>),
    Final { index: usize, accept: Accept },
}

/// A tuple that meets every constraint of `:13-20`. The fields are private,
/// so `new` is the only way to make one, and every target it holds is in S.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Machine<B> {
    initial: Step<B>,
    rest: Vec<Step<B>>,
    finals: Vec<Accept>,
}

impl<B> Machine<B> {
    /// Step 0 is `initial`; step `i + 1` is `rest[i]`.
    pub fn new(initial: Step<B>, rest: Vec<Step<B>>, finals: Vec<Accept>) -> Result<Self, Invalid> {
        let steps = rest.len() + 1;
        let exists = |target: &Target| match target {
            Target::Step(i) => *i < steps,
            Target::Final(i) => *i < finals.len(),
        };
        let dangling =
            std::iter::once(&initial)
                .chain(&rest)
                .enumerate()
                .find_map(|(step, declared)| {
                    declared
                        .done
                        .iter()
                        .chain(&declared.fail)
                        .copied()
                        .chain(declared.see.iter().copied().map(Target::Step))
                        .find(|target| !exists(target))
                        .map(|target| Invalid::Dangling { step, target })
                });
        match (finals.is_empty(), dangling) {
            (true, _) => Err(Invalid::NoFinal),
            (false, Some(dangling)) => Err(dangling),
            (false, None) => Ok(Self {
                initial,
                rest,
                finals,
            }),
        }
    }

    /// S \ F in declaration order, s₀ first.
    pub fn steps(&self) -> impl Iterator<Item = &Step<B>> {
        std::iter::once(&self.initial).chain(&self.rest)
    }

    pub fn finals(&self) -> &[Accept] {
        &self.finals
    }

    pub fn start(&self) -> At<'_, B> {
        At {
            index: 0,
            step: &self.initial,
        }
    }

    /// δ(s, σ), resolved to the state it names; `None` where δ is undefined.
    pub fn next(&self, at: &At<'_, B>, symbol: Symbol) -> Option<Next<'_, B>> {
        at.step.on(symbol).and_then(|target| match target {
            Target::Step(index) => index
                .checked_sub(1)
                .map_or(Some(&self.initial), |i| self.rest.get(i))
                .map(|step| Next::Step(At { index, step })),
            Target::Final(index) => self.finals.get(index).map(|accept| Next::Final {
                index,
                accept: *accept,
            }),
        })
    }

    /// Pairs the `i`-th binding with step `i`: β is positional, since "The
    /// interpreter uses indices" (`:231`). The binding options of `:208-220`
    /// differ in how a person writes β; each resolves to this list.
    pub fn bind<C>(self, bindings: Vec<C>) -> Result<Machine<C>, Arity> {
        let arity = Arity {
            steps: self.rest.len() + 1,
            bindings: bindings.len(),
        };
        let relabel = |step: Step<B>, bind: C| Step {
            done: step.done,
            fail: step.fail,
            see: step.see,
            bind,
        };
        let mut each = bindings.into_iter();
        // Equal lengths and at least one step: `next` is the initial's.
        match (arity.steps == arity.bindings, each.next()) {
            (true, Some(first)) => Ok(Machine {
                initial: relabel(self.initial, first),
                rest: self
                    .rest
                    .into_iter()
                    .zip(each)
                    .map(|(s, b)| relabel(s, b))
                    .collect(),
                finals: self.finals,
            }),
            (false, _) | (true, None) => Err(arity),
        }
    }
}
