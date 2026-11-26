use super::Conn;
use crate::entry::{self, Act, Event, Execution, Parts};
use crate::{Error, Result};
use rusqlite::params;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Default)]
pub(crate) struct Log {
    pub(crate) events: Vec<Event>,
    pub(crate) claims: BTreeMap<String, Parts>,
    pub(crate) executions: BTreeMap<String, Execution>,
    pub(crate) environments: BTreeMap<String, BTreeSet<String>>,
}

#[derive(Clone, Debug)]
pub(crate) enum Entry {
    Claim(String, Parts),
    Execution(Execution),
    Environment(String, BTreeSet<String>),
}

fn pairs<V: rusqlite::types::FromSql>(conn: Conn<'_>, sql: &str) -> Result<Vec<(String, V)>> {
    conn.0
        .prepare(sql)?
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<rusqlite::Result<_>>()
        .map_err(Error::from)
}

fn grouped<V: Clone, C: FromIterator<V>>(rows: &[(String, V)]) -> BTreeMap<String, C> {
    rows.chunk_by(|a, b| a.0 == b.0)
        .filter_map(|run| {
            run.first().map(|(key, _)| {
                (
                    key.clone(),
                    run.iter().map(|(_, value)| value.clone()).collect(),
                )
            })
        })
        .collect()
}

pub(crate) fn read(conn: Conn<'_>) -> Result<Log> {
    let parents: BTreeMap<String, BTreeSet<String>> = grouped(&pairs::<String>(
        conn,
        "SELECT event, parent FROM parent ORDER BY event, parent",
    )?);
    let records: BTreeMap<String, Vec<(String, String)>> = grouped(
        &conn
            .0
            .prepare("SELECT event, key, value FROM record ORDER BY event, position")?
            .query_map([], |r| Ok((r.get::<_, String>(0)?, (r.get(1)?, r.get(2)?))))?
            .collect::<rusqlite::Result<Vec<(String, (String, String))>>>()?,
    );
    let events: Vec<Event> = pairs::<String>(conn, "SELECT id, act FROM event ORDER BY seq")?
        .into_iter()
        .map(|(id, word)| {
            let named = records.get(&id).map_or(&[][..], Vec::as_slice);
            let keys: Vec<&str> = named.iter().map(|(key, _)| key.as_str()).collect();
            let values: Vec<String> = named.iter().map(|(_, value)| value.clone()).collect();
            match (word.as_str(), keys.as_slice(), values.as_slice()) {
                ("claim", ["claim"], [claim]) => Some(Act::Claim {
                    claim: claim.clone(),
                }),
                ("revise", ["revision", "of"], [revision, of]) => Some(Act::Revise {
                    revision: revision.clone(),
                    of: of.clone(),
                }),
                ("execute", ["execution", "context", "trace"], [execution, context, trace]) => {
                    Some(Act::Execute {
                        execution: execution.clone(),
                        context: context.clone(),
                        trace: trace.clone(),
                    })
                }
                ("assign", ["claim", "machine"], [claim, machine]) => Some(Act::Assign {
                    claim: claim.clone(),
                    machine: machine.clone(),
                }),
                ("unassign", keys, assigns) if keys.iter().all(|key| *key == "assign") => {
                    Some(Act::Unassign {
                        assigns: assigns.iter().cloned().collect(),
                    })
                }
                ("declare", ["environment"], [environment]) => Some(Act::Declare {
                    environment: environment.clone(),
                }),
                _ => None,
            }
            .map(|act| Event::new(parents.get(&id).cloned().unwrap_or_default(), act))
            .filter(|event| event.id == id)
            .ok_or(Error::Malformed(id))
        })
        .collect::<Result<_>>()?;
    let premises: BTreeMap<String, BTreeSet<String>> = grouped(&pairs::<String>(
        conn,
        "SELECT claim, premise FROM premise ORDER BY claim, premise",
    )?);
    let conclusions: BTreeMap<String, String> =
        pairs::<String>(conn, "SELECT claim, conclusion FROM conclusion")?
            .into_iter()
            .collect();
    let claims = pairs::<Vec<u8>>(conn, "SELECT id, statement FROM claim")?
        .into_iter()
        .map(|(id, statement)| {
            (
                id.clone(),
                Parts {
                    statement,
                    premises: premises.get(&id).cloned().unwrap_or_default(),
                    conclusion: conclusions.get(&id).cloned(),
                },
            )
        })
        .collect();
    let recorded: BTreeMap<String, (String, String)> = events
        .iter()
        .filter_map(|event| match &event.act {
            Act::Execute {
                execution,
                context,
                trace,
            } => Some((execution.clone(), (context.clone(), trace.clone()))),
            Act::Claim { .. }
            | Act::Revise { .. }
            | Act::Assign { .. }
            | Act::Unassign { .. }
            | Act::Declare { .. } => None,
        })
        .collect();
    let executions = conn
        .0
        .prepare("SELECT id, machine, claim, exit, answer, time FROM execution")?
        .query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, i32>(3)?,
                r.get::<_, String>(4)?,
                r.get::<_, String>(5)?,
            ))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?
        .into_iter()
        .map(|(id, machine, claim, code, answer, time)| {
            recorded
                .get(&id)
                .filter(|_| entry::execution(&machine, &claim, code, &answer, &time) == id)
                .map(|(context, trace)| {
                    (
                        id.clone(),
                        Execution {
                            id: id.clone(),
                            machine,
                            claim,
                            code,
                            answer,
                            time,
                            context: context.clone(),
                            trace: trace.clone(),
                        },
                    )
                })
                .ok_or_else(|| Error::Malformed(id.clone()))
        })
        .collect::<Result<_>>()?;
    let members: BTreeMap<String, BTreeSet<String>> = grouped(&pairs::<String>(
        conn,
        "SELECT environment, machine FROM environment_machine ORDER BY environment, machine",
    )?);
    let environments = pairs::<String>(conn, "SELECT id, id FROM environment")?
        .into_iter()
        .map(|(id, _)| {
            let machines = members.get(&id).cloned().unwrap_or_default();
            (id, machines)
        })
        .collect();
    Ok(Log {
        events,
        claims,
        executions,
        environments,
    })
}

