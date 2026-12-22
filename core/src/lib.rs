use std::fmt;
use std::path::PathBuf;

mod store;
mod write;

pub use praxis_log::{
    Action, Cause, Claim, Exit, Log, Name, Order, Provenance, Reason, Relation, Set, Term,
    Unknown, VOCABULARY, View, Worse, accepted, context, diff, framed, hash, hex, owed, provenance,
    query, seen, unhex, worse,
};
pub use store::{Store, action, discover, entries, last, open, view};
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
    EncodedClaim,
    ConclusionAlone,
    NotAStatement(String),
    Signature { key: String },
    Signed { key: String, claim: String },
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

impl From<praxis_log::Error> for Error {
    fn from(e: praxis_log::Error) -> Self {
        match e {
            praxis_log::Error::Malformed(id) => Self::Malformed(id),
            praxis_log::Error::NoAction(id) => Self::NoAction(id),
        }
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
            Self::EncodedClaim => f.write_str(
                "a statement that is the encoding of a claim with premises is that claim: \
                 write it with its premises",
            ),
            Self::ConclusionAlone => {
                f.write_str("a conclusion with no premises: a claim with a conclusion has premises")
            }
            Self::NotAStatement(id) => write!(
                f,
                "{id} is a claim with premises: each premise and each conclusion is a statement"
            ),
            Self::Signature { key } => write!(
                f,
                "the signature is not valid under the key {key}: sign the action's bytes before \
                 the signature with the private key of that key"
            ),
            Self::Signed { key, claim } => write!(
                f,
                "the key {key} has already signed an exit on the claim {claim}"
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
