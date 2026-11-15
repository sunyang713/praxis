//! Truth: claims, the log, the three edge types, the projections and
//! their snapshot, and the claim mutex (`token`, `receipt`). Holds hashes as
//! values, never the CAS (`praxis-automata-spec.md:747`, `:761`).
//!
//! Every write is one of six events (complete-spec `:28-36`, and `revise` by
//! PD23), appended to the log and projected in the same transaction.
//! The log reads back as typed entries (`log`), and any prefix of it replays
//! into a graph held in memory (`at`). The invariants are
//! constraints and triggers in `schema.sql`, the claim mutex's included
//! (P13). Two checks are here: that an event's claim exists, and acyclicity,
//! which walks a closure.

use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::num::NonZeroI32;
use std::time::Duration;

#[derive(Debug)]
pub enum Error {
    Sql(rusqlite::Error),
    NoClaim(String),
    NoNewClaim(usize),
    Held(String),
    Lapsed(String),
    Cycle,
    UnknownEvent(String),
    /// A work row's `end` and `code` that no `End` names.
    UnknownEnd(String, i32),
}

pub type Result<T> = std::result::Result<T, Error>;

impl From<rusqlite::Error> for Error {
    fn from(e: rusqlite::Error) -> Self {
        Self::Sql(e)
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sql(e) => write!(f, "{e}"),
            Self::NoClaim(id) => write!(f, "no claim {id}"),
            Self::NoNewClaim(i) => write!(f, "compose has no new claim {i}"),
            Self::Held(id) => write!(f, "a live lease holds {id}"),
            Self::Lapsed(id) => write!(f, "the lease on {id} lapsed or was superseded"),
            Self::Cycle => write!(f, "compose would close a cycle"),
            Self::UnknownEvent(kind) => write!(f, "unknown event type {kind}"),
            Self::UnknownEnd(end, code) => write!(f, "no end is {end} with code {code}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Sql(e) => Some(e),
            Self::NoClaim(_)
            | Self::NoNewClaim(_)
            | Self::Held(_)
            | Self::Lapsed(_)
            | Self::Cycle
            | Self::UnknownEvent(_)
            | Self::UnknownEnd(..) => None,
        }
    }
}

/// An endpoint in a compose: a claim it creates, by index, or one that exists.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ref {
    New(usize),
    Existing(String),
}

/// A compose's new claims (requests) and its edges. Each edge reads
/// `(claim, other)`: claim is a part of, depends on, or supersedes other.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Compose {
    pub claims: Vec<String>,
    pub parts: Vec<(Ref, Ref)>,
    pub deps: Vec<(Ref, Ref)>,
    pub supersedes: Vec<(Ref, Ref)>,
}

pub type Edges = Vec<(String, String)>;

/// One event's typed detail, with every reference resolved to an id. A
/// compose's `claims` pairs each new id with its request; each edge reads as
/// in `Compose`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    Claim {
        request: String,
    },
    Compose {
        claims: Edges,
        parts: Edges,
        deps: Edges,
        supersedes: Edges,
    },
    Revise {
        request: String,
    },
    /// The work that answered (PD43).
    Prove(Work),
    Accept,
    Reject,
}

/// One execution of a machine on a claim, as the four CAS hashes it leaves
/// (PD43), held as text: what ran, what it read on stdin, what it wrote on
/// stderr, and what it wrote on stdout. A prove carries the work that
/// answered, and it is the claim's proof.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Work {
    pub machine: String,
    pub context: String,
    pub trace: String,
    pub answer: String,
}

/// How a work ended (PD44).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    /// Exit 0: its stdout is its answer.
    Answered,
    Exit(NonZeroI32),
    /// The signal's number.
    Signal(i32),
    /// The limit; then the exit code or the signal's number that ended it.
    Timeout(i32),
}

impl End {
    // The `end` and `code` columns of `work`.
    fn columns(self) -> (&'static str, i32) {
        match self {
            Self::Answered => ("answered", 0),
            Self::Exit(code) => ("exit", code.get()),
            Self::Signal(signal) => ("signal", signal),
            Self::Timeout(code) => ("timeout", code),
        }
    }
}

/// One row of `work`: an execution of a machine on a claim, as `record`
/// wrote it. `id` numbers the rows in the order recorded; the times are UTC,
/// ISO 8601, to the millisecond, as the log's are.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Execution {
    pub id: i64,
    pub claim: String,
    pub work: Work,
    pub end: End,
    pub started: String,
    pub ended: String,
}