pub(crate) struct Ran<'a> {
    pub(crate) machine: &'a str,
    pub(crate) claim: &'a str,
    pub(crate) code: i32,
    pub(crate) context: String,
    pub(crate) trace: String,
    pub(crate) answer: String,
}

pub(crate) fn executed(conn: Conn<'_>, ran: Ran<'_>) -> Result<(String, Act, Entry)> {
    let time: String =
        conn.0
            .query_row("SELECT strftime('%Y-%m-%dT%H:%M:%fZ', 'now')", [], |r| {
                r.get(0)
            })?;
    let id = entry::execution(ran.machine, ran.claim, ran.code, &ran.answer, &time);
    Ok((
        id.clone(),
        Act::Execute {
            execution: id.clone(),
            context: ran.context.clone(),
            trace: ran.trace.clone(),
        },
        Entry::Execution(Execution {
            id,
            machine: ran.machine.to_owned(),
            claim: ran.claim.to_owned(),
            code: ran.code,
            answer: ran.answer,
            time,
            context: ran.context,
            trace: ran.trace,
        }),
    ))
}

pub(crate) fn append(conn: Conn<'_>, written: &[(Event, Option<Entry>)]) -> Result<()> {
    written
        .iter()
        .map(|(event, entry)| {
            conn.0.execute(
                "INSERT INTO event (id, act) VALUES (?1, ?2)",
                params![event.id, event.act.word()],
            )?;
            event
                .parents
                .iter()
                .map(|parent| {
                    conn.0.execute(
                        "INSERT INTO parent (event, parent) VALUES (?1, ?2)",
                        params![event.id, parent],
                    )
                })
                .collect::<rusqlite::Result<Vec<usize>>>()?;
            event
                .act
                .records()
                .iter()
                .zip(0_i64..)
                .map(|((key, value), position)| {
                    conn.0.execute(
                        "INSERT INTO record (event, position, key, value) VALUES (?1, ?2, ?3, ?4)",
                        params![event.id, position, key, value],
                    )
                })
                .collect::<rusqlite::Result<Vec<usize>>>()?;
            entry
                .iter()
                .map(|entry| match entry {
                    Entry::Claim(id, parts) => {
                        conn.0.execute(
                            "INSERT INTO claim (id, statement) VALUES (?1, ?2) ON CONFLICT DO NOTHING",
                            params![id, parts.statement],
                        )?;
                        parts
                            .premises
                            .iter()
                            .map(|premise| {
                                conn.0.execute(
                                    "INSERT INTO premise (claim, premise) VALUES (?1, ?2)
                                     ON CONFLICT DO NOTHING",
                                    params![id, premise],
                                )
                            })
                            .chain(parts.conclusion.iter().map(|conclusion| {
                                conn.0.execute(
                                    "INSERT INTO conclusion (claim, conclusion) VALUES (?1, ?2)
                                     ON CONFLICT DO NOTHING",
                                    params![id, conclusion],
                                )
                            }))
                            .collect::<rusqlite::Result<Vec<usize>>>()
                            .map(drop)
                    }
                    Entry::Execution(execution) => conn
                        .0
                        .execute(
                            "INSERT INTO execution (id, machine, claim, exit, answer, time)
                             VALUES (?1, ?2, ?3, ?4, ?5, ?6) ON CONFLICT DO NOTHING",
                            params![
                                execution.id,
                                execution.machine,
                                execution.claim,
                                execution.code,
                                execution.answer,
                                execution.time
                            ],
                        )
                        .map(drop),
                    Entry::Environment(id, machines) => {
                        conn.0.execute(
                            "INSERT INTO environment (id) VALUES (?1) ON CONFLICT DO NOTHING",
                            [id],
                        )?;
                        machines
                            .iter()
                            .map(|machine| {
                                conn.0.execute(
                                    "INSERT INTO environment_machine (environment, machine)
                                     VALUES (?1, ?2) ON CONFLICT DO NOTHING",
                                    params![id, machine],
                                )
                            })
                            .collect::<rusqlite::Result<Vec<usize>>>()
                            .map(drop)
                    }
                })
                .collect::<rusqlite::Result<Vec<()>>>()
                .map(drop)
                .map_err(Error::from)
        })
        .collect::<Result<Vec<()>>>()
        .map(drop)
}
