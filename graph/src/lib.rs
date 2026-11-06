//! Truth: claims, the proof log, the three edge types, the projections, the
//! query language, and the claim mutex (`token`, `receipt`). Holds hashes as
//! values, never the CAS (`praxis-automata-spec.md:747`, `:761`).
//!
//! Every write is one of five events (complete-spec `:28-36`), appended to the
//! proof log and projected in the same transaction. Invariants that hold of the
//! tables are constraints and triggers in `schema.sql`; the two that read live
//! state or a whole closure (the token, acyclicity) are checks here.

use rusqlite::{Connection, Transaction, TransactionBehavior, params};
use std::fmt;
use std::fs::{File, TryLockError};

#[derive(Debug)]
pub enum Error {
    Sql(rusqlite::Error),
    Io(std::io::Error),
    NoClaim(String),
    NoNewClaim(usize),
    Locked(String),
    Held(String),
    NotHeld(String),
    NoLockDir,
    Cycle,
    UnknownEvent(String),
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
            Self::NoNewClaim(i) => write!(f, "compose has no new claim {i}"),
            Self::Locked(id) => write!(f, "an active token blocks accept of {id}"),
            Self::Held(id) => write!(f, "another live holder has the token on {id}"),
            Self::NotHeld(id) => write!(f, "token on {id} is not held"),
            Self::NoLockDir => write!(f, "an in-memory database has no lock folder"),
            Self::Cycle => write!(f, "compose would close a cycle"),
            Self::UnknownEvent(kind) => write!(f, "unknown proof event type {kind}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Sql(e) => Some(e),
            Self::Io(e) => Some(e),
            Self::NoClaim(_)
            | Self::NoNewClaim(_)
            | Self::Locked(_)
            | Self::Held(_)
            | Self::NotHeld(_)
            | Self::NoLockDir
            | Self::Cycle
            | Self::UnknownEvent(_) => None,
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

type Edges = Vec<(String, String)>;

// One proof event's typed detail, with every reference resolved to an id.
enum Event {
    Claim {
        request: String,
    },
    Compose {
        claims: Edges,
        parts: Edges,
        deps: Edges,
        supersedes: Edges,
    },
    Prove {
        form: String,
    },
    Accept,
    Reject,
}

impl Event {
    fn kind(&self) -> &'static str {
        match self {
            Self::Claim { .. } => "claim",
            Self::Compose { .. } => "compose",
            Self::Prove { .. } => "prove",
            Self::Accept => "accept",
            Self::Reject => "reject",
        }
    }
}

/// The claim mutex (PD10, P9): an exclusive `flock` on `<db>.lock/<claim>`,
/// held as long as this value lives, and a `token` row naming the holder.
/// The kernel drops the flock when the holder's process exits, SIGKILL
/// included, so a row whose flock is free belongs to a dead holder. Made only
/// by `acquire`, spent only by `release`.
#[derive(Debug)]
pub struct Token {
    claim: String,
    holder: String,
    _flock: File,
}

impl Token {
    pub fn claim(&self) -> &str {
        &self.claim
    }
}

pub fn init(conn: &Connection) -> Result<()> {
    conn.execute_batch(include_str!("schema.sql"))
        .map_err(Error::from)
}

pub fn claim(conn: &mut Connection, request: &str) -> Result<String> {
    append(conn, |tx| {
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
    append(conn, |tx| {
        let ids = fresh(tx, plan.claims.len())?;
        let at = |r: &Ref| match r {
            Ref::New(i) => ids.get(*i).cloned().ok_or(Error::NoNewClaim(*i)),
            Ref::Existing(id) => Ok(id.clone()),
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

/// Attaches `form`, a CAS hash, as the claim's material.
pub fn prove(conn: &mut Connection, claim: &str, form: &str) -> Result<()> {
    append(conn, |_| {
        Ok((
            claim.to_owned(),
            Event::Prove {
                form: form.to_owned(),
            },
            (),
        ))
    })
}

pub fn accept(conn: &mut Connection, claim: &str) -> Result<()> {
    append(conn, |_| Ok((claim.to_owned(), Event::Accept, ())))
}

/// Clears the claim's truth and, transitively, that of every claim it is a
/// part of and every claim that depends on it (complete-spec `:381`).
pub fn reject(conn: &mut Connection, claim: &str) -> Result<()> {
    append(conn, |_| Ok((claim.to_owned(), Event::Reject, ())))
}

/// Takes the claim's flock without waiting: a live holder makes it `Held`.
/// Once the flock is taken, any row for the claim is a dead holder's, and the
/// new holder replaces it.
pub fn acquire(conn: &Connection, claim: &str, holder: &str) -> Result<Token> {
    conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM claim WHERE id = ?1)",
        [claim],
        |r| r.get::<_, bool>(0),
    )?
    .then_some(())
    .ok_or_else(|| Error::NoClaim(claim.to_owned()))?;
    let flock = take(conn, claim)?.ok_or_else(|| Error::Held(claim.to_owned()))?;
    conn.execute(
        "INSERT INTO token (claim, holder) VALUES (?1, ?2)
         ON CONFLICT (claim) DO UPDATE SET holder = excluded.holder",
        params![claim, holder],
    )?;
    Ok(Token {
        claim: claim.to_owned(),
        holder: holder.to_owned(),
        _flock: flock,
    })
}

/// Deletes the row, then drops the flock with the token.
pub fn release(conn: &Connection, token: Token) -> Result<()> {
    conn.execute(
        "DELETE FROM token WHERE claim = ?1 AND holder = ?2",
        params![token.claim, token.holder],
    )
    .map_err(Error::from)
    .and_then(|n| (n == 1).then_some(()).ok_or(Error::NotHeld(token.claim)))
}

// The claim's flock, if no live process holds it. The lock folder sits beside
// the database file, so it is a function of the database.
fn take(conn: &Connection, claim: &str) -> Result<Option<File>> {
    let dir = conn
        .path()
        .filter(|db| !db.is_empty())
        .map(|db| std::path::PathBuf::from(format!("{db}.lock")))
        .ok_or(Error::NoLockDir)?;
    std::fs::create_dir_all(&dir)?;
    let file = File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(dir.join(claim))?;
    match file.try_lock() {
        Ok(()) => Ok(Some(file)),
        Err(TryLockError::WouldBlock) => Ok(None),
        Err(TryLockError::Error(e)) => Err(Error::Io(e)),
    }
}

/// Replays the proof log from the first event into empty projections. The
/// token table is live state and keeps its rows.
pub fn rebuild(conn: &mut Connection) -> Result<()> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    tx.execute_batch(
        "PRAGMA defer_foreign_keys = ON;
         DELETE FROM material_dep; DELETE FROM material; DELETE FROM truth;
         DELETE FROM supersede; DELETE FROM dependency; DELETE FROM part;
         DELETE FROM claim;",
    )?;
    let log: Vec<(i64, String, String, String)> = tx
        .prepare("SELECT seq, claim, type, ts FROM proof ORDER BY seq")?
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?
        .collect::<rusqlite::Result<_>>()?;
    log.iter().try_for_each(|(seq, claim, kind, ts)| {
        let edges = |table: &str, other: &str| {
            tx.prepare(&format!(
                "SELECT claim, {other} FROM {table} WHERE seq = ?1 ORDER BY rowid"
            ))?
            .query_map([seq], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<rusqlite::Result<Edges>>()
        };
        let one = |sql: &str| tx.query_row(sql, [seq], |r| r.get::<_, String>(0));
        let event = match kind.as_str() {
            "claim" => Ok(Event::Claim {
                request: one("SELECT request FROM proof_claim WHERE seq = ?1")?,
            }),
            "compose" => Ok(Event::Compose {
                claims: edges("proof_compose_claim", "request")?,
                parts: edges("proof_compose_part", "of")?,
                deps: edges("proof_compose_dep", "\"on\"")?,
                supersedes: edges("proof_compose_supersede", "of")?,
            }),
            "prove" => Ok(Event::Prove {
                form: one("SELECT form FROM proof_prove WHERE seq = ?1")?,
            }),
            "accept" => Ok(Event::Accept),
            "reject" => Ok(Event::Reject),
            other => Err(Error::UnknownEvent(other.to_owned())),
        }?;
        project(&tx, *seq, claim, ts, &event)
    })?;
    tx.commit().map_err(Error::from)
}

const COMPOSE_LOG: [&str; 4] = [
    "INSERT INTO proof_compose_claim (seq, claim, request) VALUES (?1, ?2, ?3)",
    "INSERT INTO proof_compose_part (seq, claim, of) VALUES (?1, ?2, ?3)",
    "INSERT INTO proof_compose_dep (seq, claim, \"on\") VALUES (?1, ?2, ?3)",
    "INSERT INTO proof_compose_supersede (seq, claim, of) VALUES (?1, ?2, ?3)",
];

// One command, one event: check live state, log, project, all in one write
// transaction. `build` runs inside it, so the ids it allocates cannot race
// another writer.
fn append<T>(
    conn: &mut Connection,
    build: impl FnOnce(&Transaction) -> Result<(String, Event, T)>,
) -> Result<T> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let (claim, event, out) = build(&tx)?;
    let exists = |sql: &str| tx.query_row(sql, [&claim], |r| r.get::<_, bool>(0));
    let present = || {
        exists("SELECT EXISTS (SELECT 1 FROM claim WHERE id = ?1)")?
            .then_some(())
            .ok_or_else(|| Error::NoClaim(claim.clone()))
    };
    // A claim event names a fresh id; every other event names a claim that
    // exists; accept also needs no active token (complete-spec `:130`). A row
    // is active only while its flock is held: a free flock means its holder
    // died, and the row goes.
    match &event {
        Event::Claim { .. } => Ok(()),
        Event::Compose { .. } | Event::Prove { .. } | Event::Reject => present(),
        Event::Accept => present().and_then(|()| {
            if exists("SELECT EXISTS (SELECT 1 FROM token WHERE claim = ?1)")? {
                take(&tx, &claim)?.map_or_else(
                    || Err(Error::Locked(claim.clone())),
                    |_flock| {
                        tx.execute("DELETE FROM token WHERE claim = ?1", [&claim])
                            .map(drop)
                            .map_err(Error::from)
                    },
                )
            } else {
                Ok(())
            }
        }),
    }?;
    let (seq, ts): (i64, String) = tx.query_row(
        "INSERT INTO proof (claim, type) VALUES (?1, ?2) RETURNING seq, ts",
        params![claim, event.kind()],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    match &event {
        Event::Claim { request } => tx
            .execute(
                "INSERT INTO proof_claim (seq, request) VALUES (?1, ?2)",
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
        Event::Prove { form } => tx
            .execute(
                "INSERT INTO proof_prove (seq, form) VALUES (?1, ?2)",
                params![seq, form],
            )
            .map(drop),
        Event::Accept | Event::Reject => Ok(()),
    }?;
    project(&tx, seq, &claim, &ts, &event)?;
    tx.commit()?;
    Ok(out)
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
    SELECT claim, of FROM proof_compose_part WHERE seq = ?1
    UNION ALL SELECT claim, \"on\" FROM proof_compose_dep WHERE seq = ?1
    UNION ALL SELECT claim, of FROM proof_compose_supersede WHERE seq = ?1
    UNION SELECT reach.origin, edge.b FROM reach JOIN edge ON edge.a = reach.node)
SELECT EXISTS (SELECT 1 FROM reach WHERE origin = node)";

const STALE_ON_REJECT: &str = "
WITH RECURSIVE hit(id) AS (
  SELECT ?1
  UNION SELECT part.of FROM part JOIN hit ON part.claim = hit.id
  UNION SELECT dependency.claim FROM dependency JOIN hit ON dependency.\"on\" = hit.id)
DELETE FROM truth WHERE claim IN (SELECT id FROM hit)";

// The event's effect on the projections. Replay calls this alone.
fn project(tx: &Transaction, seq: i64, claim: &str, ts: &str, event: &Event) -> Result<()> {
    let insert_claim = |id: &str, request: &str| {
        tx.execute(
            "INSERT INTO claim (id, request, created) VALUES (?1, ?2, ?3)",
            params![id, request, ts],
        )
        .map(drop)
    };
    match event {
        Event::Claim { request } => insert_claim(claim, request).map_err(Error::from),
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
        Event::Prove { form } => tx
            .execute(
                "INSERT INTO material (claim, form) VALUES (?1, ?2)
                 ON CONFLICT (claim) DO UPDATE SET form = excluded.form",
                params![claim, form],
            )
            .and_then(|_| tx.execute("DELETE FROM material_dep WHERE claim = ?1", [claim]))
            .and_then(|_| {
                tx.execute(
                    "INSERT INTO material_dep (claim, \"on\", form)
                     SELECT d.claim, d.\"on\", m.form FROM dependency d
                     JOIN material m ON m.claim = d.\"on\" WHERE d.claim = ?1",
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
            .execute(STALE_ON_REJECT, [claim])
            .map(drop)
            .map_err(Error::from),
    }
}
