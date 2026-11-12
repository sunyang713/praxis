//! A read and a write, each one object (PD27): the shapes an interface that
//! speaks a wire protocol hands to `core` as they arrive. `Query` is a query
//! or a claim's id; `Mutation` is exactly one of the six events, picked by
//! which fields it carries, so `revise` is an edit of a claim's request and
//! never a verb of its own. The MCP is one transport over them; a published
//! API would be another (`on-llm-tool-ergonomics.md:43`: "The schema is the
//! interface.").

use crate::query::{self, Term};
use crate::store::{self, Compose, Connection, Entry, Ref, Snapshot};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// A read: `q`, a query, lists the claims in its sequence; `id` is one claim
/// in full. Exactly one of the two.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Query {
    q: Option<String>,
    id: Option<String>,
}

/// A write, one event. `request` alone is a `claim`; on `id`, `request` is a
/// `revise`, `proof` a `prove`, `action` an `accept` or a `reject`, and
/// any of `parts`, `part_of`, `depends_on`, `supersedes` one `compose`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mutation {
    id: Option<String>,
    request: Option<String>,
    proof: Option<String>,
    action: Option<Action>,
    #[serde(default)]
    parts: Vec<Node>,
    part_of: Option<String>,
    #[serde(default)]
    depends_on: Vec<String>,
    supersedes: Option<String>,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Action {
    Accept,
    Reject,
}

/// A claim a compose creates: its request, the new claims that are its
/// parts, and the edges it starts. A reference is a `key` of a new claim in
/// the same mutation, or else the id of a claim that exists.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Node {
    request: String,
    key: Option<String>,
    #[serde(default)]
    parts: Vec<Node>,
    #[serde(default)]
    depends_on: Vec<String>,
    supersedes: Option<String>,
}

/// Claims in sequence: a query's (PD31), or a write's in creation order;
/// with the snapshot that describes them.
#[derive(Debug)]
pub struct Listing {
    pub snapshot: Snapshot,
    pub claims: Vec<store::Claim>,
}

/// One claim in full: the snapshot it stands in, the events that name it,
/// and its proof's answer.
#[derive(Debug)]
pub struct Detail {
    pub snapshot: Snapshot,
    pub claim: store::Claim,
    pub history: Vec<Entry>,
    pub proof: Option<Vec<u8>>,
}

#[derive(Debug)]
pub enum Reply {
    List(Listing),
    Show(Detail),
}

#[derive(Debug)]
pub enum Error {
    Store(store::Error),
    Parse(query::Error),
    Unknown(query::Unknown),
    /// A read with both or neither of `q` and `id`.
    Read,
    /// A write whose fields are no one event.
    Write,
    /// A key given to two new claims.
    Key(String),
}

impl From<store::Error> for Error {
    fn from(e: store::Error) -> Self {
        Self::Store(e)
    }
}

impl From<praxis_graph::Error> for Error {
    fn from(e: praxis_graph::Error) -> Self {
        Self::Store(store::Error::Graph(e))
    }
}

impl From<praxis_cas::Error> for Error {
    fn from(e: praxis_cas::Error) -> Self {
        Self::Store(store::Error::Cas(e))
    }
}

impl From<query::Error> for Error {
    fn from(e: query::Error) -> Self {
        Self::Parse(e)
    }
}

impl From<query::Unknown> for Error {
    fn from(e: query::Unknown) -> Self {
        Self::Unknown(e)
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Store(e) => write!(f, "{e}"),
            Self::Parse(e) => write!(f, "{e}"),
            Self::Unknown(e) => write!(f, "{e}"),
            Self::Read => f.write_str(
                "a query takes exactly one of `q` (a query: its claims, one line each) \
                 or `id` (one claim, in full)",
            ),
            Self::Write => f.write_str(
                "a mutation is exactly one event: `request` (a new claim); or `id` with \
                 one of `request` (a new request), `proof` (prove), `action` (accept \
                 or reject), or any of `parts`, `part_of`, `depends_on`, `supersedes` \
                 (compose)",
            ),
            Self::Key(key) => write!(f, "the key {key} names two new claims"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Store(e) => Some(e),
            Self::Parse(e) => Some(e),
            Self::Unknown(e) => Some(e),
            Self::Read | Self::Write | Self::Key(_) => None,
        }
    }
}

// The claims `order` names, in its order, with the snapshot.
fn listing(snapshot: Snapshot, order: &[String]) -> Listing {
    Listing {
        claims: order
            .iter()
            .filter_map(|id| snapshot.claims.iter().find(|c| c.id == *id).cloned())
            .collect(),
        snapshot,
    }
}