impl Event {
    /// The event's type as the log stores it.
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Claim { .. } => "claim",
            Self::Compose { .. } => "compose",
            Self::Revise { .. } => "revise",
            Self::Prove(_) => "prove",
            Self::Accept => "accept",
            Self::Reject => "reject",
        }
    }
}

/// One event of the log: its sequence number, the claim it is written on, and
/// its time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub seq: i64,
    pub claim: String,
    pub ts: String,
    pub event: Event,
}

impl Entry {
    /// Every claim the event names: the claim it is written on and, for a
    /// compose, each claim it creates and both ends of each edge. A claim's
    /// history is the entries that name it.
    pub fn names(&self) -> BTreeSet<&str> {
        let detail: Vec<&str> = match &self.event {
            Event::Compose {
                claims,
                parts,
                deps,
                supersedes,
            } => claims
                .iter()
                .map(|(id, _)| id.as_str())
                .chain(
                    [parts, deps, supersedes]
                        .into_iter()
                        .flatten()
                        .flat_map(|(a, b)| [a.as_str(), b.as_str()]),
                )
                .collect(),
            Event::Claim { .. }
            | Event::Revise { .. }
            | Event::Prove(_)
            | Event::Accept
            | Event::Reject => Vec::new(),
        };
        std::iter::once(self.claim.as_str()).chain(detail).collect()
    }
}

/// A lease on a claim (PD10, P13): the claim and the epoch it was granted at.
/// Made only by `acquire`, extended by `renew`, spent by `release`. The
/// database, not this value, decides whether it is still live.
#[derive(Debug, PartialEq, Eq)]
pub struct Token {
    claim: String,
    epoch: i64,
}

impl Token {
    pub fn claim(&self) -> &str {
        &self.claim
    }

    pub fn epoch(&self) -> i64 {
        self.epoch
    }
}

pub fn init(conn: &Connection) -> Result<()> {
    conn.execute_batch(include_str!("schema.sql"))
        .map_err(Error::from)
}

pub fn claim(conn: &mut Connection, request: &str) -> Result<String> {
    append(conn, None, |tx| {
        fresh(tx, 1).map(|ids| {
            let id = ids.concat();
            (
                id.clone(),
                Event::Claim {
                    request: request.to_owned(),
                },
                id,
            )
        })
    })
}

/// Creates `plan.claims` and its edges under `parent` as one event; returns
/// the new ids in plan order.
pub fn compose(conn: &mut Connection, parent: &str, plan: &Compose) -> Result<Vec<String>> {
    append(conn, None, |tx| {
        let ids = fresh(tx, plan.claims.len())?;
        let at = |r: &Ref| match r {
            Ref::New(i) => ids.get(*i).cloned().ok_or(Error::NoNewClaim(*i)),
            Ref::Existing(id) => exists(tx, id)?
                .then(|| id.clone())
                .ok_or_else(|| Error::NoClaim(id.clone())),
        };
        let resolve = |edges: &[(Ref, Ref)]| {
            edges
                .iter()
                .map(|(a, b)| Ok((at(a)?, at(b)?)))
                .collect::<Result<Edges>>()
        };
        let event = Event::Compose {
            claims: ids
                .iter()
                .cloned()
                .zip(plan.claims.iter().cloned())
                .collect(),
            parts: resolve(&plan.parts)?,
            deps: resolve(&plan.deps)?,
            supersedes: resolve(&plan.supersedes)?,
        };
        Ok((parent.to_owned(), event, ids))
    })
}

/// Sets a new request on the claim, keeping its id (PD23). Its truth clears
/// as `reject` clears it; its proof stays, and is stale, since it answered
/// the old request. Refused while a live lease holds the claim.
pub fn revise(conn: &mut Connection, claim: &str, request: &str) -> Result<()> {
    append(conn, None, |_| {
        Ok((
            claim.to_owned(),
            Event::Revise {
                request: request.to_owned(),
            },
            (),
        ))
    })
}

/// Attaches `work`, which answered, as the claim's proof, outside any lease
/// (the human path, complete-spec `:562`).
pub fn prove(conn: &mut Connection, claim: &str, work: &Work) -> Result<()> {
    append(conn, None, |_| {
        Ok((claim.to_owned(), Event::Prove(work.clone()), ()))
    })
}

