use crate::entry::{self, Act, Event, Parts};
use crate::graph::{self, History, latest, unique};
use crate::store::log::{self, Entry};
use crate::store::{Conn, Store, cas};
use crate::{Error, Refusal, Result};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Machine {
    Hash(String),
    Bytes(Vec<u8>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Revision {
    Claim(Parts),
    Machine(Vec<u8>),
    Environment(Vec<Machine>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wrote {
    pub event: Option<String>,
    pub id: String,
}

pub(crate) enum Named {
    Entry(String),
    Event,
}

type Written = Vec<(Act, Option<Entry>)>;

pub(crate) fn acted(
    store: &mut Store,
    parents: &[String],
    act: impl FnOnce(Conn<'_>, &History) -> Result<(Written, Named)>,
) -> Result<Wrote> {
    store.write(|conn| {
        let log = log::read(conn)?;
        let parents: BTreeSet<String> = parents
            .iter()
            .map(|parent| graph::event(&log, parent))
            .collect::<Result<_>>()?;
        let (acts, named) = act(conn, &graph::history(&log, &parents))?;
        let events: Vec<(Event, Option<Entry>)> = acts.into_iter().fold(
            Vec::new(),
            |events: Vec<(Event, Option<Entry>)>, (act, entry)| {
                let follows = events.last().map_or_else(
                    || parents.clone(),
                    |(event, _)| BTreeSet::from([event.id.clone()]),
                );
                events
                    .into_iter()
                    .chain([(Event::new(follows, act), entry)])
                    .collect()
            },
        );
        log::append(conn, &events)?;
        let event = events.last().map(|(event, _)| event.id.clone());
        Ok(Wrote {
            id: match named {
                Named::Entry(id) => id,
                Named::Event => event.clone().unwrap_or_default(),
            },
            event,
        })
    })
}

fn claimed(history: &History, name: &str) -> Result<String> {
    graph::resolve(history, name).ok_or_else(|| Error::NoClaim(name.to_owned()))
}

fn shaped(history: &History, parts: &Parts) -> Result<Parts> {
    let parts = Parts {
        statement: parts.statement.clone(),
        premises: parts
            .premises
            .iter()
            .map(|premise| claimed(history, premise))
            .collect::<Result<_>>()?,
        conclusion: parts
            .conclusion
            .as_deref()
            .map(|conclusion| claimed(history, conclusion))
            .transpose()?,
    };
    match (
        parts.statement.is_empty(),
        parts.premises.is_empty(),
        &parts.conclusion,
    ) {
        (true, true, None) => Err(Refusal::NoStatement),
        (_, true, Some(_)) => Err(Refusal::ConclusionAlone),
        (false, false, _) => Err(Refusal::StatementBesidePremises),
        (false, true, None) | (true, false, _) => parts
            .conclusion
            .iter()
            .find(|conclusion| {
                history
                    .claims
                    .get(*conclusion)
                    .is_some_and(|named| !named.premises.is_empty())
            })
            .map_or(Ok(()), |conclusion| {
                Err(Refusal::ConclusionWithPremises(conclusion.clone()))
            }),
    }
    .map_err(Error::Refused)
    .map(|()| parts)
}

fn made(claims: &BTreeMap<String, Parts>, parts: &Parts) -> Written {
    let id = parts.id();
    if claims.contains_key(&id) {
        Vec::new()
    } else {
        vec![(
            Act::Claim { claim: id.clone() },
            Some(Entry::Claim(id, parts.clone())),
        )]
    }
}

fn machine(conn: Conn<'_>, machine: &Machine) -> Result<String> {
    match machine {
        Machine::Hash(hash) => (hash.len() == 64
            && hash
                .chars()
                .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c)))
        .then(|| hash.clone())
        .ok_or_else(|| Error::Refused(Refusal::NotAHash(hash.clone()))),
        Machine::Bytes(bytes) => cas::put(conn, bytes),
    }
}

pub fn claim(store: &mut Store, parents: &[String], parts: &Parts) -> Result<Wrote> {
    acted(store, parents, |_, history| {
        let parts = shaped(history, parts)?;
        Ok((made(&history.claims, &parts), Named::Entry(parts.id())))
    })
}

struct Built {
    frontier: Vec<(String, String)>,
    claims: BTreeMap<String, Parts>,
    revisions: Vec<(String, String)>,
    written: Written,
}

enum Kind {
    Claim(String),
    Machine(String),
    Environment(String),
}

pub fn revise(
    store: &mut Store,
    parents: &[String],
    revision: &Revision,
    of: &str,
) -> Result<Wrote> {
    acted(store, parents, |conn, history| {
        let kind = graph::resolve(history, of)
            .map(Kind::Claim)
            .or_else(|| unique(history.environments.keys(), of).map(Kind::Environment))
            .or_else(|| unique(&history.machines, of).map(Kind::Machine))
            .ok_or_else(|| Error::Refused(Refusal::NoEntry(of.to_owned())))?;
        let itself = |id: &str, of: &str| {
            (id != of)
                .then_some(())
                .ok_or(Error::Refused(Refusal::RevisionOfItself))
        };
        match (kind, revision) {
            (Kind::Claim(of), Revision::Claim(parts)) => {
                let parts = shaped(history, parts)?;
                let id = parts.id();
                itself(&id, &of)?;
                let start = Built {
                    frontier: vec![(id.clone(), of.clone())],
                    claims: history
                        .claims
                        .iter()
                        .map(|(claim, named)| (claim.clone(), named.clone()))
                        .chain([(id.clone(), parts.clone())])
                        .collect(),
                    revisions: history
                        .revisions
                        .iter()
                        .cloned()
                        .chain([(id.clone(), of.clone())])
                        .collect(),
                    written: made(&history.claims, &parts)
                        .into_iter()
                        .chain([(
                            Act::Revise {
                                revision: id.clone(),
                                of: of.clone(),
                            },
                            None,
                        )])
                        .collect(),
                };
                let written = std::iter::successors(Some(start), |built| {
                    (!built.frontier.is_empty()).then(|| {
                        built.frontier.iter().fold(
                            Built {
                                frontier: Vec::new(),
                                claims: built.claims.clone(),
                                revisions: built.revisions.clone(),
                                written: built.written.clone(),
                            },
                            |step, (revision, of)| {
                                let revisions = step.revisions.clone();
                                step.claims
                                    .clone()
                                    .into_iter()
                                    .filter(|(claim, named)| {
                                        named.premises.contains(of)
                                            && latest(&revisions, claim) == *claim
                                    })
                                    .fold(step, |step, (claim, named)| {
                                        let again = Parts {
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
                                        };
                                        let again_id = again.id();
                                        Built {
                                            frontier: step
                                                .frontier
                                                .into_iter()
                                                .chain([(again_id.clone(), claim.clone())])
                                                .collect(),
                                            written: step
                                                .written
                                                .into_iter()
                                                .chain(made(&step.claims, &again))
                                                .chain([(
                                                    Act::Revise {
                                                        revision: again_id.clone(),
                                                        of: claim.clone(),
                                                    },
                                                    None,
                                                )])
                                                .collect(),
                                            claims: step
                                                .claims
                                                .into_iter()
                                                .chain([(again_id.clone(), again)])
                                                .collect(),
                                            revisions: step
                                                .revisions
                                                .into_iter()
                                                .chain([(again_id, claim)])
                                                .collect(),
                                        }
                                    })
                            },
                        )
                    })
                })
                .fold(Vec::new(), |_, built| built.written);
                Ok((written, Named::Entry(id)))
            }
            (Kind::Machine(of), Revision::Machine(bytes)) => {
                let id = cas::put(conn, bytes)?;
                itself(&id, &of)?;
                Ok((
                    vec![(
                        Act::Revise {
                            revision: id.clone(),
                            of,
                        },
                        None,
                    )],
                    Named::Entry(id),
                ))
            }
            (Kind::Environment(of), Revision::Environment(machines)) => {
                let (declared, id) = declaration(conn, history, machines)?;
                itself(&id, &of)?;
                Ok((
                    declared
                        .into_iter()
                        .chain([(
                            Act::Revise {
                                revision: id.clone(),
                                of,
                            },
                            None,
                        )])
                        .collect(),
                    Named::Entry(id),
                ))
            }
            (Kind::Claim(of) | Kind::Machine(of) | Kind::Environment(of), _) => {
                Err(Error::Refused(Refusal::RevisionAcrossKinds(of)))
            }
        }
    })
}

fn declaration(
    conn: Conn<'_>,
    history: &History,
    machines: &[Machine],
) -> Result<(Written, String)> {
    let machines: BTreeSet<String> = machines
        .iter()
        .map(|named| machine(conn, named))
        .collect::<Result<_>>()?;
    let id = entry::environment(&machines);
    Ok((
        if history.environments.contains_key(&id) {
            Vec::new()
        } else {
            vec![(
                Act::Declare {
                    environment: id.clone(),
                },
                Some(Entry::Environment(id.clone(), machines)),
            )]
        },
        id,
    ))
}

pub fn declare(store: &mut Store, parents: &[String], machines: &[Machine]) -> Result<Wrote> {
    acted(store, parents, |conn, history| {
        declaration(conn, history, machines).map(|(written, id)| (written, Named::Entry(id)))
    })
}

pub fn assign(store: &mut Store, parents: &[String], claim: &str, by: &Machine) -> Result<Wrote> {
    acted(store, parents, |conn, history| {
        Ok((
            vec![(
                Act::Assign {
                    claim: claimed(history, claim)?,
                    machine: machine(conn, by)?,
                },
                None,
            )],
            Named::Event,
        ))
    })
}

pub fn unassign(store: &mut Store, parents: &[String], assigns: &[String]) -> Result<Wrote> {
    acted(store, parents, |_, history| {
        Ok((
            vec![(
                Act::Unassign {
                    assigns: assigns
                        .iter()
                        .map(|assign| {
                            unique(&history.assigns, assign)
                                .ok_or_else(|| Error::Refused(Refusal::NotAnAssign(assign.clone())))
                        })
                        .collect::<Result<_>>()?,
                },
                None,
            )],
            Named::Event,
        ))
    })
}

pub fn execute(
    store: &mut Store,
    parents: &[String],
    claim: &str,
    person: &str,
    code: i32,
    answer: &[u8],
) -> Result<Wrote> {
    acted(store, parents, |conn, history| {
        let claim = claimed(history, claim)?;
        let person = machine(conn, &Machine::Hash(person.to_owned()))?;
        let context = crate::context::context(&history.claims, &claim)
            .ok_or_else(|| Error::NoClaim(claim.clone()))?;
        let answer = cas::put(conn, answer)?;
        let (id, act, entry) = log::executed(
            conn,
            log::Ran {
                machine: &person,
                claim: &claim,
                code,
                context: cas::put(conn, &context)?,
                trace: answer.clone(),
                answer,
            },
        )?;
        Ok((vec![(act, Some(entry))], Named::Entry(id)))
    })
}
