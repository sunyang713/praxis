use crate::entry::{Act, Action, Exit, Parts};
use crate::store::live::{self, Clock};
use crate::store::{Store, log};
use crate::{Error, Result};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

pub type Relation = BTreeSet<(String, String)>;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Reconciliation {
    pub machines: BTreeSet<String>,
    pub actions: Vec<Action>,
    pub claims: BTreeMap<String, Parts>,
    pub numbers: BTreeMap<String, usize>,
    pub order: Vec<String>,
    pub premise: Relation,
    pub conclusion: Relation,
    pub revision: Relation,
    pub assignment: Relation,
    pub accept: Relation,
    pub reject: Relation,
    pub lease: Relation,
    pub sets: BTreeMap<String, BTreeSet<String>>,
}

impl Reconciliation {
    pub fn relation(&self, name: &str) -> Option<&Relation> {
        [
            ("premise", &self.premise),
            ("conclusion", &self.conclusion),
            ("revision", &self.revision),
            ("assignment", &self.assignment),
            ("accept", &self.accept),
            ("reject", &self.reject),
            ("lease", &self.lease),
        ]
        .into_iter()
        .find(|(named, _)| *named == name)
        .map(|(_, relation)| relation)
    }
}

#[derive(Clone, Copy, Debug)]
pub enum At<'a> {
    Now(Clock),
    Action(&'a str),
}

pub(crate) fn fixpoint<T: PartialEq + Clone>(start: T, step: impl Fn(&T) -> T) -> T {
    std::iter::successors(Some(start.clone()), |reached| {
        let next = step(reached);
        (next != *reached).then_some(next)
    })
    .fold(start, |_, reached| reached)
}

pub(crate) fn closure(relation: &Relation) -> Relation {
    fixpoint(relation.clone(), |reached| {
        relation
            .iter()
            .cloned()
            .chain(reached.iter().flat_map(|(a, b)| {
                relation
                    .range((b.clone(), String::new())..)
                    .take_while(move |(x, _)| x == b)
                    .map(move |(_, c)| (a.clone(), c.clone()))
            }))
            .collect()
    })
}

fn follows(
    claims: &BTreeMap<String, Parts>,
    accept: &Relation,
    among: &BTreeSet<String>,
) -> BTreeSet<String> {
    fixpoint(
        accept
            .iter()
            .map(|(claim, _)| claim)
            .filter(|claim| among.contains(*claim))
            .cloned()
            .collect::<BTreeSet<String>>(),
        |accepted| {
            claims
                .iter()
                .filter(|(id, parts)| accepted.contains(*id) && parts.premises.is_subset(accepted))
                .filter_map(|(_, parts)| parts.conclusion.clone())
                .filter(|conclusion| among.contains(conclusion))
                .chain(accepted.iter().cloned())
                .collect()
        },
    )
}

pub fn accepted(reconciliation: &Reconciliation, among: &BTreeSet<String>) -> BTreeSet<String> {
    follows(&reconciliation.claims, &reconciliation.accept, among)
}

