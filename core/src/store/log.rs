use super::Conn;
use crate::entry::{Action, Claim};
use crate::{Error, Result};
use rusqlite::params;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Default)]
pub(crate) struct Log {
    pub(crate) actions: Vec<Action>,
    pub(crate) claims: BTreeMap<String, Claim>,
    pub(crate) numbers: BTreeMap<String, usize>,
}

pub(crate) fn read(conn: Conn<'_>) -> Result<Log> {
    let actions = conn
        .0
        .prepare("SELECT id, entry FROM action ORDER BY seq")?
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<rusqlite::Result<Vec<(String, String)>>>()?
        .into_iter()
        .map(|(id, form)| {
            form.parse::<Action>().and_then(|action| {
                if action.id == id {
                    Ok(action)
                } else {
                    Err(Error::Malformed(id))
                }
            })
        })
        .collect::<Result<_>>()?;
    let claims = conn
        .0
        .prepare("SELECT number, id, entry FROM claim ORDER BY number")?
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
        .collect::<rusqlite::Result<Vec<(i64, String, Vec<u8>)>>>()?
        .into_iter()
        .map(|(number, id, form)| {
            let entry = Claim::try_from(form.as_slice())?;
            let number = usize::try_from(number)
                .map_err(|e| Error::Malformed(format!("{id}, numbered {number}: {e}")))?;
            if entry.id() == id {
                Ok((number, id, entry))
            } else {
                Err(Error::Malformed(id))
            }
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(Log {
        actions,
        numbers: claims
            .iter()
            .map(|(number, id, _)| (id.clone(), *number))
            .collect(),
        claims: claims
            .into_iter()
            .map(|(_, id, entry)| (id, entry))
            .collect(),
    })
}

pub(crate) fn append(conn: Conn<'_>, written: &[(Action, Option<Claim>)]) -> Result<()> {
    written
        .iter()
        .map(|(action, entry)| {
            conn.0.execute(
                "INSERT INTO action (id, entry) VALUES (?1, ?2)",
                params![
                    action.id,
                    Action::form(
                        &action.after,
                        &action.r#type,
                        &action.key,
                        &action.signature
                    )
                ],
            )?;
            entry
                .iter()
                .map(|entry| {
                    conn.0.execute(
                        "INSERT INTO claim (id, entry) VALUES (?1, ?2) ON CONFLICT DO NOTHING",
                        params![entry.id(), entry.form()],
                    )
                })
                .collect::<rusqlite::Result<Vec<usize>>>()
                .map(drop)
                .map_err(Error::from)
        })
        .collect::<Result<Vec<()>>>()
        .map(drop)
}

pub(crate) fn last(actions: &[Action]) -> BTreeSet<String> {
    let named: BTreeSet<&String> = actions.iter().flat_map(|action| &action.after).collect();
    actions
        .iter()
        .filter(|action| !named.contains(&action.id))
        .map(|action| action.id.clone())
        .collect()
}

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

pub(crate) fn resolve(log: &Log, name: &str) -> Option<String> {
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
}