/// Proves as the lease holder: the event records the token's epoch, and the
/// log refuses it unless that epoch is the claim's live one.
pub fn prove_holding(conn: &mut Connection, token: &Token, work: &Work) -> Result<()> {
    append(conn, Some(token.epoch), |_| {
        Ok((token.claim.clone(), Event::Prove(work.clone()), ()))
    })
}

/// Records one execution of a machine on the claim, however it ended
/// (PD39), begun at `started`, in Unix seconds, and ended now. No event: a
/// work is live state, and a prove that follows is its own write, so the
/// record stands even when that prove is refused.
pub fn record(conn: &Connection, claim: &str, work: &Work, end: End, started: f64) -> Result<()> {
    let (end, code) = end.columns();
    conn.execute(
        "INSERT INTO work (claim, machine, context, trace, answer, \"end\", code, started)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, strftime('%Y-%m-%dT%H:%M:%fZ', ?8, 'unixepoch'))",
        params![
            claim,
            work.machine,
            work.context,
            work.trace,
            work.answer,
            end,
            code,
            started
        ],
    )
    .map(drop)
    .map_err(Error::from)
}

/// Adds a piece of the trace the lease holder's machine is writing, as it
/// arrives (PD55). Unfenced, as `record` is: the trace is live state, and
/// the last pieces of a run that outlasted its lease still belong to it.
pub fn stream(conn: &Connection, token: &Token, piece: &[u8]) -> Result<()> {
    conn.execute(
        "INSERT INTO trace (claim, epoch, bytes) VALUES (?1, ?2, ?3)",
        params![token.claim, token.epoch, piece],
    )
    .map(drop)
    .map_err(Error::from)
}

/// A run's trace as far as it has arrived (PD55): the epoch of the lease the
/// run holds or held, whether that lease is live, and its pieces joined.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trace {
    pub epoch: i64,
    pub live: bool,
    pub bytes: Vec<u8>,
}

/// The trace of the claim's last run under a lease, from the start, read in
/// one statement. A run writes its pieces before it releases its lease, so a
/// read that finds the lease no longer live finds every piece. `None` when
/// no run has held the claim.
pub fn trace(conn: &Connection, claim: &str) -> Result<Option<Trace>> {
    let rows: Vec<(i64, bool, Option<Vec<u8>>)> = conn
        .prepare(
            "SELECT k.epoch, k.expires > unixepoch('subsec'), t.bytes
             FROM token k LEFT JOIN trace t ON t.claim = k.claim AND t.epoch = k.epoch
             WHERE k.claim = ?1 ORDER BY t.id",
        )?
        .query_map([claim], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
        .collect::<rusqlite::Result<_>>()?;
    Ok(rows.first().map(|&(epoch, live, _)| Trace {
        epoch,
        live,
        bytes: rows
            .iter()
            .filter_map(|(_, _, piece)| piece.as_deref())
            .collect::<Vec<&[u8]>>()
            .concat(),
    }))
}

/// Puts each of `claims` on the queue, in order (PD58). No event: the queue
/// is live state. Refused whole when one names no claim.
pub fn enqueue(conn: &mut Connection, claims: &[String]) -> Result<()> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    claims.iter().try_for_each(|claim| {
        exists(&tx, claim)?
            .then_some(())
            .ok_or_else(|| Error::NoClaim(claim.clone()))?;
        tx.execute("INSERT INTO queue (claim) VALUES (?1)", [claim])
            .map(drop)
            .map_err(Error::from)
    })?;
    tx.commit().map_err(Error::from)
}

/// The database's clock, in Unix seconds: the one clock every holder shares.
pub fn now(conn: &Connection) -> Result<f64> {
    conn.query_row("SELECT unixepoch('subsec')", [], |r| r.get(0))
        .map_err(Error::from)
}

pub fn accept(conn: &mut Connection, claim: &str) -> Result<()> {
    append(conn, None, |_| Ok((claim.to_owned(), Event::Accept, ())))
}

/// Clears the claim's truth and, transitively, that of every claim it is a
/// part of and every claim that depends on it (complete-spec `:381`), and
/// takes the claim's own proof off, so it is open again (PD52). The log and
/// the work keep the proof.
pub fn reject(conn: &mut Connection, claim: &str) -> Result<()> {
    append(conn, None, |_| Ok((claim.to_owned(), Event::Reject, ())))
}