pub fn reconcile(
    store: &Store,
    at: &At<'_>,
    machines: &BTreeSet<String>,
) -> Result<Reconciliation> {
    let (log, leased) = store.read(|conn| {
        Ok((
            log::read(conn)?,
            match at {
                At::Now(clock) => live::held(conn, live::moment(*clock)?)?
                    .into_iter()
                    .map(|(claim, machine, _)| (claim, machine))
                    .collect(),
                At::Action(_) => Relation::new(),
            },
        ))
    })?;
    let last = match at {
        At::Now(_) => log::heads(&log.actions),
        At::Action(prefix) => log::unique(log.actions.iter().map(|action| &action.id), prefix)
            .map(|last| BTreeSet::from([last]))
            .ok_or_else(|| Error::NoAction((*prefix).to_owned()))?,
    };
    let named: BTreeMap<&String, &Action> = log
        .actions
        .iter()
        .map(|action| (&action.id, action))
        .collect();
    let heights: BTreeMap<String, usize> = std::iter::successors(Some(last), |frontier| {
        let before: BTreeSet<String> = frontier
            .iter()
            .filter_map(|id| named.get(id))
            .flat_map(|action| action.after.iter().cloned())
            .collect();
        (!before.is_empty()).then_some(before)
    })
    .enumerate()
    .flat_map(|(height, frontier)| frontier.into_iter().map(move |id| (id, height)))
    .collect();
    let actions: Vec<Action> = log
        .actions
        .iter()
        .filter_map(|action| {
            heights
                .get(&action.id)
                .map(|height| ((Reverse(*height), &action.id), action))
        })
        .collect::<BTreeMap<_, _>>()
        .into_values()
        .cloned()
        .collect();
    let claims: BTreeMap<String, Parts> = actions
        .iter()
        .filter_map(|action| match &action.act {
            Act::Claim { claim } => log
                .claims
                .get(claim)
                .map(|parts| (claim.clone(), parts.clone())),
            Act::Revise { .. }
            | Act::Execute { .. }
            | Act::Assign { .. }
            | Act::Withdraw { .. } => None,
        })
        .collect();
    let counting: Vec<&Action> = actions
        .iter()
        .filter(|action| machines.contains(&action.by))
        .collect();
    let led = |of_claims: bool| -> Relation {
        closure(
            &counting
                .iter()
                .flat_map(|action| match &action.act {
                    Act::Revise {
                        revision,
                        supersedes,
                    } if claims.contains_key(revision) == of_claims => supersedes
                        .iter()
                        .map(|superseded| (revision.clone(), superseded.clone()))
                        .collect(),
                    Act::Claim { .. }
                    | Act::Revise { .. }
                    | Act::Execute { .. }
                    | Act::Assign { .. }
                    | Act::Withdraw { .. } => Vec::new(),
                })
                .collect(),
        )
    };
    let revised = led(true);
    let moved = led(false);
    let executed = |exit: Exit| -> Relation {
        counting
            .iter()
            .filter_map(|action| match &action.act {
                Act::Execute { claim, exit: ended } if *ended == exit => {
                    Some((claim.clone(), action.by.clone()))
                }
                Act::Claim { .. }
                | Act::Revise { .. }
                | Act::Execute { .. }
                | Act::Assign { .. }
                | Act::Withdraw { .. } => None,
            })
            .collect()
    };
    let accept = executed(Exit::Accept);
    let truth = follows(&claims, &accept, &claims.keys().cloned().collect());
    let removed: BTreeSet<&String> = counting
        .iter()
        .flat_map(|action| match &action.act {
            Act::Withdraw { assigns } => assigns.iter().collect(),
            Act::Claim { .. } | Act::Revise { .. } | Act::Execute { .. } | Act::Assign { .. } => {
                Vec::new()
            }
        })
        .collect();
    let leading = |led: &Relation, to: &String| -> Vec<String> {
        std::iter::once(to.clone())
            .chain(
                led.iter()
                    .filter(|(_, superseded)| superseded == to)
                    .map(|(revision, _)| revision.clone()),
            )
            .collect()
    };
    let assignment: Relation = counting
        .iter()
        .filter(|action| !removed.contains(&action.id))
        .flat_map(|action| match &action.act {
            Act::Assign { claim, machine } => {
                let held: Vec<String> = leading(&moved, machine)
                    .into_iter()
                    .filter(|candidate| machines.contains(candidate))
                    .collect();
                leading(&revised, claim)
                    .into_iter()
                    .flat_map(|claim| {
                        held.iter()
                            .filter(|candidate| {
                                !held.iter().any(|other| {
                                    moved.contains(&(other.clone(), (*candidate).clone()))
                                        && !moved.contains(&((*candidate).clone(), other.clone()))
                                })
                            })
                            .map(|candidate| (claim.clone(), candidate.clone()))
                            .collect::<Vec<_>>()
                    })
                    .collect()
            }
            Act::Claim { .. } | Act::Revise { .. } | Act::Execute { .. } | Act::Withdraw { .. } => {
                Vec::new()
            }
        })
        .collect();
    let spoken: Relation = actions
        .iter()
        .filter_map(|action| match &action.act {
            Act::Execute { claim, .. } => Some((claim.clone(), action.by.clone())),
            Act::Claim { .. } | Act::Revise { .. } | Act::Assign { .. } | Act::Withdraw { .. } => {
                None
            }
        })
        .collect();
    let firsts: BTreeMap<String, usize> = actions
        .iter()
        .flat_map(|action| {
            match &action.act {
                Act::Claim { claim } | Act::Execute { claim, .. } => vec![claim.clone()],
                Act::Revise {
                    revision,
                    supersedes,
                } => std::iter::once(revision)
                    .chain(supersedes)
                    .cloned()
                    .collect(),
                Act::Assign { claim, machine } => vec![claim.clone(), machine.clone()],
                Act::Withdraw { .. } => Vec::new(),
            }
            .into_iter()
            .chain([action.by.clone()])
        })
        .enumerate()
        .map(|(index, id)| (id, index))
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    Ok(Reconciliation {
        machines: machines.clone(),
        numbers: log
            .numbers
            .into_iter()
            .filter(|(claim, _)| claims.contains_key(claim))
            .collect(),
        order: firsts
            .into_iter()
            .map(|(id, index)| (index, id))
            .collect::<BTreeMap<usize, String>>()
            .into_values()
            .collect(),
        premise: claims
            .iter()
            .flat_map(|(id, parts)| {
                parts
                    .premises
                    .iter()
                    .map(move |premise| (id.clone(), premise.clone()))
            })
            .collect(),
        conclusion: claims
            .iter()
            .filter_map(|(id, parts)| {
                parts
                    .conclusion
                    .as_ref()
                    .map(|conclusion| (id.clone(), conclusion.clone()))
            })
            .collect(),
        revision: revised
            .into_iter()
            .filter(|(revision, superseded)| {
                truth.contains(revision) || !truth.contains(superseded)
            })
            .collect(),
        assignment,
        reject: executed(Exit::Reject),
        accept,
        lease: &leased - &spoken,
        sets: BTreeMap::new(),
        claims,
        actions,
    })
}

