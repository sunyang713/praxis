use super::Conn;
use crate::error::{Error, Result};
use crate::rules;
pub(crate) use praxis_log::Log;
use praxis_log::{Action, Claim};
use rusqlite::params;
use std::collections::BTreeSet;

pub(crate) struct Rows {
    pub actions: Vec<(String, Vec<u8>)>,
    pub claims: Vec<(i64, String, Vec<u8>)>,
}

pub(crate) fn rows(conn: Conn<'_>) -> Rows {
    Rows {
        actions: conn
            .0
            .prepare("SELECT id, entry FROM action ORDER BY seq")
            .unwrap()
            .query_map([], |row| Ok((row.get_unwrap(0), row.get_unwrap(1))))
            .unwrap()
            .map(rusqlite::Result::unwrap)
            .collect(),
        claims: conn
            .0
            .prepare("SELECT number, id, entry FROM claim ORDER BY number")
            .unwrap()
            .query_map([], |row| {
                Ok((row.get_unwrap(0), row.get_unwrap(1), row.get_unwrap(2)))
            })
            .unwrap()
            .map(rusqlite::Result::unwrap)
            .collect(),
    }
}

pub(crate) fn read(conn: Conn<'_>) -> Result<Log> {
    let rows = rows(conn);
    let actions: Result<Vec<Action>> = rows
        .actions
        .iter()
        .map(|(id, form)| {
            rules::identified(
                id,
                form,
                || rules::formed(form, Ok, |_| Err(Error::Malformed(id.clone()))),
                |_| Err(Error::Malformed(id.clone())),
            )
        })
        .collect();
    let claims: Result<Vec<(usize, String, Claim)>> = rows
        .claims
        .iter()
        .map(|(number, id, form)| match usize::try_from(*number) {
            Ok(number) => rules::identified(
                id,
                form,
                || Ok((number, id.clone(), Claim::from(form.as_slice()))),
                |_| Err(Error::Malformed(id.clone())),
            ),
            Err(e) => Err(Error::Malformed(format!("{id}, numbered {number}: {e}"))),
        })
        .collect();
    match (actions, claims) {
        (Ok(actions), Ok(claims)) => Ok(Log {
            actions,
            numbers: claims
                .iter()
                .map(|(number, id, _)| (id.clone(), *number))
                .collect(),
            claims: claims
                .into_iter()
                .map(|(_, id, entry)| (id, entry))
                .collect(),
        }),
        (Err(e), _) | (_, Err(e)) => Err(e),
    }
}

pub(crate) fn append(conn: Conn<'_>, action: &Action, claims: &[&Claim]) {
    let inserted: usize = claims
        .iter()
        .map(|entry| {
            conn.0
                .execute(
                    "INSERT INTO claim (id, entry) VALUES (?1, ?2)",
                    params![entry.id(), entry.form()],
                )
                .unwrap()
        })
        .chain(std::iter::once_with(|| {
            conn.0
                .execute(
                    "INSERT INTO action (id, entry) VALUES (?1, ?2)",
                    params![action.id, action.form()],
                )
                .unwrap()
        }))
        .sum();
    assert!(
        inserted == claims.len() + 1,
        "the action and each claim that enters with it is one row: {inserted} rows for {} \
         claims and one action",
        claims.len()
    );
}

pub(crate) use praxis_log::last;

pub(crate) fn unique<'a>(
    ids: impl IntoIterator<Item = &'a String>,
    prefix: &str,
) -> Option<String> {
    let matched: Vec<&String> = ids
        .into_iter()
        .filter(|id| id.starts_with(prefix))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    matched
        .first()
        .filter(|_| matched.len() == 1)
        .map(|id| (*id).clone())
}

pub(crate) fn resolve(log: &Log, name: &str) -> Result<String> {
    name.strip_prefix("px-")
        .and_then(|n| n.parse::<usize>().ok())
        .and_then(|n| {
            log.numbers
                .iter()
                .find(|(_, number)| **number == n)
                .map(|(id, _)| id.clone())
        })
        .or_else(|| Some(name.to_owned()))
        .filter(|id| log.claims.contains_key(id))
        .ok_or_else(|| Error::NoClaim(name.to_owned()))
}