/// Grants a lease of `lease` on the claim at the next epoch, unless a live
/// lease holds it (`Held`). One statement: the take-over condition is its
/// `WHERE`.
pub fn acquire(conn: &Connection, claim: &str, holder: &str, lease: Duration) -> Result<Token> {
    conn.query_row(
        "INSERT INTO token (claim, holder, epoch, expires, started)
         VALUES (?1, ?2, 1, unixepoch('subsec') + ?3, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
         ON CONFLICT (claim) DO UPDATE
           SET holder = excluded.holder, epoch = token.epoch + 1, expires = excluded.expires,
               started = excluded.started
           WHERE token.expires <= unixepoch('subsec')
         RETURNING epoch",
        params![claim, holder, lease.as_secs_f64()],
        |r| r.get(0),
    )
    .optional()?
    .map(|epoch| Token {
        claim: claim.to_owned(),
        epoch,
    })
    .ok_or_else(|| Error::Held(claim.to_owned()))
}

/// Extends a live lease to `lease` from now. A lapsed or superseded one is
/// gone: the holder stops (`Lapsed`).
pub fn renew(conn: &Connection, token: &Token, lease: Duration) -> Result<()> {
    conn.execute(
        "UPDATE token SET expires = unixepoch('subsec') + ?3
         WHERE claim = ?1 AND epoch = ?2 AND expires > unixepoch('subsec')",
        params![token.claim, token.epoch, lease.as_secs_f64()],
    )
    .map_err(Error::from)
    .and_then(|n| {
        (n == 1)
            .then_some(())
            .ok_or_else(|| Error::Lapsed(token.claim.clone()))
    })
}

/// Ends a live lease now. The row stays, keeping its epoch.
pub fn release(conn: &Connection, token: Token) -> Result<()> {
    conn.execute(
        "UPDATE token SET expires = unixepoch('subsec')
         WHERE claim = ?1 AND epoch = ?2 AND expires > unixepoch('subsec')",
        params![token.claim, token.epoch],
    )
    .map_err(Error::from)
    .and_then(|n| (n == 1).then_some(()).ok_or(Error::Lapsed(token.claim)))
}

pub fn request(conn: &Connection, claim: &str) -> Result<String> {
    conn.query_row("SELECT request FROM claim WHERE id = ?1", [claim], |r| {
        r.get(0)
    })
    .optional()?
    .ok_or_else(|| Error::NoClaim(claim.to_owned()))
}

/// A claim that another depends on, as a machine downstream will read it:
/// its request, its proof's answer if it has been proven, and whether it is
/// accepted (complete-spec `:155`, before PD37: "Their delegates receive
/// this claim's material through dependency edges").
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Upstream {
    pub claim: String,
    pub request: String,
    pub answer: Option<String>,
    pub accepted: bool,
}

/// What `claim` depends on, in id order.
pub fn dependencies(conn: &Connection, claim: &str) -> Result<Vec<Upstream>> {
    conn.prepare(
        "SELECT d.\"on\", c.request, m.answer, t.claim IS NOT NULL
         FROM dependency d
         JOIN claim c ON c.id = d.\"on\"
         LEFT JOIN proof m ON m.claim = d.\"on\"
         LEFT JOIN truth t ON t.claim = d.\"on\"
         WHERE d.claim = ?1
         ORDER BY d.\"on\"",
    )?
    .query_map([claim], |r| {
        Ok(Upstream {
            claim: r.get(0)?,
            request: r.get(1)?,
            answer: r.get(2)?,
            accepted: r.get(3)?,
        })
    })?
    .collect::<rusqlite::Result<Vec<_>>>()
    .map_err(Error::from)
}

/// A claim as the `claim` projection holds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Claim {
    pub id: String,
    pub request: String,
    pub created: String,
}

