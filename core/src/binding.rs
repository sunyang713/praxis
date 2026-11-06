//! What computes a machine state from its context (PD13). A prompt is
//! `Context → Artifact`: an LLM answers it, and its only event is `done`. A
//! check is `Context → Σ × Artifact`: an executable whose exit code is the
//! verdict (automata-spec `:241-245`). `fail` comes from checks alone, so every
//! verdict comes from a decision procedure.

use crate::delegate::{self, Abort, Event, Exit};
use praxis_machine::{Machine, State};
use std::fmt;
use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Binding {
    /// The prompt's bytes. They precede the context on claude's stdin, so
    /// Praxis writes every byte the model reads and `claude` gets no prompt
    /// argument.
    Prompt(Vec<u8>),
    /// An executable, run with no arguments: a function closes over all of
    /// its parameters (complete-spec `:216`).
    Check(PathBuf),
}

/// The one `claude` every prompt runs through (PD5), started from the
/// workspace (PD11).
#[derive(Clone, Debug)]
pub struct Claude {
    pub program: PathBuf,
    pub workspace: PathBuf,
}

pub fn run(
    binding: &Binding,
    claude: &Claude,
    context: Vec<u8>,
    limit: Duration,
) -> std::io::Result<Exit> {
    match binding {
        Binding::Prompt(text) => {
            let mut command = Command::new(&claude.program);
            command.arg("-p").current_dir(&claude.workspace);
            delegate::run(command, [text.as_slice(), &context].concat(), limit).map(|exit| Exit {
                // claude's exit 1 is claude failing, not a verdict.
                event: match exit.event {
                    Event::Done => Event::Done,
                    Event::Fail => Event::Error(Abort::Exit(1)),
                    Event::Error(abort) => Event::Error(abort),
                },
                ..exit
            })
        }
        Binding::Check(program) => delegate::run(Command::new(program), context, limit),
    }
}

/// Why a machine and a binding do not make a run (automata-spec `:212`,
/// PD13).
#[derive(Debug, PartialEq, Eq)]
pub enum Refusal {
    /// β covers S \ F exactly: one binding per step.
    Arity { steps: usize, bindings: usize },
    /// A prompt's only event is `done`, so a `fail` edge out of its state
    /// is one the run can never take, or one an LLM would decide.
    PromptCanFail { state: usize },
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Arity { steps, bindings } => {
                write!(f, "{bindings} bindings for {steps} non-final states")
            }
            Self::PromptCanFail { state } => {
                write!(f, "state {state} is a prompt with a fail transition")
            }
        }
    }
}

impl std::error::Error for Refusal {}

/// `(M, β)` checked against each other. The machine alone cannot hold
/// PD13's rule: it knows no prompt (`:24`) and is analyzed without β
/// (`:66`). The rule needs both, so it is checked where they meet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bound {
    machine: Machine,
    bindings: Vec<Binding>,
}

/// β is positional: the `i`-th binding is the `i`-th non-final state's, in
/// declaration order, since "The interpreter uses indices" (`:231`). The
/// notation's binding options (`:208-220`) differ in how a person writes β,
/// and each resolves to this list.
pub fn bind(machine: Machine, bindings: Vec<Binding>) -> Result<Bound, Refusal> {
    let steps: Vec<(usize, &Option<usize>)> = machine
        .states()
        .iter()
        .enumerate()
        .filter_map(|(state, declared)| match declared {
            State::Step { fail, .. } => Some((state, fail)),
            State::Final => None,
        })
        .collect();
    (steps.len() == bindings.len())
        .then_some(())
        .ok_or(Refusal::Arity {
            steps: steps.len(),
            bindings: bindings.len(),
        })?;
    steps
        .iter()
        .zip(&bindings)
        .find_map(|((state, fail), binding)| match (binding, fail) {
            (Binding::Prompt(_), Some(_)) => Some(Refusal::PromptCanFail { state: *state }),
            (Binding::Prompt(_), None) | (Binding::Check(_), _) => None,
        })
        .map_or(Ok(()), Err)?;
    Ok(Bound { machine, bindings })
}

impl Bound {
    pub fn machine(&self) -> &Machine {
        &self.machine
    }

    pub fn bindings(&self) -> &[Binding] {
        &self.bindings
    }
}
