use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

mod cas;
mod context;
mod entry;
mod query;
mod view;

pub use cas::{hash, hex};
pub use context::context;
pub use entry::{Action, Claim, Exit, Type, encoded, lines};
pub use query::{Name, Order, Relation, Set, Term, Unknown, query};
pub use view::{
    Cause, Provenance, Reason, View, Worse, accepted, diff, provenance, seen, view, worse,
};

pub const VOCABULARY: [(&str, &str); 5] = [
    ("accepted", "(accepted *)"),
    (
        "contested",
        "(intersect (image (converse accept) (image accept *)) \
         (image (converse reject) (image reject *)))",
    ),
    (
        "contradiction",
        "(image premise (minus (intersect (minus (image (converse premise) *) \
         (image (converse conclusion) *)) accepted) \
         (image (converse premise) (minus * accepted))))",
    ),
    (
        "needed",
        "(union goals (image (closure (union (converse conclusion) premise)) \
         (minus goals (image (converse premise) *))))",
    ),
    ("work-left", "(minus needed (union accepted aside))"),
];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Log {
    pub actions: Vec<Action>,
    pub claims: BTreeMap<String, Claim>,
    pub numbers: BTreeMap<String, usize>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    Malformed(String),
    NoAction(String),
}

pub type Result<T> = std::result::Result<T, Error>;

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Malformed(id) => write!(f, "the log's record of {id} is malformed"),
            Self::NoAction(id) => write!(f, "no action {id}"),
        }
    }
}

impl std::error::Error for Error {}

pub fn last(actions: &[Action]) -> BTreeSet<String> {
    let named: BTreeSet<&String> = actions
        .iter()
        .flat_map(|action| &action.predecessors)
        .collect();
    actions
        .iter()
        .filter(|action| !named.contains(&action.id))
        .map(|action| action.id.clone())
        .collect()
}

fn record(head: &str, bytes: &[u8]) -> Vec<u8> {
    [format!("{head} {}\n", bytes.len()).as_bytes(), bytes].concat()
}

pub fn framed(log: &Log) -> Vec<u8> {
    let numbered: Vec<&String> = log
        .numbers
        .iter()
        .map(|(id, number)| (number, id))
        .collect::<BTreeMap<_, _>>()
        .into_values()
        .collect();
    let claims = |from: usize, upto: usize| -> Vec<u8> {
        numbered
            .get(from..upto)
            .unwrap_or_default()
            .iter()
            .filter_map(|id| log.claims.get(*id))
            .flat_map(|entry| record("claim", &entry.form()))
            .collect()
    };
    let spans: Vec<(usize, usize)> = log.actions.iter().fold(Vec::new(), |spans, action| {
        let from = spans.last().map_or(0, |(_, upto): &(usize, usize)| *upto);
        let upto = match &action.r#type {
            Type::Claim { claim } => numbered
                .iter()
                .position(|id| *id == claim)
                .map_or(from, |at| from.max(at + 1)),
            Type::Sign { .. } => from,
        };
        spans.into_iter().chain([(from, upto)]).collect()
    });
    let written = spans.last().map_or(0, |(_, upto)| *upto);
    spans
        .iter()
        .zip(&log.actions)
        .flat_map(|((from, upto), action)| {
            [
                claims(*from, *upto),
                record(
                    "action",
                    Action::form(
                        &action.predecessors,
                        &action.r#type,
                        &action.key,
                        &action.signature,
                    )
                    .as_bytes(),
                ),
            ]
            .concat()
        })
        .chain(claims(written, numbered.len()))
        .collect()
}

fn parsed(rest: &[u8]) -> Option<(&str, &[u8], &[u8])> {
    let line = rest.iter().position(|byte| *byte == b'\n')?;
    let (head, length) = std::str::from_utf8(rest.get(..line)?)
        .ok()?
        .split_once(' ')?;
    let end = length.parse::<usize>().ok()?.checked_add(line + 1)?;
    rest.get(line + 1..end)
        .zip(rest.get(end..))
        .map(|(value, rest)| (head, value, rest))
}

pub fn read(stream: &[u8]) -> Result<Log> {
    let records: Vec<(&str, &[u8], &[u8])> =
        std::iter::successors(parsed(stream), |(_, _, rest)| parsed(rest)).collect();
    let whole = records
        .last()
        .map_or(stream.is_empty(), |(_, _, rest)| rest.is_empty());
    let known = records
        .iter()
        .all(|(head, ..)| ["claim", "action"].contains(head));
    if !(whole && known) {
        return Err(Error::Malformed(format!(
            "a stream of {} bytes that is no sequence of claim and action records",
            stream.len()
        )));
    }
    let claims: Vec<Claim> = records
        .iter()
        .filter(|(head, ..)| *head == "claim")
        .map(|(_, bytes, _)| Claim::from(*bytes))
        .collect();
    let actions = records
        .iter()
        .filter(|(head, ..)| *head == "action")
        .map(|(_, bytes, _)| {
            std::str::from_utf8(bytes)
                .map_err(|e| Error::Malformed(e.to_string()))
                .and_then(str::parse::<Action>)
        })
        .collect::<Result<Vec<Action>>>()?;
    Ok(Log {
        actions,
        numbers: claims
            .iter()
            .enumerate()
            .map(|(at, entry)| (entry.id(), at + 1))
            .collect(),
        claims: claims.into_iter().map(|entry| (entry.id(), entry)).collect(),
    })
}