/// Every projection, read in one transaction: the graph as of event `seq`
/// (0 before the first), and the leases live at the moment of the read. Each
/// edge reads `(claim, other)`, as in `Compose`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot {
    pub seq: i64,
    /// In creation order: `project` inserts in log order, on append and on
    /// replay alike, and a rowid table numbers each insert one past its
    /// largest rowid.
    pub claims: Vec<Claim>,
    pub part: BTreeSet<(String, String)>,
    pub dependency: BTreeSet<(String, String)>,
    pub supersede: BTreeSet<(String, String)>,
    pub truth: BTreeSet<String>,
    /// Each proven claim's proof: the work that answered it (PD37, PD43).
    pub proof: BTreeMap<String, Work>,
    /// Proven claims whose request was revised since the prove (PD23), or a
    /// dependency of which now holds an answer other than the one recorded
    /// at prove time: one where none was, or none where one was, its proof
    /// rejected (PD52) (complete-spec `:383`: "compare `dep_hashes` against
    /// current dependency hashes").
    pub stale: BTreeSet<String>,
    pub leased: BTreeSet<String>,
    /// The claims on the queue (PD58, PD64), live as `leased` is: each claim
    /// in flight, by when its run started, then each claim with an entry
    /// later than its latest run's start, the lease's or the work's, at the
    /// place of its first entry since. A run uses up the entries before its
    /// start; its claim stays queued while it is in flight, and a killed
    /// run's claim does not come back.
    pub queued: Vec<String>,
}

const QUEUED: &str = "
SELECT claim FROM (
  SELECT claim, 0 AS rank, started AS place FROM token WHERE expires > unixepoch('subsec')
  UNION ALL
  SELECT q.claim, 1, min(q.id) FROM queue q
  WHERE q.claim NOT IN (SELECT claim FROM token WHERE expires > unixepoch('subsec'))
    AND q.ts > coalesce((
      SELECT max(started) FROM (
        SELECT w.started FROM work w WHERE w.claim = q.claim
        UNION ALL SELECT t.started FROM token t WHERE t.claim = q.claim)), '')
  GROUP BY q.claim)
ORDER BY rank, place";

const STALE: &str = "
SELECT d.claim FROM dependency d
JOIN proof mine ON mine.claim = d.claim
LEFT JOIN proof theirs ON theirs.claim = d.\"on\"
LEFT JOIN proof_dep recorded ON recorded.claim = d.claim AND recorded.\"on\" = d.\"on\"
WHERE recorded.answer IS NOT theirs.answer
UNION
SELECT m.claim FROM proof m JOIN claim c ON c.id = m.claim
WHERE m.request IS NOT c.request";

pub fn snapshot(conn: &Connection) -> Result<Snapshot> {
    let tx = conn.unchecked_transaction()?;
    let pairs = |sql: &str| {
        tx.prepare(sql)?
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<rusqlite::Result<BTreeSet<(String, String)>>>()
    };
    let ids = |sql: &str| {
        tx.prepare(sql)?
            .query_map([], |r| r.get(0))?
            .collect::<rusqlite::Result<BTreeSet<String>>>()
    };
    let snapshot = Snapshot {
        seq: tx.query_row("SELECT coalesce(max(seq), 0) FROM log", [], |r| r.get(0))?,
        claims: tx
            .prepare("SELECT id, request, created FROM claim ORDER BY rowid")?
            .query_map([], |r| {
                Ok(Claim {
                    id: r.get(0)?,
                    request: r.get(1)?,
                    created: r.get(2)?,
                })
            })?
            .collect::<rusqlite::Result<_>>()?,
        part: pairs("SELECT claim, of FROM part")?,
        dependency: pairs("SELECT claim, \"on\" FROM dependency")?,
        supersede: pairs("SELECT claim, of FROM supersede")?,
        truth: ids("SELECT claim FROM truth")?,
        proof: tx
            .prepare("SELECT claim, machine, context, trace, answer FROM proof")?
            .query_map([], |r| {
                Ok((
                    r.get(0)?,
                    Work {
                        machine: r.get(1)?,
                        context: r.get(2)?,
                        trace: r.get(3)?,
                        answer: r.get(4)?,
                    },
                ))
            })?
            .collect::<rusqlite::Result<_>>()?,
        stale: ids(STALE)?,
        leased: ids("SELECT claim FROM token WHERE expires > unixepoch('subsec')")?,
        queued: tx
            .prepare(QUEUED)?
            .query_map([], |r| r.get(0))?
            .collect::<rusqlite::Result<_>>()?,
    };
    tx.commit()?;
    Ok(snapshot)
}

