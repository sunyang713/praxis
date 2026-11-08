//! What computes a machine state from its context (PD13). A prompt is
//! `Context → Artifact`: an LLM answers it, and its only event is `done`. A
//! check is `Context → Σ × Artifact`: an executable whose exit code is the
//! verdict (automata-spec `:241-245`). `fail` comes from checks alone, so every
//! verdict comes from a decision procedure.

use crate::delegate::{self, Abort, Event, Exit};
use praxis_machine::{Arity, Machine};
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

/// The `claude` every prompt runs through, and the directory it starts in.
/// Both are configuration: Praxis knows neither (PD17). djs passes its one
/// wrapper and `~/workspace` (its PD5, PD11).
#[derive(Clone, Debug)]
pub struct Claude {
    pub program: PathBuf,
    pub dir: PathBuf,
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
            command.arg("-p").current_dir(&claude.dir);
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
    Arity(Arity),
    /// A prompt's only event is `done`, so a `fail` edge out of its step is
    /// one the run can never take, or one an LLM would decide.
    PromptCanFail { step: usize },
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Arity(arity) => write!(f, "{arity}"),
            Self::PromptCanFail { step } => {
                write!(f, "step {step} is a prompt with a fail transition")
            }
        }
    }
}

impl std::error::Error for Refusal {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Arity(arity) => Some(arity),
            Self::PromptCanFail { .. } => None,
        }
    }
}

/// `(M, β)` checked against each other. The machine alone cannot hold
/// PD13's rule: it knows no prompt (`:24`) and is analyzed without β
/// (`:66`). The rule needs both, so it is checked where they meet. The field
/// is private, so a run can take only a pair that passed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bound(Machine<Binding>);

pub fn bind(machine: Machine<()>, bindings: Vec<Binding>) -> Result<Bound, Refusal> {
    let bound = machine.bind(bindings).map_err(Refusal::Arity)?;
    let refusal = bound.steps().enumerate().find_map(|(step, declared)| {
        match (&declared.bind, declared.fail) {
            (Binding::Prompt(_), Some(_)) => Some(Refusal::PromptCanFail { step }),
            (Binding::Prompt(_), None) | (Binding::Check(_), _) => None,
        }
    });
    refusal.map_or(Ok(Bound(bound)), Err)
}

impl Bound {
    pub fn machine(&self) -> &Machine<Binding> {
        &self.0
    }
}
