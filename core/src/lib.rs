use std::fmt;

mod cas;
mod context;
mod execution;
mod graph;
mod query;
mod standing;
mod store;
#[cfg(test)]
mod tests;

pub use execution::{Abort, End, Interface, Of, Status, execute, reconcile, trace};
pub use graph::{Detail, Event, Execution, Parts, Refusal, Work, claim, enqueue, revise};
pub use query::{Key, Name, Part, Rel, Set, Term, Unknown, parts, query};
pub use standing::{Graph, Point, Provenance, Reason, Relation, Standing, Violation, at, diff};
pub use store::{Place, Store, open};

#[derive(Debug)]
pub enum Error {
    Sql(rusqlite::Error),
    Io(std::io::Error),
    NoClaim(String),
    Refused(Refusal),
    Held(String),
    Lapsed(String),
    UnknownEvent(String),
    Missing(String),
    Unreleased {
        first: Box<Self>,
        release: Box<Self>,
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

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sql(e) => write!(f, "{e}"),
            Self::Io(e) => write!(f, "{e}"),
            Self::NoClaim(id) => write!(f, "no claim {id}"),
            Self::Refused(why) => write!(f, "{why}"),
            Self::Held(id) => write!(f, "a live lease holds {id}"),
            Self::Lapsed(id) => write!(f, "the lease on {id} lapsed or was superseded"),
            Self::UnknownEvent(kind) => write!(f, "unknown event type {kind}"),
            Self::Missing(id) => write!(f, "no execution {id}"),
            Self::Unreleased { first, release } => {
                write!(f, "{first}; releasing the lease failed too: {release}")
            }
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Sql(e) => Some(e),
            Self::Io(e) => Some(e),
            Self::Unreleased { release, .. } => Some(release.as_ref()),
            Self::NoClaim(_)
            | Self::Refused(_)
            | Self::Held(_)
            | Self::Lapsed(_)
            | Self::UnknownEvent(_)
            | Self::Missing(_) => None,
        }
    }
}