fn current(reconciliation: &Reconciliation) -> BTreeSet<String> {
    let replaced: BTreeSet<&String> = reconciliation
        .revision
        .iter()
        .filter(|(revision, superseded)| {
            !reconciliation
                .revision
                .contains(&(superseded.clone(), revision.clone()))
        })
        .map(|(_, superseded)| superseded)
        .collect();
    reconciliation
        .claims
        .keys()
        .filter(|claim| !replaced.contains(claim))
        .cloned()
        .collect()
}

fn contradictions(
    claims: &BTreeMap<String, Parts>,
    accepted: &BTreeSet<String>,
) -> BTreeSet<String> {
    claims
        .iter()
        .filter(|(id, parts)| {
            parts.conclusion.is_none()
                && !parts.premises.is_empty()
                && accepted.contains(*id)
                && parts.premises.is_subset(accepted)
        })
        .map(|(id, _)| id.clone())
        .collect()
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Provenance {
    pub rests: BTreeSet<(String, String)>,
    pub ends: BTreeSet<String>,
    pub accepts: BTreeSet<(String, String)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reason {
    NoLongerAccepted,
    Contradiction { not: String, with: BTreeSet<String> },
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Cause {
    Revision {
        revision: String,
        superseded: String,
    },
    Execution {
        claim: String,
        machine: String,
    },
    Machine {
        claim: String,
        machine: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Worse {
    pub claim: String,
    pub reason: Reason,
    pub provenance: Provenance,
    pub cause: BTreeSet<Cause>,
}

fn provenance(
    reconciliation: &Reconciliation,
    accepted: &BTreeSet<String>,
    claim: &str,
) -> Provenance {
    let executed: BTreeSet<&String> = reconciliation
        .accept
        .iter()
        .map(|(claim, _)| claim)
        .collect();
    let supported: Vec<(&String, &Parts)> = reconciliation
        .claims
        .iter()
        .filter(|(id, parts)| accepted.contains(*id) && parts.premises.is_subset(accepted))
        .collect();
    let rests_of = |reached: &BTreeSet<String>| -> BTreeSet<(String, String)> {
        supported
            .iter()
            .flat_map(|(id, parts)| {
                parts
                    .premises
                    .iter()
                    .filter(|_| reached.contains(*id))
                    .map(|premise| ((*id).clone(), premise.clone()))
                    .chain(
                        parts
                            .conclusion
                            .iter()
                            .filter(|conclusion| {
                                reached.contains(*conclusion) && !executed.contains(conclusion)
                            })
                            .map(|conclusion| (conclusion.clone(), (*id).clone())),
                    )
            })
            .collect()
    };
    let reached = fixpoint(BTreeSet::from([claim.to_owned()]), |reached| {
        rests_of(reached)
            .into_iter()
            .map(|(_, on)| on)
            .chain(reached.iter().cloned())
            .collect()
    });
    let rests = rests_of(&reached);
    Provenance {
        ends: reached
            .iter()
            .filter(|claim| {
                executed.contains(claim) && !rests.iter().any(|(from, _)| from == *claim)
            })
            .cloned()
            .collect(),
        accepts: reconciliation
            .accept
            .iter()
            .filter(|(claim, _)| reached.contains(claim))
            .cloned()
            .collect(),
        rests,
    }
}

fn cause(
    provenance: &Provenance,
    read: &Reconciliation,
    other: &Reconciliation,
) -> BTreeSet<Cause> {
    read.revision
        .symmetric_difference(&other.revision)
        .filter(|(revision, superseded)| {
            provenance.ends.contains(revision) || provenance.ends.contains(superseded)
        })
        .map(|(revision, superseded)| Cause::Revision {
            revision: revision.clone(),
            superseded: superseded.clone(),
        })
        .chain(
            provenance
                .accepts
                .iter()
                .filter(|(claim, _)| provenance.ends.contains(claim))
                .filter_map(|(claim, machine)| {
                    match (
                        other.machines.contains(machine),
                        other.accept.contains(&(claim.clone(), machine.clone())),
                    ) {
                        (false, _) => Some(Cause::Machine {
                            claim: claim.clone(),
                            machine: machine.clone(),
                        }),
                        (true, false) => Some(Cause::Execution {
                            claim: claim.clone(),
                            machine: machine.clone(),
                        }),
                        (true, true) => None,
                    }
                }),
        )
        .collect()
}

pub fn diff(first: &Reconciliation, second: &Reconciliation) -> Vec<Worse> {
    let before = accepted(first, &current(first));
    let after = accepted(second, &current(second));
    let stood: BTreeSet<&String> = contradictions(&first.claims, &before)
        .iter()
        .filter_map(|not| first.claims.get(not))
        .flat_map(|parts| &parts.premises)
        .collect();
    before
        .iter()
        .filter(|claim| {
            !after.contains(*claim)
                && !second
                    .revision
                    .iter()
                    .any(|(revision, superseded)| superseded == *claim && after.contains(revision))
        })
        .map(|claim| {
            let provenance = provenance(first, &before, claim);
            Worse {
                claim: claim.clone(),
                reason: Reason::NoLongerAccepted,
                cause: cause(&provenance, first, second),
                provenance,
            }
        })
        .chain(
            contradictions(&second.claims, &after)
                .into_iter()
                .filter_map(|not| second.claims.get(&not).map(|parts| (not, parts)))
                .flat_map(|(not, parts)| {
                    let provenance = provenance(second, &after, &not);
                    let cause = cause(&provenance, second, first);
                    parts
                        .premises
                        .iter()
                        .filter(|premise| !stood.contains(premise))
                        .map(|premise| Worse {
                            claim: premise.clone(),
                            reason: Reason::Contradiction {
                                not: not.clone(),
                                with: parts
                                    .premises
                                    .iter()
                                    .filter(|other| *other != premise)
                                    .cloned()
                                    .collect(),
                            },
                            cause: cause.clone(),
                            provenance: provenance.clone(),
                        })
                        .collect::<Vec<_>>()
                }),
        )
        .collect()
}
