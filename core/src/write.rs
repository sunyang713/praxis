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

#[derive(Clone, Copy)]
pub struct Key<'a> {
    pub id: &'a str,
    pub signature: &'a dyn Fn(&[u8]) -> std::io::Result<Vec<u8>>,
}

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

fn sealed(by: &Key<'_>, after: BTreeSet<String>, r#type: Type) -> Result<Action> {
    let refused = |why: String| {
        Error::Refused(Refusal::Signature {
            key: by.id.to_owned(),
            why,
        })
    };
    let lines = entry::lines(&after, &r#type, by.id);
    let signature =
        SshSig::from_pem((by.signature)(lines.as_bytes())?).map_err(|e| refused(e.to_string()))?;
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
    Ok(Action::new(
        after,
        r#type,
        by.id.to_owned(),
        cas::hex(&bytes),
    ))
}

fn written<T>(
    store: &mut Store,
    by: &Key<'_>,
    build: impl FnOnce(Conn<'_>, &Log) -> Result<(T, Vec<Type>, Vec<Claim>)>,
) -> Result<T> {
    store.write(|conn| {
        let log = log::read(conn)?;
        let (made, types, entries) = build(conn, &log)?;
        let (actions, _, _) = types.into_iter().try_fold(
            (
                Vec::new(),
                log::last(&log.actions),
                log.claims.keys().cloned().collect::<BTreeSet<String>>(),
            ),
            |(actions, after, known): (Vec<Action>, BTreeSet<String>, BTreeSet<String>),
             r#type|
             -> Result<_> {
                let named: BTreeSet<String> = match &r#type {
                    Type::Claim { claim } => BTreeSet::from([claim.clone()]),
                    Type::Revise { .. }
                    | Type::Assign { .. }
                    | Type::Withdraw { .. }
                    | Type::Sign { .. } => BTreeSet::new(),
                };
                if named.is_subset(&known) && !named.is_empty() {
                    Ok((actions, after, known))
                } else {
                    sealed(by, after, r#type)
                        .map(|action| {
                            (
                                BTreeSet::from([action.id.clone()]),
                                actions.into_iter().chain([action]).collect(),
                            )
                        })
                        .map(|(after, actions)| (actions, after, &known | &named))
                }
            },
        )?;
        log::append(conn, &actions, &entries)?;
        Ok(made)
    })
}

fn one(
    store: &mut Store,
    by: &Key<'_>,
    build: impl FnOnce(Conn<'_>, &Log) -> Result<Type>,
) -> Result<String> {
    store.write(|conn| {
        let log = log::read(conn)?;
        let action = sealed(by, log::last(&log.actions), build(conn, &log)?)?;
        log::append(conn, std::slice::from_ref(&action), &[])?;
        Ok(action.id)
    })
}

fn shaped(log: &Log, entry: &Claim) -> Result<Claim> {
    let entry = Claim {
        statement: entry.statement.clone(),
        premises: entry
            .premises
            .iter()
            .map(|premise| log::resolve(log, premise))
            .collect::<Result<_>>()?,
        conclusion: entry
            .conclusion
            .as_deref()
            .map(|conclusion| log::resolve(log, conclusion))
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
        (false, true, None) if entry::lined(&entry.statement).is_some() => {
            Err(Refusal::StatementOfLines)
        }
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

pub fn claim(store: &mut Store, entry: &Claim, by: &Key<'_>) -> Result<String> {
    written(store, by, |_, log| {
        let entry = shaped(log, entry)?;
        let id = entry.id();
        Ok((id.clone(), vec![Type::Claim { claim: id }], vec![entry]))
    })
}

pub fn revise(
    store: &mut Store,
    revision: &Revision,
    revises: &[String],
    by: &Key<'_>,
) -> Result<String> {
    written(store, by, |conn, log| {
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
                let of: BTreeSet<String> = revises
                    .iter()
                    .map(|name| log::resolve(log, name))
                    .collect::<Result<_>>()?;
                itself(&id, &of)?;
                let start = (
                    vec![(id.clone(), of.clone())],
                    log.claims
                        .iter()
                        .map(|(claim, named)| (claim.clone(), named.clone()))
                        .chain([(id.clone(), entry.clone())])
                        .collect::<BTreeMap<String, Claim>>(),
                    crate::reconcile::led(log.actions.iter(), entry::Line::claim)
                        .into_iter()
                        .map(|(_, revised)| revised)
                        .chain(of.iter().cloned())
                        .collect::<BTreeSet<String>>(),
                    vec![
                        Type::Claim { claim: id.clone() },
                        Type::Revise {
                            revision: entry::Line::Claim(id.clone()),
                            revises: of,
                        },
                    ],
                    vec![entry],
                );
                let (types, entries) = std::iter::successors(
                    Some(start),
                    |(frontier, claims, revised, types, entries)| {
                        (!frontier.is_empty()).then(|| {
                            frontier.iter().fold(
                                (
                                    Vec::new(),
                                    claims.clone(),
                                    revised.clone(),
                                    types.clone(),
                                    entries.clone(),
                                ),
                                |(frontier, claims, revised, types, entries), (revision, of)| {
                                    claims.clone().into_iter().fold(
                                        (frontier, claims, revised, types, entries),
                                        |(frontier, claims, revised, types, entries),
                                         (claim, named)| {
                                            if claim == *revision
                                                || named.premises.is_disjoint(of)
                                                || revised.contains(&claim)
                                            {
                                                (frontier, claims, revised, types, entries)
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
                                                (
                                                    frontier
                                                        .into_iter()
                                                        .chain([(
                                                            again_id.clone(),
                                                            BTreeSet::from([claim.clone()]),
                                                        )])
                                                        .collect(),
                                                    claims
                                                        .into_iter()
                                                        .chain([(again_id.clone(), again.clone())])
                                                        .collect(),
                                                    revised
                                                        .into_iter()
                                                        .chain([claim.clone()])
                                                        .collect(),
                                                    types
                                                        .into_iter()
                                                        .chain([
                                                            Type::Claim {
                                                                claim: again_id.clone(),
                                                            },
                                                            Type::Revise {
                                                                revision: entry::Line::Claim(
                                                                    again_id,
                                                                ),
                                                                revises: BTreeSet::from([claim]),
                                                            },
                                                        ])
                                                        .collect(),
                                                    entries.into_iter().chain([again]).collect(),
                                                )
                                            }
                                        },
                                    )
                                },
                            )
                        })
                    },
                )
                .fold((Vec::new(), Vec::new()), |_, (_, _, _, types, entries)| {
                    (types, entries)
                });
                Ok((id, types, entries))
            }
            Revision::Machine(command) => {
                let id = cas::put(conn, command)?;
                let machines: BTreeSet<&String> = log
                    .actions
                    .iter()
                    .flat_map(|action| match &action.r#type {
                        Type::Assign { machine, .. } | Type::Sign { machine, .. } => vec![machine],
                        Type::Revise {
                            revision: entry::Line::Machine(machine),
                            revises,
                        } => std::iter::once(machine).chain(revises).collect(),
                        Type::Revise {
                            revision: entry::Line::Claim(_),
                            ..
                        }
                        | Type::Claim { .. }
                        | Type::Withdraw { .. } => Vec::new(),
                    })
                    .collect();
                let of: BTreeSet<String> = revises
                    .iter()
                    .map(|name| {
                        log::unique(machines.iter().copied(), name)
                            .ok_or_else(|| Error::Refused(Refusal::NoMachine(name.clone())))
                    })
                    .collect::<Result<_>>()?;
                itself(&id, &of)?;
                Ok((
                    id.clone(),
                    vec![Type::Revise {
                        revision: entry::Line::Machine(id),
                        revises: of,
                    }],
                    Vec::new(),
                ))
            }
        }
    })
}

pub fn assign(store: &mut Store, claim: &str, machine: &Machine, by: &Key<'_>) -> Result<String> {
    one(store, by, |conn, log| {
        Ok(Type::Assign {
            claim: log::resolve(log, claim)?,
            machine: hash(conn, machine)?,
        })
    })
}

pub fn withdraw(store: &mut Store, assigns: &[String], by: &Key<'_>) -> Result<String> {
    one(store, by, |_, log| {
        let assigned: Vec<&String> = log
            .actions
            .iter()
            .filter(|action| matches!(action.r#type, Type::Assign { .. }))
            .map(|action| &action.id)
            .collect();
        Ok(Type::Withdraw {
            assigns: assigns
                .iter()
                .map(|assign| {
                    log::unique(assigned.iter().copied(), assign)
                        .ok_or_else(|| Error::Refused(Refusal::NotAnAssign(assign.clone())))
                })
                .collect::<Result<_>>()?,
        })
    })
}

pub fn sign(
    store: &mut Store,
    claim: &str,
    machine: &Machine,
    verdict: Verdict,
    by: &Key<'_>,
) -> Result<String> {
    one(store, by, |conn, log| {
        let claim = log::resolve(log, claim)?;
        let machine = hash(conn, machine)?;
        let signed = log.actions.iter().any(|action| {
            action.key == by.id
                && matches!(
                    &action.r#type,
                    Type::Sign { claim: on, machine: of, .. } if *on == claim && *of == machine
                )
        });
        let revised = crate::reconcile::led(log.actions.iter(), entry::Line::claim);
        let moved = crate::reconcile::led(log.actions.iter(), entry::Line::machine);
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
                        && (*on == claim || revised.contains(&(claim.clone(), on.clone())))
                        && (*to == machine || moved.contains(&(machine.clone(), to.clone())))
            )
        });
        match (signed, assigned) {
            (true, _) => Err(Error::Refused(Refusal::Signed {
                key: by.id.to_owned(),
                machine,
                claim,
            })),
            (false, false) => Err(Error::Refused(Refusal::NoAssign { machine, claim })),
            (false, true) => Ok(Type::Sign {
                claim,
                machine,
                verdict,
            }),
        }
    })
}
