use std::fmt;
use std::path::PathBuf;

mod act;
mod context;
mod entry;
mod machine;
mod query;
mod reconcile;
mod store;
#[cfg(test)]
mod tests;

pub use act::{
    By, Executed, Machine, Revision, Wrote, assign, claim, execute, revise, trace, withdraw, work,
};
pub use context::{context, record};
pub use entry::{Act, Action, Exit, Parts};
pub use machine::{End, GRACE, Ran};
pub use query::{Key, Name, Rel, Set, Term, Unknown, query};
pub use reconcile::{
    At, Cause, Provenance, Reason, Reconciliation, Relation, Worse, accepted, diff, reconcile,
};
pub use store::cas::hash;
pub use store::live::{Clock, Leased, lease};
pub use store::{Place, Store, open};

#[derive(Debug)]
pub enum Error {
    Sql(rusqlite::Error),
    Io(std::io::Error),
    OtherSchema(PathBuf),
    Malformed(String),
    NoClaim(String),
    NoAction(String),
    NoExecution(String),
    Refused(Refusal),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    NoStatement,
    StatementBesidePremises,
    ConclusionAlone,
    ConclusionWithPremises(String),
    RevisionOfItself,
    RevisionAcrossKinds(String),
    NotAnAssign(String),
    NotAHash(String),
    NoBytes(String),
    NotAccepted { machine: String, end: End },
    Spoke { machine: String, claim: String },
    NoAssign { machine: String, claim: String },
}

pub type Result<T> = std::result::Result<T, Error>;

impl From<rusqlite::Error> for Error {
    fn from(e: rusqlite::Error) -> Self {
        Self::Sql(e)
    }
}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}

impl fmt::Display for End {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Exit(code) => write!(f, "exit {code}"),
            Self::Signal(signal) => write!(f, "signal {signal}"),
            Self::Timeout => f.write_str("the time limit"),
        }
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoStatement => f.write_str("a claim with no premises has a statement"),
            Self::StatementBesidePremises => {
                f.write_str("a claim with premises has an empty statement")
            }
            Self::ConclusionAlone => f.write_str("a claim with a conclusion has premises"),
            Self::ConclusionWithPremises(id) => {
                write!(f, "the conclusion {id} has premises of its own")
            }
            Self::RevisionOfItself => f.write_str("an entry is no revision of itself"),
            Self::RevisionAcrossKinds(of) => {
                write!(f, "{of} is of another kind than its revision")
            }
            Self::NotAnAssign(id) => write!(f, "{id} is no assign action"),
            Self::NotAHash(text) => {
                write!(f, "{text:?} is no hash: 64 lowercase hex digits")
            }
            Self::NoBytes(machine) => {
                write!(f, "the store holds no bytes of the machine {machine}")
            }
            Self::NotAccepted { machine, end } => write!(
                f,
                "the machine {machine} did not accept the action: it ended with {end}"
            ),
            Self::Spoke { machine, claim } => write!(
                f,
                "the machine {machine} already has an execution on the claim {claim}"
            ),
            Self::NoAssign { machine, claim } => write!(
                f,
                "no assign names the machine {machine} on the claim {claim}, and none was given to write"
            ),
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sql(e) => write!(f, "{e}"),
            Self::Io(e) => write!(f, "{e}"),
            Self::OtherSchema(dir) => write!(
                f,
                "{} holds a store of an earlier schema, which this build neither reads nor migrates",
                dir.display()
            ),
            Self::Malformed(id) => write!(f, "the store's record of {id} is malformed"),
            Self::NoClaim(id) => write!(f, "no claim {id}"),
            Self::NoAction(id) => write!(f, "no action {id}"),
            Self::NoExecution(id) => write!(f, "no execution {id}"),
            Self::Refused(why) => write!(f, "{why}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Sql(e) => Some(e),
            Self::Io(e) => Some(e),
            Self::OtherSchema(_)
            | Self::Malformed(_)
            | Self::NoClaim(_)
            | Self::NoAction(_)
            | Self::NoExecution(_)
            | Self::Refused(_) => None,
        }
    }
}