/// The log in order, each event with its typed detail.
pub fn log(conn: &Connection) -> Result<Vec<Entry>> {
    let rows: Vec<(i64, String, String, String)> = conn
        .prepare("SELECT seq, claim, type, ts FROM log ORDER BY seq")?
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?
        .collect::<rusqlite::Result<_>>()?;
    rows.into_iter()
        .map(|(seq, claim, kind, ts)| {
            let edges = |table: &str, other: &str| {
                conn.prepare_cached(&format!(
                    "SELECT claim, {other} FROM {table} WHERE seq = ?1 ORDER BY rowid"
                ))?
                .query_map([seq], |r| Ok((r.get(0)?, r.get(1)?)))?
                .collect::<rusqlite::Result<Edges>>()
            };
            let one = |sql: &str| {
                conn.prepare_cached(sql)?
                    .query_row([seq], |r| r.get::<_, String>(0))
            };
            let event = match kind.as_str() {
                "claim" => Ok(Event::Claim {
                    request: one("SELECT request FROM log_claim WHERE seq = ?1")?,
                }),
                "compose" => Ok(Event::Compose {
                    claims: edges("log_compose_claim", "request")?,
                    parts: edges("log_compose_part", "of")?,
                    deps: edges("log_compose_dep", "\"on\"")?,
                    supersedes: edges("log_compose_supersede", "of")?,
                }),
                "revise" => Ok(Event::Revise {
                    request: one("SELECT request FROM log_revise WHERE seq = ?1")?,
                }),
                "prove" => Ok(Event::Prove(
                    conn.prepare_cached(
                        "SELECT machine, context, trace, answer FROM log_prove WHERE seq = ?1",
                    )?
                    .query_row([seq], |r| {
                        Ok(Work {
                            machine: r.get(0)?,
                            context: r.get(1)?,
                            trace: r.get(2)?,
                            answer: r.get(3)?,
                        })
                    })?,
                )),
                "accept" => Ok(Event::Accept),
                "reject" => Ok(Event::Reject),
                other => Err(Error::UnknownEvent(other.to_owned())),
            }?;
            Ok(Entry {
                seq,
                claim,
                ts,
                event,
            })
        })
        .collect()
}

/// Every execution recorded, in the order recorded. The work is live state,
/// not the log's, so no snapshot holds it.
pub fn work(conn: &Connection) -> Result<Vec<Execution>> {
    type Row = (i64, String, Work, String, i32, String, String);
    let rows: Vec<Row> = conn
        .prepare(
            "SELECT id, claim, machine, context, trace, answer, \"end\", code, started, ended
             FROM work ORDER BY id",
        )?
        .query_map([], |r| {
            Ok((
                r.get(0)?,
                r.get(1)?,
                Work {
                    machine: r.get(2)?,
                    context: r.get(3)?,
                    trace: r.get(4)?,
                    answer: r.get(5)?,
                },
                r.get(6)?,
                r.get(7)?,
                r.get(8)?,
                r.get(9)?,
            ))
        })?
        .collect::<rusqlite::Result<_>>()?;
    rows.into_iter()
        .map(|(id, claim, work, end, code, started, ended)| {
            // `End::columns` read back; the table's checks admit no other
            // pair.
            let end = match (end.as_str(), NonZeroI32::new(code)) {
                ("answered", None) => Ok(End::Answered),
                ("exit", Some(code)) => Ok(End::Exit(code)),
                ("signal", _) => Ok(End::Signal(code)),
                ("timeout", _) => Ok(End::Timeout(code)),
                (other, _) => Err(Error::UnknownEnd(other.to_owned(), code)),
            }?;
            Ok(Execution {
                id,
                claim,
                work,
                end,
                started,
                ended,
            })
        })
        .collect()
}

/// The graph as it stood after event `seq`: the log's prefix replayed, by
/// the projector every write uses, into a store held in memory. A lease is
/// live state, not the log's, so none is live there.
pub fn at(conn: &Connection, seq: i64) -> Result<Snapshot> {
    let past = Connection::open_in_memory()?;
    init(&past)?;
    let tx = past.unchecked_transaction()?;
    log(conn)?
        .iter()
        .take_while(|entry| entry.seq <= seq)
        .try_for_each(|entry| {
            tx.execute(
                "INSERT INTO log (seq, claim, type, ts) VALUES (?1, ?2, ?3, ?4)",
                params![entry.seq, entry.claim, entry.event.kind(), entry.ts],
            )?;
            detail(&tx, entry)?;
            project(&tx, entry)
        })?;
    tx.commit()?;
    snapshot(&past)
}

