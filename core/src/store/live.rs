use super::{Conn, Store, log};
use crate::{Error, Result};
use rusqlite::{OptionalExtension, params};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub type Clock = fn() -> SystemTime;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Leased {
    Token(i64),
    Worker(String),
}

pub(crate) fn moment(clock: Clock) -> Result<f64> {
    clock()
        .duration_since(UNIX_EPOCH)
        .map(|since| since.as_secs_f64())
        .map_err(|e| Error::Io(std::io::Error::other(e)))
}

pub fn lease(
    store: &mut Store,
    claim: &str,
    machine: &str,
    worker: &str,
    period: Duration,
    clock: Clock,
) -> Result<Leased> {
    store.write(|conn| {
        let claim = log::resolve(&log::read(conn)?, claim)
            .ok_or_else(|| Error::NoClaim(claim.to_owned()))?;
        let now = moment(clock)?;
        conn.0
            .query_row(
                "INSERT INTO lease (claim, machine, worker, token, expires)
                 VALUES (?1, ?2, ?3, 1, ?4 + ?5)
                 ON CONFLICT (claim, machine) DO UPDATE
                   SET token = lease.token + (lease.expires <= ?4),
                       worker = excluded.worker, expires = excluded.expires
                   WHERE lease.expires <= ?4 OR lease.worker = excluded.worker
                 RETURNING token",
                params![claim, machine, worker, now, period.as_secs_f64()],
                |r| r.get(0),
            )
            .optional()?
            .map_or_else(
                || {
                    leases(conn, now)?
                        .into_iter()
                        .find(|(on, by, _)| (on, by.as_str()) == (&claim, machine))
                        .map(|(_, _, worker)| Leased::Worker(worker))
                        .ok_or_else(|| Error::Malformed(format!("the lease of {claim}")))
                },
                |token| Ok(Leased::Token(token)),
            )
    })
}

pub(crate) fn leases(conn: Conn<'_>, now: f64) -> Result<Vec<(String, String, String)>> {
    conn.0
        .prepare("SELECT claim, machine, worker FROM lease WHERE expires > ?1")?
        .query_map([now], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
        .collect::<rusqlite::Result<_>>()
        .map_err(Error::from)
}
