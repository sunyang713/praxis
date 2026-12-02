use crate::entry::{self, Action, Claim, Type, Verdict};
use crate::store::log::{self, Log};
use crate::store::{Conn, Store, cas};
use crate::{Error, Refusal, Result};
use ssh_key::encoding::Encode;
use ssh_key::{HashAlg, PublicKey, SshSig};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Machine {
    Hash(String),
    Bytes(Vec<u8>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Revision {
    Claim(Claim),
    Machine(Vec<u8>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wrote {
    pub action: Option<String>,
    pub id: String,
}

#[derive(Clone, Copy)]
pub struct Key<'a> {
    pub id: &'a str,
    pub signature: &'a dyn Fn(&[u8]) -> std::io::Result<Vec<u8>>,
}

enum Named {
    Entry(String),
    Action,
}

type Written = Vec<(Type, Option<Claim>)>;

fn hash(conn: Conn<'_>, machine: &Machine) -> Result<String> {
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

fn acted(
    store: &mut Store,
    by: &Key<'_>,
    act: impl FnOnce(Conn<'_>, &Log) -> Result<(Written, Named)>,
) -> Result<Wrote> {
    store.write(|conn| {
        let log = log::read(conn)?;
        let (written, named) = act(conn, &log)?;
        let refused = |why: String| {
            Error::Refused(Refusal::Signature {
                key: by.id.to_owned(),
                why,
            })
        };
        let written = written.into_iter().try_fold(
            Vec::new(),
            |written: Vec<(Action, Option<Claim>)>, (r#type, entry)| -> Result<_> {
                let after = written.last().map_or_else(
                    || log::last(&log.actions),
                    |(action, _)| BTreeSet::from([action.id.clone()]),
                );
                let lines = entry::lines(&after, &r#type, by.id);
                let signature = SshSig::from_pem((by.signature)(lines.as_bytes())?)
                    .map_err(|e| refused(e.to_string()))?;
                let public = signature.public_key();
                (cas::hex(public.fingerprint(HashAlg::Sha256).as_bytes()) == by.id)
                    .then_some(())
                    .ok_or_else(|| refused("the signature is another key's".to_owned()))
                    .and_then(|()| {
                        PublicKey::from(public.clone())
                            .verify("praxis", lines.as_bytes(), &signature)
                            .map_err(|e| refused(e.to_string()))
                    })?;
                let bytes = signature.encode_vec().map_err(|e| refused(e.to_string()))?;
                let action = Action::new(after, r#type, by.id.to_owned(), cas::hex(&bytes));
                Ok(written.into_iter().chain([(action, entry)]).collect())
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

fn shaped(log: &Log, entry: &Claim) -> Result<Claim> {
    let entry = Claim {
        statement: entry.statement.clone(),
        premises: entry
            .premises
            .iter()
            .map(|premise| claimed(log, premise))
            .collect::<Result<_>>()?,
        conclusion: entry
            .conclusion
            .as_deref()
            .map(|conclusion| claimed(log, conclusion))
            .transpose()?,
    };
    match (
        entry.statement.is_empty(),
        entry.premises.is_empty(),
        &entry.conclusion,
    ) {
        (true, true, None) => Err(Refusal::NoStatement),
        (_, true, Some(_)) => Err(Refusal::ConclusionAlone),
        (false, false, _) => Err(Refusal::StatementBesidePremises),
        (false, true, None) | (true, false, _) => entry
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
    .map(|()| entry)
}

fn made(claims: &BTreeMap<String, Claim>, entry: &Claim) -> Written {
    let id = entry.id();
    if claims.contains_key(&id) {
        Vec::new()
    } else {
        vec![(Type::Claim { claim: id }, Some(entry.clone()))]
    }
}

pub fn claim(store: &mut Store, entry: &Claim, by: &Key<'_>) -> Result<Wrote> {
    acted(store, by, |_, log| {
        let entry = shaped(log, entry)?;
        Ok((made(&log.claims, &entry), Named::Entry(entry.id())))
    })
}

struct Built {
    frontier: Vec<(String, BTreeSet<String>)>,
    claims: BTreeMap<String, Claim>,
    superseded: BTreeSet<String>,
    written: Written,
}

fn led(log: &Log) -> BTreeSet<(String, String)> {
    crate::reconcile::closure(
        &log.actions
            .iter()
            .flat_map(|action| match &action.r#type {
                Type::Revise {
                    revision,
                    supersedes,
                } => supersedes
                    .iter()
                    .map(|superseded| (revision.clone(), superseded.clone()))
                    .collect(),
                Type::Claim { .. }
                | Type::Assign { .. }
                | Type::Withdraw { .. }
                | Type::Sign { .. } => Vec::new(),
            })
            .collect(),
    )
}

pub fn revise(
    store: &mut Store,
    revision: &Revision,
    supersedes: &[String],
    by: &Key<'_>,
) -> Result<Wrote> {
    acted(store, by, |conn, log| {
        let machines: BTreeSet<&String> = log
            .actions
            .iter()
            .flat_map(|action| match &action.r#type {
                Type::Assign { machine, .. } | Type::Sign { machine, .. } => vec![machine],
                Type::Revise {
                    revision,
                    supersedes,
                } if !log.claims.contains_key(revision) => {
                    std::iter::once(revision).chain(supersedes).collect()
                }
                Type::Claim { .. } | Type::Revise { .. } | Type::Withdraw { .. } => Vec::new(),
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
            Revision::Claim(entry) => {
                let entry = shaped(log, entry)?;
                let id = entry.id();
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
                        .chain([(id.clone(), entry.clone())])
                        .collect(),
                    superseded: led(log)
                        .into_iter()
                        .map(|(_, superseded)| superseded)
                        .chain(of.iter().cloned())
                        .collect(),
                    written: made(&log.claims, &entry)
                        .into_iter()
                        .chain([(
                            Type::Revise {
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
                                            let again = Claim {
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
                                                        Type::Revise {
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
                            hash(conn, &Machine::Hash(name.clone()))
                        }
                    })
                    .collect::<Result<_>>()?;
                itself(&id, &of)?;
                Ok((
                    vec![(
                        Type::Revise {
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

pub fn assign(store: &mut Store, claim: &str, machine: &Machine, by: &Key<'_>) -> Result<Wrote> {
    acted(store, by, |conn, log| {
        Ok((
            vec![(
                Type::Assign {
                    claim: claimed(log, claim)?,
                    machine: hash(conn, machine)?,
                },
                None,
            )],
            Named::Action,
        ))
    })
}

pub fn withdraw(store: &mut Store, assigns: &[String], by: &Key<'_>) -> Result<Wrote> {
    acted(store, by, |_, log| {
        let assigned: Vec<&String> = log
            .actions
            .iter()
            .filter(|action| matches!(action.r#type, Type::Assign { .. }))
            .map(|action| &action.id)
            .collect();
        Ok((
            vec![(
                Type::Withdraw {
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

pub fn sign(
    store: &mut Store,
    claim: &str,
    machine: &Machine,
    verdict: Verdict,
    by: &Key<'_>,
) -> Result<Wrote> {
    acted(store, by, |conn, log| {
        let claim = claimed(log, claim)?;
        let machine = hash(conn, machine)?;
        let signed = log.actions.iter().any(|action| {
            action.key == by.id
                && matches!(
                    &action.r#type,
                    Type::Sign { claim: on, machine: of, .. } if *on == claim && *of == machine
                )
        });
        let led = led(log);
        let withdrawn: BTreeSet<&String> = log
            .actions
            .iter()
            .flat_map(|action| match &action.r#type {
                Type::Withdraw { assigns } => assigns.iter().collect(),
                Type::Claim { .. }
                | Type::Revise { .. }
                | Type::Assign { .. }
                | Type::Sign { .. } => Vec::new(),
            })
            .collect();
        let assigned = log.actions.iter().any(|action| {
            matches!(
                &action.r#type,
                Type::Assign { claim: on, machine: to }
                    if !withdrawn.contains(&action.id)
                        && (*on == claim || led.contains(&(claim.clone(), on.clone())))
                        && (*to == machine || led.contains(&(machine.clone(), to.clone())))
            )
        });
        match (signed, assigned) {
            (true, _) => Err(Error::Refused(Refusal::Signed {
                key: by.id.to_owned(),
                machine,
                claim,
            })),
            (false, false) => Err(Error::Refused(Refusal::NoAssign { machine, claim })),
            (false, true) => Ok((
                vec![(
                    Type::Sign {
                        claim,
                        machine,
                        verdict,
                    },
                    None,
                )],
                Named::Action,
            )),
        }
    })
}