/// Replays the log from the first event into empty projections. The
/// token table is live state and keeps its rows.
pub fn rebuild(conn: &mut Connection) -> Result<()> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    tx.execute_batch(
        "PRAGMA defer_foreign_keys = ON;
         DELETE FROM proof_dep; DELETE FROM proof; DELETE FROM truth;
         DELETE FROM supersede; DELETE FROM dependency; DELETE FROM part;
         DELETE FROM claim;",
    )?;
    log(&tx)?.iter().try_for_each(|entry| project(&tx, entry))?;
    tx.commit().map_err(Error::from)
}

const COMPOSE_LOG: [&str; 4] = [
    "INSERT INTO log_compose_claim (seq, claim, request) VALUES (?1, ?2, ?3)",
    "INSERT INTO log_compose_part (seq, claim, of) VALUES (?1, ?2, ?3)",
    "INSERT INTO log_compose_dep (seq, claim, \"on\") VALUES (?1, ?2, ?3)",
    "INSERT INTO log_compose_supersede (seq, claim, of) VALUES (?1, ?2, ?3)",
];

// One command, one event: check, log, project, all in one write transaction.
// `build` runs inside it, so the ids it allocates cannot race another writer.
// `fence` is the epoch of the lease the event is written under, if any.
fn append<T>(
    conn: &mut Connection,
    fence: Option<i64>,
    build: impl FnOnce(&Transaction) -> Result<(String, Event, T)>,
) -> Result<T> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let (claim, event, out) = build(&tx)?;
    // A claim event names a fresh id; every other event names a claim that
    // exists.
    match &event {
        Event::Claim { .. } => Ok(()),
        Event::Compose { .. }
        | Event::Revise { .. }
        | Event::Prove(_)
        | Event::Accept
        | Event::Reject => exists(&tx, &claim)?
            .then_some(())
            .ok_or_else(|| Error::NoClaim(claim.clone())),
    }?;
    let (seq, ts): (i64, String) = tx.query_row(
        "INSERT INTO log (claim, type) VALUES (?1, ?2) RETURNING seq, ts",
        params![claim, event.kind()],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    fence
        .map(|epoch| {
            tx.execute(
                "INSERT INTO log_fence (seq, epoch) VALUES (?1, ?2)",
                params![seq, epoch],
            )
        })
        .transpose()?;
    let entry = Entry {
        seq,
        claim,
        ts,
        event,
    };
    detail(&tx, &entry)?;
    project(&tx, &entry)?;
    tx.commit()?;
    Ok(out)
}

// The event's typed detail, into the log's detail tables.
fn detail(tx: &Transaction, entry: &Entry) -> Result<()> {
    let seq = entry.seq;
    match &entry.event {
        Event::Claim { request } => tx
            .execute(
                "INSERT INTO log_claim (seq, request) VALUES (?1, ?2)",
                params![seq, request],
            )
            .map(drop),
        Event::Compose {
            claims,
            parts,
            deps,
            supersedes,
        } => COMPOSE_LOG
            .iter()
            .zip([claims, parts, deps, supersedes])
            .try_for_each(|(sql, rows)| {
                rows.iter()
                    .try_for_each(|(a, b)| tx.execute(sql, params![seq, a, b]).map(drop))
            }),
        Event::Revise { request } => tx
            .execute(
                "INSERT INTO log_revise (seq, request) VALUES (?1, ?2)",
                params![seq, request],
            )
            .map(drop),
        Event::Prove(work) => tx
            .execute(
                "INSERT INTO log_prove (seq, machine, context, trace, answer)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![seq, work.machine, work.context, work.trace, work.answer],
            )
            .map(drop),
        Event::Accept | Event::Reject => Ok(()),
    }
    .map_err(Error::from)
}

fn exists(tx: &Transaction, id: &str) -> Result<bool> {
    tx.query_row(
        "SELECT EXISTS (SELECT 1 FROM claim WHERE id = ?1)",
        [id],
        |r| r.get(0),
    )
    .map_err(Error::from)
}

fn fresh(tx: &Transaction, n: usize) -> Result<Vec<String>> {
    tx.query_row("SELECT count(*) FROM claim", [], |r| r.get::<_, i64>(0))
        .map(|count| (count + 1..).take(n).map(|k| format!("px-{k}")).collect())
        .map_err(Error::from)
}

const COMPOSE_EDGES: [&str; 3] = [
    "INSERT INTO part (claim, of) VALUES (?1, ?2)",
    "INSERT INTO dependency (claim, \"on\") VALUES (?1, ?2)",
    "INSERT INTO supersede (claim, of) VALUES (?1, ?2)",
];