pub fn read(conn: &Connection, query: Query) -> Result<Reply, Error> {
    let snapshot = store::snapshot(conn)?;
    match (query.q, query.id) {
        (Some(q), None) => {
            let order = query::sequence(
                &q.parse::<Term>()?,
                &query::structure(&snapshot, &store::proofs(conn, &snapshot)?),
            )?;
            Ok(Reply::List(listing(snapshot, &order)))
        }
        (None, Some(id)) => {
            let claim = snapshot
                .claims
                .iter()
                .find(|c| c.id == id)
                .cloned()
                .ok_or_else(|| praxis_graph::Error::NoClaim(id.clone()))?;
            Ok(Reply::Show(Detail {
                history: store::log(conn)?
                    .into_iter()
                    .filter(|entry| entry.names().contains(id.as_str()))
                    .collect(),
                proof: snapshot
                    .proof
                    .get(&id)
                    .map(|work| Ok::<_, Error>(praxis_cas::get(conn, &work.answer.parse()?)?))
                    .transpose()?,
                claim,
                snapshot,
            }))
        }
        (Some(_), Some(_)) | (None, None) => Err(Error::Read),
    }
}

// A compose's new claims in pre-order, each with the claim it is a part of:
// `parent` for the top level, the enclosing new claim's index below it.
fn flatten<'a>(
    nodes: &'a [Node],
    parent: &Ref,
    flat: Vec<(&'a Node, Ref)>,
) -> Vec<(&'a Node, Ref)> {
    nodes.iter().fold(flat, |flat, node| {
        let index = flat.len();
        flatten(
            &node.parts,
            &Ref::New(index),
            flat.into_iter().chain([(node, parent.clone())]).collect(),
        )
    })
}

/// Writes the one event the mutation is, and lists every claim it touched:
/// the claim it is written on, then any it created. `machine` is the
/// caller as a proof records it (PD44), and a prove's work starts at the
/// call.
pub fn mutate(conn: &mut Connection, mutation: Mutation, machine: &[u8]) -> Result<Listing, Error> {
    let Mutation {
        id,
        request,
        proof,
        action,
        parts,
        part_of,
        depends_on,
        supersedes,
    } = mutation;
    let edges =
        !parts.is_empty() || part_of.is_some() || !depends_on.is_empty() || supersedes.is_some();
    let touched: BTreeSet<String> = match (id, request, proof, action, edges) {
        (None, Some(request), None, None, false) => {
            Ok(BTreeSet::from([store::claim(conn, &request)?]))
        }
        (Some(id), Some(request), None, None, false) => {
            store::revise(conn, &id, &request)?;
            Ok(BTreeSet::from([id]))
        }
        (Some(id), None, Some(proof), None, false) => {
            let started = store::now(conn)?;
            store::prove(conn, &id, machine, proof.as_bytes(), started)?;
            Ok(BTreeSet::from([id]))
        }
        (Some(id), None, None, Some(action), false) => {
            match action {
                Action::Accept => store::accept(conn, &id),
                Action::Reject => store::reject(conn, &id),
            }?;
            Ok(BTreeSet::from([id]))
        }
        (Some(id), None, None, None, true) => {
            let anchor = Ref::Existing(id.clone());
            let flat = flatten(&parts, &anchor, Vec::new());
            let keyed: Vec<(&str, usize)> = flat
                .iter()
                .enumerate()
                .filter_map(|(index, (node, _))| node.key.as_deref().map(|key| (key, index)))
                .collect();
            let keys: BTreeMap<&str, usize> = keyed.iter().copied().collect();
            // A key given twice maps to its last claim, so its first differs.
            keyed
                .iter()
                .find(|(key, index)| keys.get(key) != Some(index))
                .map_or(Ok(()), |(key, _)| Err(Error::Key((*key).to_owned())))?;
            let to = |name: &String| {
                keys.get(name.as_str())
                    .map_or_else(|| Ref::Existing(name.clone()), |index| Ref::New(*index))
            };
            let plan = Compose {
                claims: flat.iter().map(|(node, _)| node.request.clone()).collect(),
                parts: flat
                    .iter()
                    .enumerate()
                    .map(|(index, (_, parent))| (Ref::New(index), parent.clone()))
                    .chain(part_of.iter().map(|of| (anchor.clone(), to(of))))
                    .collect(),
                deps: flat
                    .iter()
                    .enumerate()
                    .flat_map(|(index, (node, _))| {
                        node.depends_on
                            .iter()
                            .map(move |on| (Ref::New(index), to(on)))
                    })
                    .chain(depends_on.iter().map(|on| (anchor.clone(), to(on))))
                    .collect(),
                supersedes: flat
                    .iter()
                    .enumerate()
                    .filter_map(|(index, (node, _))| {
                        node.supersedes.as_ref().map(|of| (Ref::New(index), to(of)))
                    })
                    .chain(supersedes.iter().map(|of| (anchor.clone(), to(of))))
                    .collect(),
            };
            let created = store::compose(conn, &id, &plan)?;
            Ok(std::iter::once(id).chain(created).collect())
        }
        _ => Err(Error::Write),
    }?;
    let snapshot = store::snapshot(conn)?;
    let order: Vec<String> = snapshot
        .claims
        .iter()
        .map(|c| c.id.clone())
        .filter(|id| touched.contains(id))
        .collect();
    Ok(listing(snapshot, &order))
}
