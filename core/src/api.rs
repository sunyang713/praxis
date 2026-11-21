use crate::query::{self, Term};
use crate::standing::{self, Graph};
use crate::store::{self, Connection, Detail, Event, Live, Parts};
use serde::Deserialize;
use std::fmt;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Query {
    q: Option<String>,
    id: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mutation {
    statement: Option<String>,
    #[serde(default)]
    premises: Vec<String>,
    conclusion: Option<String>,
    of: Option<String>,
    id: Option<String>,
    exit: Option<i32>,
    answer: Option<String>,
}

#[derive(Debug)]
pub struct Listing {
    pub graph: Graph,
    pub live: Live,
    pub claims: Vec<String>,
}

#[derive(Debug)]
pub struct Show {
    pub graph: Graph,
    pub live: Live,
    pub claim: String,
    pub history: Vec<Event>,
}

#[derive(Debug)]
pub enum Reply {
    List(Listing),
    Show(Show),
}

#[derive(Debug)]
pub enum Error {
    Store(store::Error),
    Parse(query::Error),
    Unknown(query::Unknown),
    Read,
    Write,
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
                "a mutation is exactly one act: `statement`, or `premises` with at most \
                 one `conclusion` (claim); the same with `of` (revise: a revision of that \
                 claim); or `id` with `exit` and at most an `answer` (execute: this \
                 interface's execution on that claim, which accepts it when `exit` is 0)",
            ),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Store(e) => Some(e),
            Self::Parse(e) => Some(e),
            Self::Unknown(e) => Some(e),
            Self::Read | Self::Write => None,
        }
    }
}

pub fn read(conn: &Connection, query: Query) -> Result<Reply, Error> {
    let log = store::log(conn)?;
    let graph = standing::at(&log, i64::MAX, &|_| true);
    let live = store::live(conn)?;
    match (query.q, query.id) {
        (Some(q), None) => Ok(Reply::List(Listing {
            claims: query::sequence(&q.parse::<Term>()?, &query::structure(&graph, &live))?,
            graph,
            live,
        })),
        (None, Some(name)) => {
            let id = standing::named(&graph, &name)
                .ok_or_else(|| praxis_graph::Error::NoClaim(name.clone()))?;
            Ok(Reply::Show(Show {
                history: log
                    .into_iter()
                    .filter(|event| {
                        event.claim == id
                            || match &event.detail {
                                Detail::Claim(parts) => {
                                    parts.premises.contains(&id)
                                        || parts.conclusion.as_ref() == Some(&id)
                                }
                                Detail::Revise { of } => *of == id,
                                Detail::Execute(_) => false,
                            }
                    })
                    .collect(),
                claim: id,
                graph,
                live,
            }))
        }
        (Some(_), Some(_)) | (None, None) => Err(Error::Read),
    }
}

pub fn mutate(conn: &mut Connection, mutation: Mutation, machine: &[u8]) -> Result<Listing, Error> {
    let Mutation {
        statement,
        premises,
        conclusion,
        of,
        id,
        exit,
        answer,
    } = mutation;
    let before = standing::at(&store::log(conn)?, i64::MAX, &|_| true);
    let named =
        |name: String| standing::named(&before, &name).ok_or(praxis_graph::Error::NoClaim(name));
    let stated = statement.is_some() || !premises.is_empty() || conclusion.is_some();
    let parts = Parts {
        statement: statement.unwrap_or_default().into_bytes(),
        premises: premises.into_iter().map(named).collect::<Result<_, _>>()?,
        conclusion: conclusion.map(named).transpose()?,
    };
    let (of, id) = (of.map(named).transpose()?, id.map(named).transpose()?);
    let touched = match (stated, of, id, exit, answer) {
        (true, None, None, None, None) => store::claim(conn, &parts).map_err(Error::from),
        (true, Some(of), None, None, None) => store::revise(conn, &parts, &of).map_err(Error::from),
        (false, None, Some(id), Some(code), answer) => store::execute(
            conn,
            &id,
            machine,
            code,
            answer.unwrap_or_default().as_bytes(),
        )
        .map(|_| id)
        .map_err(Error::from),
        _ => Err(Error::Write),
    }?;
    let graph = standing::at(&store::log(conn)?, i64::MAX, &|_| true);
    Ok(Listing {
        claims: graph
            .order
            .iter()
            .filter(|id| **id == touched || !before.claims.contains_key(*id))
            .cloned()
            .collect(),
        live: store::live(conn)?,
        graph,
    })
}