// A cycle through the combined graph must pass through an edge this compose
// added, so the walk starts from those edges only (complete-spec `:132`).
const CYCLE: &str = "
WITH RECURSIVE
  edge(a, b) AS (
    SELECT claim, of FROM part
    UNION ALL SELECT claim, \"on\" FROM dependency
    UNION ALL SELECT claim, of FROM supersede),
  reach(origin, node) AS (
    SELECT claim, of FROM log_compose_part WHERE seq = ?1
    UNION ALL SELECT claim, \"on\" FROM log_compose_dep WHERE seq = ?1
    UNION ALL SELECT claim, of FROM log_compose_supersede WHERE seq = ?1
    UNION SELECT reach.origin, edge.b FROM reach JOIN edge ON edge.a = reach.node)
SELECT EXISTS (SELECT 1 FROM reach WHERE origin = node)";

// The truth a reject or a revise clears: the claim's, and that of every claim
// reached from it up a part edge or back along a dependency edge.
const CLEAR_TRUTH: &str = "
WITH RECURSIVE hit(id) AS (
  SELECT ?1
  UNION SELECT part.of FROM part JOIN hit ON part.claim = hit.id
  UNION SELECT dependency.claim FROM dependency JOIN hit ON dependency.\"on\" = hit.id)
DELETE FROM truth WHERE claim IN (SELECT id FROM hit)";

// The event's effect on the projections. Replay calls this alone.
fn project(tx: &Transaction, entry: &Entry) -> Result<()> {
    let Entry {
        seq,
        claim,
        ts,
        event,
    } = entry;
    let insert_claim = |id: &str, request: &str| {
        tx.execute(
            "INSERT INTO claim (id, request, created) VALUES (?1, ?2, ?3)",
            params![id, request, ts],
        )
        .map(drop)
    };
    match event {
        Event::Claim { request } => insert_claim(claim, request).map_err(Error::from),
        Event::Revise { request } => tx
            .execute(
                "UPDATE claim SET request = ?2 WHERE id = ?1",
                params![claim, request],
            )
            .and_then(|_| tx.execute(CLEAR_TRUTH, [claim]))
            .map(drop)
            .map_err(Error::from),
        Event::Compose {
            claims,
            parts,
            deps,
            supersedes,
        } => {
            claims
                .iter()
                .try_for_each(|(id, request)| insert_claim(id, request))?;
            COMPOSE_EDGES
                .iter()
                .zip([parts, deps, supersedes])
                .try_for_each(|(sql, rows)| {
                    rows.iter()
                        .try_for_each(|(a, b)| tx.execute(sql, params![a, b]).map(drop))
                })?;
            (!tx.query_row(CYCLE, [seq], |r| r.get::<_, bool>(0))?)
                .then_some(())
                .ok_or(Error::Cycle)
        }
        Event::Prove(work) => tx
            .execute(
                "INSERT INTO proof (claim, machine, context, trace, answer, request)
                 SELECT id, ?2, ?3, ?4, ?5, request FROM claim WHERE id = ?1
                 ON CONFLICT (claim) DO UPDATE
                   SET machine = excluded.machine, context = excluded.context,
                       trace = excluded.trace, answer = excluded.answer,
                       request = excluded.request",
                params![claim, work.machine, work.context, work.trace, work.answer],
            )
            .and_then(|_| tx.execute("DELETE FROM proof_dep WHERE claim = ?1", [claim]))
            .and_then(|_| {
                tx.execute(
                    "INSERT INTO proof_dep (claim, \"on\", answer)
                     SELECT d.claim, d.\"on\", m.answer FROM dependency d
                     JOIN proof m ON m.claim = d.\"on\" WHERE d.claim = ?1",
                    [claim],
                )
            })
            .map(drop)
            .map_err(Error::from),
        Event::Accept => tx
            .execute(
                "INSERT INTO truth (claim, ts) VALUES (?1, ?2)",
                params![claim, ts],
            )
            .map(drop)
            .map_err(Error::from),
        Event::Reject => tx
            .execute(CLEAR_TRUTH, [claim])
            .and_then(|_| tx.execute("DELETE FROM proof_dep WHERE claim = ?1", [claim]))
            .and_then(|_| tx.execute("DELETE FROM proof WHERE claim = ?1", [claim]))
            .map(drop)
            .map_err(Error::from),
    }
}
