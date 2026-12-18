use std::fmt;
use std::path::PathBuf;

mod context;
mod entry;
mod query;
mod store;
mod view;
mod write;

pub use context::context;
pub use entry::{Action, Claim, Exit, Type};
pub use query::{Name, Order, Relation, Set, Term, Unknown, query};
pub use store::cas::{hash, hex};
pub use store::{Store, action, discover, last, open};
pub use view::{Cause, Provenance, Reason, View, Worse, accepted, diff, provenance, view};
pub use write::{Key, claim, sign};

#[derive(Debug)]
pub enum Error {
    Sql(rusqlite::Error),
    Io(std::io::Error),
    OtherSchema(PathBuf),
    Malformed(String),
    NoClaim(String),
    NoAction(String),
    Refused(Refusal),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    NoStatement,
    StatementBesidePremises,
    StatementOfLines,
    ConclusionAlone,
    NotAStatement(String),
    NotAHash(String),
    Signature {
        key: String,
        why: String,
    },
    Signed {
        key: String,
        machine: String,
        claim: String,
    },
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

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoStatement => {
                f.write_str("empty statement: a claim with no premises has a statement")
            }
            Self::StatementBesidePremises => f.write_str(
                "a statement beside premises: a claim with premises has an empty statement",
            ),
            Self::StatementOfLines => f.write_str(
                "a statement that is wholly `premise` and `conclusion` lines is a claim with \
                 premises: write it with its premises",
            ),
            Self::ConclusionAlone => {
                f.write_str("a conclusion with no premises: a claim with a conclusion has premises")
            }
            Self::NotAStatement(id) => write!(
                f,
                "{id} is a claim with premises: each premise and each conclusion is a statement"
            ),
            Self::NotAHash(text) => {
                write!(f, "{text:?} is no hash: 64 lowercase hex digits")
            }
            Self::Signature { key, why } => write!(
                f,
                "the action carries no signature of the key {key} over its lines: {why}"
            ),
            Self::Signed {
                key,
                machine,
                claim,
            } => write!(
                f,
                "the key {key} has already signed an exit of the machine {machine} on the claim {claim}"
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
                "{} is a store whose tables differ from those this version of Praxis makes; \
                 move the folder aside to start a new store there",
                dir.display()
            ),
            Self::Malformed(id) => write!(f, "the store's record of {id} is malformed"),
            Self::NoClaim(id) => write!(f, "no claim {id}"),
            Self::NoAction(id) => write!(f, "no action {id}"),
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
            | Self::Refused(_) => None,
        }
    }
}
