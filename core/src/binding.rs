//! What computes a machine state from its context (PD13). A prompt is
//! `Context → Artifact`: an LLM answers it, and its only event is `done`. A
//! check is `Context → Σ × Artifact`: an executable whose exit code is the
//! verdict (automata-spec `:241-245`). `fail` comes from checks alone, so every
//! verdict comes from a decision procedure.

use crate::delegate::{self, Abort, Event, Exit};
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
