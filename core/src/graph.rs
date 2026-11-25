use crate::store::Store;
use crate::{Error, Result};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::fmt;
use std::ops::ControlFlow;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    NoStatement,
    StatementBesidePremises,
    ConclusionAlone,
    ConclusionWithPremises(String),
    RevisionOfItself,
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
            Self::RevisionOfItself => f.write_str("a claim is no revision of itself"),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Parts {
    pub statement: Vec<u8>,
    pub premises: BTreeSet<String>,
    pub conclusion: Option<String>,
}

impl Parts {
    pub fn id(&self) -> String {
        entry_id(
            "claim",
            &[
                self.premises
                    .iter()
                    .map(|premise| format!("premise {premise}\n"))
                    .chain(
                        self.conclusion
                            .iter()
                            .map(|conclusion| format!("conclusion {conclusion}\n")),
                    )
                    .chain([String::from("\n")])
                    .collect::<String>()
                    .as_bytes(),
                self.statement.as_slice(),
            ]
            .concat(),
        )
    }
}

fn entry_id(word: &str, content: &[u8]) -> String {
    Sha256::digest([format!("{word} {}\0", content.len()).as_bytes(), content].concat())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Work {
    pub machine: String,
    pub context: String,
    pub trace: String,
    pub answer: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Execution {
    pub id: String,
    pub work: Work,
    pub code: i32,
    pub time: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Detail {
    Claim(Parts),
    Revise { of: String },
    Execute(Execution),
}

impl Detail {
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Claim(_) => "claim",
            Self::Revise { .. } => "revise",
            Self::Execute(_) => "execute",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    pub seq: i64,
    pub claim: String,
    pub ts: String,
    pub detail: Detail,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Token {
    pub(crate) claim: String,
    pub(crate) machine: String,
    pub(crate) epoch: i64,
}

pub fn claim(store: &mut Store, parts: &Parts) -> Result<String> {
    let tx = store
        .conn
        .transaction_with_behavior(TransactionBehavior::Immediate)?;
    let id = put(&tx, &resolved(&tx, parts)?)?;
    tx.commit()?;
    Ok(id)
}

const BUILT_FROM: &str = "
SELECT p.claim FROM premise p
WHERE p.premise = ?1
  AND NOT EXISTS (
    SELECT 1 FROM revision r WHERE r.of = p.claim
      AND r.seq > coalesce((SELECT max(i.seq) FROM revision i WHERE i.claim = p.claim), 0))
ORDER BY p.claim";

const QUEUE_FOR_ITS_ACCEPTS: &str = "
INSERT INTO queue (claim, machine)
SELECT DISTINCT ?1, e.machine FROM log_execute e JOIN log l ON l.seq = e.seq
WHERE l.claim = ?2 AND e.code = 0
ORDER BY e.machine";

pub fn revise(store: &mut Store, parts: &Parts, of: &str) -> Result<String> {
    let tx = store
        .conn
        .transaction_with_behavior(TransactionBehavior::Immediate)?;
    let of = resolve(&tx, of)?;
    let id = put(&tx, &resolved(&tx, parts)?)?;
    (id != of)
        .then_some(())
        .ok_or(Error::Refused(Refusal::RevisionOfItself))?;
    match std::iter::repeat(()).try_fold(vec![(id.clone(), of)], |revisions, ()| {
        match revisions
            .iter()
            .map(|(revision, of)| {
                append(&tx, None, revision, &Detail::Revise { of: of.clone() })?;
                tx.prepare_cached(BUILT_FROM)?
                    .query_map([of], |r| r.get::<_, String>(0))?
                    .collect::<rusqlite::Result<Vec<String>>>()?
                    .into_iter()
                    .map(|from| {
                        let named = self::parts(&tx, &from)?;
                        let again = put(
                            &tx,
                            &Parts {
                                premises: named
                                    .premises
                                    .iter()
                                    .map(|premise| {
                                        if premise == of {
                                            revision.clone()
                                        } else {
                                            premise.clone()
                                        }
                                    })
                                    .collect(),
                                ..named
                            },
                        )?;
                        tx.execute(QUEUE_FOR_ITS_ACCEPTS, params![again, from])?;
                        Ok((again, from))
                    })
                    .collect::<Result<Vec<_>>>()
            })
            .collect::<Result<Vec<_>>>()
        {
            Err(e) => ControlFlow::Break(Err(e)),
            Ok(built) if built.iter().all(Vec::is_empty) => ControlFlow::Break(Ok(())),
            Ok(built) => ControlFlow::Continue(built.concat()),
        }
    }) {
        ControlFlow::Break(ended) => ended,
        ControlFlow::Continue(_) => Ok(()),
    }?;
    tx.commit()?;
    Ok(id)
}

pub(crate) fn record(
    conn: &mut Connection,
    fence: Option<&Token>,
    claim: &str,
    work: &Work,
    code: i32,
) -> Result<String> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    known(&tx, claim)?;
    let time: String = tx.query_row("SELECT strftime('%Y-%m-%dT%H:%M:%fZ', 'now')", [], |r| {
        r.get(0)
    })?;
    let id = entry_id(
        "execution",
        format!(
            "machine {}\nclaim {claim}\nexit {code}\nanswer {}\ntime {time}\n",
            work.machine, work.answer
        )
        .as_bytes(),
    );
    append(
        &tx,
        fence,
        claim,
        &Detail::Execute(Execution {
            id: id.clone(),
            work: work.clone(),
            code,
            time,
        }),
    )?;
    tx.commit()?;
    Ok(id)
}

pub fn enqueue(store: &mut Store, entries: &[(String, String)]) -> Result<()> {
    let tx = store
        .conn
        .transaction_with_behavior(TransactionBehavior::Immediate)?;
    entries
        .iter()
        .map(|(claim, machine)| {
            tx.execute(
                "INSERT INTO queue (claim, machine) VALUES (?1, ?2)",
                params![resolve(&tx, claim)?, machine],
            )
            .map_err(Error::from)
        })
        .collect::<Result<Vec<usize>>>()?;
    tx.commit().map_err(Error::from)
}

fn known(conn: &Connection, id: &str) -> Result<i64> {
    conn.query_row(
        "SELECT seq FROM log WHERE claim = ?1 AND type = 'claim'",
        [id],
        |r| r.get(0),
    )
    .optional()?
    .ok_or_else(|| Error::NoClaim(id.to_owned()))
}

pub(crate) fn resolve(conn: &Connection, name: &str) -> Result<String> {
    match name
        .strip_prefix("px-")
        .and_then(|n| n.parse::<i64>().ok())
        .filter(|n| *n > 0)
    {
        Some(n) => conn
            .query_row(
                "SELECT claim FROM log WHERE type = 'claim' ORDER BY seq LIMIT 1 OFFSET ?1",
                [n - 1],
                |r| r.get(0),
            )
            .optional()?
            .ok_or_else(|| Error::NoClaim(name.to_owned())),
        None => known(conn, name).map(|_| name.to_owned()),
    }
}

fn resolved(conn: &Connection, parts: &Parts) -> Result<Parts> {
    Ok(Parts {
        statement: parts.statement.clone(),
        premises: parts
            .premises
            .iter()
            .map(|premise| resolve(conn, premise))
            .collect::<Result<_>>()?,
        conclusion: parts
            .conclusion
            .as_deref()
            .map(|conclusion| resolve(conn, conclusion))
            .transpose()?,
    })
}

fn put(conn: &Connection, parts: &Parts) -> Result<String> {
    match (
        parts.statement.is_empty(),
        parts.premises.is_empty(),
        &parts.conclusion,
    ) {
        (true, true, None) => Err(Refusal::NoStatement),
        (_, true, Some(_)) => Err(Refusal::ConclusionAlone),
        (false, false, _) => Err(Refusal::StatementBesidePremises),
        (false, true, None) | (true, false, _) => Ok(()),
    }
    .map_err(Error::Refused)?;
    parts
        .conclusion
        .iter()
        .map(|conclusion| match self::parts(conn, conclusion) {
            Ok(named) if named.premises.is_empty() => Ok(()),
            Ok(_) => Err(Error::Refused(Refusal::ConclusionWithPremises(
                conclusion.clone(),
            ))),
            Err(e) => Err(e),
        })
        .collect::<Result<Vec<()>>>()?;
    let id = parts.id();
    match known(conn, &id) {
        Ok(_) => Ok(id),
        Err(Error::NoClaim(_)) => {
            append(conn, None, &id, &Detail::Claim(parts.clone())).map(|()| id)
        }
        Err(e) => Err(e),
    }
}

fn append(conn: &Connection, fence: Option<&Token>, claim: &str, detail: &Detail) -> Result<()> {
    let seq: i64 = conn.query_row(
        "INSERT INTO log (claim, type) VALUES (?1, ?2) RETURNING seq",
        params![claim, detail.kind()],
        |r| r.get(0),
    )?;
    fence
        .map(|token| {
            conn.execute(
                "INSERT INTO log_fence (seq, machine, epoch) VALUES (?1, ?2, ?3)",
                params![seq, token.machine, token.epoch],
            )
        })
        .transpose()?;
    match detail {
        Detail::Claim(parts) => {
            conn.execute(
                "INSERT INTO log_claim (seq, statement) VALUES (?1, ?2)",
                params![seq, parts.statement],
            )?;
            parts
                .premises
                .iter()
                .map(|premise| {
                    conn.execute(
                        "INSERT INTO log_claim_premise (seq, premise) VALUES (?1, ?2)",
                        params![seq, premise],
                    )
                })
                .collect::<rusqlite::Result<Vec<usize>>>()?;
            parts
                .conclusion
                .iter()
                .map(|conclusion| {
                    conn.execute(
                        "INSERT INTO log_claim_conclusion (seq, conclusion) VALUES (?1, ?2)",
                        params![seq, conclusion],
                    )
                })
                .collect::<rusqlite::Result<Vec<usize>>>()
                .map(drop)
        }
        Detail::Revise { of } => conn
            .execute(
                "INSERT INTO log_revise (seq, of) VALUES (?1, ?2)",
                params![seq, of],
            )
            .map(drop),
        Detail::Execute(execution) => conn
            .execute(
                "INSERT INTO log_execute (seq, id, machine, code, answer, time, context, trace)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    seq,
                    execution.id,
                    execution.work.machine,
                    execution.code,
                    execution.work.answer,
                    execution.time,
                    execution.work.context,
                    execution.work.trace
                ],
            )
            .map(drop),
    }
    .map_err(Error::from)
}

pub(crate) fn entry(conn: &Connection, seq: i64) -> rusqlite::Result<Parts> {
    Ok(Parts {
        statement: conn
            .prepare_cached("SELECT statement FROM log_claim WHERE seq = ?1")?
            .query_row([seq], |r| r.get(0))?,
        premises: conn
            .prepare_cached("SELECT premise FROM log_claim_premise WHERE seq = ?1")?
            .query_map([seq], |r| r.get(0))?
            .collect::<rusqlite::Result<_>>()?,
        conclusion: conn
            .prepare_cached("SELECT conclusion FROM log_claim_conclusion WHERE seq = ?1")?
            .query_row([seq], |r| r.get(0))
            .optional()?,
    })
}

pub(crate) fn parts(conn: &Connection, claim: &str) -> Result<Parts> {
    entry(conn, known(conn, claim)?).map_err(Error::from)
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Live {
    pub(crate) leased: BTreeSet<(String, String)>,
    pub(crate) queued: Vec<(String, String)>,
}

const QUEUED: &str = "
SELECT q.claim, q.machine FROM queue q
WHERE q.id > coalesce((
  SELECT t.entry FROM token t WHERE t.claim = q.claim AND t.machine = q.machine), 0)
GROUP BY q.claim, q.machine
ORDER BY min(q.id)";

pub(crate) fn live(conn: &Connection) -> Result<Live> {
    Ok(Live {
        leased: conn
            .prepare("SELECT claim, machine FROM token WHERE expires > unixepoch('subsec')")?
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<rusqlite::Result<_>>()?,
        queued: conn
            .prepare(QUEUED)?
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<rusqlite::Result<_>>()?,
    })
}
