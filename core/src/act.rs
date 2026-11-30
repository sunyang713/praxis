use crate::context::{context, record};
use crate::entry::{self, Act, Action, Exit, Parts};
use crate::machine::{self, End};
use crate::store::log::{self, Log};
use crate::store::{Conn, Store, cas};
use crate::{Error, Refusal, Result};
use std::collections::{BTreeMap, BTreeSet};
use std::io::{ErrorKind, Write};
use std::time::Duration;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Machine {
    Hash(String),
    Bytes(Vec<u8>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Revision {
    Claim(Parts),
    Machine(Vec<u8>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wrote {
    pub action: Option<String>,
    pub id: String,
}

#[derive(Clone, Copy)]
pub struct By<'a> {
    pub machine: &'a Machine,
    pub answer: &'a dyn Fn(&[u8]) -> std::io::Result<Vec<u8>>,
    pub limit: Duration,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Executed {
    Execution { action: String, exit: Exit },
    NoAnswer(End),
}

enum Named {
    Entry(String),
    Action,
}

type Written = Vec<(Act, Option<Parts>)>;

fn held(conn: Conn<'_>, machine: &Machine) -> Result<String> {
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

fn bytes(conn: Conn<'_>, machine: &str) -> Result<Vec<u8>> {
    cas::get(conn, machine)?.ok_or_else(|| Error::Refused(Refusal::NoBytes(machine.to_owned())))
}

fn acted(
    store: &mut Store,
    by: &By<'_>,
    act: impl FnOnce(Conn<'_>, &Log) -> Result<(Written, Named)>,
) -> Result<Wrote> {
    let dir = store.dir.clone();
    store.write(|conn| {
        let log = log::read(conn)?;
        let (acts, named) = act(conn, &log)?;
        let machine = held(conn, by.machine)?;
        let command = bytes(conn, &machine)?;
        let written = acts.into_iter().try_fold(
            Vec::new(),
            |written: Vec<(Action, Option<Parts>)>, (act, parts)| -> Result<_> {
                let after = written.last().map_or_else(
                    || log::heads(&log.actions),
                    |(action, _)| BTreeSet::from([action.id.clone()]),
                );
                let lines = entry::lines(&after, &act, &machine);
                let answer = (by.answer)(lines.as_bytes())?;
                let input = [
                    record("action", lines.as_bytes()),
                    record("answer", &answer),
                ]
                .concat();
                match machine::run(&dir, &command, input, Some(by.limit))?.end {
                    End::Exit(0) => {
                        let action =
                            Action::new(after, act, machine.clone(), cas::put(conn, &answer)?);
                        Ok(written.into_iter().chain([(action, parts)]).collect())
                    }
                    end @ (End::Exit(_) | End::Signal(_) | End::Timeout) => {
                        Err(Error::Refused(Refusal::NotAccepted {
                            machine: machine.clone(),
                            end,
                        }))
                    }
                }
            },
        )?;
        log::append(conn, &written)?;
        let action = written.last().map(|(action, _)| action.id.clone());
        Ok(Wrote {
            id: match named {
                Named::Entry(id) => id,
                Named::Action => action.clone().unwrap_or_default(),
            },
            action,
        })
    })
}

fn claimed(log: &Log, name: &str) -> Result<String> {
    log::resolve(log, name).ok_or_else(|| Error::NoClaim(name.to_owned()))
}

fn shaped(log: &Log, parts: &Parts) -> Result<Parts> {
    let parts = Parts {
        statement: parts.statement.clone(),
        premises: parts
            .premises
            .iter()
            .map(|premise| claimed(log, premise))
            .collect::<Result<_>>()?,
        conclusion: parts
            .conclusion
            .as_deref()
            .map(|conclusion| claimed(log, conclusion))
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
                log.claims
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
        vec![(Act::Claim { claim: id }, Some(parts.clone()))]
    }
}

pub fn claim(store: &mut Store, parts: &Parts, by: &By<'_>) -> Result<Wrote> {
    acted(store, by, |_, log| {
        let parts = shaped(log, parts)?;
        Ok((made(&log.claims, &parts), Named::Entry(parts.id())))
    })
}

struct Built {
    frontier: Vec<(String, BTreeSet<String>)>,
    claims: BTreeMap<String, Parts>,
    superseded: BTreeSet<String>,
    written: Written,
}

pub fn revise(
    store: &mut Store,
    revision: &Revision,
    supersedes: &[String],
    by: &By<'_>,
) -> Result<Wrote> {
    acted(store, by, |conn, log| {
        let machines: BTreeSet<&String> = log
            .actions
            .iter()
            .flat_map(|action| {
                std::iter::once(&action.by).chain(match &action.act {
                    Act::Assign { machine, .. } => vec![machine],
                    Act::Revise {
                        revision,
                        supersedes,
                    } if !log.claims.contains_key(revision) => {
                        std::iter::once(revision).chain(supersedes).collect()
                    }
                    Act::Claim { .. }
                    | Act::Revise { .. }
                    | Act::Execute { .. }
                    | Act::Withdraw { .. } => Vec::new(),
                })
            })
            .collect();
        let itself = |id: &String, of: &BTreeSet<String>| {
            if of.contains(id) {
                Err(Error::Refused(Refusal::RevisionOfItself))
            } else {
                Ok(())
            }
        };
        match revision {
            Revision::Claim(parts) => {
                let parts = shaped(log, parts)?;
                let id = parts.id();
                let of: BTreeSet<String> = supersedes
                    .iter()
                    .map(|name| {
                        log::resolve(log, name).ok_or_else(|| {
                            if machines.contains(name) {
                                Error::Refused(Refusal::RevisionAcrossKinds(name.clone()))
                            } else {
                                Error::NoClaim(name.clone())
                            }
                        })
                    })
                    .collect::<Result<_>>()?;
                itself(&id, &of)?;
                let start = Built {
                    frontier: vec![(id.clone(), of.clone())],
                    claims: log
                        .claims
                        .iter()
                        .map(|(claim, named)| (claim.clone(), named.clone()))
                        .chain([(id.clone(), parts.clone())])
                        .collect(),
                    superseded: log
                        .actions
                        .iter()
                        .flat_map(|action| match &action.act {
                            Act::Revise { supersedes, .. } => supersedes.iter().cloned().collect(),
                            Act::Claim { .. }
                            | Act::Execute { .. }
                            | Act::Assign { .. }
                            | Act::Withdraw { .. } => Vec::new(),
                        })
                        .chain(of.iter().cloned())
                        .collect(),
                    written: made(&log.claims, &parts)
                        .into_iter()
                        .chain([(
                            Act::Revise {
                                revision: id.clone(),
                                supersedes: of,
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
                                superseded: built.superseded.clone(),
                                written: built.written.clone(),
                            },
                            |step, (revision, of)| {
                                step.claims.clone().into_iter().fold(
                                    step,
                                    |step, (claim, named)| {
                                        if claim == *revision
                                            || named.premises.is_disjoint(of)
                                            || step.superseded.contains(&claim)
                                        {
                                            step
                                        } else {
                                            let again = Parts {
                                                premises: named
                                                    .premises
                                                    .iter()
                                                    .map(|premise| {
                                                        if of.contains(premise) {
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
                                                    .chain([(
                                                        again_id.clone(),
                                                        BTreeSet::from([claim.clone()]),
                                                    )])
                                                    .collect(),
                                                written: step
                                                    .written
                                                    .into_iter()
                                                    .chain(made(&step.claims, &again))
                                                    .chain([(
                                                        Act::Revise {
                                                            revision: again_id.clone(),
                                                            supersedes: BTreeSet::from([
                                                                claim.clone()
                                                            ]),
                                                        },
                                                        None,
                                                    )])
                                                    .collect(),
                                                claims: step
                                                    .claims
                                                    .into_iter()
                                                    .chain([(again_id, again)])
                                                    .collect(),
                                                superseded: step
                                                    .superseded
                                                    .into_iter()
                                                    .chain([claim])
                                                    .collect(),
                                            }
                                        }
                                    },
                                )
                            },
                        )
                    })
                })
                .fold(Vec::new(), |_, built| built.written);
                Ok((written, Named::Entry(id)))
            }
            Revision::Machine(command) => {
                let id = cas::put(conn, command)?;
                let of: BTreeSet<String> = supersedes
                    .iter()
                    .map(|name| {
                        if log::resolve(log, name).is_some() {
                            Err(Error::Refused(Refusal::RevisionAcrossKinds(name.clone())))
                        } else {
                            held(conn, &Machine::Hash(name.clone()))
                        }
                    })
                    .collect::<Result<_>>()?;
                itself(&id, &of)?;
                Ok((
                    vec![(
                        Act::Revise {
                            revision: id.clone(),
                            supersedes: of,
                        },
                        None,
                    )],
                    Named::Entry(id),
                ))
            }
        }
    })
}

pub fn assign(store: &mut Store, claim: &str, machine: &Machine, by: &By<'_>) -> Result<Wrote> {
    acted(store, by, |conn, log| {
        Ok((
            vec![(
                Act::Assign {
                    claim: claimed(log, claim)?,
                    machine: held(conn, machine)?,
                },
                None,
            )],
            Named::Action,
        ))
    })
}

pub fn withdraw(store: &mut Store, assigns: &[String], by: &By<'_>) -> Result<Wrote> {
    acted(store, by, |_, log| {
        let assigned: Vec<&String> = log
            .actions
            .iter()
            .filter(|action| matches!(action.act, Act::Assign { .. }))
            .map(|action| &action.id)
            .collect();
        Ok((
            vec![(
                Act::Withdraw {
                    assigns: assigns
                        .iter()
                        .map(|assign| {
                            log::unique(assigned.iter().copied(), assign)
                                .ok_or_else(|| Error::Refused(Refusal::NotAnAssign(assign.clone())))
                        })
                        .collect::<Result<_>>()?,
                },
                None,
            )],
            Named::Action,
        ))
    })
}

fn unspoken(log: &Log, machine: &str, claim: &str) -> Result<()> {
    log.actions
        .iter()
        .find(|action| {
            action.by == machine
                && matches!(&action.act, Act::Execute { claim: on, .. } if on == claim)
        })
        .map_or(Ok(()), |_| {
            Err(Error::Refused(Refusal::Spoke {
                machine: machine.to_owned(),
                claim: claim.to_owned(),
            }))
        })
}

fn stated(conn: Conn<'_>, log: &Log, claim: &str, machine: &str) -> Result<(Vec<u8>, Vec<u8>)> {
    Ok((
        bytes(conn, machine)?,
        context(&log.claims, claim).ok_or_else(|| Error::NoClaim(claim.to_owned()))?,
    ))
}

pub fn work(store: &Store, claim: &str, machine: &str, limit: Duration) -> Result<machine::Ran> {
    let (command, stated) = store.read(|conn| {
        let log = log::read(conn)?;
        stated(conn, &log, &claimed(&log, claim)?, machine)
    })?;
    Ok(machine::run(
        &store.dir,
        &command,
        [stated, record("answer", b"")].concat(),
        Some(limit),
    )?)
}

pub fn execute(
    store: &mut Store,
    claim: &str,
    machine: &Machine,
    answer: &[u8],
    limit: Duration,
    assigned: Option<&By<'_>>,
) -> Result<Executed> {
    let dir = store.dir.clone();
    let (claim, machine, command, stated, named) = store.write(|conn| {
        let log = log::read(conn)?;
        let claim = claimed(&log, claim)?;
        let machine = held(conn, machine)?;
        unspoken(&log, &machine, &claim)?;
        let led = crate::reconcile::closure(
            &log.actions
                .iter()
                .flat_map(|action| match &action.act {
                    Act::Revise {
                        revision,
                        supersedes,
                    } => supersedes
                        .iter()
                        .map(|superseded| (revision.clone(), superseded.clone()))
                        .collect(),
                    Act::Claim { .. }
                    | Act::Execute { .. }
                    | Act::Assign { .. }
                    | Act::Withdraw { .. } => Vec::new(),
                })
                .collect(),
        );
        let withdrawn: BTreeSet<&String> = log
            .actions
            .iter()
            .flat_map(|action| match &action.act {
                Act::Withdraw { assigns } => assigns.iter().collect(),
                Act::Claim { .. }
                | Act::Revise { .. }
                | Act::Execute { .. }
                | Act::Assign { .. } => Vec::new(),
            })
            .collect();
        let named = log.actions.iter().find_map(|action| match &action.act {
            Act::Assign {
                claim: on,
                machine: to,
            } if !withdrawn.contains(&action.id)
                && (*on == claim || led.contains(&(claim.clone(), on.clone())))
                && (*to == machine || led.contains(&(machine.clone(), to.clone()))) =>
            {
                Some(action.id.clone())
            }
            Act::Claim { .. }
            | Act::Revise { .. }
            | Act::Execute { .. }
            | Act::Assign { .. }
            | Act::Withdraw { .. } => None,
        });
        let (command, stated) = stated(conn, &log, &claim, &machine)?;
        Ok((claim, machine, command, stated, named))
    })?;
    let input = [stated, record("answer", answer)].concat();
    let exit = match machine::run(&dir, &command, input, Some(limit))?.end {
        End::Exit(0) => Ok(Exit::Accept),
        End::Exit(1) => Ok(Exit::Reject),
        end @ (End::Exit(_) | End::Signal(_) | End::Timeout) => Err(end),
    };
    match exit {
        Err(end) => Ok(Executed::NoAnswer(end)),
        Ok(exit) => {
            match (named, assigned) {
                (Some(assign), _) => Ok(assign),
                (None, Some(by)) => {
                    assign(store, &claim, &Machine::Hash(machine.clone()), by).map(|wrote| wrote.id)
                }
                (None, None) => Err(Error::Refused(Refusal::NoAssign {
                    machine: machine.clone(),
                    claim: claim.clone(),
                })),
            }?;
            store.write(|conn| {
                let log = log::read(conn)?;
                unspoken(&log, &machine, &claim)?;
                let action = Action::new(
                    log::heads(&log.actions),
                    Act::Execute { claim, exit },
                    machine,
                    cas::put(conn, answer)?,
                );
                log::append(conn, &[(action.clone(), None)])?;
                Ok(Executed::Execution {
                    action: action.id,
                    exit,
                })
            })
        }
    }
}

pub fn trace(store: &Store, execution: &str, mut out: impl Write) -> Result<()> {
    let (input, command) = store.read(|conn| {
        let log = log::read(conn)?;
        let executions: Vec<&Action> = log
            .actions
            .iter()
            .filter(|action| matches!(action.act, Act::Execute { .. }))
            .collect();
        let action = log::unique(executions.iter().map(|action| &action.id), execution)
            .and_then(|id| executions.iter().find(|action| action.id == id))
            .ok_or_else(|| Error::NoExecution(execution.to_owned()))?;
        let stated = match &action.act {
            Act::Execute { claim, .. } => context(&log.claims, claim),
            Act::Claim { .. } | Act::Revise { .. } | Act::Assign { .. } | Act::Withdraw { .. } => {
                None
            }
        }
        .ok_or_else(|| Error::Malformed(action.id.clone()))?;
        let answer =
            cas::get(conn, &action.answer)?.ok_or_else(|| Error::Malformed(action.id.clone()))?;
        Ok((
            [stated, record("answer", &answer)].concat(),
            bytes(conn, &action.by)?,
        ))
    })?;
    let ran = machine::run(&store.dir, &command, input, None)?;
    match out.write_all(&ran.trace).and_then(|()| out.flush()) {
        Err(e) if e.kind() == ErrorKind::BrokenPipe => Ok(()),
        written => written.map_err(Error::Io),
    }
}
